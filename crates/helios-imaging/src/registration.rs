//! IGRT rigid setup correction: integer-voxel translation registration.
//!
//! Aligns a daily image (e.g. an MVCT reconstruction) to a planning reference by
//! finding the whole-voxel displacement that minimizes the mean squared intensity
//! difference over their overlap — the setup-error / couch-shift estimate that
//! image-guided radiation therapy applies before delivery.
//!
//! The exhaustive search is `ritk-registration`'s
//! [`classical::translation`](ritk_registration::classical::translation) kernel:
//! two borrowed flat buffers, a zero-sized metric policy resolved statically, and
//! no allocation. Helios supplies the [`Volume`] views and the displacement sign
//! convention. It checks grid equality before scoring because the kernel
//! receives a single shape and cannot see either volume's physical pose.
//! Sub-voxel interpolation, rotation, and deformable registration (mutual
//! information, also `ritk`) extend it; the whole-voxel search here is the
//! deterministic, analytically verifiable base case (recovering a known applied
//! shift exactly).

use core::any::TypeId;
use helios_domain::Volume;
use helios_math::{FloatElement, GeometryScalar};
use ritk_registration::classical::translation::{
    self, MeanSquaredDifference, NormalizedCrossCorrelation,
};

/// Failure to register two Helios volumes on a common voxel grid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistrationError {
    /// The volumes have different dimensions, spacing, origin or orientation.
    GridMismatch,
    /// The shared RITK search rejected the input or found no defined score.
    Kernel(TranslationRegistrationError),
}

impl std::fmt::Display for RegistrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::GridMismatch => f.write_str(
                "translation requires identical grid dimensions, spacing, origin and orientation",
            ),
            Self::Kernel(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for RegistrationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::GridMismatch => None,
            Self::Kernel(error) => Some(error),
        }
    }
}

fn search<T, M>(
    fixed: &Volume<T>,
    moving: &Volume<T>,
    max_shift: [usize; 3],
) -> Result<[isize; 3], RegistrationError>
where
    T: GeometryScalar,
    M: translation::TranslationMetric<f32> + translation::TranslationMetric<f64>,
{
    if fixed.grid() != moving.grid() {
        return Err(RegistrationError::GridMismatch);
    }
    let dims = fixed.grid().dims();
    // Bridge eunomia 0.14 GeometryScalar to ritk-registration 0.61 (eunomia 0.13)
    // until ritk-registration publishes on eunomia 0.14.1.
    if TypeId::of::<T>() == TypeId::of::<f32>() {
        let f: Vec<f32> = fixed
            .as_slice()
            .iter()
            .copied()
            .map(<T as FloatElement>::to_f32)
            .collect();
        let m: Vec<f32> = moving
            .as_slice()
            .iter()
            .copied()
            .map(<T as FloatElement>::to_f32)
            .collect();
        return translation::register_translation::<f32, M>(&f, &m, dims, max_shift)
            .map_err(RegistrationError::Kernel);
    }
    let f: Vec<f64> = fixed
        .as_slice()
        .iter()
        .copied()
        .map(<T as eunomia::NumericElement>::to_f64)
        .collect();
    let m: Vec<f64> = moving
        .as_slice()
        .iter()
        .copied()
        .map(<T as eunomia::NumericElement>::to_f64)
        .collect();
    translation::register_translation::<f64, M>(&f, &m, dims, max_shift)
        .map_err(RegistrationError::Kernel)
}

/// Why the RITK translation search produced no displacement.
///
/// Re-exported from `ritk-registration`, which owns the search and the checks
/// that precede it: a shape that does not match the buffers, a search radius that
/// is not representable as a signed offset, a non-finite voxel, or a search in
/// which every candidate had an undefined metric.
pub use ritk_registration::classical::translation::TranslationRegistrationError;

