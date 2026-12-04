//! MVCT forward projector: ray-marched line integral of attenuation.
//!
//! Computes the optical depth `τ = ∫ μ dl` of a [`Ray`] through a linear-
//! attenuation [`Volume`] — the core of MVCT forward projection and dose
//! ray-tracing. Geometry comes from the gaia kernel ([`Ray`]/[`Aabb`], consumed
//! via `helios-math`): the ray is clipped to the grid's world bounding box, then
//! marched with midpoint sampling of the trilinearly-interpolated `μ` field.
//!
//! A [`Ray`] is the half-line `t ≥ 0`: the march covers `[max(t_enter, 0), t_exit]`,
//! so an origin inside the grid integrates only the segment ahead of it,
//! matching the Hephaestus kernels.
//!
//! Midpoint integration is exact for `μ` fields affine along the ray (the
//! analytical oracle in the tests); for a homogeneous slab it reproduces
//! `τ = μ·L` exactly.
//!
//! The ray is transformed into the grid's scaled-index frame for clipping, then
//! sampled along its original world-space parameter. Consequently the same
//! integration contract holds for every rigid [`VoxelGrid`] pose, including
//! DICOM orientation-cosine grids.

use helios_domain::{Volume, VoxelGrid};
use helios_math::{Aabb, GeometryScalar, Point3, Ray, Vector3};
use helios_quantities::constants::MM_PER_CM;

/// Precomputed uniform ray-march plan for an in-grid interval.
///
/// Chooses `steps = ceil(length / step_mm)` (clamped to at least 1) so the
/// effective substep divides the clipped interval exactly.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RayMarchPlan<T: GeometryScalar> {
    t_enter: T,
    steps: usize,
    step_mm: T,
}

impl<T: GeometryScalar> RayMarchPlan<T> {
    /// Build a plan for `[t_enter, t_exit]`; returns `None` for non-positive
    /// intervals (hit at a point or numerically inverted bounds).
    #[inline]
    pub(crate) fn from_interval(t_enter: T, t_exit: T, step_mm: T) -> Option<Self> {
        let length = t_exit - t_enter;
        if length <= T::ZERO {
            return None;
        }
        let steps = ((length * step_mm.recip()).ceil().to_f64() as usize).max(1);
        let step_mm = length * T::from_count(steps).recip();
        Some(Self {
            t_enter,
            steps,
            step_mm,
        })
    }

    /// Number of uniform midpoint samples.
    #[inline]
    pub(crate) fn steps(self) -> usize {
        self.steps
    }

    /// Dimensioned distance between successive midpoint samples.
    #[inline]
    pub(crate) fn segment_length(self) -> aequitas::systems::si::quantities::Length<T>
    where
        T: eunomia::UnitScalar,
    {
        aequitas::systems::si::quantities::Length::from_unit::<
            aequitas::systems::si::units::Millimeter,
        >(self.step_mm)
    }

    /// Substep length in centimetres.
    #[inline]
    pub(crate) fn step_cm(self) -> T {
        self.step_mm * <T as GeometryScalar>::from_f64(MM_PER_CM).recip()
    }

    /// World-space ray parameter at the midpoint of substep `sample`.
    #[inline]
    pub(crate) fn midpoint_t(self, sample: usize) -> T {
        debug_assert!(sample < self.steps, "midpoint index out of range");
        let half = <T as GeometryScalar>::from_f64(0.5);
        self.t_enter + (T::from_count(sample) + half) * self.step_mm
    }
}

/// Intersect a world-space unit ray with the grid's node-centre box.
///
/// Clipping occurs in continuous index coordinates, where the node-centre box
/// is axis-aligned. `local_speed` converts the normalized local-ray parameter
/// back to the original world-space millimetre parameter, so midpoint samples
/// preserve the physical path-length convention of [`forward_project_ray`].
///
/// Gaia reports the signed slab entry, which is negative when the origin lies
/// inside the box. The returned entry is clamped to the ray origin, giving the
/// half-line interval `[max(t_enter, 0), t_exit]`; an origin on the exit face
/// yields the zero-length interval `(0, 0)`, and a box wholly behind the origin
/// yields `None`.
pub(crate) fn ray_grid_interval<T: GeometryScalar>(
    grid: &VoxelGrid<T>,
    ray: &Ray<T>,
) -> Option<(T, T)> {
    let [nx, ny, nz] = grid.dims();
    let local_origin = grid.world_to_index(ray.origin());
    let local_direction_mm = grid.pose().inverse().transform_vector(ray.direction());
    let spacing = grid.spacing();
    let local_direction = Vector3::new(
        local_direction_mm.x * spacing[0].recip(),
        local_direction_mm.y * spacing[1].recip(),
        local_direction_mm.z * spacing[2].recip(),
    );
    let local_speed = local_direction.norm();
    if !local_speed.is_finite() || local_speed <= T::ZERO {
        return None;
    }
    let local_ray = Ray::try_new(local_origin, local_direction).ok()?;
    let local_aabb = Aabb::new(
        Point3::new(T::ZERO, T::ZERO, T::ZERO),
        Point3::new(
            T::from_count(nx - 1),
            T::from_count(ny - 1),
            T::from_count(nz - 1),
        ),
    );
    let (enter, exit) = local_ray.intersect_aabb(&local_aabb)?;
    let speed_recip = local_speed.recip();
    let enter = enter * speed_recip;
    let enter = if enter < T::ZERO { T::ZERO } else { enter };
    Some((enter, exit * speed_recip))
}

