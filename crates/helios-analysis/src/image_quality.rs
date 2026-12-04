//! MVCT image-quality metrics: reconstruction accuracy, noise, and contrast.
//!
//! Quantitative instruments for the imaging validation gate. Raw MVCT
//! reconstruction accuracy and noise use scalar intensity metrics
//! ([`volume_rmse`], [`volume_relative_l2_error`], [`roi_statistics`]); dose
//! callers use the typed [`dose_volume_rmse`] and [`dose_roi_statistics`]
//! surfaces. Contrast and contrast-to-noise remain dimensionless
//! ([`michelson_contrast`], [`contrast_to_noise_ratio`]). All are generic over
//! the [`Scalar`] seam.

use aequitas::systems::si::quantities::AbsorbedDose;
use helios_domain::Volume;
use helios_math::{NumericElement, Scalar};
use helios_quantities::HeliosError;

/// Mean and (population) standard deviation of a region of interest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoiStats<T: Scalar> {
    /// Mean intensity over the ROI (the signal level).
    pub mean: T,
    /// Population standard deviation over the ROI (the noise level).
    pub std: T,
}

/// Mean and population standard deviation of a dose-valued region of interest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoseRoiStats<T: Scalar> {
    /// Mean absorbed dose over the ROI.
    pub mean: AbsorbedDose<T>,
    /// Population standard deviation of absorbed dose over the ROI.
    pub std: AbsorbedDose<T>,
}

/// Mean and population standard deviation over the half-open index box
/// `[min, max)` (inclusive `min`, exclusive `max`) of `volume`.
///
/// The standard deviation over a *uniform* region is the MVCT noise metric (a
/// noiseless region yields `std = 0`). An empty box returns zero statistics.
#[must_use]
fn roi_statistics_values<T: Scalar>(
    volume: &Volume<T>,
    min: [usize; 3],
    max: [usize; 3],
) -> (T, T) {
    let zero = <T as NumericElement>::ZERO;
    let values = roi_values(volume, min, max);
    let (sum, count, lower, upper) = values.clone().fold(
        (zero, 0usize, T::infinity(), -T::infinity()),
        |(sum, n, lower, upper), value| {
            (
                sum + value,
                n + 1,
                lower.min_scalar(value),
                upper.max_scalar(value),
            )
        },
    );
    if count == 0 {
        return (zero, zero);
    }
    // The count conversion rounds once in T through the numeric SSOT.
    let count = T::from_count(count);
    // Keep the existing public mean calculation. The variance needs a more
    // accurate center: a drifting raw sum can place that mean many ULPs away
    // from a narrow sample, making a corrected moment subtraction cancel too.
    let mean = sum * count.recip();
    let half = T::from_f64(0.5);
    let span = upper - lower;
    let wide = !span.is_finite();
    // For finite bounds, the midpoint keeps every translated value bounded. If the span
    // overflows, halve before subtraction; the scaled span then fits. Halving is exact for
    // |x| >= 2 MIN_POSITIVE; below that it rounds to even whenever the lowest significand bit
    // is set, giving zero, a subnormal, or MIN_POSITIVE.
    let anchor = if wide {
        lower * half + upper * half
    } else {
        lower + span * half
    };
    let translated = |value: T| {
        if wide {
            value * half - anchor * half
        } else {
            value - anchor
        }
    };
    let scale = translated(lower).abs().max_scalar(translated(upper).abs());
    if scale == zero {
        // The NaN-ignoring range fold misses a NaN sample; the sum does not.
        return (mean, if mean.is_nan() { mean } else { zero });
    }
    // Normalize before averaging: dividing subnormal translated values by n
    // first can erase every contribution, even when their standard deviation
    // is representable. The endpoint scale bounds normalized values by one.
    let normalized = |value: T| translated(value) / scale;
    let offset = compensated_sum(values.clone().map(|value| normalized(value) / count));
    // E[(x-c)^2] = variance + (c-true_mean)^2: center error enters
    // quadratically instead of cancelling the variance. With a compensated
    // center, the residual norm needs no subtractive correction. The exact
    // normalized residuals are bounded by two, far from scalar overflow.
    // sigma = scale * sqrt(sum((normalized(x) - offset)^2) / n).
    let squares = compensated_sum(values.map(|value| {
        let residual = normalized(value) - offset;
        residual * residual
    }));
    let standard_deviation = scale * (squares / count).sqrt();
    (
        mean,
        if wide {
            standard_deviation / half
        } else {
            standard_deviation
        },
    )
}