/// Estimate the integer-voxel displacement `s` of `moving` relative to `fixed`.
///
/// Returns the `s ∈ [−max_shift, max_shift]` (per axis) minimizing the mean
/// squared difference `mean_v (moving(v) − fixed(v − s))²` over the voxels where
/// both samples exist. For a `moving` image that is `fixed` translated by `s`,
/// the minimum (zero) is at exactly that `s` — so `s` is the setup displacement to
/// correct. `fixed` and `moving` must share a grid.
///
/// # Errors
///
/// [`RegistrationError::GridMismatch`] if dimensions, spacing, origin or
/// orientation differ. Grid equality is exact. Resample to a common grid
/// before calling if necessary. [`RegistrationError::Kernel`] wraps
/// [`TranslationRegistrationError::SearchRadiusOverflow`] when a radius exceeds
/// `isize::MAX`, [`TranslationRegistrationError::NonFiniteInput`] when either
/// volume holds a NaN or infinite voxel — every candidate cost is then undefined,
/// so the volume is reported rather than silently scored — and
/// [`TranslationRegistrationError::UndefinedMetric`] when no candidate had a
/// non-empty overlap.
///
/// The mean-over-overlap SSD assumes **textured** images (real CT/MVCT), where any
/// misalignment leaves residual structure; on a near-flat image a large shift that
/// slides all features out of the overlap can tie the true minimum. Use
/// [`register_translation_ncc`] for that case.
///
/// Cost: `∏(2·max_shift + 1)` candidate shifts × overlap voxels (exhaustive); a
/// coarse-to-fine search and `ritk` mutual-information registration scale it up.
pub fn register_translation<T: GeometryScalar>(
    fixed: &Volume<T>,
    moving: &Volume<T>,
    max_shift: [usize; 3],
) -> Result<[isize; 3], RegistrationError> {
    search::<T, MeanSquaredDifference>(fixed, moving, max_shift)
}

/// Normalized-cross-correlation (NCC) variant of [`register_translation`],
/// **robust on low-texture images**.
///
/// Returns the integer-voxel displacement `s ∈ [−max_shift, max_shift]` maximizing
/// the NCC over the overlap:
/// `NCC(s) = Σ(m−m̄)(f−f̄) / (N·σ_m·σ_f)`, `m = moving(v)`, `f = fixed(v − s)`.
/// Because NCC measures *correlation* (invariant to intensity offset/scale), a
/// shift that slides all structure out of the overlap leaves a near-constant
/// (zero-variance) region — which the metric rejects rather than scoring as a
/// perfect match, curing the SSD false-minimum on near-flat images (the H-044
/// limitation). Candidates whose variance product is not positive are skipped; if
/// no shift yields a valid correlation the search reports
/// [`TranslationRegistrationError::UndefinedMetric`].
///
/// # Errors
///
/// As [`register_translation`], except that an all-zero-variance search reaches
/// [`TranslationRegistrationError::UndefinedMetric`] rather than returning a
/// displacement.
pub fn register_translation_ncc<T: GeometryScalar>(
    fixed: &Volume<T>,
    moving: &Volume<T>,
    max_shift: [usize; 3],
) -> Result<[isize; 3], RegistrationError> {
    search::<T, NormalizedCrossCorrelation>(fixed, moving, max_shift)
}

