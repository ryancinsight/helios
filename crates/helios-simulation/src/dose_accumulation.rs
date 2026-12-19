//! Delivered-dose accumulation: ray-trace every [`DeliveryFrame`] beamlet into a
//! dose [`Volume`].
//!
//! Closes the delivery→dose loop. Each frame carries the machine state (gantry
//! angle, couch position) and the effective per-leaf fluence actually delivered
//! (leakage + tongue-and-groove already applied by the MLC model). This kernel
//! turns that time-ordered fluence into a spatial dose distribution by depositing
//! each leaf's beamlet terma through the attenuation volume, summed over all
//! frames — the input the DVH / gamma analysis consumes.
//!
//! # Beam geometry
//! A helical `TomoTherapy` fan: at gantry angle `θ` the beam travels along the
//! axial-plane direction `d = (cosθ, sinθ, 0)`; each binary-MLC leaf is a beamlet
//! laterally offset along the in-plane perpendicular `p = (−sinθ, cosθ, 0)` by
//! `(leaf − centre)·leaf_width`, at `z = grid.origin().z + couch`. [`BeamGeometry`] selects
//! whether the beamlets run parallel (small-fan approximation) or diverge from a
//! point source (true fan, with inverse-square fluence falloff).
//!
//! [`accumulate_delivered_dose`] returns the pooled **terma**; a beam-aligned
//! anisotropic collapsed cone is available via
//! [`accumulate_delivered_dose_anisotropic`], which scatters each frame's terma
//! along that frame's own gantry direction (the forward-peaked physics follows
//! the rotating beam). The [`CollapsedCone`] kernel is monoenergetic
//! ([`CollapsedCone::forward_peaked`]) or poly-energetic / beam-hardened
//! ([`CollapsedCone::poly_forward_peaked`]). Per-leaf gaia collimation remains a
//! later increment.

use crate::delivery::DeliveryFrame;
use aequitas::systems::si::{
    quantities::{Angle, EnergyPerArea, Length},
    units::{Millimeter, Radian},
};
use eunomia::UnitScalar;
use helios_domain::Volume;
use helios_math::{GeometryScalar, NumericElement, Point3, Ray, Vector3};
use helios_solver::{
    deposit_ray_terma, deposit_ray_terma_diverging, forward_peaked_kernel,
    oriented_forward_scatter, poly_forward_peaked_kernel, symmetric_deposition_kernel,
    SpectralComponent,
};
use hyperion::TransportError;

/// Beam geometry for delivered-dose accumulation — the seam that selects how each
/// MLC leaf's beamlet ray is cast for a gantry angle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BeamGeometry<T: GeometryScalar> {
    /// Parallel beamlets (small-fan approximation): every leaf ray runs along the
    /// gantry direction, offset laterally; `standoff` places the origin behind
    /// isocentre. Cheap and exact for a narrow field.
    Parallel {
        /// Distance the beamlet origin stands off behind isocentre (mm).
        standoff: Length<T>,
    },
    /// Divergent fan from a point source at `source_axis` from isocentre (SAD):
    /// each beamlet runs from the focal spot through its isocentre-plane offset
    /// point, so beamlets diverge with depth — the true `TomoTherapy` fan geometry.
    /// Reduces to [`Parallel`](Self::Parallel) as `source_axis → ∞`.
    PointSource {
        /// Source-to-axis distance / SAD (mm).
        source_axis: Length<T>,
    },
}

/// Accumulate the delivered dose from a helical-delivery `frames` sequence into a
/// dose [`Volume`] over the same grid as the attenuation volume `mu`.
///
/// `geometry` selects the beam model (parallel vs divergent point-source fan);
/// `leaf_width` is the inter-leaf lateral pitch; `step` is the ray-march
/// sampling step. `frame.couch` is measured relative to `mu.grid().origin().z`
/// (`z = origin.z + couch`), matching how `x`/`y` track the grid's axial
/// centre. Beamlets that miss the volume deposit zero dose. Dose is linear in
/// the per-leaf fluence, so scaling all fluence scales the dose and independent
/// frames/leaves superpose (the test oracles).
///
/// # Errors
///
/// Returns [`TransportError`] when a sampled attenuation coefficient violates
/// Hyperion's transport contract. Validation is transactional per beamlet.
pub fn accumulate_delivered_dose<T: GeometryScalar + UnitScalar>(
    frames: &[DeliveryFrame<T>],
    mu: &Volume<T>,
    geometry: BeamGeometry<T>,
    leaf_width: Length<T>,
    step: Length<T>,
) -> Result<Volume<T>, TransportError<T>> {
    let grid = *mu.grid();
    let mut dose = Volume::zeros(grid);
    for frame in frames {
        deposit_frame_terma(&mut dose, frame, mu, geometry, leaf_width, step)?;
    }
    Ok(dose)
}