/// Kahan accumulation in the caller's precision, with no widened accumulator.
fn compensated_sum<T: Scalar>(values: impl Iterator<Item = T>) -> T {
    let zero = <T as NumericElement>::ZERO;
    let (mut sum, mut correction) = (zero, zero);
    for value in values {
        let adjusted = value - correction;
        let next = sum + adjusted;
        correction = (next - sum) - adjusted;
        sum = next;
    }
    sum
}

/// Iterate the included values by copy in the established i/j/k traversal order.
fn roi_values<T: Scalar>(
    volume: &Volume<T>,
    min: [usize; 3],
    max: [usize; 3],
) -> impl Iterator<Item = T> + Clone + '_ {
    // Out-of-grid cells were skipped by `get`; clip the ranges so they are
    // not traversed in any pass. Reversed/empty ranges remain empty.
    let dims = volume.grid().dims();
    let end = std::array::from_fn::<_, 3, _>(|axis| max[axis].min(dims[axis]));
    (min[0]..end[0]).flat_map(move |i| {
        (min[1]..end[1])
            .flat_map(move |j| (min[2]..end[2]).filter_map(move |k| volume.get(i, j, k)))
    })
}

/// Mean and population standard deviation over the half-open index box
/// `[min, max)` of a raw MVCT intensity volume.
///
/// This is the intensity-semantic API. Dose-valued callers must use
/// [`dose_roi_statistics`] so the physical result retains its Aequitas
/// `AbsorbedDose` dimension.
///
/// For finite samples with no subnormal intermediate, the standard deviation
/// does not degrade under a common offset: with `u = T::EPSILON / 2`, `gamma_2
/// = 2u / (1 - 2u)` and `kappa = sqrt(1 + (m / std)^2)`, where `m` is the mean
/// minus the anchor (the range midpoint up to rounding), its relative error is
/// at most `gamma_2 * kappa + 5u`, up to `O(n u^2 + u^2 kappa^2)`. A NaN or
/// infinite sample makes it NaN (the range ignores NaN, so equal finite samples
/// return zero only if the sum is not NaN); the mean follows IEEE-754 addition.
///
/// The neglected term `n u^2` is of order `n u` relative to the `u` that the
/// bound states, so the bound is stated for `n u <= 2^-4`: at most `2^20` samples in `f32`
/// (`u = 2^-24`) and `2^49` in `f64` (`u = 2^-53`). Beyond that count the
/// bound claims nothing about the neglected term; the count itself converts
/// exactly up to `2^24` samples in `f32` and `2^53` in `f64`.
#[must_use]
pub fn roi_statistics<T: Scalar>(
    volume: &Volume<T>,
    min: [usize; 3],
    max: [usize; 3],
) -> RoiStats<T> {
    let (mean, std) = roi_statistics_values(volume, min, max);
    RoiStats { mean, std }
}

/// Mean and population standard deviation over a dose-valued region of
/// interest.
///
/// The dense volume remains scalar storage; this boundary attaches the
/// `AbsorbedDose` semantic to the returned physical statistics.
/// Accuracy and non-finite handling are those of [`roi_statistics`].
#[must_use]
pub fn dose_roi_statistics<T: Scalar>(
    volume: &Volume<T>,
    min: [usize; 3],
    max: [usize; 3],
) -> DoseRoiStats<T> {
    let (mean, std) = roi_statistics_values(volume, min, max);
    DoseRoiStats {
        mean: AbsorbedDose::from_base(mean),
        std: AbsorbedDose::from_base(std),
    }
}