#[cfg(test)]
mod tests {
    #![expect(
        clippy::unwrap_used,
        reason = "ratchet HELIOS-UNWRAP-1: pre-existing debt"
    )]
    use super::*;
    use aequitas::systems::si::{quantities::Length, units::Millimeter};
    use helios_domain::VoxelGrid;
    use helios_math::Point3;
    use helios_math::ShippedScalar;

    // A textured phantom: a paraboloid bowl centred at `(cx, cy)`. Every voxel
    // carries distinct signal (like a real image), so `moving = fixed` translated
    // by `s` has a unique SSD minimum at exactly `s` — no flat region to slide a
    // feature out of. Two independent quadratic terms → two independent linear
    // constraints → a unique two-axis minimum.
    fn bowl(cx: f64, cy: f64) -> Volume<f64> {
        let grid = VoxelGrid::axis_aligned(
            [9, 9, 1],
            [Length::from_unit::<Millimeter>(2.0); 3],
            Point3::new(0.0, 0.0, 0.0),
        )
        .unwrap();
        Volume::from_shape_fn(grid, move |idx| {
            let (di, dj) = (idx[0] as f64 - cx, idx[1] as f64 - cy);
            di * di + dj * dj
        })
    }

    #[test]
    fn recovers_a_known_applied_shift() {
        // moving bowl centred at (4,4), fixed at (2,5) → displacement (2,−1,0).
        let fixed = bowl(2.0, 5.0);
        let moving = bowl(4.0, 4.0);
        assert_eq!(
            register_translation(&fixed, &moving, [3, 3, 0]),
            Ok([2, -1, 0])
        );
    }

    #[test]
    fn identical_images_register_to_zero() {
        let fixed = bowl(4.0, 4.0);
        assert_eq!(
            register_translation(&fixed, &fixed, [2, 2, 0]),
            Ok([0, 0, 0])
        );
    }

    #[test]
    fn recovers_a_negative_shift() {
        // moving centred at (3,4), fixed at (6,6) → displacement (−3,−2,0).
        let fixed = bowl(6.0, 6.0);
        let moving = bowl(3.0, 4.0);
        assert_eq!(
            register_translation(&fixed, &moving, [3, 3, 0]),
            Ok([-3, -2, 0])
        );
    }

    /// Asserts sum-of-squares translation recovery in one scalar width.
    ///
    /// The result is an integer voxel offset, so this assertion is exact and
    /// carries no tolerance: any bound would be meaningless on a discrete search
    /// result, and an off-by-one would be a defect rather than a rounding effect.
    fn translation_registration_recovers_a_known_shift<T>()
    where
        T: ShippedScalar + helios_math::GeometryScalar,
    {
        let cast = <T as helios_math::FloatElement>::from_f64;
        let zero = cast(0.0);
        let spacing = cast(2.0);
        let grid = VoxelGrid::<T>::axis_aligned(
            [9, 9, 1],
            [Length::from_unit::<Millimeter>(spacing); 3],
            Point3::new(zero, zero, zero),
        )
        .expect("valid axis-aligned grid");

        // Quadratic bowl centred at (cx, cy): its minimum locates the shift.
        let bowl = |cx: f64, cy: f64| {
            Volume::from_shape_fn(grid, move |idx| {
                let di = cast(idx[0] as f64 - cx);
                let dj = cast(idx[1] as f64 - cy);
                di * di + dj * dj
            })
        };

        assert_eq!(
            register_translation(&bowl(3.0, 3.0), &bowl(5.0, 2.0), [3, 3, 0]),
            Ok([2, -1, 0])
        );
    }

    #[test]
    fn translation_registration_recovers_a_known_shift_in_single_precision() {
        translation_registration_recovers_a_known_shift::<f32>();
    }

    #[test]
    fn translation_registration_recovers_a_known_shift_in_double_precision() {
        translation_registration_recovers_a_known_shift::<f64>();
    }

    // Low-texture phantom: flat background 1.0 with a single bright voxel at
    // `spike` — the SSD-over-overlap case where a large shift can slide the feature
    // out of overlap and tie the true minimum (H-044 note).
    fn spike(sx: usize, sy: usize) -> Volume<f64> {
        let grid = VoxelGrid::axis_aligned(
            [9, 9, 1],
            [Length::from_unit::<Millimeter>(2.0); 3],
            Point3::new(0.0, 0.0, 0.0),
        )
        .unwrap();
        Volume::from_shape_fn(grid, move |idx| {
            if idx[0] == sx && idx[1] == sy {
                10.0
            } else {
                1.0
            }
        })
    }

    #[test]
    fn ncc_recovers_shift_on_a_low_texture_image() {
        // moving spike at (4,2), fixed at (2,3) → displacement (2,−1,0). NCC rejects
        // the flat-overlap shifts that make plain SSD ambiguous here.
        let fixed = spike(2, 3);
        let moving = spike(4, 2);
        assert_eq!(
            register_translation_ncc(&fixed, &moving, [3, 3, 0]),
            Ok([2, -1, 0])
        );
    }

    #[test]
    fn ncc_recovers_shift_on_a_textured_image_and_zero_for_identical() {
        assert_eq!(
            register_translation_ncc(&bowl(2.0, 5.0), &bowl(4.0, 4.0), [3, 3, 0]),
            Ok([2, -1, 0])
        );
        assert_eq!(
            register_translation_ncc(&bowl(4.0, 4.0), &bowl(4.0, 4.0), [2, 2, 0]),
            Ok([0, 0, 0])
        );
    }

    /// Asserts normalized cross-correlation translation recovery in one width.
    ///
    /// Exact for the same reason as the sum-of-squares case: the search returns an
    /// integer voxel offset.
    fn ncc_registration_recovers_a_known_shift<T>()
    where
        T: ShippedScalar + helios_math::GeometryScalar,
    {
        let cast = <T as helios_math::FloatElement>::from_f64;
        let zero = cast(0.0);
        let spacing = cast(2.0);
        let grid = VoxelGrid::<T>::axis_aligned(
            [9, 9, 1],
            [Length::from_unit::<Millimeter>(spacing); 3],
            Point3::new(zero, zero, zero),
        )
        .expect("valid axis-aligned grid");

        // Single bright voxel on a unit background; correlation peaks on the shift.
        let spike = |sx: usize, sy: usize| {
            Volume::from_shape_fn(grid, move |idx| {
                if idx[0] == sx && idx[1] == sy {
                    cast(10.0)
                } else {
                    cast(1.0)
                }
            })
        };

        assert_eq!(
            register_translation_ncc(&spike(3, 3), &spike(5, 2), [3, 3, 0]),
            Ok([2, -1, 0])
        );
    }

    #[test]
    fn ncc_registration_recovers_a_known_shift_in_single_precision() {
        ncc_registration_recovers_a_known_shift::<f32>();
    }

    #[test]
    fn ncc_registration_recovers_a_known_shift_in_double_precision() {
        ncc_registration_recovers_a_known_shift::<f64>();
    }

    #[test]
    fn both_metrics_reject_incompatible_grids_before_scoring() {
        use helios_math::{UnitQuaternion, Vector3};

        let fixed = bowl(4.0, 4.0);
        let dims = [9, 9, 1];
        let spacing = [Length::from_unit::<Millimeter>(2.0); 3];
        let origin = Point3::new(0.0, 0.0, 0.0);
        let shifted = Point3::new(0.0, 0.0, 1.0);
        let mut anisotropic = spacing;
        anisotropic[1] = Length::from_unit::<Millimeter>(3.0);
        let rotated = UnitQuaternion::try_from_rotation_columns(
            Vector3::new(0.0, 1.0, 0.0),
            Vector3::new(-1.0, 0.0, 0.0),
            Vector3::new(0.0, 0.0, 1.0),
            f64::EPSILON * 32.0,
        )
        .expect("quarter turn");
        let oriented = VoxelGrid::oriented(dims, spacing, origin, rotated).expect("rotated grid");
        for grid in [
            VoxelGrid::axis_aligned([5, 5, 1], spacing, origin),
            VoxelGrid::axis_aligned([27, 3, 1], spacing, origin),
            VoxelGrid::axis_aligned(dims, anisotropic, origin),
            VoxelGrid::axis_aligned(dims, spacing, shifted),
            Ok(oriented),
        ] {
            // A kernel call would report either a shape error or non-finite input.
            let moving = Volume::from_shape_fn(grid.expect("valid grid"), |_| f64::NAN);
            let mismatch = Err(RegistrationError::GridMismatch);
            assert_eq!(register_translation(&fixed, &moving, [1, 1, 0]), mismatch);
            assert_eq!(
                register_translation_ncc(&fixed, &moving, [1, 1, 0]),
                mismatch
            );
        }

        // A shared rotated pose is valid. The shift remains in index coordinates.
        let a = Volume::from_shape_fn(oriented, |i| if i == [4, 4, 0] { 2.0 } else { 1.0 });
        let b = Volume::from_shape_fn(oriented, |i| if i == [5, 4, 0] { 2.0 } else { 1.0 });
        assert_eq!(register_translation(&a, &b, [1, 0, 0]), Ok([1, 0, 0]));
        assert_eq!(register_translation_ncc(&a, &b, [1, 0, 0]), Ok([1, 0, 0]));
    }

    #[test]
    fn a_non_finite_voxel_is_reported_rather_than_scored() {
        let grid = VoxelGrid::axis_aligned(
            [9, 9, 1],
            [Length::from_unit::<Millimeter>(2.0); 3],
            Point3::new(0.0, 0.0, 0.0),
        )
        .unwrap();
        // Flat index of voxel (3, 0, 0) in the (i·ny + j)·nz + k layout.
        let invalid = |buffer| {
            RegistrationError::Kernel(TranslationRegistrationError::NonFiniteInput {
                buffer,
                index: 27,
            })
        };
        let poisoned =
            Volume::from_shape_fn(grid, |idx| if idx == [3, 0, 0] { f64::NAN } else { 1.0 });
        assert_eq!(
            register_translation(&poisoned, &poisoned, [1, 1, 0]),
            Err(invalid("fixed"))
        );
        // The moving buffer is checked too, and the label says which one failed.
        let clean = bowl(4.0, 4.0);
        assert_eq!(
            register_translation(&clean, &poisoned, [1, 1, 0]),
            Err(invalid("moving"))
        );
    }

    #[test]
    fn ncc_over_a_constant_volume_has_no_defined_metric() {
        let grid = VoxelGrid::axis_aligned(
            [4, 4, 1],
            [Length::from_unit::<Millimeter>(2.0); 3],
            Point3::new(0.0, 0.0, 0.0),
        )
        .unwrap();
        let flat = Volume::from_shape_fn(grid, |_| 1.0);
        let error = TranslationRegistrationError::UndefinedMetric;
        assert_eq!(
            register_translation_ncc(&flat, &flat, [1, 1, 0]),
            Err(RegistrationError::Kernel(error))
        );
    }
}
