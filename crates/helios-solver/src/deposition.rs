//! Primary-fluence energy deposition (TERMA) along a beam ray.
//!
//! Companion to the [`forward_project_ray`](crate::forward_project_ray) line
//! integral: where the projector reduces `∫ μ dl` to a single optical depth, this
//! kernel *deposits* the energy the primary beam loses as it attenuates, voxel by
//! voxel, producing the terma (total energy released per unit mass) that a
//! collapsed-cone/convolution dose engine spreads with a scatter kernel.

use crate::attenuation_map::voxel_attenuation;
use crate::projector::{ray_grid_interval, sample_volume_along_ray, RayMarchPlan};
use aequitas::systems::si::quantities::EnergyPerArea;
use eunomia::UnitScalar;
use helios_domain::Volume;
use helios_math::{GeometryScalar, NumericElement, Point3, Ray};
use hyperion::{
    quantity::{OpticalDepth, PathLength},
    TransportError,
};

#[inline]
fn segment_optical_depth<T: GeometryScalar + UnitScalar>(
    mu_sample: T,
    path: PathLength<T>,
) -> Result<OpticalDepth<T>, TransportError<T>> {
    voxel_attenuation(mu_sample)?.optical_depth(path)
}

/// Nearest voxel index along one axis for a continuous index `coord`, clamped to
/// `[0, n−1]`. Segment midpoints lie inside the node-centre AABB, so the clamp
/// only guards floating-point boundary rounding.
fn nearest<T: GeometryScalar>(coord: T, n: usize) -> usize {
    let half = <T as GeometryScalar>::from_f64(0.5);
    let r = (coord + half).floor().to_f64();
    if r <= 0.0 {
        0
    } else {
        (r as usize).min(n - 1)
    }
}

/// Deposit primary-beam areal energy along `ray` into `dose`, returning the
/// total areal energy removed from the primary beam.
///
/// # Model
/// The primary energy fluence attenuates as `Ψ(s) = weight · e^{−τ(s)}`. The
/// areal energy lost in a path segment `[s_i, s_{i+1}]` is
/// `weight · (e^{−τ_i} − e^{−τ_{i+1}})`; it is scattered into the voxel nearest
/// the segment midpoint. Because the per-segment losses telescope, the returned
/// total is **exactly** `weight · (1 − e^{−τ_total})` — independent of `step_mm`
/// — and equals the sum of the deposited voxel values (energy conservation).
/// This is the attenuated areal-energy loss along the ray; converting to
/// absorbed dose (Gy) requires an explicit `μ_en/ρ` or `1/(ρ·Δl)` factor, and
/// lateral scatter is a later increment.
///
/// # Units
/// `dose` and `mu` must share the same grid. `mu` is in cm⁻¹ and the grid / `ray`
/// in mm, so segment lengths are converted mm→cm (matching the projector). A ray
/// that misses the grid deposits nothing and returns zero. Deposition covers the
/// half-line `t ≥ 0`: an origin inside the grid deposits only ahead of itself,
/// and the voxels behind the origin are untouched. The returned total is an
/// Aequitas [`EnergyPerArea`] quantity (J/m² when `weight` is in J/m²); the
/// voxel field remains the established scalar `Volume` storage boundary and
/// inherits that areal-energy unit.
///
/// # Errors
///
/// Returns [`TransportError`] when a sampled attenuation coefficient is negative
/// or non-finite, or when an optical-depth product or partial sum is non-finite.
/// Validation completes before `dose` is mutated, so an error leaves the output
/// unchanged.
pub fn deposit_ray_terma<T: GeometryScalar + UnitScalar>(
    dose: &mut Volume<T>,
    mu: &Volume<T>,
    ray: &Ray<T>,
    weight: T,
    step_mm: T,
) -> Result<EnergyPerArea<T>, TransportError<T>> {
    deposit_terma_impl(dose, mu, ray, weight, step_mm, None)
}

/// Divergent-fan variant of [`deposit_ray_terma`]: the per-segment areal energy
/// is additionally scaled by the inverse-square fluence falloff `(sad_mm / r)²`
/// from the point source at `focal`, with `r` the focal-to-segment distance.
///
/// The factor is 1 at isocentre (`r = sad_mm`), `> 1` nearer the source, and `< 1`
/// beyond — the geometric divergence of a real fan beam. It reduces to
/// [`deposit_ray_terma`] as `sad_mm → ∞`. The returned total is no longer the
/// closed-form `weight·(1 − e^{−τ})` (the falloff breaks the telescoping) but still
/// equals the summed deposited voxel values.
///
/// # Errors
///
/// Returns the same typed transport failures as [`deposit_ray_terma`]. The
/// returned total is an Aequitas [`EnergyPerArea`] quantity; voxel storage keeps
/// the established scalar `Volume` boundary and inherits that areal-energy unit.
pub fn deposit_ray_terma_diverging<T: GeometryScalar + UnitScalar>(
    dose: &mut Volume<T>,
    mu: &Volume<T>,
    ray: &Ray<T>,
    weight: T,
    step_mm: T,
    focal: Point3<T>,
    sad_mm: T,
) -> Result<EnergyPerArea<T>, TransportError<T>> {
    deposit_terma_impl(dose, mu, ray, weight, step_mm, Some((focal, sad_mm)))
}

/// Shared ray-march for [`deposit_ray_terma`] and [`deposit_ray_terma_diverging`];
/// `falloff = Some((focal, sad))` applies the inverse-square divergence factor.
fn deposit_terma_impl<T: GeometryScalar + UnitScalar>(
    dose: &mut Volume<T>,
    mu: &Volume<T>,
    ray: &Ray<T>,
    weight: T,
    step_mm: T,
    falloff: Option<(Point3<T>, T)>,
) -> Result<EnergyPerArea<T>, TransportError<T>> {
    let grid = *mu.grid();
    debug_assert_eq!(
        grid.dims(),
        dose.grid().dims(),
        "dose and mu must share the same grid"
    );
    let Some((t_enter, t_exit)) = ray_grid_interval(&grid, ray) else {
        return Ok(EnergyPerArea::from_base(T::ZERO));
    };
    let Some(plan) = RayMarchPlan::from_interval(t_enter, t_exit, step_mm) else {
        return Ok(EnergyPerArea::from_base(T::ZERO));
    };
    let path = PathLength::new(plan.segment_length())?;
    let [nx, ny, nz] = grid.dims();

    // Validate the complete ray before mutating the output. Non-negative
    // segment depths make every partial sum bounded by this checked total.
    let _validated_total = (0..plan.steps()).try_fold(OpticalDepth::zero(), |total, i| {
        let (_, _, mu_sample) = sample_volume_along_ray(mu, ray, plan, i);
        total.checked_add(segment_optical_depth(mu_sample, path)?)
    })?;

    let mut optical_depth = OpticalDepth::zero();
    let mut trans_before = <T as NumericElement>::ONE; // e^{−τ} at τ = 0.
    let mut total = T::ZERO;
    for i in 0..plan.steps() {
        let (world_pt, index, mu_sample) = sample_volume_along_ray(mu, ray, plan, i);
        optical_depth = optical_depth.checked_add(segment_optical_depth(mu_sample, path)?)?;
        let trans_after = optical_depth.transmission().into_quantity().into_base();
        let mut absorbed = weight * (trans_before - trans_after);
        if let Some((focal, sad)) = falloff {
            let dx = world_pt.x - focal.x;
            let dy = world_pt.y - focal.y;
            let dz = world_pt.z - focal.z;
            let r2 = dx * dx + dy * dy + dz * dz;
            if r2 > T::ZERO {
                absorbed *= sad * sad * r2.recip();
            }
        }
        dose.add_at(
            nearest(index.x, nx),
            nearest(index.y, ny),
            nearest(index.z, nz),
            absorbed,
        );
        total += absorbed;
        trans_before = trans_after;
    }
    Ok(EnergyPerArea::from_base(total))
}