/// Michelson contrast `(a − b) / (a + b)` between two intensity levels.
///
/// Defined for non-negative intensities not both zero (`a + b > 0`).
#[must_use]
pub fn michelson_contrast<T: Scalar>(a: T, b: T) -> T {
    (a - b) * (a + b).recip()
}

/// Contrast-to-noise ratio `|signal − background| / noise_std`.
///
/// The noise-normalized detectability of a feature against its background; the
/// standard MVCT low-contrast metric. `noise_std` must be positive.
#[must_use]
pub fn contrast_to_noise_ratio<T: Scalar>(signal_mean: T, background_mean: T, noise_std: T) -> T {
    (signal_mean - background_mean).abs() * noise_std.recip()
}

/// Accumulate `(Σ(a−b)², Σb², n)` over two equally-shaped volumes.
fn error_accumulate<T: Scalar>(a: &Volume<T>, b: &Volume<T>) -> Result<(T, T, usize), HeliosError> {
    let da = a.grid().dims();
    let db = b.grid().dims();
    if da != db {
        return Err(HeliosError::InvalidDomainValue {
            field: "image_quality::volume error",
            value: (db[0] * db[1] * db[2]) as f64,
            reason: "the two volumes must have identical grid dimensions",
        });
    }
    let zero = <T as NumericElement>::ZERO;
    let (mut sq_diff, mut sq_ref) = (zero, zero);
    for i in 0..da[0] {
        for j in 0..da[1] {
            for k in 0..da[2] {
                let va = a.get(i, j, k).expect("index within grid");
                let vb = b.get(i, j, k).expect("index within grid");
                let d = va - vb;
                sq_diff += d * d;
                sq_ref += vb * vb;
            }
        }
    }
    Ok((sq_diff, sq_ref, da[0] * da[1] * da[2]))
}

fn volume_rmse_value<T: Scalar>(recon: &Volume<T>, truth: &Volume<T>) -> Result<T, HeliosError> {
    let (sq_diff, _sq_ref, n) = error_accumulate(recon, truth)?;
    Ok((sq_diff * T::from_f64(n as f64).recip()).sqrt())
}

/// Root-mean-square error between raw MVCT intensity volumes.
///
/// Use [`dose_volume_rmse`] when the volumes represent absorbed dose.
///
/// # Errors
/// [`HeliosError::InvalidDomainValue`] if the grid dimensions differ.
pub fn volume_rmse<T: Scalar>(recon: &Volume<T>, truth: &Volume<T>) -> Result<T, HeliosError> {
    volume_rmse_value(recon, truth)
}

/// Root-mean-square error between dose volumes as an Aequitas quantity.
///
/// The dense input volumes retain scalar storage; the result carries the
/// dose dimension required by a dose-specific image-quality contract.
///
/// # Errors
/// [`HeliosError::InvalidDomainValue`] if the grid dimensions differ.
pub fn dose_volume_rmse<T: Scalar>(
    recon: &Volume<T>,
    truth: &Volume<T>,
) -> Result<AbsorbedDose<T>, HeliosError> {
    volume_rmse_value(recon, truth).map(AbsorbedDose::from_base)
}

/// Relative L2 error `‖recon − truth‖₂ / ‖truth‖₂` (identical grids). `0` for an
/// exact reconstruction; `1` when `recon` is uniformly zero against a non-zero
/// truth.
///
/// # Errors
/// [`HeliosError::InvalidDomainValue`] if the grid dimensions differ or `truth`
/// has zero norm (relative error undefined).
pub fn volume_relative_l2_error<T: Scalar>(
    recon: &Volume<T>,
    truth: &Volume<T>,
) -> Result<T, HeliosError> {
    let (sq_diff, sq_ref, _n) = error_accumulate(recon, truth)?;
    if sq_ref <= <T as NumericElement>::ZERO {
        return Err(HeliosError::InvalidDomainValue {
            field: "image_quality::volume_relative_l2_error",
            value: 0.0,
            reason: "truth has zero L2 norm; relative error is undefined",
        });
    }
    Ok((sq_diff * sq_ref.recip()).sqrt())
}