/// Visit each positive-fluence leaf beamlet for one delivery `frame`, sharing the
/// per-frame gantry basis and beamlet geometry construction between dose and
/// portal kernels. The callback receives the leaf index, leaf fluence in base
/// units, and the optional constructed beamlet (degenerate rays map to `None`).
#[inline]
pub(crate) fn for_each_positive_leaf_beamlet<T, E, F>(
    frame: &DeliveryFrame<T>,
    grid: &helios_domain::VoxelGrid<T>,
    geometry: BeamGeometry<T>,
    leaf_width: Length<T>,
    mut visit: F,
) -> Result<(), E>
where
    T: GeometryScalar + UnitScalar,
    F: FnMut(usize, T, Option<Beamlet<T>>) -> Result<(), E>,
{
    let zero = <T as NumericElement>::ZERO;
    let basis = gantry_basis(grid, frame.gantry_angle_rad);
    for (leaf, fluence) in frame.leaf_fluence.iter().enumerate() {
        let weight = *fluence.as_base();
        if weight <= zero {
            continue;
        }
        let beamlet = beamlet_ray(&basis, frame, leaf, leaf_width, geometry);
        visit(leaf, weight, beamlet)?;
    }
    Ok(())
}

/// Deposit one `frame`'s per-leaf beamlet terma into `dose`, returning the beam's
/// forward unit direction (the gantry central axis) — the SSOT deposition loop
/// shared by the isotropic accumulation and the per-frame anisotropic path, so
/// the beamlet geometry lives in exactly one place.
fn deposit_frame_terma<T: GeometryScalar + UnitScalar>(
    dose: &mut Volume<T>,
    frame: &DeliveryFrame<T>,
    mu: &Volume<T>,
    geometry: BeamGeometry<T>,
    leaf_width: Length<T>,
    step: Length<T>,
) -> Result<Vector3<T>, TransportError<T>> {
    let step_mm = step.in_unit::<Millimeter>();
    let basis = gantry_basis(mu.grid(), frame.gantry_angle_rad);
    for_each_positive_leaf_beamlet(
        frame,
        mu.grid(),
        geometry,
        leaf_width,
        |_, weight, beamlet| {
            let Some(beamlet) = beamlet else {
                return Ok(());
            };
            let _deposited: EnergyPerArea<T> = match beamlet.falloff {
                Some((focal, sad)) => {
                    deposit_ray_terma_diverging(dose, mu, &beamlet.ray, weight, step_mm, focal, sad)
                }
                None => deposit_ray_terma(dose, mu, &beamlet.ray, weight, step_mm),
            }?;
            Ok(())
        },
    )?;
    Ok(basis.dir)
}

/// Beam-frame collapsed-cone scatter kernel for anisotropic delivered dose: a
/// forward-peaked axial kernel (secondary electrons carried downstream) plus a
/// symmetric lateral kernel across the beam, both sampled at `sample_step_mm`.
///
/// Built once and reused across every frame; the anisotropy is re-oriented to
/// each frame's gantry direction at application time.
#[derive(Debug, Clone, PartialEq)]
pub struct CollapsedCone<T: GeometryScalar> {
    beam_kernel: Vec<T>,
    beam_center: usize,
    lateral: Vec<T>,
    sample_step: Length<T>,
}

impl<T: GeometryScalar> CollapsedCone<T> {
    /// Build a forward-peaked cone: exponential deposition with distinct upstream
    /// (`range_up`) and downstream (`range_down`) ranges along the beam and a
    /// symmetric `lateral_range` across it. `voxel_spacing` is the sampling pitch;
    /// the radii bound each kernel's tap support. Equal up/down ranges give an
    /// isotropic (direction-independent) cone.
    #[must_use]
    pub fn forward_peaked(
        range_up: Length<T>,
        range_down: Length<T>,
        lateral_range: Length<T>,
        voxel_spacing: Length<T>,
        radius_up: usize,
        radius_down: usize,
        lateral_radius: usize,
    ) -> Self {
        let (beam_kernel, beam_center) =
            forward_peaked_kernel(range_up, range_down, voxel_spacing, radius_up, radius_down);
        Self::from_beam_kernel(
            beam_kernel,
            beam_center,
            lateral_range,
            voxel_spacing,
            lateral_radius,
        )
    }

    /// Build a **poly-energetic** forward-peaked cone: the beam kernel is the
    /// energy-fluence-weighted [`poly_forward_peaked_kernel`] of the spectral
    /// `components` (beam hardening — harder components reach farther downstream),
    /// with the same symmetric lateral spread. A single-component spectrum reduces
    /// to [`forward_peaked`](Self::forward_peaked) exactly.
    #[must_use]
    pub fn poly_forward_peaked(
        components: &[SpectralComponent<T>],
        lateral_range: Length<T>,
        voxel_spacing: Length<T>,
        radius_up: usize,
        radius_down: usize,
        lateral_radius: usize,
    ) -> Self {
        let (beam_kernel, beam_center) =
            poly_forward_peaked_kernel(components, voxel_spacing, radius_up, radius_down);
        Self::from_beam_kernel(
            beam_kernel,
            beam_center,
            lateral_range,
            voxel_spacing,
            lateral_radius,
        )
    }