/// Midpoint-sample `vol` at a ray-march step, returning the world-space sample
/// point, its continuous grid index, and the trilinearly interpolated value.
#[inline]
pub(crate) fn sample_volume_along_ray<T: GeometryScalar>(
    vol: &Volume<T>,
    ray: &Ray<T>,
    plan: RayMarchPlan<T>,
    sample: usize,
) -> (Point3<T>, Point3<T>, T) {
    let world_pt: Point3<T> = ray.point_at(plan.midpoint_t(sample));
    let index = vol.grid().world_to_index(world_pt);
    let value = vol.sample_trilinear(index).unwrap_or(T::ZERO);
    (world_pt, index, value)
}

/// Ray-march the optical depth `τ = ∫ μ dl` of `ray` through the `mu` volume.
///
/// The `mu` volume holds the linear attenuation coefficient in **cm⁻¹** (physics
/// convention, matching `helios_physics::LinearAttenuation`), while the grid /
/// `ray` are in **mm** (DICOM convention). The path length is converted mm→cm so
/// `τ` is a true dimensionless optical depth.
///
/// `step_mm` is the nominal sampling step (the actual step is `L / ceil(L/step)`
/// so it divides the traversed length exactly). Returns `None` if the ray misses
/// the grid, including a grid wholly behind the origin. The integral covers the
/// half-line `t ≥ 0` only: an origin inside the grid contributes the segment
/// from the origin to the exit face, and an origin on the exit face gives zero.
#[must_use]
pub fn forward_project_ray<T: GeometryScalar>(
    mu: &Volume<T>,
    ray: &Ray<T>,
    step_mm: T,
) -> Option<T> {
    let grid = *mu.grid();
    let (t_enter, t_exit) = ray_grid_interval(&grid, ray)?;
    let Some(plan) = RayMarchPlan::from_interval(t_enter, t_exit, step_mm) else {
        return Some(T::ZERO);
    };
    let step_cm = plan.step_cm();

    let mut tau = T::ZERO;
    for i in 0..plan.steps() {
        let (_, _, mu_sample) = sample_volume_along_ray(mu, ray, plan, i);
        tau += mu_sample * step_cm;
    }
    Some(tau)
}