#[cfg(test)]
mod tests {
    #![expect(
        clippy::unwrap_used,
        reason = "ratchet HELIOS-UNWRAP-1: pre-existing debt"
    )]
    use super::*;
    use aequitas::systems::si::{
        quantities::Length,
        units::{Gray, Millimeter},
    };
    use eunomia::assert_relative_eq;
    use helios_domain::VoxelGrid;
    use helios_math::Point3;
    use helios_math::ShippedScalar;

    fn grid(dims: [usize; 3]) -> VoxelGrid<f64> {
        VoxelGrid::axis_aligned(
            dims,
            [Length::from_unit::<Millimeter>(1.0); 3],
            Point3::new(0.0, 0.0, 0.0),
        )
        .expect("grid")
    }

    #[test]
    fn roi_statistics_of_uniform_region_has_zero_noise() {
        let vol = Volume::from_shape_fn(grid([3, 3, 3]), |_| 7.0);
        let s = roi_statistics(&vol, [0, 0, 0], [3, 3, 3]);
        assert_relative_eq!(s.mean, 7.0, epsilon = 1e-14);
        assert_relative_eq!(s.std, 0.0, epsilon = 1e-14);
    }

    #[test]
    fn roi_statistics_matches_hand_computed_mean_and_std() {
        // Two voxels [2, 4]: mean 3, population var ((2−3)²+(4−3)²)/2 = 1, std 1.
        let vol = Volume::from_shape_vec(grid([1, 1, 2]), vec![2.0, 4.0]).unwrap();
        let s = roi_statistics(&vol, [0, 0, 0], [1, 1, 2]);
        assert_relative_eq!(s.mean, 3.0, epsilon = 1e-14);
        assert_relative_eq!(s.std, 1.0, epsilon = 1e-14);
    }

    #[test]
    fn dose_roi_statistics_preserve_absorbed_dose_semantics() {
        let vol = Volume::from_shape_vec(grid([1, 1, 2]), vec![2.0, 4.0]).unwrap();
        let stats = dose_roi_statistics(&vol, [0, 0, 0], [1, 1, 2]);

        assert_relative_eq!(stats.mean.in_unit::<Gray>(), 3.0, epsilon = 1e-14);
        assert_relative_eq!(stats.std.in_unit::<Gray>(), 1.0, epsilon = 1e-14);
    }

    #[test]
    fn michelson_contrast_is_the_normalized_difference() {
        assert_relative_eq!(michelson_contrast(3.0, 1.0), 0.5, epsilon = 1e-15);
        assert_relative_eq!(michelson_contrast(5.0, 5.0), 0.0, epsilon = 1e-15);
    }

    #[test]
    fn cnr_is_absolute_contrast_over_noise() {
        // |10 − 4| / 2 = 3; symmetric in the two levels.
        assert_relative_eq!(
            contrast_to_noise_ratio(10.0, 4.0, 2.0),
            3.0,
            epsilon = 1e-15
        );
        assert_relative_eq!(
            contrast_to_noise_ratio(4.0, 10.0, 2.0),
            3.0,
            epsilon = 1e-15
        );
    }

    #[test]
    fn rmse_is_zero_for_identical_and_equals_constant_offset() {
        let truth = Volume::from_shape_fn(grid([2, 2, 2]), |idx| idx[0] as f64 + idx[1] as f64);
        assert_relative_eq!(volume_rmse(&truth, &truth).unwrap(), 0.0, epsilon = 1e-15);
        // Uniform +0.5 offset → RMSE = 0.5.
        let shifted =
            Volume::from_shape_fn(grid([2, 2, 2]), |idx| idx[0] as f64 + idx[1] as f64 + 0.5);
        assert_relative_eq!(volume_rmse(&shifted, &truth).unwrap(), 0.5, epsilon = 1e-14);
    }

    #[test]
    fn dose_volume_rmse_preserves_absorbed_dose_semantics() {
        let truth = Volume::from_shape_fn(grid([2, 2, 2]), |_| 2.0);
        let recon = Volume::from_shape_fn(grid([2, 2, 2]), |_| 2.5);
        let rmse = dose_volume_rmse(&recon, &truth).unwrap();

        assert_relative_eq!(rmse.in_unit::<Gray>(), 0.5, epsilon = 1e-14);
    }

    #[test]
    fn relative_l2_error_matches_closed_form() {
        // truth ≡ 2, recon ≡ 2.5 over N voxels: ‖diff‖ = 0.5√N, ‖truth‖ = 2√N →
        // ratio = 0.25.
        let truth = Volume::from_shape_fn(grid([2, 2, 2]), |_| 2.0);
        let recon = Volume::from_shape_fn(grid([2, 2, 2]), |_| 2.5);
        assert_relative_eq!(
            volume_relative_l2_error(&recon, &truth).unwrap(),
            0.25,
            epsilon = 1e-14
        );
        assert_relative_eq!(
            volume_relative_l2_error(&truth, &truth).unwrap(),
            0.0,
            epsilon = 1e-15
        );
    }

    #[test]
    fn mismatched_grids_and_zero_truth_norm_error() {
        let a = Volume::from_shape_fn(grid([2, 2, 2]), |_| 1.0);
        let b = Volume::from_shape_fn(grid([2, 2, 3]), |_| 1.0);
        assert!(volume_rmse(&a, &b).is_err());
        let zero_truth = Volume::from_shape_fn(grid([2, 2, 2]), |_| 0.0);
        assert!(volume_relative_l2_error(&a, &zero_truth).is_err());
    }

    /// The standard deviation of `{2, 4}` is exactly 1, reached through a mean,
    /// two squared deviations, a division, and a square root -- a handful of
    /// roundings. Michelson contrast of `(3, 1)` is one subtraction over one
    /// addition. Sixteen ulps of `T` bounds either chain.
    const METRIC_ULPS: f64 = 16.0;

    /// Asserts the ROI metrics in one scalar width.
    fn roi_metrics_match_closed_form<T: ShippedScalar>() {
        let zero = T::from_f64(0.0);
        let unit = T::from_f64(1.0);
        let grid = VoxelGrid::<T>::axis_aligned(
            [1, 1, 2],
            [Length::from_unit::<Millimeter>(unit); 3],
            Point3::new(zero, zero, zero),
        )
        .expect("valid axis-aligned grid");
        let volume = Volume::from_shape_vec(grid, vec![T::from_f64(2.0), T::from_f64(4.0)])
            .expect("two values for a two-voxel grid");
        let tolerance = T::EPSILON * T::from_f64(METRIC_ULPS);

        // std({2, 4}) = 1 exactly.
        let stats = roi_statistics(&volume, [0, 0, 0], [1, 1, 2]);
        assert_relative_eq!(stats.std, unit, max_relative = tolerance);

        // (3 - 1) / (3 + 1) = 0.5 exactly.
        assert_relative_eq!(
            michelson_contrast(T::from_f64(3.0), unit),
            T::from_f64(0.5),
            max_relative = tolerance
        );

        // A volume against itself has no error at all, so this one is exact and a
        // relative bound cannot express nearness to zero.
        let dose_rmse = dose_volume_rmse(&volume, &volume).expect("matching grids");
        assert_relative_eq!(dose_rmse.into_base(), zero, epsilon = tolerance);
    }

    #[test]
    fn roi_metrics_match_closed_form_in_single_precision() {
        roi_metrics_match_closed_form::<f32>();
    }

    #[test]
    fn roi_metrics_match_closed_form_in_double_precision() {
        roi_metrics_match_closed_form::<f64>();
    }
}