    /// Shared assembly: pair a prepared beam kernel with the symmetric lateral
    /// kernel and the trilinear sample step (`voxel_cm × 10` mm). SSOT for the two
    /// public constructors above.
    fn from_beam_kernel(
        beam_kernel: Vec<T>,
        beam_center: usize,
        lateral_range: Length<T>,
        voxel_spacing: Length<T>,
        lateral_radius: usize,
    ) -> Self {
        let lateral = symmetric_deposition_kernel(lateral_range, voxel_spacing, lateral_radius);
        let sample_step = voxel_spacing;
        Self {
            beam_kernel,
            beam_center,
            lateral,
            sample_step,
        }
    }
}

/// Accumulate delivered dose with a **beam-aligned anisotropic** collapsed cone:
/// each frame's terma is scattered along that frame's own gantry direction before
/// summing, so the forward-peaked physics follows the rotating beam (unlike a
/// single separable scatter applied to the pooled terma, which has no coherent
/// beam axis).
///
/// Identical to [`accumulate_delivered_dose`] in beamlet geometry; it adds the
/// per-frame [`oriented_forward_scatter`] stage. With an isotropic `cone` (equal
/// up/down ranges) and a single frame at gantry angle 0 it reduces to
/// [`scatter_superposition`](helios_solver::scatter_superposition) of the
/// delivered terma (the differential oracle).
///
/// # Errors
///
/// Returns [`TransportError`] under the same attenuation contract as
/// [`accumulate_delivered_dose`].
pub fn accumulate_delivered_dose_anisotropic<T: GeometryScalar + UnitScalar>(
    frames: &[DeliveryFrame<T>],
    mu: &Volume<T>,
    geometry: BeamGeometry<T>,
    leaf_width: Length<T>,
    step: Length<T>,
    cone: &CollapsedCone<T>,
) -> Result<Volume<T>, TransportError<T>> {
    let grid = *mu.grid();
    let mut acc = vec![<T as NumericElement>::ZERO; grid.num_voxels()];
    for frame in frames {
        let mut frame_terma = Volume::zeros(grid);
        let dir = deposit_frame_terma(&mut frame_terma, frame, mu, geometry, leaf_width, step)?;
        let frame_dose = oriented_forward_scatter(
            &frame_terma,
            dir,
            &cone.beam_kernel,
            cone.beam_center,
            &cone.lateral,
            cone.sample_step,
        );
        for (a, d) in acc.iter_mut().zip(frame_dose.as_slice()) {
            *a += *d;
        }
    }
    Ok(Volume::from_shape_vec(grid, acc).expect("output length equals grid voxel count"))
}

/// A single MLC-leaf beamlet: its ray plus, for a divergent fan, the inverse-square
/// falloff `(focal spot, SAD)`.
pub(crate) struct Beamlet<T: GeometryScalar> {
    pub ray: Ray<T>,
    pub falloff: Option<(Point3<T>, T)>,
}

/// Per-frame gantry frame anchored to a voxel grid.
pub(crate) struct GantryBasis<T: GeometryScalar> {
    pub centre: Point3<T>,
    pub origin_z: T,
    pub dir: Vector3<T>,
    pub perp: Vector3<T>,
}

/// Construct the [`Beamlet`] for one MLC `leaf` of a `frame` under the selected
/// [`BeamGeometry`]. Shared by dose accumulation and portal dosimetry so the fan
/// geometry lives in one place.
///
/// `basis` supplies the grid axial centre, `origin_z` (`grid.origin().z`), and
/// gantry directions (`dir`/`perp`). Couch position is interpreted relative to
/// `origin_z` (`z = origin_z + couch_mm`). Returns `None` if the resulting
/// direction is degenerate.
pub(crate) fn beamlet_ray<T: GeometryScalar + UnitScalar>(
    basis: &GantryBasis<T>,
    frame: &DeliveryFrame<T>,
    leaf: usize,
    leaf_width: Length<T>,
    geometry: BeamGeometry<T>,
) -> Option<Beamlet<T>> {
    let zero = <T as NumericElement>::ZERO;
    let leaf_width_mm = leaf_width.in_unit::<Millimeter>();
    let z_mm = basis.origin_z + frame.couch.in_unit::<Millimeter>();
    let (centre, dir, perp) = (basis.centre, basis.dir, basis.perp);
    let leaves = frame.leaf_fluence.len();
    let centre_leaf = <T as GeometryScalar>::from_f64((leaves as f64 - 1.0) * 0.5);
    let offset = (<T as GeometryScalar>::from_f64(leaf as f64) - centre_leaf) * leaf_width_mm;
    // (origin, direction, inverse-square falloff) per the selected geometry. Both
    // branches lie in the couch z-slice (dir.z = perp.z = 0); the ray constructor
    // normalizes the direction vector.
    let (origin, direction, falloff) = match geometry {
        BeamGeometry::Parallel { standoff } => {
            let standoff_mm = standoff.in_unit::<Millimeter>();
            (
                Point3::new(
                    centre.x + perp.x * offset - dir.x * standoff_mm,
                    centre.y + perp.y * offset - dir.y * standoff_mm,
                    z_mm,
                ),
                dir,
                None,
            )
        }
        BeamGeometry::PointSource { source_axis } => {
            let source_axis_mm = source_axis.in_unit::<Millimeter>();
            // Focal spot behind isocentre; ray aims through the leaf's isocentre-
            // plane point `centre + perp·offset`, so direction = (perp·offset +
            // dir·SAD). For offset 0 this is the central axis; off-axis leaves fan
            // out with depth. Fluence falls off inverse-square from the focal spot.
            let focal = Point3::new(
                centre.x - dir.x * source_axis_mm,
                centre.y - dir.y * source_axis_mm,
                z_mm,
            );
            let aim = Vector3::new(
                perp.x * offset + dir.x * source_axis_mm,
                perp.y * offset + dir.y * source_axis_mm,
                zero,
            );
            (focal, aim, Some((focal, source_axis_mm)))
        }
    };
    Ray::try_new(origin, direction)
        .ok()
        .map(|ray| Beamlet { ray, falloff })
}