#[cfg(test)]
mod tests {
    #![expect(
        clippy::unwrap_used,
        reason = "ratchet HELIOS-UNWRAP-1: pre-existing debt"
    )]
    use super::*;
    use crate::test_support::quarter_turn_rotation;
    use aequitas::systems::si::{quantities::Length, units::Millimeter};
    use eunomia::assert_relative_eq;
    use helios_math::ShippedScalar;
    use helios_math::{Ray, Vector3};

    fn axis_grid() -> VoxelGrid<f64> {
        // Node box: x∈[0,20], y∈[0,4], z∈[0,4]; 2 mm spacing.
        VoxelGrid::axis_aligned(
            [11, 3, 3],
            [Length::from_unit::<Millimeter>(2.0); 3],
            Point3::new(0.0, 0.0, 0.0),
        )
        .expect("grid")
    }

    fn ray_along_x(origin_x: f64) -> Ray<f64> {
        Ray::try_new(Point3::new(origin_x, 2.0, 2.0), Vector3::new(1.0, 0.0, 0.0))
            .expect("unit +x ray")
    }

    fn oriented_grid() -> VoxelGrid<f64> {
        VoxelGrid::oriented(
            [11, 3, 3],
            [
                Length::from_unit::<Millimeter>(2.0),
                Length::from_unit::<Millimeter>(2.0),
                Length::from_unit::<Millimeter>(2.0),
            ],
            Point3::new(10.0, 20.0, 30.0),
            quarter_turn_rotation(),
        )
        .expect("grid")
    }

    #[test]
    fn homogeneous_slab_gives_mu_times_length() {
        // Uniform μ=0.06 cm⁻¹ over a 20 mm = 2 cm crossing → τ = 0.06·2 = 0.12.
        let mu = Volume::from_shape_fn(axis_grid(), |_| 0.06);
        let tau = forward_project_ray(&mu, &ray_along_x(-5.0), 0.5).expect("hit");
        assert_relative_eq!(
            tau,
            0.06 * 2.0,
            epsilon = 0.0,
            max_relative = f64::EPSILON * PROJECTION_ULPS
        );
    }

    #[test]
    fn linear_field_is_integrated_exactly_by_midpoint() {
        // μ(index i) = 0.01·i + 0.02 cm⁻¹ → along x, index i = x_mm/2, so
        // μ(x) = 0.005·x_mm + 0.02. τ = ∫₀²⁰ μ dx_cm = 0.1·∫₀²⁰(0.005x+0.02)dx_mm
        //      = 0.1·(0.005·200 + 0.02·20) = 0.1·1.4 = 0.14. Midpoint is exact for
        // an affine field.
        let mu = Volume::from_shape_fn(axis_grid(), |idx| 0.01 * idx[0] as f64 + 0.02);
        let tau = forward_project_ray(&mu, &ray_along_x(-5.0), 1.0).expect("hit");
        assert_relative_eq!(
            tau,
            0.14,
            epsilon = 0.0,
            max_relative = f64::EPSILON * PROJECTION_ULPS
        );
    }

    #[test]
    fn ray_missing_the_grid_returns_none() {
        let mu = Volume::from_shape_fn(axis_grid(), |_| 0.06);
        // Offset in y beyond [0,4].
        let miss =
            Ray::try_new(Point3::new(-5.0, 100.0, 2.0), Vector3::new(1.0, 0.0, 0.0)).unwrap();
        assert_eq!(forward_project_ray(&mu, &miss, 0.5), None);
    }

    #[test]
    fn step_size_does_not_change_homogeneous_result() {
        let mu = Volume::from_shape_fn(axis_grid(), |_| 0.06);
        let coarse = forward_project_ray(&mu, &ray_along_x(-5.0), 5.0).expect("hit");
        let fine = forward_project_ray(&mu, &ray_along_x(-5.0), 0.1).expect("hit");
        assert_relative_eq!(
            coarse,
            fine,
            epsilon = 0.0,
            max_relative = f64::EPSILON * STEP_INVARIANCE_ULPS
        );
    }

    #[test]
    fn oriented_homogeneous_slab_gives_mu_times_length() {
        // The local +x node span is 20 mm. The grid rotates it onto world +y,
        // so this world-space ray must still integrate τ = 0.06 cm⁻¹ · 2 cm.
        let mu = Volume::from_shape_fn(oriented_grid(), |_| 0.06);
        let ray = Ray::try_new(Point3::new(10.0, 15.0, 30.0), Vector3::new(0.0, 1.0, 0.0))
            .expect("unit +y ray");
        let tau = forward_project_ray(&mu, &ray, 0.5).expect("hit");
        assert_relative_eq!(
            tau,
            0.12,
            epsilon = 0.0,
            max_relative = f64::EPSILON * PROJECTION_ULPS
        );
    }

    /// Relative bound, in ulps of `T::EPSILON`, on a ray-marched optical depth.
    ///
    /// With `u = EPSILON / 2` the unit roundoff, the first-order worst case
    /// (every rounding at its maximum, all signs aligned) for the relative
    /// error of `tau` over `n` midpoint terms of one positive sign is, in `u`:
    ///
    /// - recursive accumulation of `n` positive terms: `n - 1`;
    /// - the per-term product `mu * step_cm`: 1;
    /// - `step_cm = step_mm * recip(10)`: 2, and `step_mm = length * recip(n)`: 2;
    /// - `length = t_exit - t_enter`: 1 for the subtraction, plus
    ///   `SLAB_ENDPOINT_ROUNDINGS * c` for the two slab endpoints and
    ///   `RAY_DIRECTION_ROUNDINGS` for the direction, both defined with the
    ///   chord model in `test_support`, where `c = (|t_enter| + |t_exit|) /
    ///   length` is the conditioning.
    ///
    /// The total is `n + 5 + 3c + 16`. Every fixture here has `n <= 40` and
    /// `c <= 1.5` (`c = 1.5` for entry 5 mm and exit 25 mm of a 20 mm chord,
    /// the same pair shifted by the pose; `c = 1` for an origin inside the
    /// grid, where `t_enter = 0`), giving at most 65.5u.
    /// Two further terms are bounded by inspection of the call chain, not
    /// measured. A constant field is interpolated exactly, but the affine field
    /// adds the sample position (`midpoint_t` 3, `point_at` 2, `world_to_index`
    /// 2 roundings of coordinates up to 25 mm, at a slope of 0.005 cm^-1/mm,
    /// 12.5u of `tau`) and three lerp levels (9u). The quarter-turn pose adds
    /// `ORIENTED_FRAME_ROUNDINGS`, 10u. The largest total, 65.5u + 21.5u,
    /// stays below the 128u that 64 ulps of `EPSILON` allow; the 41u left is
    /// margin, not derived.
    const PROJECTION_ULPS: f64 = 64.0;

    /// Relative bound, in ulps of `EPSILON`, on the difference of two marches of
    /// one homogeneous chord at different steps.
    ///
    /// Both marches follow one ray over one grid, so they share the computed
    /// `length` and its slab and direction roundings; only the march
    /// roundings differ, `n + 4` u each (`PROJECTION_ULPS`: accumulation
    /// `n - 1`, product 1, `step_cm` 2, `step_mm` 2). The difference of two
    /// values is bounded by the sum of their relative errors. The coarse 5 mm
    /// step gives `n = 4` and the fine 0.1 mm step `n = 200`
    /// (`ceil(20 * recip(0.1))`, which is 200 because `recip(0.1)` rounds to
    /// exactly 10): `(4 + 4) + (200 + 4) = 212u`, or 106 ulps of `EPSILON`.
    const STEP_INVARIANCE_ULPS: f64 = 106.0;

    /// Asserts ray-marched optical depth in one scalar width.
    fn forward_projection_accumulates_uniform_optical_depth<
        T: ShippedScalar + helios_math::GeometryScalar,
    >() {
        // Both FloatElement and GeometryScalar define `from_f64`; name the one
        // that performs the literal conversion so the call is unambiguous.
        let cast = <T as helios_math::FloatElement>::from_f64;
        let zero = cast(0.0);
        let spacing = cast(2.0);
        let grid = VoxelGrid::<T>::axis_aligned(
            [11, 3, 3],
            [Length::from_unit::<Millimeter>(spacing); 3],
            Point3::new(zero, zero, zero),
        )
        .expect("valid axis-aligned grid");

        let mu = cast(0.06);
        let volume = Volume::from_shape_fn(grid, |_| mu);
        let ray = Ray::try_new(
            Point3::new(cast(-5.0), spacing, spacing),
            Vector3::new(cast(1.0), zero, zero),
        )
        .expect("non-degenerate ray direction");

        let tau = forward_project_ray(&volume, &ray, cast(0.5)).expect("ray hits the volume");

        // Uniform mu over a 2 cm traversal: tau = mu * 2.
        assert_relative_eq!(
            tau,
            mu * cast(2.0),
            epsilon = zero,
            max_relative = T::EPSILON * cast(PROJECTION_ULPS)
        );
    }

    /// Rows of the half-line oracle on the 20 mm grid: ray origin abscissa,
    /// direction sign, and the forward in-grid length `[max(t_enter, 0), t_exit]`
    /// in millimetres.
    const HALF_LINE_CASES: [(f64, f64, f64); 7] = [
        // Centre origin: the forward half spans the half-extent.
        (10.0, 1.0, 10.0),
        // Origin 0.25 mm inside the entry face: the slab entry is -0.25 mm and
        // must still clamp to the origin, so the path is 19.75 mm, not 20 mm.
        (0.25, 1.0, 19.75),
        // Off-centre origin integrates only toward the direction of travel.
        (4.0, 1.0, 16.0),
        (4.0, -1.0, 4.0),
        // Origin on the entry face: the whole extent.
        (0.0, 1.0, 20.0),
        (20.0, -1.0, 20.0),
        // Origin on the exit face: a zero-length forward interval.
        (20.0, 1.0, 0.0),
    ];

    /// Asserts the half-line contract of the projector in one scalar width.
    ///
    /// A `Ray` is the half-line `t >= 0`, so an origin inside the grid
    /// integrates `[0, t_exit]` and never the segment behind it. Uniform `mu`
    /// gives `tau = mu * length_mm / 10`. The bound is `PROJECTION_ULPS`: the
    /// sum has at most 40 midpoint terms at the 0.5 mm step and the interval
    /// endpoints carry a few ulps of slab arithmetic.
    fn inside_origin_integrates_only_the_forward_half_line<
        T: ShippedScalar + helios_math::GeometryScalar,
    >() {
        let cast = <T as helios_math::FloatElement>::from_f64;
        let zero = cast(0.0);
        let spacing = cast(2.0);
        let grid = VoxelGrid::<T>::axis_aligned(
            [11, 3, 3],
            [Length::from_unit::<Millimeter>(spacing); 3],
            Point3::new(zero, zero, zero),
        )
        .expect("valid axis-aligned grid");
        let mu = cast(0.06);
        let volume = Volume::from_shape_fn(grid, |_| mu);
        for (origin_x, direction_x, length_mm) in HALF_LINE_CASES {
            let ray = Ray::try_new(
                Point3::new(cast(origin_x), spacing, spacing),
                Vector3::new(cast(direction_x), zero, zero),
            )
            .expect("non-degenerate ray direction");
            let tau = forward_project_ray(&volume, &ray, cast(0.5)).expect("ray touches the grid");
            if length_mm == 0.0 {
                assert_eq!(tau, zero, "origin {origin_x}, direction {direction_x}");
            } else {
                assert_relative_eq!(
                    tau,
                    mu * cast(length_mm) * cast(0.1),
                    epsilon = zero,
                    max_relative = T::EPSILON * cast(PROJECTION_ULPS)
                );
            }
        }
    }

    #[test]
    fn inside_origin_integrates_only_the_forward_half_line_in_single_precision() {
        inside_origin_integrates_only_the_forward_half_line::<f32>();
    }

    #[test]
    fn inside_origin_integrates_only_the_forward_half_line_in_double_precision() {
        inside_origin_integrates_only_the_forward_half_line::<f64>();
    }

    #[test]
    fn oriented_inside_origin_integrates_only_the_forward_half_line() {
        // Local +x maps to world +y over [20, 40] mm; world y = 30 is the
        // local midpoint, so the forward half is 10 mm and tau = 0.06.
        let mu = Volume::from_shape_fn(oriented_grid(), |_| 0.06);
        let ray = Ray::try_new(Point3::new(9.0, 30.0, 32.0), Vector3::new(0.0, 1.0, 0.0))
            .expect("unit +y ray");
        let tau = forward_project_ray(&mu, &ray, 0.5).expect("hit");
        // 20 midpoint terms at the 0.5 mm step. In u: 19 (sum), 5 (step), 3
        // (exit endpoint; the clamped entry is exact 0), 16 (direction), 10
        // (pose): 53. The origin error does not cancel; it enters `t_exit`
        // alone as `|delta o| / 5` index, at most 31u (307u mm over spacing 2,
        // by inspection of the pose transform): 84u, below 128u of 64 ulps.
        assert_relative_eq!(
            tau,
            0.06,
            epsilon = 0.0,
            max_relative = f64::EPSILON * PROJECTION_ULPS
        );
    }

    #[test]
    fn grid_interval_clamps_entry_to_the_ray_origin() {
        let grid = axis_grid();
        let interval = |origin_x: f64, direction_x: f64| {
            let ray = Ray::try_new(
                Point3::new(origin_x, 2.0, 2.0),
                Vector3::new(direction_x, 0.0, 0.0),
            )
            .expect("unit x ray");
            ray_grid_interval(&grid, &ray)
        };
        // Outside origin: the slab entry is positive and passes through unchanged.
        assert_eq!(interval(-5.0, 1.0), Some((5.0, 25.0)));
        // Inside origin: entry is the origin itself.
        assert_eq!(interval(4.0, 1.0), Some((0.0, 16.0)));
        assert_eq!(interval(4.0, -1.0), Some((0.0, 4.0)));
        // Origin 0.25 mm inside the entry face: the entry is -0.25 mm and is
        // clamped, so a clamp that only fired below -1 mm would return it.
        assert_eq!(interval(0.25, 1.0), Some((0.0, 19.75)));
        // The grid lies wholly behind the origin.
        assert_eq!(interval(30.0, 1.0), None);
    }

    #[test]
    fn forward_projection_accumulates_uniform_optical_depth_in_single_precision() {
        forward_projection_accumulates_uniform_optical_depth::<f32>();
    }

    #[test]
    fn forward_projection_accumulates_uniform_optical_depth_in_double_precision() {
        forward_projection_accumulates_uniform_optical_depth::<f64>();
    }
}