#[cfg(test)]
mod tests {
    #![expect(
        clippy::unwrap_used,
        reason = "ratchet HELIOS-UNWRAP-1: pre-existing debt"
    )]
    use super::*;
    use crate::test_support::{
        quarter_turn_rotation, ORIENTED_FRAME_ROUNDINGS, RAY_DIRECTION_ROUNDINGS,
        SLAB_ENDPOINT_ROUNDINGS,
    };
    use aequitas::systems::si::{quantities::Length, units::Millimeter};
    use eunomia::assert_relative_eq;
    use helios_domain::VoxelGrid;
    use helios_math::ShippedScalar;
    use helios_math::{Point3, Vector3};
    use std::num::NonZeroUsize;
    use std::ops::RangeInclusive;
    use std::thread;

    /// Node-box extent of the 9-voxel, 2 mm cube along each axis.
    const CUBE_EXTENT_MM: f64 = 16.0;

    /// Distance from the central beam's origin to the cube's entry face.
    const BEAM_STANDOFF_MM: f64 = 50.0;

    // Uniform-μ cube: 9³ voxels, 2 mm spacing → node box [0,16] mm = 1.6 cm/axis.
    fn uniform_cube(mu_val: f64) -> Volume<f64> {
        let grid = VoxelGrid::axis_aligned(
            [9, 9, 9],
            [Length::from_unit::<Millimeter>(2.0); 3],
            Point3::new(0.0, 0.0, 0.0),
        )
        .expect("grid");
        Volume::from_shape_fn(grid, move |_| mu_val)
    }

    // +x ray through the cube centre (y = z = 8 mm), starting outside the box.
    fn central_x_ray() -> Ray<f64> {
        Ray::try_new(
            Point3::new(-BEAM_STANDOFF_MM, 8.0, 8.0),
            Vector3::new(1.0, 0.0, 0.0),
        )
        .expect("unit +x ray")
    }

    fn oriented_cube(mu_val: f64) -> Volume<f64> {
        let grid = VoxelGrid::oriented(
            [9, 9, 9],
            [Length::from_unit::<Millimeter>(2.0); 3],
            Point3::new(10.0, 20.0, 30.0),
            quarter_turn_rotation(),
        )
        .expect("grid");
        Volume::from_shape_fn(grid, move |_| mu_val)
    }

    /// Unit roundoff `u = EPSILON / 2` of `T`.
    fn unit_roundoff<T: ShippedScalar>() -> T {
        T::EPSILON / T::from_f64(2.0)
    }

    /// `exp` as the kernel evaluates it, `FloatElement::exp`. A method call on a
    /// concrete `f64` or `f32` resolves to the inherent `std` function, whose
    /// precision varies by platform, so references go through this function.
    fn kernel_exp<T: ShippedScalar>(x: T) -> T {
        x.exp()
    }

    /// Error bound of the `exp` the kernel evaluates, in ulps of the exact
    /// result: 1.
    ///
    /// The kernel (`transmission()` of `hyperion-transport`) and the generic
    /// references call `eunomia`'s `FloatElement::exp`, which is `libm::exp`
    /// for `f64` and `libm::expf` for `f32` (crate `libm` 0.2.16, a pure-Rust
    /// port of FreeBSD `e_exp.c` and `e_expf.c`, `Cargo.lock` checksum
    /// `b6d2cec3eae94f9f509c767b45932f1ada8350c4bdb85af2fcab4a3c14807981`).
    /// No platform C library is called, so no libc figure applies on any
    /// host, the CI runner included.
    ///
    /// Validity range: arguments whose result is a normal number, that is
    /// `exp(x) >= MIN_POSITIVE`, `x >= -87.33654` for `f32` and
    /// `x >= -708.396` for `f64`. A subnormal result has fewer significant
    /// bits, so its relative error is larger and none of the figures below
    /// covers it; the kernel bounds therefore need `tau` below 87.3 in `f32`
    /// and 708.4 in `f64`.
    ///
    /// - `f64`: `src/math/exp.rs` of `libm` states "according to an error
    ///   analysis, the error is always less than 1 ulp". An error analysis
    ///   bounds the distance to the exact `exp(x)`, so the figure is read in
    ///   ulps of the exact result. It is a claim of the ported source, not
    ///   re-derived here, and no test here checks it: a check needs an `exp`
    ///   more precise than `f64`, which this crate does not have.
    /// - `f32`: `src/math/expf.rs` and the FreeBSD source it ports state no
    ///   bound, so the figure is measured. The test
    ///   `single_precision_exp_is_within_the_allowance_at_every_normal_result`
    ///   evaluates `libm::expf` at every one of the 1,118,743,632 `f32`
    ///   arguments from `-0` down to the last with a normal result (bit
    ///   pattern `0xC2AEAC4F`) and compares each value with `libm::exp` of the
    ///   same argument in `f64`. Over all of them the largest error is
    ///   0.910078 ulps of the exact result and 1.286665 `f32` unit roundoffs
    ///   `u` (one ulp spans `u` to `2u` of relative size across a binade); no
    ///   argument exceeds 1 ulp or `2u`. The enumeration covers every
    ///   argument, so for `f32` it is a proof rather than a sample, conditional
    ///   on the `f64` claim above: the reference differs from the exact value
    ///   by at most `2^-28` of an `f32` ulp or of `u`, which the test adds to
    ///   its bounds. Measured on `x86_64-pc-windows-msvc` with `rustc` 1.97.0
    ///   and the `libm` above, in 17.5 s on one thread and 1.3 s on 24
    ///   threads. The table is not target-specific in principle, as `libm` is
    ///   pure Rust without fused multiply-add contraction, but only that host
    ///   was run. The test pins the printed figures, so a different `libm`
    ///   result fails it and the table and this doc must be re-measured; it
    ///   is `#[ignore]`d from the ordinary profiles and runs under the
    ///   `exhaustive` profile of `.config/nextest.toml`. The sampled
    ///   `single_precision_exp_stays_within_the_allowance` is its in-budget
    ///   smoke.
    const EXP_MAX_ULPS: f64 = 1.0;

    /// Largest size of one ulp of `T` relative to the value it spaces, for the
    /// exact normal value `v` in the binade `2^e <= |v| < 2^(e+1)`:
    /// `ulp(v) / |v| <= 2^(1-p) = EPSILON = 2u`, with `ulp(v) = 2^(e - p + 1)`.
    const ULP_IN_UNIT_ROUNDOFFS: f64 = 2.0;

    /// Relative error of `exp`, in `u`: `EXP_MAX_ULPS` ulps at their largest
    /// relative size.
    const EXP_ROUNDINGS: f64 = EXP_MAX_ULPS * ULP_IN_UNIT_ROUNDOFFS;

    /// Roundings of one segment's optical depth that do not scale with the
    /// segment count, 7 in all:
    ///
    /// - `mu` to base units (1): `from_unit::<PerCentimeter>` multiplies by
    ///   the exactly representable `1e2`, so only the product rounds.
    /// - The step from millimetres to base units (2): the scale 0.001
    ///   rounds in the scalar representation, then multiplication rounds.
    /// - The product of the two base-unit values (1).
    /// - `step_mm = length * recip(n)` (2): the reciprocal and the product.
    /// - The subtraction forming `length` (1).
    const SEGMENT_DEPTH_ROUNDINGS: f64 = 7.0;

    /// Conditioning `(|t_enter| + |t_exit|) / length` of the chord length
    /// against errors in the two slab parameters.
    fn slab_conditioning<T: ShippedScalar>(t_enter: T, t_exit: T) -> T {
        (t_enter.abs() + t_exit.abs()) / (t_exit - t_enter)
    }

    /// Conditioning of the central beam: entry at the standoff, exit one cube
    /// extent beyond it.
    fn central_beam_conditioning<T: ShippedScalar>() -> T {
        slab_conditioning(
            T::from_f64(BEAM_STANDOFF_MM),
            T::from_f64(BEAM_STANDOFF_MM + CUBE_EXTENT_MM),
        )
    }

    /// Cancellation factor `T / (1 - T) = 1 / expm1(tau)` that carries a
    /// relative error of `T = exp(-tau)` into the absorbed fraction `1 - T`.
    fn cancellation<T: ShippedScalar>(tau: T) -> T {
        tau.exp_m1().recip()
    }

    /// First-order worst-case relative error of a kernel total over `segments`
    /// uniform segments of total optical depth `tau`, with every rounding at its
    /// maximum and all signs aligned. `pose_roundings` is
    /// `ORIENTED_FRAME_ROUNDINGS` for an oriented grid and zero otherwise.
    ///
    /// The terms, in `u`: the relative error of `tau` is `segments - 1`
    /// (accumulation), `SEGMENT_DEPTH_ROUNDINGS`, the two slab endpoints
    /// `SLAB_ENDPOINT_ROUNDINGS * conditioning`, and the direction terms
    /// `RAY_DIRECTION_ROUNDINGS` and `pose_roundings`, which scale both
    /// endpoints alike and are not amplified (see their docs). It reaches the
    /// absorbed fraction `1 - T` through `tau * T / (1 - T)`, as does the
    /// `exp` error of `T` through `T / (1 - T)`. Each difference of
    /// neighbouring transmissions is exact (Sterbenz: the ratio lies in
    /// `[1/2, 2]`), so the total telescopes to `weight * (1 - T)` up to its
    /// `segments`-term positive sum and the per-term weight product:
    /// `segments`.
    ///
    /// Valid for `tau > 0` with `tau / segments <= ln 2` (the Sterbenz
    /// condition), `k * u << 1` for the `k` roundings counted, and a normal
    /// `exp(-tau)`, which is `tau` below 87.3 in `f32` and 708.4 in `f64`
    /// (the validity range of [`EXP_MAX_ULPS`]).
    ///
    /// The model is first order and carries no margin for the neglected
    /// terms: `k` roundings of at most `u` compound to at most
    /// `(1 + u)^k - 1 <= k u / (1 - k u)`, so the bound falls short of that
    /// worst case by a relative `k u`, second order in `u`. Here `k` is the
    /// coefficient of `u` in this function's result. At the central beam of
    /// `ray_deposition_conserves_absorbed_energy` (64 segments, `tau = 0.08`,
    /// conditioning 7.25, no pose) `k` is 191.5, so the shortfall is about
    /// `1.14e-5` of the bound in `f32` and `2.1e-14` in `f64`
    /// (`kernel_error_note_figures_reproduce` checks them). The bound is not
    /// a rigorous upper bound.
    fn kernel_total_error<T: ShippedScalar>(
        segments: u32,
        tau: T,
        conditioning: T,
        pose_roundings: T,
    ) -> T {
        let n = T::from_f64(f64::from(segments));
        let depth = n - T::from_f64(1.0)
            + T::from_f64(SEGMENT_DEPTH_ROUNDINGS)
            + T::from_f64(SLAB_ENDPOINT_ROUNDINGS) * conditioning
            + T::from_f64(RAY_DIRECTION_ROUNDINGS)
            + pose_roundings;
        unit_roundoff::<T>() * ((T::from_f64(EXP_ROUNDINGS) + depth * tau) * cancellation(tau) + n)
    }

    /// First-order worst-case relative error of the closed-form reference
    /// `1 - exp(-mu * path)`: the rounded `path` literal and the product (2
    /// in `tau`), the `exp` error, and the final subtraction. Valid for
    /// `tau > 0` and `k * u << 1`, as [`kernel_total_error`].
    fn closed_form_error<T: ShippedScalar>(tau: T) -> T {
        unit_roundoff::<T>()
            * ((T::from_f64(EXP_ROUNDINGS) + T::from_f64(2.0) * tau) * cancellation(tau)
                + T::from_f64(1.0))
    }

    /// Worst-case relative disagreement of two summations of the same `terms`
    /// positive values in different orders: each is within `(terms - 1) u`.
    /// Valid for `terms >= 1` and `terms * u << 1`.
    fn reordered_sum_error<T: ShippedScalar>(terms: u32) -> T {
        T::from_f64(2.0 * f64::from(terms - 1)) * unit_roundoff::<T>()
    }

    /// Worst-case relative disagreement of a kernel total with the closed-form
    /// absorbed fraction `1 - exp(-tau)`: the kernel error and the reference
    /// error add, since each carries its own roundings. The bound for the
    /// uniform-field fixtures of a grid-aligned ray, which has no pose.
    fn absorbed_fraction_bound<T: ShippedScalar>(segments: u32, tau: T, conditioning: T) -> T {
        kernel_total_error(segments, tau, conditioning, <T as NumericElement>::ZERO)
            + closed_form_error(tau)
    }

    /// Half unit of the last printed digit of `k = 191.5` in the
    /// [`kernel_total_error`] note, relative to `k`.
    const K_NOTE_HALF_UNIT: f64 = 0.05 / 191.5;

    /// Half unit of the last printed digit of the note's `f32` figure
    /// `1.14e-5`, relative to it.
    const F32_FIGURE_HALF_UNIT: f64 = 0.005 / 1.14;

    /// Half unit of the last printed digit of the note's `f64` figure
    /// `2.1e-14`, relative to it.
    const F64_FIGURE_HALF_UNIT: f64 = 0.05 / 2.1;

    /// Asserts the note's figures on `kernel_total_error` for the central beam
    /// of `ray_deposition_conserves_absorbed_energy`: `k = 191.5` and the
    /// bound `k u` equal to `figure`, each within the half unit of its last
    /// printed digit (`figure_half_unit`, relative). The coefficient is 191.510792 to six decimal
    /// places, so rounding it to one decimal leaves ample room for scalar
    /// roundoff at both tested precisions.
    fn kernel_error_note_figures_reproduce<T: ShippedScalar>(figure: f64, figure_half_unit: f64) {
        let zero = <T as NumericElement>::ZERO;
        let bound = kernel_total_error(64, T::from_f64(0.08), central_beam_conditioning(), zero);
        assert_relative_eq!(
            bound / unit_roundoff::<T>(),
            T::from_f64(191.5),
            epsilon = zero,
            max_relative = T::from_f64(K_NOTE_HALF_UNIT)
        );
        assert_relative_eq!(
            bound,
            T::from_f64(figure),
            epsilon = zero,
            max_relative = T::from_f64(figure_half_unit)
        );
    }

    #[test]
    fn kernel_error_note_figures_reproduce_in_single_precision() {
        kernel_error_note_figures_reproduce::<f32>(1.14e-5, F32_FIGURE_HALF_UNIT);
    }

    #[test]
    fn kernel_error_note_figures_reproduce_in_double_precision() {
        kernel_error_note_figures_reproduce::<f64>(2.1e-14, F64_FIGURE_HALF_UNIT);
    }

    /// Distance in bit patterns between sampled arguments of the `f32` `exp`
    /// check; 4099 is odd so the sample does not align with binade edges, and
    /// it gives 266 thousand arguments over `[-8, 0]`.
    const EXP_SAMPLE_BIT_STRIDE: usize = 4099;

    /// Number of `f32` arguments from `-0` to the last with a normal `exp`
    /// result, as scanned and recorded.
    const F32_EXP_SCAN_ARGUMENTS: u32 = 1_118_743_632;

    /// Largest scanned error of `f32` `exp`, in `f32` ulps of the exact result.
    const F32_EXP_SCAN_MAX_ULPS: f64 = 0.910_078;

    /// Largest scanned error of `f32` `exp`, in `f32` unit roundoffs `u`.
    const F32_EXP_SCAN_MAX_UNIT_ROUNDOFFS: f64 = 1.286_665;

    /// Half unit of the last printed digit of the two scanned maxima (six
    /// decimals), absolute.
    const F32_EXP_SCAN_HALF_UNIT: f64 = 5.0e-7;

    /// In-budget smoke of the `f32` figure of [`EXP_MAX_ULPS`] against `f64`;
    /// the exhaustive scan below is the measured table.
    ///
    /// The reference is the kernel's own `f64` `exp` (`libm::exp`) at the
    /// same argument, which has `EXP_ROUNDINGS` of its own error in `f64`
    /// units (the claim of [`EXP_MAX_ULPS`]); the two errors add. Arguments
    /// are every [`EXP_SAMPLE_BIT_STRIDE`]-th `f32` in `[-8, 0]`, an interval
    /// that contains minus every optical depth of these fixtures (all below
    /// 1), though the sampled arguments themselves are not those depths. It
    /// fails if the allowance is below the error at any sampled argument.
    #[test]
    fn single_precision_exp_stays_within_the_allowance() {
        let bound = EXP_ROUNDINGS * (f64::from(unit_roundoff::<f32>()) + unit_roundoff::<f64>());
        for bits in (0..=8.0_f32.to_bits()).step_by(EXP_SAMPLE_BIT_STRIDE) {
            let x = -f32::from_bits(bits);
            assert_relative_eq!(
                f64::from(kernel_exp(x)),
                kernel_exp(f64::from(x)),
                epsilon = 0.0,
                max_relative = bound
            );
        }
    }

    /// Size of one `f32` ulp at the exact positive normal result `r`: for `r`
    /// in `[2^e, 2^(e+1))` it is `2^(e - 23)`. The `f64` biased exponent field
    /// of `r` is `e + 1023`, and that of the ulp is the field minus 23.
    fn f32_ulp_at(r: f64) -> f64 {
        let field = (r.to_bits() >> 52) & 0x7ff;
        f64::from_bits((field - 23) << 52)
    }

    /// Bit pattern of the most negative `f32` argument whose `exp` is still a
    /// normal `f32`, found by bisection since the result falls monotonically
    /// with the argument.
    fn last_normal_exp_argument_bits() -> u32 {
        let normal =
            |bits: u32| kernel_exp(f64::from(f32::from_bits(bits))) >= f64::from(f32::MIN_POSITIVE);
        let (mut normal_bits, mut subnormal_bits) =
            ((-0.0_f32).to_bits(), f32::NEG_INFINITY.to_bits());
        while subnormal_bits - normal_bits > 1 {
            let middle = normal_bits + (subnormal_bits - normal_bits) / 2;
            if normal(middle) {
                normal_bits = middle;
            } else {
                subnormal_bits = middle;
            }
        }
        normal_bits
    }

    /// Worst error of the kernel's `f32` `exp` against its `f64` `exp` over a
    /// range of argument bit patterns, in `f32` ulps of the exact result and in
    /// `f32` unit roundoffs `u`.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct ExpScan {
        arguments: u32,
        max_ulps: f64,
        max_unit_roundoffs: f64,
    }

    impl ExpScan {
        fn over(bits: RangeInclusive<u32>) -> Self {
            let unit = f64::from(unit_roundoff::<f32>());
            let mut scan = Self::default();
            for b in bits {
                let x = f32::from_bits(b);
                let y = f64::from(kernel_exp(x));
                let reference = kernel_exp(f64::from(x));
                let difference = (y - reference).abs();
                scan.arguments += 1;
                scan.max_ulps = scan.max_ulps.max(difference / f32_ulp_at(reference));
                scan.max_unit_roundoffs =
                    scan.max_unit_roundoffs.max(difference / reference / unit);
            }
            scan
        }

        fn merge(self, other: Self) -> Self {
            Self {
                arguments: self.arguments + other.arguments,
                max_ulps: self.max_ulps.max(other.max_ulps),
                max_unit_roundoffs: self.max_unit_roundoffs.max(other.max_unit_roundoffs),
            }
        }
    }

    #[test]
    fn exp_scan_helpers_match_their_definitions() {
        assert_eq!(f32_ulp_at(1.0), 2.0_f64.powi(-23));
        assert_eq!(f32_ulp_at(1.999_999), 2.0_f64.powi(-23));
        assert_eq!(f32_ulp_at(0.75), 2.0_f64.powi(-24));
        assert_eq!(f32_ulp_at(f64::from(f32::MIN_POSITIVE)), 2.0_f64.powi(-149));
        let last = last_normal_exp_argument_bits();
        let normal = |bits: u32| kernel_exp(f64::from(f32::from_bits(bits)));
        assert!(normal(last) >= f64::from(f32::MIN_POSITIVE));
        assert!(normal(last + 1) < f64::from(f32::MIN_POSITIVE));
        // `exp(-0)` is exact, so a scan of that one argument records no error.
        let at_zero = (-0.0_f32).to_bits();
        assert_eq!(
            ExpScan::over(at_zero..=at_zero),
            ExpScan {
                arguments: 1,
                max_ulps: 0.0,
                max_unit_roundoffs: 0.0
            }
        );
    }

    /// Exhaustive check of [`EXP_MAX_ULPS`] for `f32`, the measured table
    /// recorded at the `F32_EXP_SCAN_*` constants.
    ///
    /// It evaluates the kernel's `f32` `exp` at every argument from `-0` down to
    /// the last one with a normal result and compares each value with the
    /// kernel's `f64` `exp` there. That reference is within `EXP_ROUNDINGS` of
    /// its own `f64` unit roundoffs of the exact value (the claim of
    /// [`EXP_MAX_ULPS`]), at most `2^-28` of an `f32` ulp or of `u`, so each bound
    /// below carries that slack.
    ///
    /// Run it with `cargo nextest run -p helios-solver --profile exhaustive
    /// --run-ignored only`; it is `#[ignore]`d from the ordinary profiles
    /// because it does not fit their 60 s limit on a slow host (see the
    /// `exhaustive` profile in `.config/nextest.toml`).
    #[test]
    #[ignore = "exhaustive scan of 1.1e9 arguments; run with --profile exhaustive --run-ignored only"]
    fn single_precision_exp_is_within_the_allowance_at_every_normal_result() {
        let first = (-0.0_f32).to_bits();
        let last = last_normal_exp_argument_bits();
        let workers = u32::try_from(thread::available_parallelism().map_or(1, NonZeroUsize::get))
            .expect("invariant: the worker count fits u32");
        let chunk = (last - first + 1).div_ceil(workers);
        let scan = thread::scope(|scope| {
            let handles: Vec<_> = (0..workers)
                .map(|w| first + w * chunk)
                .take_while(|&start| start <= last)
                .map(|start| {
                    let end = last.min(start.saturating_add(chunk - 1));
                    scope.spawn(move || ExpScan::over(start..=end))
                })
                .collect();
            handles
                .into_iter()
                .map(|handle| handle.join().expect("invariant: scan workers do not panic"))
                .fold(ExpScan::default(), ExpScan::merge)
        });
        let slack = EXP_ROUNDINGS * unit_roundoff::<f64>() / f64::from(unit_roundoff::<f32>());
        assert!(
            scan.max_ulps <= EXP_MAX_ULPS + slack,
            "max error {} ulps exceeds the allowance {EXP_MAX_ULPS} ulps",
            scan.max_ulps
        );
        assert!(
            scan.max_unit_roundoffs <= EXP_ROUNDINGS + slack,
            "max error {}u exceeds the allowance {EXP_ROUNDINGS}u",
            scan.max_unit_roundoffs
        );
        // The recorded table: a change of any digit means the `libm` result
        // changed, and the table and `EXP_MAX_ULPS` doc must be re-measured.
        assert_eq!(scan.arguments, F32_EXP_SCAN_ARGUMENTS);
        assert_relative_eq!(
            scan.max_ulps,
            F32_EXP_SCAN_MAX_ULPS,
            epsilon = 0.0,
            max_relative = F32_EXP_SCAN_HALF_UNIT / F32_EXP_SCAN_MAX_ULPS
        );
        assert_relative_eq!(
            scan.max_unit_roundoffs,
            F32_EXP_SCAN_MAX_UNIT_ROUNDOFFS,
            epsilon = 0.0,
            max_relative = F32_EXP_SCAN_HALF_UNIT / F32_EXP_SCAN_MAX_UNIT_ROUNDOFFS
        );
    }

    #[test]
    fn total_deposited_equals_primary_energy_lost() {
        // Uniform μ = 0.05 cm⁻¹, chord 1.6 cm → τ = 0.08. Energy removed from a
        // unit-weight beam = 1 − e^{−0.08}. Exact (telescoping), any step.
        let mu = uniform_cube(0.05);
        let mut dose = Volume::zeros(*mu.grid());
        let total = deposit_ray_terma(&mut dose, &mu, &central_x_ray(), 1.0, 0.5)
            .expect("valid attenuation volume")
            .into_base();
        let expected = 1.0 - kernel_exp(-0.05 * 1.6_f64);
        // 32 segments at the 0.5 mm step over the 16 mm chord.
        let bound = absorbed_fraction_bound(32, 0.08, central_beam_conditioning());
        assert_relative_eq!(total, expected, epsilon = 0.0, max_relative = bound);
    }

    #[test]
    fn oriented_grid_deposition_preserves_primary_energy_loss() {
        // The local x-span is 16 mm; rotation maps it to world +y. The same
        // Beer–Lambert oracle must hold after index-space clipping.
        let mu = oriented_cube(0.05);
        let mut dose = Volume::zeros(*mu.grid());
        let ray = Ray::try_new(Point3::new(2.0, -20.0, 38.0), Vector3::new(0.0, 1.0, 0.0))
            .expect("unit +y ray");
        let total = deposit_ray_terma(&mut dose, &mu, &ray, 1.0, 0.5)
            .expect("valid attenuation volume")
            .into_base();
        let expected = 1.0 - kernel_exp(-0.05 * 1.6_f64);
        // 32 segments; the ray enters at 40 mm and exits at 56 mm along +y.
        let total_bound = kernel_total_error(
            32,
            0.08,
            slab_conditioning(40.0, 56.0),
            ORIENTED_FRAME_ROUNDINGS,
        ) + closed_form_error(0.08);
        assert_relative_eq!(total, expected, epsilon = 0.0, max_relative = total_bound);
        // The voxel sum adds one reordering of the 32 positive segment terms.
        assert_relative_eq!(
            dose.sum(),
            expected,
            epsilon = 0.0,
            max_relative = total_bound + reordered_sum_error::<f64>(32)
        );
    }

    #[test]
    fn deposited_voxels_conserve_the_returned_total() {
        // The voxel sum and the returned total add the same 54 positive terms
        // in different orders, so they agree to the reordering error.
        let mu = uniform_cube(0.08);
        let mut dose = Volume::zeros(*mu.grid());
        let total = deposit_ray_terma(&mut dose, &mu, &central_x_ray(), 3.0, 0.3)
            .expect("valid attenuation volume")
            .into_base();
        // 16 mm / 0.3 mm rounds up to 54 segments.
        assert_relative_eq!(
            dose.sum(),
            total,
            epsilon = 0.0,
            max_relative = reordered_sum_error(54)
        );
    }

    #[test]
    fn step_size_does_not_change_the_total() {
        // Telescoping makes the total independent of the sampling step.
        let mu = uniform_cube(0.05);
        let (mut d_coarse, mut d_fine) = (Volume::zeros(*mu.grid()), Volume::zeros(*mu.grid()));
        let coarse = deposit_ray_terma(&mut d_coarse, &mu, &central_x_ray(), 1.0, 4.0)
            .expect("valid attenuation volume")
            .into_base();
        let fine = deposit_ray_terma(&mut d_fine, &mu, &central_x_ray(), 1.0, 0.05)
            .expect("valid attenuation volume")
            .into_base();
        // 16 mm / 4 mm = 4 segments and 16 mm / 0.05 mm = 320 segments; two
        // independent totals differ by at most the sum of their errors.
        let conditioning = central_beam_conditioning();
        let bound = kernel_total_error(4, 0.08, conditioning, 0.0)
            + kernel_total_error(320, 0.08, conditioning, 0.0);
        assert_relative_eq!(coarse, fine, epsilon = 0.0, max_relative = bound);
    }

    #[test]
    fn energy_is_front_loaded_by_attenuation() {
        // Primary fluence decays with depth, so the entry voxel absorbs more than
        // the exit voxel along the beam.
        let mu = uniform_cube(0.3); // strong attenuation to make the gradient clear
        let mut dose = Volume::zeros(*mu.grid());
        let _ = deposit_ray_terma(&mut dose, &mu, &central_x_ray(), 1.0, 0.1)
            .expect("valid attenuation volume");
        let entry = dose.get(0, 4, 4).unwrap();
        let exit = dose.get(8, 4, 4).unwrap();
        assert!(entry > exit, "entry {entry} should exceed exit {exit}");
    }

    #[test]
    fn zero_attenuation_and_zero_weight_deposit_nothing() {
        let empty = uniform_cube(0.0);
        let mut d0 = Volume::zeros(*empty.grid());
        // tau = 0 exactly, so T = exp(0) = 1 and every difference is zero.
        assert_eq!(
            deposit_ray_terma(&mut d0, &empty, &central_x_ray(), 1.0, 0.5)
                .expect("valid attenuation volume")
                .into_base(),
            0.0
        );
        assert_eq!(d0.sum(), 0.0);

        let mu = uniform_cube(0.05);
        let mut dw = Volume::zeros(*mu.grid());
        // Zero weight scales every finite loss to exactly zero.
        assert_eq!(
            deposit_ray_terma(&mut dw, &mu, &central_x_ray(), 0.0, 0.5)
                .expect("valid attenuation volume")
                .into_base(),
            0.0
        );
    }

    #[test]
    fn missing_ray_deposits_nothing() {
        let mu = uniform_cube(0.05);
        let mut dose = Volume::zeros(*mu.grid());
        let miss =
            Ray::try_new(Point3::new(-50.0, 500.0, 8.0), Vector3::new(1.0, 0.0, 0.0)).unwrap();
        // A miss returns before any arithmetic and leaves the zeroed dose as is.
        assert_eq!(
            deposit_ray_terma(&mut dose, &mu, &miss, 1.0, 0.5)
                .expect("valid attenuation volume")
                .into_base(),
            0.0
        );
        assert_eq!(dose.sum(), 0.0);
    }

    #[test]
    fn invalid_attenuation_leaves_dose_unchanged() {
        let mu = uniform_cube(-0.05);
        let mut dose = Volume::from_shape_fn(*mu.grid(), |_| 2.0);
        let before = dose.as_slice().to_vec();
        let error = deposit_ray_terma(&mut dose, &mu, &central_x_ray(), 1.0, 0.5)
            .expect_err("negative attenuation must fail");
        assert!(matches!(
            error,
            TransportError::InvalidValue {
                field: hyperion::ValueKind::LinearAttenuation,
                ..
            }
        ));
        assert_eq!(dose.as_slice(), before);
    }

    /// Asserts ray TERMA deposition and its energy balance in one scalar width.
    ///
    /// The central beam crosses the 16 mm chord in 64 segments of 0.25 mm at
    /// `tau = 0.08`, so `1 - exp(-tau)` is about 0.077 and the cancellation
    /// factor `1 / expm1(tau)` amplifies each relative error by about 12. The
    /// total agrees with the closed form within `absorbed_fraction_bound` of
    /// those 64 segments at the beam's conditioning. The voxel sum and the
    /// total add the same 64 positive terms in different orders, so they agree
    /// within `reordered_sum_error(64)`.
    fn ray_deposition_conserves_absorbed_energy<T: ShippedScalar + helios_math::GeometryScalar>() {
        // Both FloatElement and GeometryScalar define `from_f64`; name the one
        // that performs the literal conversion so the call is unambiguous.
        let cast = <T as helios_math::FloatElement>::from_f64;
        let zero = cast(0.0);
        let spacing = cast(2.0);
        let grid = VoxelGrid::<T>::axis_aligned(
            [9, 9, 9],
            [Length::from_unit::<Millimeter>(spacing); 3],
            Point3::new(zero, zero, zero),
        )
        .expect("valid axis-aligned grid");

        let mu = cast(0.05);
        let attenuation = Volume::from_shape_fn(grid, |_| mu);
        let mut dose = Volume::zeros(*attenuation.grid());
        let ray = Ray::try_new(
            Point3::new(cast(-50.0), cast(8.0), cast(8.0)),
            Vector3::new(cast(1.0), zero, zero),
        )
        .expect("non-degenerate ray direction");

        let total = deposit_ray_terma(&mut dose, &attenuation, &ray, cast(1.0), cast(0.25))
            .expect("valid attenuation volume")
            .into_base();

        // Absorbed fraction over the 1.6 cm traversed path.
        let path_cm = cast(1.6);
        let tau = mu * path_cm;
        let expected = cast(1.0) - (-tau).exp();
        // `epsilon = zero` removes the macro's default absolute floor
        // (`EPSILON`, about 26u relative for values near 0.077). It does not
        // bind at the derived bound, which is larger, but it would accept any
        // bound or regression that shrinks below it, so the derived bound is
        // made the only tolerance.
        assert_relative_eq!(
            total,
            expected,
            epsilon = zero,
            max_relative = absorbed_fraction_bound(64, tau, central_beam_conditioning())
        );

        // Energy conservation: what the kernel reports equals what it deposited.
        assert_relative_eq!(
            dose.sum(),
            total,
            epsilon = zero,
            max_relative = reordered_sum_error(64)
        );
    }

    /// Asserts TERMA deposition from an origin inside the grid in one scalar
    /// width: only the forward half-line deposits, the total follows
    /// Beer-Lambert over the forward chord, and the voxels behind the origin
    /// stay exactly zero.
    ///
    /// `mu = 0.5 cm^-1` over the 0.8 cm forward chord gives `tau = 0.4` in 32
    /// segments of 0.25 mm. The entry is clamped to the origin, an exact
    /// `t = 0`, so only the exit endpoint at `t = 8 mm` carries slab roundings
    /// and the conditioning is `slab_conditioning(0, 8) = 1`.
    ///
    /// A clamped entry puts the origin error `delta o` in `t_exit` alone,
    /// adding `|delta o| / (bound - o)` (see `SLAB_ENDPOINT_ROUNDINGS`). Here
    /// `delta o = 0` in both widths: the pose is the identity, whose Rodrigues
    /// form returns a point unchanged, the grid origin is zero, and the 2 mm
    /// spacing is a power of two, so `world_to_index`, which the kernel
    /// applies to the ray origin, maps `(8, 8, 8)` mm to `(4, 4, 4)` exactly.
    /// The fixture asserts that mapping, so the term is absent from the bound
    /// by construction and not by omission.
    ///
    /// The total agrees with the closed form within
    /// `absorbed_fraction_bound`, and the voxel sum within
    /// `reordered_sum_error(32)` of the total.
    fn inside_origin_deposits_only_the_forward_half_line<
        T: ShippedScalar + helios_math::GeometryScalar,
    >() {
        let cast = <T as helios_math::FloatElement>::from_f64;
        let zero = cast(0.0);
        let grid = VoxelGrid::<T>::axis_aligned(
            [9, 9, 9],
            [Length::from_unit::<Millimeter>(cast(2.0)); 3],
            Point3::new(zero, zero, zero),
        )
        .expect("valid axis-aligned grid");
        let centre = cast(8.0);
        let origin_index = grid.world_to_index(Point3::new(centre, centre, centre));
        let index_centre = cast(4.0);
        assert_eq!(
            (origin_index.x, origin_index.y, origin_index.z),
            (index_centre, index_centre, index_centre),
            "the ray origin maps exactly, so the origin error is zero"
        );
        let mu = cast(0.5);
        let attenuation = Volume::from_shape_fn(grid, |_| mu);
        let mut dose = Volume::zeros(*attenuation.grid());
        let ray = Ray::try_new(
            Point3::new(centre, centre, centre),
            Vector3::new(cast(1.0), zero, zero),
        )
        .expect("non-degenerate ray direction");

        let total = deposit_ray_terma(&mut dose, &attenuation, &ray, cast(1.0), cast(0.25))
            .expect("valid attenuation volume")
            .into_base();

        let tau = mu * cast(0.8);
        let expected = cast(1.0) - (-tau).exp();
        // The ray runs along +x with a unit direction, so the exit parameter
        // is the distance from the origin to the node box's far face.
        let exit_mm = cast(CUBE_EXTENT_MM) - centre;
        assert_relative_eq!(
            total,
            expected,
            epsilon = zero,
            max_relative = absorbed_fraction_bound(32, tau, slab_conditioning(zero, exit_mm))
        );
        assert_relative_eq!(
            dose.sum(),
            total,
            epsilon = zero,
            max_relative = reordered_sum_error(32)
        );
        for ix in 0..4 {
            for iy in 0..9 {
                for iz in 0..9 {
                    assert_eq!(
                        dose.get(ix, iy, iz).expect("voxel in range"),
                        zero,
                        "voxel ({ix}, {iy}, {iz}) lies behind the ray origin"
                    );
                }
            }
        }
    }

    #[test]
    fn inside_origin_deposits_only_the_forward_half_line_in_single_precision() {
        inside_origin_deposits_only_the_forward_half_line::<f32>();
    }

    #[test]
    fn inside_origin_deposits_only_the_forward_half_line_in_double_precision() {
        inside_origin_deposits_only_the_forward_half_line::<f64>();
    }

    #[test]
    fn ray_deposition_conserves_absorbed_energy_in_single_precision() {
        ray_deposition_conserves_absorbed_energy::<f32>();
    }

    #[test]
    fn ray_deposition_conserves_absorbed_energy_in_double_precision() {
        ray_deposition_conserves_absorbed_energy::<f64>();
    }

    #[test]
    fn diverging_reduces_to_no_falloff_at_large_sad() {
        // As SAD → ∞ the inverse-square factor → 1 everywhere → the diverging
        // deposition matches the plain energy-conserving one.
        let mu = uniform_cube(0.05);
        let (mut plain_d, mut div_d) = (Volume::zeros(*mu.grid()), Volume::zeros(*mu.grid()));
        let plain = deposit_ray_terma(&mut plain_d, &mu, &central_x_ray(), 1.0, 0.25)
            .expect("valid attenuation volume")
            .into_base();
        let focal = Point3::new(-LARGE_SAD_MM, 8.0, 8.0);
        let div = deposit_ray_terma_diverging(
            &mut div_d,
            &mu,
            &central_x_ray(),
            1.0,
            0.25,
            focal,
            LARGE_SAD_MM,
        )
        .expect("valid attenuation volume")
        .into_base();
        assert_relative_eq!(div, plain, epsilon = 0.0, max_relative = large_sad_bound());
    }

    /// Source-to-axis distance, and focal-point offset, that stand in for
    /// "infinite" in the large-SAD limit.
    const LARGE_SAD_MM: f64 = 1.0e9;

    /// Roundings of the falloff factor `fl(sad^2) * fl(1 / fl(dx^2))` applied to
    /// a segment loss, in `u`: the focal offset `dx` (1, doubled to 2 in `dx^2`),
    /// the square (1), the reciprocal (1), the product by `sad^2` (1) and the
    /// product into the loss (1). `dy` and `dz` are exactly zero on the axis, so
    /// the sum of squares adds none, and `sad^2 = 1e18` is exact in `f64`.
    const FALLOFF_ROUNDINGS: f64 = 6.0;

    /// Bound on the relative difference of the diverging and plain totals at
    /// `LARGE_SAD_MM`.
    ///
    /// Segment midpoints lie at `x` in `[0, CUBE_EXTENT_MM]` ahead of a focus at
    /// `-R`, so the exact falloff is `R^2 / (R + x)^2` in `[1 - 2x / R, 1]`.
    /// Both totals sum the same 64 positive segment losses (16 mm at the 0.25 mm
    /// step) and the falloff weights them by factors inside that interval, so
    /// the totals differ by at most `2 * CUBE_EXTENT_MM / R`: a truncation of
    /// the limit, not a rounding. Rounding adds the falloff roundings above and
    /// the two 64-term sums, `2 * 63` in `u`.
    fn large_sad_bound() -> f64 {
        2.0 * CUBE_EXTENT_MM / LARGE_SAD_MM
            + unit_roundoff::<f64>() * (FALLOFF_ROUNDINGS + 2.0 * 63.0)
    }

    /// Relative tolerance, in ulps of `T`, for the inverse-square ratio.
    ///
    /// `deposit_ray_terma` and `deposit_ray_terma_diverging` share one march, so
    /// with identical inputs the pre-falloff per-segment loss is bit-identical
    /// and cancels in the per-voxel ratio: what is compared is
    /// `fl(loss · isf) / loss`, two roundings. The kernel's
    /// `isf = fl(sad²) · fl(1/fl(r²))` adds two more (here `sad = 28` and
    /// `r ∈ {21,…,35}` are integers, so the squares are exact), and the test's
    /// own `sad²/r²` one. Six roundings; eight bounds them — 9.5e-7 for `f32`,
    /// 1.8e-15 for `f64`.
    const INVERSE_SQUARE_ULPS: f64 = 8.0;

    /// Asserts the point-source inverse-square falloff in one scalar width.
    ///
    /// The oracle is geometric and independent of the transport: the step is set
    /// to the voxel pitch so each voxel receives exactly one segment, at a known
    /// midpoint, and the divergent deposition must differ from the parallel one
    /// by exactly `(SAD/r)²` there. The attenuation physics cancels in the
    /// ratio, so only the divergence law is under test.
    fn point_source_falloff_matches_inverse_square<
        T: ShippedScalar + helios_math::GeometryScalar,
    >() {
        let cast = <T as helios_math::FloatElement>::from_f64;
        let zero = cast(0.0);
        let spacing = cast(2.0);
        let grid = VoxelGrid::<T>::axis_aligned(
            [9, 9, 9],
            [Length::from_unit::<Millimeter>(spacing); 3],
            Point3::new(zero, zero, zero),
        )
        .expect("valid axis-aligned grid");
        let mu = Volume::from_shape_fn(grid, |_| cast(0.05));
        let ray = Ray::try_new(
            Point3::new(cast(-50.0), cast(8.0), cast(8.0)),
            Vector3::new(cast(1.0), zero, zero),
        )
        .expect("non-degenerate ray direction");

        // Step == pitch over the 16 mm node box: 8 segments with midpoints at
        // x = 1, 3, …, 15 mm, one per voxel i = 1..=8 (voxel 0 receives none).
        let (weight, step) = (cast(1.0), spacing);
        // Source 20 mm before the entry face; SAD 28 mm reaches the grid centre.
        let focal = Point3::new(cast(-20.0), cast(8.0), cast(8.0));
        let sad = cast(28.0);

        let mut parallel = Volume::zeros(grid);
        deposit_ray_terma(&mut parallel, &mu, &ray, weight, step)
            .expect("valid attenuation volume");
        let mut divergent = Volume::zeros(grid);
        deposit_ray_terma_diverging(&mut divergent, &mu, &ray, weight, step, focal, sad)
            .expect("valid attenuation volume");

        for i in 1..=8usize {
            let midpoint_mm = cast(2.0 * i as f64 - 1.0);
            let r = midpoint_mm - focal.x;
            let expected = sad * sad * (r * r).recip();
            let ratio = divergent.get(i, 4, 4).expect("in-grid voxel")
                * parallel.get(i, 4, 4).expect("in-grid voxel").recip();
            assert_relative_eq!(
                ratio,
                expected,
                epsilon = zero,
                max_relative = T::EPSILON * cast(INVERSE_SQUARE_ULPS)
            );
        }

        // The factor spans 784/441 = 1.78 at the entry voxel down to
        // 784/1225 = 0.64 at the exit voxel, so no constant factor — in
        // particular none at all — satisfies the loop above.
        let voxel = |v: &Volume<T>, i: usize| v.get(i, 4, 4).expect("in-grid voxel");
        assert!(
            voxel(&divergent, 1) > voxel(&parallel, 1),
            "near-source voxel must gain fluence"
        );
        assert!(
            voxel(&divergent, 8) < voxel(&parallel, 8),
            "far voxel must lose fluence"
        );
    }

    #[test]
    fn point_source_falloff_matches_inverse_square_in_single_precision() {
        point_source_falloff_matches_inverse_square::<f32>();
    }

    #[test]
    fn point_source_falloff_matches_inverse_square_in_double_precision() {
        point_source_falloff_matches_inverse_square::<f64>();
    }

    /// Water linear attenuation at the `TomoTherapy` 6 MV working point, `cm⁻¹`:
    /// the `(μ/ρ) = 0.06 cm²/g` used across the Helios fixtures at unit density.
    const WATER_MU_PER_CM: f64 = 0.06;

    /// Source-to-surface distance for the depth-dose phantom, mm.
    const PDD_SSD_MM: f64 = 800.0;

    /// Relative tolerance, in ulps of `T`, for the primary depth-dose ratio.
    ///
    /// The per-voxel deposit is a subtractive cancellation:
    /// `e^{−τ} − e^{−(τ+μΔ)} = e^{−τ}(1 − e^{−0.12}) = 0.1131·e^{−τ}`, so the
    /// relative error of the two transmissions is amplified by `1/0.1131 ≈ 8.8`.
    /// Each transmission carries the accumulated optical depth (up to seven
    /// `checked_add`s summing to 0.84, ≲4.2 ulps absolute) plus `exp` at
    /// `EXP_MAX_ULPS` = 1 ulp: ≈5.2 ulps. Doubled for the pair and amplified
    /// by 8.8 this gives ≈92 ulps at the deepest voxel (`2 * 5.2 * 8.8`).
    /// With the reference voxel, the inverse-square factor, the ratio, and the
    /// oracle's own `exp` and squaring, the estimate is ≈164 ulps. That total
    /// is the earlier derivation's ≈191 ulps, which took `exp` at 2 ulps,
    /// less the `exp` share of the change to 1 ulp: `exp` enters the deepest
    /// voxel twice, the reference once (each amplified by 8.8) and the oracle
    /// once, `(2 * 8.8 + 8.8 + 1) * 1 = 27.4` ulps, so `191 - 27.4 = 163.6`.
    /// The terms other than `exp` carry over from the earlier derivation and
    /// are not re-derived here.
    ///
    /// 256 is the smallest power of two above that estimate (128 is below it);
    /// it is a bound with headroom over the estimate, not a tight derived
    /// figure: 3.0e-5 for `f32` (`256 * 2^-23`), 5.7e-14 for `f64`
    /// (`256 * 2^-52`).
    const DEPTH_DOSE_ULPS: f64 = 256.0;

    /// Asserts percentage depth dose in water in one scalar width.
    ///
    /// In a uniform medium with one ray segment per voxel, the primary terma at
    /// depth `d` relative to a reference depth `d₀` obeys the textbook law
    ///
    /// ```text
    /// PDD(d) = exp(−μ·(d − d₀)) · ((SSD + d₀)/(SSD + d))²
    /// ```
    ///
    /// — exponential attenuation of the primary fluence times inverse-square
    /// divergence. The `weight·(1 − e^{−μΔ})` factor common to every segment
    /// cancels in the ratio, so the oracle is that analytical law rather than a
    /// restatement of the kernel's recursion. Buildup and phantom scatter are
    /// absent by construction: this kernel transports the primary beam only, so
    /// the curve is monotonically decreasing from the surface.
    fn depth_dose_in_water_matches_the_primary_law<
        T: ShippedScalar + helios_math::GeometryScalar,
    >() {
        let cast = <T as helios_math::FloatElement>::from_f64;
        let zero = cast(0.0);
        // 16 cm of water along x, 2 cm voxels; the beam runs down the y = z = 20 mm axis.
        let pitch_mm = 20.0;
        let spacing = cast(pitch_mm);
        let grid = VoxelGrid::<T>::axis_aligned(
            [9, 3, 3],
            [Length::from_unit::<Millimeter>(spacing); 3],
            Point3::new(zero, zero, zero),
        )
        .expect("valid axis-aligned grid");
        let mu = Volume::from_shape_fn(grid, |_| cast(WATER_MU_PER_CM));

        let focal = Point3::new(cast(-PDD_SSD_MM), cast(20.0), cast(20.0));
        let ray = Ray::try_new(focal, Vector3::new(cast(1.0), zero, zero))
            .expect("non-degenerate ray direction");
        let mut dose = Volume::zeros(grid);
        deposit_ray_terma_diverging(
            &mut dose,
            &mu,
            &ray,
            cast(1.0),
            spacing,
            focal,
            cast(PDD_SSD_MM + 100.0),
        )
        .expect("valid attenuation volume");

        // Step == pitch: segment midpoints at depth 10, 30, …, 150 mm land one
        // per voxel i = 1..=8. Voxel 1 (d₀ = 10 mm) is the reference depth.
        let depth_mm = |i: usize| pitch_mm * i as f64 - pitch_mm / 2.0;
        let reference_depth = depth_mm(1);
        let reference = dose.get(1, 1, 1).expect("in-grid voxel");

        for i in 2..=8usize {
            let depth = depth_mm(i);
            // exp(−μ·Δdepth) with μ in cm⁻¹ and the depth difference in cm.
            let attenuation = cast(
                -WATER_MU_PER_CM * (depth - reference_depth)
                    / helios_quantities::constants::MM_PER_CM,
            )
            .exp();
            let divergence = cast(((PDD_SSD_MM + reference_depth) / (PDD_SSD_MM + depth)).powi(2));
            let expected = attenuation * divergence;
            let pdd = dose.get(i, 1, 1).expect("in-grid voxel") * reference.recip();
            assert_relative_eq!(
                pdd,
                expected,
                epsilon = zero,
                max_relative = T::EPSILON * cast(DEPTH_DOSE_ULPS)
            );
            // Primary-only transport: no buildup, so the curve only descends.
            assert!(
                pdd < <T as helios_math::NumericElement>::ONE,
                "primary depth dose must fall below the reference depth"
            );
        }

        // The divergence term is not decorative: at 15 cm the full law sits
        // strictly below pure attenuation, by the (810/950)² = 0.727 factor.
        let deepest = dose.get(8, 1, 1).expect("in-grid voxel") * reference.recip();
        let attenuation_only = cast(
            -WATER_MU_PER_CM * (depth_mm(8) - reference_depth)
                / helios_quantities::constants::MM_PER_CM,
        )
        .exp();
        assert!(
            deepest < attenuation_only,
            "inverse-square divergence must steepen the depth-dose curve: \
             {deepest:?} !< {attenuation_only:?}"
        );
    }

    #[test]
    fn depth_dose_in_water_matches_the_primary_law_in_single_precision() {
        depth_dose_in_water_matches_the_primary_law::<f32>();
    }

    #[test]
    fn depth_dose_in_water_matches_the_primary_law_in_double_precision() {
        depth_dose_in_water_matches_the_primary_law::<f64>();
    }

    #[test]
    fn inverse_square_steepens_the_entry_to_exit_ratio() {
        // Point source 20 mm before the entry face (SAD = 28 mm to the centre):
        // the entry voxel (near source, isf > 1) gains dose relative to the exit
        // voxel (far, isf < 1) beyond the pure-attenuation ratio.
        let mu = uniform_cube(0.1);
        let mut plain_d = Volume::zeros(*mu.grid());
        let _ = deposit_ray_terma(&mut plain_d, &mu, &central_x_ray(), 1.0, 0.1)
            .expect("valid attenuation volume");
        let mut div_d = Volume::zeros(*mu.grid());
        let focal = Point3::new(-20.0, 8.0, 8.0);
        let _ =
            deposit_ray_terma_diverging(&mut div_d, &mu, &central_x_ray(), 1.0, 0.1, focal, 28.0)
                .expect("valid attenuation volume");

        let ratio_plain = plain_d.get(0, 4, 4).unwrap() / plain_d.get(8, 4, 4).unwrap();
        let ratio_div = div_d.get(0, 4, 4).unwrap() / div_d.get(8, 4, 4).unwrap();
        assert!(
            ratio_div > ratio_plain,
            "inverse-square should steepen entry/exit ratio: {ratio_div} !> {ratio_plain}"
        );
    }

    #[test]
    fn deposition_returns_energy_per_area_matching_fluence_loss() {
        use aequitas::systems::si::units::{JoulePerSquareMeter, MillijoulePerSquareCentimeter};
        let mu = uniform_cube(0.05);
        let mut field = Volume::zeros(*mu.grid());
        let fluence = EnergyPerArea::from_unit::<JoulePerSquareMeter>(2.5_f64);
        let deposited: EnergyPerArea<f64> =
            deposit_ray_terma(&mut field, &mu, &central_x_ray(), *fluence.as_base(), 0.25)
                .expect("valid attenuation volume");
        let expected_j_m2 = 2.5_f64 * (1.0 - kernel_exp(-0.05 * 1.6_f64));
        let bound = absorbed_fraction_bound(64, 0.08, central_beam_conditioning());
        assert_relative_eq!(
            deposited.in_unit::<JoulePerSquareMeter>(),
            expected_j_m2,
            epsilon = 0.0,
            max_relative = bound
        );
        assert_relative_eq!(
            deposited.in_unit::<MillijoulePerSquareCentimeter>(),
            expected_j_m2 * 0.1,
            epsilon = 0.0,
            max_relative = bound + 4.0 * f64::EPSILON
        );
    }
}