/// The [`GantryBasis`] for a frame's gantry angle over `grid`.
pub(crate) fn gantry_basis<T: GeometryScalar + UnitScalar>(
    grid: &helios_domain::VoxelGrid<T>,
    gantry_angle_rad: Angle<T>,
) -> GantryBasis<T> {
    let zero = <T as NumericElement>::ZERO;
    let centre = grid.index_centre();
    let origin_z = grid.origin().z;
    let angle = gantry_angle_rad.in_unit::<Radian>();
    let (cos, sin) = (angle.cos(), angle.sin());
    GantryBasis {
        centre,
        origin_z,
        dir: Vector3::new(cos, sin, zero),
        perp: Vector3::new(-sin, cos, zero),
    }
}

#[cfg(test)]
mod tests {
    #![expect(
        clippy::unwrap_used,
        reason = "ratchet HELIOS-UNWRAP-1: pre-existing debt"
    )]
    use super::*;
    use eunomia::assert_relative_eq;
    use helios_domain::VoxelGrid;
    use helios_math::ShippedScalar;

    // Uniform-μ cube: 9³ voxels, 2 mm spacing → node box [0,16] mm, centre 8 mm,
    // axial chord 16 mm = 1.6 cm.
    fn uniform_cube(mu_val: f64) -> Volume<f64> {
        let grid = VoxelGrid::axis_aligned(
            [9, 9, 9],
            [Length::from_unit::<Millimeter>(2.0); 3],
            Point3::new(0.0, 0.0, 0.0),
        )
        .expect("grid");
        Volume::from_shape_fn(grid, move |_| mu_val)
    }

    // A single-leaf frame at gantry angle θ, couch z, fluence w. One leaf → the
    // beamlet is on the central axis (zero lateral offset).
    fn length(value: f64) -> Length<f64> {
        Length::from_unit::<Millimeter>(value)
    }

    fn length_cm(value: f64) -> Length<f64> {
        Length::from_base(value * 0.01)
    }

    fn relative_weight(value: f64) -> aequitas::systems::si::quantities::Dimensionless<f64> {
        aequitas::systems::si::quantities::Dimensionless::from_base(value)
    }

    fn angle(value: f64) -> Angle<f64> {
        Angle::from_unit::<Radian>(value)
    }

    fn fluence(value: f64) -> aequitas::systems::si::quantities::EnergyPerArea<f64> {
        aequitas::systems::si::quantities::EnergyPerArea::from_base(value)
    }

    fn frame(gantry_angle_rad: f64, couch_mm: f64, w: f64) -> DeliveryFrame<f64> {
        DeliveryFrame {
            projection: 0,
            gantry_angle_rad: angle(gantry_angle_rad),
            couch: length(couch_mm),
            leaf_fluence: vec![fluence(w)],
        }
    }

    // Analytic primary energy removed by one central axial beamlet of weight w.
    fn expected_axial_energy(mu_val: f64, w: f64) -> f64 {
        w * (1.0 - (-mu_val * 1.6_f64).exp())
    }

    #[test]
    fn single_central_beamlet_matches_analytic_energy() {
        // θ=0 → +x beamlet through the centre (couch z = 8 mm). Total delivered
        // dose = w·(1 − e^{−μ·1.6}).
        let mu = uniform_cube(0.05);
        let dose = accumulate_delivered_dose(
            &[frame(0.0, 8.0, 2.0)],
            &mu,
            BeamGeometry::Parallel {
                standoff: length(500.0),
            },
            length(2.0),
            length(0.25),
        )
        .expect("valid attenuation volume");
        assert_relative_eq!(dose.sum(), expected_axial_energy(0.05, 2.0), epsilon = 1e-9);
    }

    #[test]
    fn zero_fluence_delivers_zero_dose() {
        let mu = uniform_cube(0.05);
        let dose = accumulate_delivered_dose(
            &[frame(0.0, 8.0, 0.0)],
            &mu,
            BeamGeometry::Parallel {
                standoff: length(500.0),
            },
            length(2.0),
            length(0.5),
        )
        .expect("valid attenuation volume");
        assert_relative_eq!(dose.sum(), 0.0, epsilon = 1e-15);
    }

    #[test]
    fn dose_is_linear_in_fluence() {
        // Doubling every leaf fluence doubles the dose voxelwise.
        let mu = uniform_cube(0.05);
        let d1 = accumulate_delivered_dose(
            &[frame(0.0, 8.0, 1.0)],
            &mu,
            BeamGeometry::Parallel {
                standoff: length(500.0),
            },
            length(2.0),
            length(0.25),
        )
        .expect("valid attenuation volume");
        let d2 = accumulate_delivered_dose(
            &[frame(0.0, 8.0, 2.0)],
            &mu,
            BeamGeometry::Parallel {
                standoff: length(500.0),
            },
            length(2.0),
            length(0.25),
        )
        .expect("valid attenuation volume");
        assert_relative_eq!(d2.sum(), 2.0 * d1.sum(), epsilon = 1e-12);
        assert_relative_eq!(
            d2.get(0, 4, 4).unwrap(),
            2.0 * d1.get(0, 4, 4).unwrap(),
            epsilon = 1e-12
        );
    }

    #[test]
    fn independent_frames_superpose() {
        // Dose from [A, B] equals dose from [A] plus dose from [B]. Use two
        // different gantry angles so the beams occupy different voxels.
        let mu = uniform_cube(0.05);
        let a = frame(0.0, 8.0, 1.0);
        let b = frame(std::f64::consts::FRAC_PI_2, 8.0, 1.0);
        let together = accumulate_delivered_dose(
            &[a.clone(), b.clone()],
            &mu,
            BeamGeometry::Parallel {
                standoff: length(500.0),
            },
            length(2.0),
            length(0.25),
        )
        .expect("valid attenuation volume");
        let da = accumulate_delivered_dose(
            &[a],
            &mu,
            BeamGeometry::Parallel {
                standoff: length(500.0),
            },
            length(2.0),
            length(0.25),
        )
        .expect("valid attenuation volume");
        let db = accumulate_delivered_dose(
            &[b],
            &mu,
            BeamGeometry::Parallel {
                standoff: length(500.0),
            },
            length(2.0),
            length(0.25),
        )
        .expect("valid attenuation volume");
        assert_relative_eq!(together.sum(), da.sum() + db.sum(), epsilon = 1e-12);
    }

    #[test]
    fn multi_leaf_fan_sums_offset_beamlets() {
        // Three open leaves at θ=0 place parallel +x beamlets at y = 6, 8, 10 mm
        // (perp = +y, 2 mm pitch). Each crosses the full 1.6 cm chord, so the
        // total energy is 3 × the single-beamlet value.
        let mu = uniform_cube(0.05);
        let f = DeliveryFrame {
            projection: 0,
            gantry_angle_rad: angle(0.0),
            couch: length(8.0),
            leaf_fluence: vec![fluence(1.0), fluence(1.0), fluence(1.0)],
        };
        let dose = accumulate_delivered_dose(
            &[f],
            &mu,
            BeamGeometry::Parallel {
                standoff: length(500.0),
            },
            length(2.0),
            length(0.25),
        )
        .expect("valid attenuation volume");
        assert_relative_eq!(
            dose.sum(),
            3.0 * expected_axial_energy(0.05, 1.0),
            epsilon = 1e-9
        );
        // The three beamlets land in distinct leaf rows (y = 3, 4, 5).
        for j in [3usize, 4, 5] {
            assert!(
                dose.get(0, j, 4).unwrap() > 0.0,
                "row {j} should be irradiated"
            );
        }
        assert_relative_eq!(dose.get(0, 1, 4).unwrap(), 0.0, epsilon = 1e-15);
    }

    /// The absorbed fraction `1 - exp(-mu*L)` is a subtractive cancellation: at
    /// `mu*L = 0.08` the result is about 0.0769, so `exp`'s relative error is
    /// amplified roughly 13x. The comparison is also against a sum over the whole
    /// 9x9x9 dose grid, an independent second computation. Two hundred fifty-six
    /// ulps of `T` bounds both effects together.
    const ACCUMULATED_DOSE_ULPS: f64 = 256.0;

    /// Asserts accumulated delivered dose conserves absorbed energy in one width.
    fn accumulated_dose_matches_the_absorbed_fraction<T>()
    where
        T: ShippedScalar + helios_math::GeometryScalar,
    {
        // GeometryScalar and FloatElement both define `from_f64`; name the
        // one that performs the literal conversion so the call is unambiguous.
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
        let incident = cast(2.0);
        let frame = DeliveryFrame {
            projection: 0,
            gantry_angle_rad: Angle::from_unit::<Radian>(zero),
            couch: Length::from_unit::<Millimeter>(cast(8.0)),
            leaf_fluence: vec![aequitas::systems::si::quantities::EnergyPerArea::from_base(
                incident,
            )],
        };

        let dose = accumulate_delivered_dose(
            &[frame],
            &attenuation,
            BeamGeometry::Parallel {
                standoff: Length::from_unit::<Millimeter>(cast(500.0)),
            },
            Length::from_unit::<Millimeter>(spacing),
            Length::from_unit::<Millimeter>(cast(0.25)),
        )
        .expect("valid attenuation volume");

        // All energy removed from the beam over the 1.6 cm path is deposited.
        let expected = incident * (cast(1.0) - (-(mu * cast(1.6))).exp());
        assert_relative_eq!(
            dose.sum(),
            expected,
            max_relative = T::EPSILON * cast(ACCUMULATED_DOSE_ULPS)
        );
    }

    #[test]
    fn accumulated_dose_matches_the_absorbed_fraction_in_single_precision() {
        accumulated_dose_matches_the_absorbed_fraction::<f32>();
    }

    #[test]
    fn accumulated_dose_matches_the_absorbed_fraction_in_double_precision() {
        accumulated_dose_matches_the_absorbed_fraction::<f64>();
    }

    #[test]
    fn point_source_reduces_to_parallel_at_large_sad() {
        // As SAD → ∞ the divergent fan degenerates to parallel: the total dose of
        // a multi-leaf frame matches the parallel geometry.
        let mu = uniform_cube(0.05);
        let f = DeliveryFrame {
            projection: 0,
            gantry_angle_rad: angle(0.0),
            couch: length(8.0),
            leaf_fluence: vec![fluence(1.0), fluence(1.0), fluence(1.0)],
        };
        let parallel = accumulate_delivered_dose(
            std::slice::from_ref(&f),
            &mu,
            BeamGeometry::Parallel {
                standoff: length(500.0),
            },
            length(2.0),
            length(0.25),
        )
        .expect("valid attenuation volume");
        let far = accumulate_delivered_dose(
            &[f],
            &mu,
            BeamGeometry::PointSource {
                source_axis: length(1.0e6),
            },
            length(2.0),
            length(0.25),
        )
        .expect("valid attenuation volume");
        assert_relative_eq!(far.sum(), parallel.sum(), max_relative = 1e-4);
    }

    #[test]
    fn point_source_fan_diverges_across_rows() {
        // A far off-axis beamlet stays in a single detector row when parallel, but
        // sweeps several rows under a divergent point-source fan — the defining fan
        // property. Fine 1 mm grid so the divergence resolves past nearest-voxel
        // quantization.
        let grid = VoxelGrid::axis_aligned(
            [31, 31, 1],
            [Length::from_unit::<Millimeter>(1.0); 3],
            Point3::new(0.0, 0.0, 0.0),
        )
        .unwrap();
        let mu = Volume::from_shape_fn(grid, |_| 0.05);
        // Single lit leaf at +6 mm offset (leaf 2 of 3 at 6 mm pitch).
        let f = DeliveryFrame {
            projection: 0,
            gantry_angle_rad: angle(0.0),
            couch: length(0.0),
            leaf_fluence: vec![fluence(0.0), fluence(0.0), fluence(1.0)],
        };
        let lit_rows = |dose: &Volume<f64>| -> usize {
            (0..31)
                .filter(|&j| (0..31).any(|i| dose.get(i, j, 0).unwrap() > 0.0))
                .count()
        };
        let par = accumulate_delivered_dose(
            std::slice::from_ref(&f),
            &mu,
            BeamGeometry::Parallel {
                standoff: length(500.0),
            },
            length(6.0),
            length(0.25),
        )
        .expect("valid attenuation volume");
        let pts = accumulate_delivered_dose(
            &[f],
            &mu,
            BeamGeometry::PointSource {
                source_axis: length(30.0),
            },
            length(6.0),
            length(0.25),
        )
        .expect("valid attenuation volume");
        assert_eq!(lit_rows(&par), 1, "parallel beamlet must stay in one row");
        assert!(
            lit_rows(&pts) >= 3,
            "divergent fan must sweep multiple rows, got {}",
            lit_rows(&pts)
        );
    }

    #[test]
    fn terma_then_scatter_produces_lateral_penumbra() {
        // End-to-end stage 1 → stage 2: a single central +x beamlet deposits terma
        // only on the y = z = centre line; the scatter kernel then spreads dose to
        // laterally-adjacent voxels that received *zero* primary terma (penumbra),
        // while the identity kernel leaves the terma unchanged.
        use helios_solver::{scatter_superposition, symmetric_deposition_kernel};
        let mu = uniform_cube(0.05);
        let terma = accumulate_delivered_dose(
            &[frame(0.0, 8.0, 1.0)],
            &mu,
            BeamGeometry::Parallel {
                standoff: length(500.0),
            },
            length(2.0),
            length(0.25),
        )
        .expect("valid attenuation volume");

        // Off-line voxel (mid-beam x=4, one voxel over in y) gets no primary terma.
        assert_relative_eq!(terma.get(4, 3, 4).unwrap(), 0.0, epsilon = 1e-15);

        // Identity kernel: dose == terma (differential vs the primary reference).
        let identity = scatter_superposition(&terma, &[1.0], &[1.0], &[1.0]);
        assert_relative_eq!(
            identity.get(4, 4, 4).unwrap(),
            terma.get(4, 4, 4).unwrap(),
            epsilon = 1e-15
        );

        // Spread kernel: the off-line voxel now receives scattered dose.
        let k = symmetric_deposition_kernel(length_cm(0.5), length_cm(0.2), 1);
        let dose = scatter_superposition(&terma, &k, &k, &k);
        assert!(
            dose.get(4, 3, 4).unwrap() > 0.0,
            "lateral neighbour must receive scattered penumbra dose"
        );
    }

    // Energy-weighted centroid along the beam axis (x, at θ=0).
    fn beam_axis_centroid_x(dose: &Volume<f64>) -> f64 {
        let [nx, ny, nz] = dose.grid().dims();
        let (mut num, mut den) = (0.0, 0.0);
        for i in 0..nx {
            for j in 0..ny {
                for k in 0..nz {
                    let d = dose.get(i, j, k).unwrap();
                    num += d * dose.grid().voxel_center(i, j, k).x;
                    den += d;
                }
            }
        }
        num / den
    }

    #[test]
    fn anisotropic_isotropic_cone_matches_the_separable_scatter_pipeline() {
        // Single frame at θ=0 (beam = +x), an ISOTROPIC cone (equal up/down
        // ranges) and a 2 mm sample step (= voxel pitch): every sample lands on a
        // node, so the per-frame oriented scatter reduces to scatter_superposition
        // of the delivered terma — the differential oracle tying the new path to
        // the verified isotropic pipeline.
        use helios_solver::scatter_superposition;
        let mu = uniform_cube(0.05);
        let geom = BeamGeometry::Parallel {
            standoff: length(500.0),
        };
        let frames = [frame(0.0, 8.0, 2.0)];
        let voxel_spacing = length_cm(0.2);

        let cone = CollapsedCone::forward_peaked(
            length_cm(0.4),
            length_cm(0.4),
            length_cm(0.3),
            voxel_spacing,
            1,
            1,
            1,
        );
        let (beam_k, _) =
            forward_peaked_kernel(length_cm(0.4), length_cm(0.4), voxel_spacing, 1, 1);
        let lat = symmetric_deposition_kernel(length_cm(0.3), voxel_spacing, 1);

        let terma = accumulate_delivered_dose(&frames, &mu, geom, length(2.0), length(0.25))
            .expect("valid attenuation volume");
        let expected = scatter_superposition(&terma, &beam_k, &lat, &lat);
        let got = accumulate_delivered_dose_anisotropic(
            &frames,
            &mu,
            geom,
            length(2.0),
            length(0.25),
            &cone,
        )
        .expect("valid attenuation volume");

        for i in 0..9 {
            for j in 0..9 {
                for k in 0..9 {
                    assert_relative_eq!(
                        got.get(i, j, k).unwrap(),
                        expected.get(i, j, k).unwrap(),
                        epsilon = 1e-10
                    );
                }
            }
        }
    }

    #[test]
    fn forward_peaked_cone_shifts_delivered_dose_downstream() {
        // Same θ=0 delivery under an isotropic vs a forward-peaked cone: the
        // forward-peaked kernel must move the beam-axis dose centroid downstream
        // (larger x) — proof the anisotropy reaches delivered dose, not just the
        // solver primitive.
        let mu = uniform_cube(0.05);
        let geom = BeamGeometry::Parallel {
            standoff: length(500.0),
        };
        let frames = [frame(0.0, 8.0, 2.0)];
        let voxel_spacing = length_cm(0.2);
        let iso = CollapsedCone::forward_peaked(
            length_cm(0.4),
            length_cm(0.4),
            length_cm(0.3),
            voxel_spacing,
            2,
            2,
            1,
        );
        let fwd = CollapsedCone::forward_peaked(
            length_cm(0.1),
            length_cm(1.0),
            length_cm(0.3),
            voxel_spacing,
            2,
            2,
            1,
        );

        let d_iso = accumulate_delivered_dose_anisotropic(
            &frames,
            &mu,
            geom,
            length(2.0),
            length(0.25),
            &iso,
        )
        .expect("valid attenuation volume");
        let d_fwd = accumulate_delivered_dose_anisotropic(
            &frames,
            &mu,
            geom,
            length(2.0),
            length(0.25),
            &fwd,
        )
        .expect("valid attenuation volume");
        let (c_iso, c_fwd) = (beam_axis_centroid_x(&d_iso), beam_axis_centroid_x(&d_fwd));
        assert!(
            c_fwd > c_iso,
            "forward-peaked centroid {c_fwd} must exceed isotropic {c_iso}"
        );
    }

    #[test]
    fn single_component_poly_cone_matches_the_monoenergetic_cone() {
        // A one-component poly-energetic cone delivers exactly the same dose as
        // the monoenergetic cone with the same ranges (the differential oracle
        // tying the poly path to the verified monoenergetic one).
        let mu = uniform_cube(0.05);
        let geom = BeamGeometry::Parallel {
            standoff: length(500.0),
        };
        let frames = [frame(0.0, 8.0, 2.0)];
        let voxel_spacing = length_cm(0.2);
        let mono = CollapsedCone::forward_peaked(
            length_cm(0.1),
            length_cm(1.0),
            length_cm(0.3),
            voxel_spacing,
            2,
            3,
            1,
        );
        let poly = CollapsedCone::poly_forward_peaked(
            &[SpectralComponent {
                range_up: length_cm(0.1),
                range_down: length_cm(1.0),
                weight: relative_weight(5.0),
            }],
            length_cm(0.3),
            voxel_spacing,
            2,
            3,
            1,
        );
        let d_mono = accumulate_delivered_dose_anisotropic(
            &frames,
            &mu,
            geom,
            length(2.0),
            length(0.25),
            &mono,
        )
        .expect("valid attenuation volume");
        let d_poly = accumulate_delivered_dose_anisotropic(
            &frames,
            &mu,
            geom,
            length(2.0),
            length(0.25),
            &poly,
        )
        .expect("valid attenuation volume");
        for i in 0..9 {
            for j in 0..9 {
                for k in 0..9 {
                    assert_relative_eq!(
                        d_poly.get(i, j, k).unwrap(),
                        d_mono.get(i, j, k).unwrap(),
                        epsilon = 1e-13
                    );
                }
            }
        }
    }

    #[test]
    fn harder_spectrum_shifts_delivered_dose_further_downstream() {
        // Two-component spectra weighted soft vs hard: the harder-weighted beam
        // pushes the delivered-dose beam-axis centroid further downstream.
        let mu = uniform_cube(0.05);
        let geom = BeamGeometry::Parallel {
            standoff: length(500.0),
        };
        let frames = [frame(0.0, 8.0, 2.0)];
        let voxel_spacing = length_cm(0.2);
        let soft = SpectralComponent {
            range_up: length_cm(0.2),
            range_down: length_cm(0.3),
            weight: relative_weight(1.0),
        };
        let hard = SpectralComponent {
            range_up: length_cm(0.05),
            range_down: length_cm(1.5),
            weight: relative_weight(1.0),
        };
        let mostly_soft = CollapsedCone::poly_forward_peaked(
            &[
                SpectralComponent {
                    weight: relative_weight(9.0),
                    ..soft
                },
                hard,
            ],
            length_cm(0.3),
            voxel_spacing,
            2,
            2,
            1,
        );
        let mostly_hard = CollapsedCone::poly_forward_peaked(
            &[
                soft,
                SpectralComponent {
                    weight: relative_weight(9.0),
                    ..hard
                },
            ],
            length_cm(0.3),
            voxel_spacing,
            2,
            2,
            1,
        );
        let d_soft = accumulate_delivered_dose_anisotropic(
            &frames,
            &mu,
            geom,
            length(2.0),
            length(0.25),
            &mostly_soft,
        )
        .expect("valid attenuation volume");
        let d_hard = accumulate_delivered_dose_anisotropic(
            &frames,
            &mu,
            geom,
            length(2.0),
            length(0.25),
            &mostly_hard,
        )
        .expect("valid attenuation volume");
        assert!(
            beam_axis_centroid_x(&d_hard) > beam_axis_centroid_x(&d_soft),
            "harder spectrum centroid {} must exceed softer {}",
            beam_axis_centroid_x(&d_hard),
            beam_axis_centroid_x(&d_soft)
        );
    }

    #[test]
    fn anisotropic_dose_is_linear_in_fluence() {
        let mu = uniform_cube(0.05);
        let geom = BeamGeometry::Parallel {
            standoff: length(500.0),
        };
        let cone = CollapsedCone::forward_peaked(
            length_cm(0.1),
            length_cm(1.0),
            length_cm(0.3),
            length_cm(0.2),
            2,
            2,
            1,
        );
        let d1 = accumulate_delivered_dose_anisotropic(
            &[frame(0.0, 8.0, 1.0)],
            &mu,
            geom,
            length(2.0),
            length(0.25),
            &cone,
        )
        .expect("valid attenuation volume");
        let d2 = accumulate_delivered_dose_anisotropic(
            &[frame(0.0, 8.0, 2.0)],
            &mu,
            geom,
            length(2.0),
            length(0.25),
            &cone,
        )
        .expect("valid attenuation volume");
        assert_relative_eq!(d2.sum(), 2.0 * d1.sum(), epsilon = 1e-12);
    }
}
