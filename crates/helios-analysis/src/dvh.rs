//! Cumulative dose-volume histogram (DVH).

use std::ops::Range;

use aequitas::systems::si::quantities::{AbsorbedDose, Dimensionless};
use asclepius::{
    response::radiation::{
        GeneralizedEquivalentUniformDose, LogisticControlProbability, LymanComplicationProbability,
    },
    BiologicalResponse, Gamma50, LymanSlope, ResponseError, VolumeEffect,
};
use eunomia::convert::IntegerTarget;
use helios_domain::Volume;
use helios_math::{FloatElement, NumericElement, Scalar};

/// A cumulative dose-volume histogram built from a dose volume.
///
/// "Cumulative" means [`volume_fraction_at_dose`](Self::volume_fraction_at_dose)
/// reports the fraction of the sampled volume receiving **at least** a given
/// dose — the standard clinical DVH. Doses are retained (sorted ascending) so
/// quantile metrics (`Dx`, `Vx`) are exact under a nearest-rank convention.
#[derive(Debug, Clone)]
pub struct Dvh<T: Scalar> {
    /// Voxel doses, sorted ascending.
    sorted: Vec<AbsorbedDose<T>>,
    /// Contiguous range containing the samples ordered by `<` (including infinities).
    ordered: Range<usize>,
}

impl<T: Scalar> Dvh<T> {
    /// Build a DVH from every voxel of a dose volume.
    #[must_use]
    pub fn from_volume(dose: &Volume<T>) -> Self {
        Self::from_samples(dose.as_slice().iter().copied())
    }

    /// Build a **structure-masked** DVH from the voxels of `dose` for which
    /// `include(idx)` is true — the per-structure (PTV / OAR) DVH clinical plan
    /// evaluation and DVH-agreement metrics operate on. [`Self::from_volume`] is the
    /// whole-volume case (`include ≡ true`).
    ///
    /// The mask predicate is the segmentation contour (an ROI binary mask, e.g.
    /// from a `ritk` RT-struct rasterization) expressed as a voxel-index test.
    ///
    /// # Panics
    /// The quantile/statistic accessors require a non-empty histogram, so `include`
    /// must select at least one voxel.
    #[must_use]
    pub fn from_volume_masked<F>(dose: &Volume<T>, mut include: F) -> Self
    where
        F: FnMut([usize; 3]) -> bool,
    {
        let [_, rows, columns] = dose.grid().dims();
        let indexed_samples = dose
            .as_slice()
            .chunks_exact(rows * columns)
            .enumerate()
            .flat_map(|(i, plane)| {
                plane
                    .chunks_exact(columns)
                    .enumerate()
                    .flat_map(move |(j, row)| {
                        row.iter()
                            .copied()
                            .enumerate()
                            .map(move |(k, value)| ([i, j, k], value))
                    })
            });
        Self::from_samples(
            indexed_samples.filter_map(|(index, value)| include(index).then_some(value)),
        )
    }

    fn from_samples(samples: impl Iterator<Item = T>) -> Self {
        let mut contains_nan = false;
        let mut sorted: Vec<_> = samples
            .map(|value| {
                contains_nan |= value.is_nan();
                AbsorbedDose::from_base(value)
            })
            .collect();
        let compare = |a: &AbsorbedDose<T>, b: &AbsorbedDose<T>| {
            a.as_base().to_f64().total_cmp(&b.as_base().to_f64())
        };
        let ordered = if contains_nan {
            // Stable sorting preserves the previous order of distinct f32
            // NaNs that widen to the same f64 comparison key.
            sorted.sort_by(compare);
            let start = sorted
                .iter()
                .position(|value| !value.as_base().is_nan())
                .unwrap_or(sorted.len());
            let end = start + sorted[start..].partition_point(|value| !value.as_base().is_nan());
            start..end
        } else {
            // Equal comparison keys are bit-identical on the numeric path.
            // The in-place sort avoids a scratch buffer for ordinary dose data.
            sorted.sort_unstable_by(compare);
            0..sorted.len()
        };
        Self { sorted, ordered }
    }

    /// Number of voxels contributing to the histogram.
    #[must_use]
    pub fn count(&self) -> usize {
        self.sorted.len()
    }

    /// Minimum dose as an Aequitas quantity.
    #[must_use]
    pub fn min(&self) -> AbsorbedDose<T> {
        *self.sorted.first().expect("non-empty DVH")
    }

    /// Maximum dose as an Aequitas quantity.
    #[must_use]
    pub fn max(&self) -> AbsorbedDose<T> {
        *self.sorted.last().expect("non-empty DVH")
    }

    /// Mean dose over all sampled voxels as an Aequitas quantity.
    #[must_use]
    pub fn mean(&self) -> AbsorbedDose<T> {
        let sum = self.sorted.iter().copied().fold(
            AbsorbedDose::from_base(<T as NumericElement>::ZERO),
            |acc, dose| acc + dose,
        );
        sum / T::from_count(self.sorted.len())
    }

    /// Volume fraction (in `[0, 1]`) receiving **at least** `dose`.
    ///
    /// The threshold is an [`AbsorbedDose`] so a caller cannot pass an
    /// unrelated scalar physical quantity by accident.
    #[must_use]
    pub fn volume_fraction_at_dose(&self, dose: AbsorbedDose<T>) -> T {
        // Both signed NaN regions are outside the searched range and still
        // count in the denominator. A NaN threshold qualifies no samples.
        let at_least = if dose.as_base().is_nan() {
            0
        } else {
            let ordered = &self.sorted[self.ordered.clone()];
            ordered.len() - ordered.partition_point(|value| *value < dose)
        };
        T::from_count(at_least) * T::from_count(self.sorted.len()).recip()
    }

    /// Nearest-rank dose `Dx`: the dose received by at least `fraction` of the
    /// volume (`fraction` in `[0, 1]`). `D_1.0` is the minimum dose, `D_0.0` the
    /// maximum. The returned dose retains its Aequitas dimension.
    ///
    /// Nearest-rank (no interpolation): `k = ceil(fraction·n)` hottest voxels
    /// must meet the threshold, so `Dx` is the `k`-th largest dose. Fractions
    /// outside the interval are clamped. A NaN fraction returns a NaN dose.
    ///
    /// # Panics
    /// The histogram must contain at least one dose.
    #[must_use]
    pub fn dose_at_volume_fraction(&self, fraction: T) -> AbsorbedDose<T> {
        let n = self.sorted.len();
        assert!(n != 0, "non-empty DVH");
        if fraction.is_nan() {
            return AbsorbedDose::from_base(fraction);
        }
        let fraction = fraction.clamp(<T as NumericElement>::ZERO, <T as NumericElement>::ONE);
        // Widen before multiplication to preserve f32 ranks at boundaries.
        // The clamped rank is bounded by the addressable dose sample length.
        let rank = fraction.to_f64() * <f64 as FloatElement>::from_count(n);
        let k = usize::try_from_rounded(rank.ceil()).expect("DVH rank fits in usize");
        let k = k.clamp(1, n);
        self.sorted[n - k]
    }

    /// ICRU-83 dose **homogeneity index** `HI = (D₂ − D₉₈) / D₅₀` over the sampled
    /// (usually target) volume. Lower is more homogeneous; a perfectly uniform
    /// dose gives `0`. Returns `0` when `D₅₀` is zero (no dose to normalize by).
    #[must_use]
    pub fn homogeneity_index(&self) -> T {
        let hundred = T::from_count(100);
        let d2 = self.dose_at_volume_fraction(T::from_count(2) / hundred);
        let d98 = self.dose_at_volume_fraction(T::from_count(98) / hundred);
        let d50 = self.dose_at_volume_fraction(T::from_count_reciprocal(2));
        if *d50.as_base() <= <T as NumericElement>::ZERO {
            return <T as NumericElement>::ZERO;
        }
        ((d2 - d98) / d50).into_base()
    }

    /// The structure's dose sample (ascending-sorted), borrowed zero-copy.
    ///
    /// The same voxel doses the histogram summarizes; the radiobiology metrics
    /// below operate on this sample without re-scanning the dose volume.
    #[must_use]
    pub fn dose_sample(&self) -> &[AbsorbedDose<T>] {
        &self.sorted
    }

    /// Generalized equivalent uniform dose (gEUD) of this structure's dose, with
    /// dimensionless volume-effect parameter `a`. The canonical Asclepius law borrows the
    /// already-sampled Aequitas dose quantities, with no allocation or volume
    /// re-scan.
    ///
    /// # Errors
    ///
    /// Returns [`ResponseError`] when `a` is zero or non-finite, the sample is
    /// empty, a dose is negative or non-finite, or a negative exponent observes
    /// zero dose.
    pub fn generalized_eud(
        &self,
        a: Dimensionless<T>,
    ) -> Result<AbsorbedDose<T>, ResponseError<T>> {
        let volume_effect = VolumeEffect::new(*a.as_base()).map_err(ResponseError::from)?;
        GeneralizedEquivalentUniformDose::new(volume_effect).evaluate(&self.sorted)
    }

    /// Niemierko logistic tumour control probability of this structure's dose:
    /// the Asclepius logistic law evaluated at this structure's gEUD.
    ///
    /// # Errors
    ///
    /// Returns [`ResponseError`] when any model parameter or dose observation
    /// violates the law's mathematical domain.
    pub fn tcp_logistic(
        &self,
        a: Dimensionless<T>,
        tcd50: AbsorbedDose<T>,
        gamma50: T,
    ) -> Result<T, ResponseError<T>> {
        let dose = self.generalized_eud(a)?;
        let gamma50 = Gamma50::new(gamma50).map_err(ResponseError::from)?;
        let model = LogisticControlProbability::new(tcd50, gamma50).map_err(ResponseError::from)?;
        model.evaluate(dose).map(asclepius::Probability::get)
    }

    /// Lyman–Kutcher–Burman normal-tissue complication probability of this
    /// structure's dose, evaluated through the canonical Asclepius law.
    ///
    /// # Errors
    ///
    /// Returns [`ResponseError`] when any model parameter or dose observation
    /// violates the law's mathematical domain.
    pub fn ntcp_lkb(
        &self,
        a: Dimensionless<T>,
        td50: AbsorbedDose<T>,
        m: T,
    ) -> Result<T, ResponseError<T>> {
        let dose = self.generalized_eud(a)?;
        let m = LymanSlope::new(m).map_err(ResponseError::from)?;
        let model = LymanComplicationProbability::new(td50, m).map_err(ResponseError::from)?;
        model.evaluate(dose).map(asclepius::Probability::get)
    }
}

#[cfg(test)]
mod tests {
    #![expect(
        clippy::unwrap_used,
        reason = "ratchet HELIOS-UNWRAP-1: pre-existing debt"
    )]
    use super::*;
    use aequitas::systems::si::{quantities::Length, units::Millimeter};
    use eunomia::assert_relative_eq;
    use helios_domain::VoxelGrid;
    use helios_math::Point3;
    use helios_math::ShippedScalar;

    fn dimensionless(value: f64) -> Dimensionless<f64> {
        Dimensionless::from_base(value)
    }

    fn grid(dims: [usize; 3]) -> VoxelGrid<f64> {
        VoxelGrid::axis_aligned(
            dims,
            [Length::from_unit::<Millimeter>(1.0); 3],
            Point3::new(0.0, 0.0, 0.0),
        )
        .expect("grid")
    }

    #[test]
    fn uniform_dose_is_a_step_histogram() {
        let dose = Volume::from_shape_fn(grid([4, 4, 4]), |_| 2.5);
        let dvh = Dvh::from_volume(&dose);
        assert_eq!(dvh.count(), 64);
        assert_relative_eq!(dvh.min().into_base(), 2.5, epsilon = 1e-15);
        assert_relative_eq!(dvh.max().into_base(), 2.5, epsilon = 1e-15);
        assert_relative_eq!(dvh.mean().into_base(), 2.5, epsilon = 1e-15);
        // At/below 2.5 → full volume; above → none.
        assert_relative_eq!(
            dvh.volume_fraction_at_dose(AbsorbedDose::from_base(2.5)),
            1.0,
            epsilon = 1e-15
        );
        assert_relative_eq!(
            dvh.volume_fraction_at_dose(AbsorbedDose::from_base(2.5001)),
            0.0,
            epsilon = 1e-15
        );
        // Every Dx equals the uniform dose.
        assert_relative_eq!(
            dvh.dose_at_volume_fraction(0.5).into_base(),
            2.5,
            epsilon = 1e-15
        );
        assert_relative_eq!(
            dvh.dose_at_volume_fraction(1.0).into_base(),
            2.5,
            epsilon = 1e-15
        );
    }

    #[test]
    fn linear_ramp_has_known_mean_and_quantiles() {
        // 100 voxels with dose = index 0..99.
        let g = VoxelGrid::axis_aligned(
            [100, 1, 1],
            [Length::from_unit::<Millimeter>(1.0); 3],
            Point3::new(0.0, 0.0, 0.0),
        )
        .unwrap();
        let dose = Volume::from_shape_fn(g, |[i, _, _]| <f64 as FloatElement>::from_count(i));
        let dvh = Dvh::from_volume(&dose);
        assert_relative_eq!(dvh.min().into_base(), 0.0, epsilon = 1e-12);
        assert_relative_eq!(dvh.max().into_base(), 99.0, epsilon = 1e-12);
        assert_relative_eq!(dvh.mean().into_base(), 49.5, epsilon = 1e-12);
        assert_eq!(dvh.dose_at_volume_fraction(0.013).into_base(), 98.0);
        // Half the volume (50 hottest voxels) receives ≥ dose 50 (values 50..99).
        assert_relative_eq!(
            dvh.dose_at_volume_fraction(0.5).into_base(),
            50.0,
            epsilon = 1e-12
        );
        // Exactly half of voxels have dose ≥ 50 (values 50..99 = 50 voxels).
        assert_relative_eq!(
            dvh.volume_fraction_at_dose(AbsorbedDose::from_base(50.0)),
            0.5,
            epsilon = 1e-12
        );
    }

    #[test]
    fn nearest_rank_preserves_f32_boundaries_and_propagates_nan() {
        let dvh = Dvh::from_samples((0..100).map(<f32 as FloatElement>::from_count));
        // 0.98f32 is slightly above 0.98. Widening before multiplying
        // selects the 99th hottest voxel, rather than the 98th.
        assert_eq!(dvh.dose_at_volume_fraction(0.98).into_base(), 1.0);
        assert_eq!(dvh.dose_at_volume_fraction(f32::INFINITY).into_base(), 0.0);
        assert_eq!(
            dvh.dose_at_volume_fraction(f32::NEG_INFINITY).into_base(),
            99.0
        );
        let nan = f32::from_bits(0xffc0_0321);
        assert_eq!(
            dvh.dose_at_volume_fraction(nan).into_base().to_bits(),
            nan.to_bits()
        );
        let dvh = Dvh::from_samples([1.0_f64].into_iter());
        assert!(dvh.dose_at_volume_fraction(f64::NAN).into_base().is_nan());
    }

    #[test]
    fn masked_dvh_restricts_to_the_structure() {
        // 4×4×4 dose: a "target" (i<2) at 2.0 Gy, surrounding "OAR" (i≥2) at 8.0.
        let dose = Volume::from_shape_fn(grid([4, 4, 4]), |idx| if idx[0] < 2 { 2.0 } else { 8.0 });

        let target = Dvh::from_volume_masked(&dose, |idx| idx[0] < 2);
        assert_eq!(target.count(), 32); // half of 64 voxels
        assert_relative_eq!(target.mean().into_base(), 2.0, epsilon = 1e-15);
        assert_relative_eq!(target.max().into_base(), 2.0, epsilon = 1e-15);

        let oar = Dvh::from_volume_masked(&dose, |idx| idx[0] >= 2);
        assert_eq!(oar.count(), 32);
        assert_relative_eq!(oar.mean().into_base(), 8.0, epsilon = 1e-15);

        // Whole-volume mean (5.0) differs from either structure — masking matters.
        assert_relative_eq!(
            Dvh::from_volume(&dose).mean().into_base(),
            5.0,
            epsilon = 1e-15
        );
    }

    #[test]
    fn single_voxel_mask_is_a_point_dvh() {
        let dose = Volume::from_shape_fn(grid([3, 3, 3]), |[i, j, k]| {
            <f64 as FloatElement>::from_count(i + j + k)
        });
        let point = Dvh::from_volume_masked(&dose, |idx| idx == [2, 2, 2]);
        assert_eq!(point.count(), 1);
        assert_relative_eq!(point.min().into_base(), 6.0, epsilon = 1e-15);
        assert_relative_eq!(
            point.dose_at_volume_fraction(1.0).into_base(),
            6.0,
            epsilon = 1e-15
        );
    }

    #[test]
    fn homogeneity_index_is_zero_for_uniform_and_known_for_a_ramp() {
        // Uniform dose → every Dx equal → HI = 0.
        let uniform = Dvh::from_volume(&Volume::from_shape_fn(grid([4, 4, 4]), |_| 3.0));
        assert_relative_eq!(uniform.homogeneity_index(), 0.0, epsilon = 1e-15);

        // Ramp 0..99 over 100 voxels: D2 = 98, D98 = 2, D50 = 50 → HI = 96/50 = 1.92.
        let g = VoxelGrid::axis_aligned(
            [100, 1, 1],
            [Length::from_unit::<Millimeter>(1.0); 3],
            Point3::new(0.0, 0.0, 0.0),
        )
        .unwrap();
        let ramp = Dvh::from_volume(&Volume::from_shape_fn(g, |[i, _, _]| {
            <f64 as FloatElement>::from_count(i)
        }));
        assert_relative_eq!(ramp.homogeneity_index(), 96.0 / 50.0, epsilon = 1e-12);
    }

    /// The mean of a uniform volume is a sum of eight identical values divided by
    /// eight, so at most nine roundings separate it from the constant. Sixteen
    /// ulps of `T` bounds that.
    const UNIFORM_MEAN_ULPS: usize = 16;

    /// Asserts the DVH mean of a uniform dose in one scalar width.
    fn dvh_mean_of_a_uniform_dose_is_that_dose<T: ShippedScalar>() {
        let [zero, unit] = [0, 1].map(T::from_count);
        let grid = VoxelGrid::<T>::axis_aligned(
            [2, 2, 2],
            [Length::from_unit::<Millimeter>(unit); 3],
            Point3::new(zero, zero, zero),
        )
        .expect("valid axis-aligned grid");

        let dose = Volume::from_shape_fn(grid, |_| unit);
        let dvh = Dvh::from_volume(&dose);

        assert_relative_eq!(
            dvh.mean().into_base(),
            unit,
            max_relative = T::EPSILON * T::from_count(UNIFORM_MEAN_ULPS)
        );
    }

    #[test]
    fn dvh_mean_of_a_uniform_dose_is_that_dose_in_single_precision() {
        dvh_mean_of_a_uniform_dose_is_that_dose::<f32>();
    }

    #[test]
    fn dvh_mean_of_a_uniform_dose_is_that_dose_in_double_precision() {
        dvh_mean_of_a_uniform_dose_is_that_dose::<f64>();
    }

    #[test]
    fn dvh_geud_reuses_the_sample_and_matches_the_canonical_law() {
        // Heterogeneous dose; the DVH method must equal direct Asclepius
        // evaluation over the identical borrowed sample.
        let dose = Volume::from_shape_fn(grid([4, 4, 4]), |[i, j, _]| {
            <f64 as FloatElement>::from_count(2 + i * 2 + j) * 0.5
        });
        let dvh = Dvh::from_volume(&dose);
        assert_eq!(dvh.dose_sample().len(), 64);
        for a in [1.0, 2.0, -3.0, 8.0] {
            let model = GeneralizedEquivalentUniformDose::new(
                VolumeEffect::new(a).expect("finite non-zero exponent"),
            );
            let direct = model
                .evaluate(dvh.dose_sample())
                .expect("valid dose observation");
            assert_relative_eq!(
                dvh.generalized_eud(dimensionless(a))
                    .expect("valid response")
                    .into_base(),
                direct.into_base(),
                max_relative = 1e-13
            );
        }
    }

    #[test]
    fn threshold_query_preserves_boundary_and_nan_semantics() {
        let g = VoxelGrid::axis_aligned(
            [4, 1, 1],
            [Length::from_unit::<Millimeter>(1.0); 3],
            Point3::new(0.0, 0.0, 0.0),
        )
        .expect("grid");
        let finite = Volume::from_shape_fn(g, |[i, _, _]| <f64 as FloatElement>::from_count(i));
        let finite_dvh = Dvh::from_volume(&finite);
        assert_eq!(
            finite_dvh.volume_fraction_at_dose(AbsorbedDose::from_base(-1.0)),
            1.0
        );
        assert_eq!(
            finite_dvh.volume_fraction_at_dose(AbsorbedDose::from_base(0.0)),
            1.0
        );
        assert_eq!(
            finite_dvh.volume_fraction_at_dose(AbsorbedDose::from_base(3.0)),
            0.25
        );
        assert_eq!(
            finite_dvh.volume_fraction_at_dose(AbsorbedDose::from_base(4.0)),
            0.0
        );
        assert_eq!(
            finite_dvh.volume_fraction_at_dose(AbsorbedDose::from_base(f64::NAN)),
            0.0
        );

        let with_nan = Volume::from_shape_fn(
            VoxelGrid::axis_aligned(
                [3, 1, 1],
                [Length::from_unit::<Millimeter>(1.0); 3],
                Point3::new(0.0, 0.0, 0.0),
            )
            .expect("grid"),
            |[i, _, _]| [1.0, f64::NAN, 3.0][i],
        );
        let nan_dvh = Dvh::from_volume(&with_nan);
        assert_eq!(
            nan_dvh.volume_fraction_at_dose(AbsorbedDose::from_base(1.0)),
            2.0 / 3.0
        );
        assert_eq!(
            nan_dvh.volume_fraction_at_dose(AbsorbedDose::from_base(2.0)),
            1.0 / 3.0
        );
        assert!(matches!(
            nan_dvh.generalized_eud(dimensionless(1.0)),
            Err(ResponseError::InvalidObservation { index: 2, .. })
        ));
    }

    fn special_dose_samples<T: ShippedScalar>(samples: &[T], bits: impl Fn(T) -> u64) {
        let zero = T::from_count(0);
        let grid = VoxelGrid::axis_aligned(
            [1, 1, samples.len()],
            [Length::from_unit::<Millimeter>(T::from_count(1)); 3],
            Point3::new(zero, zero, zero),
        )
        .expect("test grid is valid");
        let volume = Volume::from_shape_fn(grid, |[_, _, k]| samples[k]);
        let histogram = Dvh::from_volume(&volume);
        let mut expected = samples.to_vec();
        expected.sort_by(|a, b| a.to_f64().total_cmp(&b.to_f64()));
        assert!(histogram
            .dose_sample()
            .iter()
            .map(|dose| bits(dose.into_base()))
            .eq(expected.into_iter().map(&bits)));

        for threshold in [-T::infinity(), -zero, zero, T::infinity(), T::nan()] {
            let count = samples.iter().filter(|&&dose| dose >= threshold).count();
            let fraction = T::from_count(count) * T::from_count(samples.len()).recip();
            assert_eq!(
                histogram.volume_fraction_at_dose(AbsorbedDose::from_base(threshold)),
                fraction
            );
        }
    }

    #[test]
    fn f32_signed_nans_preserve_sample_bits_and_thresholds() {
        let mixed = [
            f32::from_bits(0x7f80_0001),
            0.0,
            f32::NEG_INFINITY,
            f32::from_bits(0xffc0_0001),
            1.0,
            f32::from_bits(0xff80_0001),
            -0.0,
            f32::INFINITY,
            f32::from_bits(0x7fc0_0001),
        ];
        special_dose_samples(&mixed, |value| u64::from(value.to_bits()));
        special_dose_samples(&[mixed[8], mixed[1]], |value| u64::from(value.to_bits()));
        special_dose_samples(&[mixed[3], mixed[1]], |value| u64::from(value.to_bits()));
        special_dose_samples(&[mixed[8], mixed[3]], |value| u64::from(value.to_bits()));
        special_dose_samples(
            &[0.0_f32, f32::NEG_INFINITY, -0.0, f32::INFINITY],
            |value| u64::from(value.to_bits()),
        );
    }

    #[test]
    fn f64_signed_nans_preserve_sample_bits_and_thresholds() {
        let mixed = [
            f64::from_bits(0x7ff0_0000_0000_0002),
            1.0,
            f64::NEG_INFINITY,
            f64::from_bits(0xfff8_0000_0000_0010),
            0.0,
            f64::from_bits(0xfff0_0000_0000_0002),
            -0.0,
            f64::INFINITY,
            f64::from_bits(0x7ff8_0000_0000_0010),
        ];
        special_dose_samples(&mixed, f64::to_bits);
        special_dose_samples(&[mixed[8], mixed[1]], f64::to_bits);
        special_dose_samples(&[mixed[3], mixed[1]], f64::to_bits);
        special_dose_samples(&[mixed[8], mixed[3]], f64::to_bits);
        special_dose_samples(&[0.0, f64::NEG_INFINITY, -0.0, f64::INFINITY], f64::to_bits);
    }

    #[test]
    fn stateful_mask_visits_one_sample_per_voxel_in_grid_order() {
        let volume = Volume::from_shape_fn(grid([2, 2, 3]), |[i, j, k]| {
            <f64 as eunomia::FloatElement>::from_count((i * 2 + j) * 3 + k)
        });
        let mut visited = 0;
        let histogram = Dvh::from_volume_masked(&volume, |index| {
            assert_eq!(index, [visited / 6, visited / 3 % 2, visited % 3]);
            visited += 1;
            visited % 4 == 2
        });
        assert_eq!(visited, 12);
        assert!(histogram
            .dose_sample()
            .iter()
            .map(|value| value.into_base())
            .eq([1.0, 5.0, 9.0]));
        assert!(Dvh::from_volume_masked(&volume, |_| false)
            .volume_fraction_at_dose(AbsorbedDose::from_base(0.0))
            .is_nan());
    }

    #[test]
    fn outcome_parameters_preserve_asclepius_validation_errors() {
        let dvh = Dvh::from_volume(&Volume::from_shape_fn(grid([2, 1, 1]), |_| 1.0));
        assert!(matches!(
            dvh.generalized_eud(dimensionless(0.0)),
            Err(ResponseError::InvalidValue(source))
                if source.kind() == asclepius::ValueKind::VolumeEffect
                    && source.constraint() == asclepius::ValueConstraint::FiniteNonZero
        ));
        assert!(matches!(
            dvh.tcp_logistic(dimensionless(1.0), AbsorbedDose::from_base(1.0), -0.5),
            Err(ResponseError::InvalidValue(source))
                if source.kind() == asclepius::ValueKind::Gamma50
                    && source.constraint() == asclepius::ValueConstraint::FinitePositive
        ));
        assert!(matches!(
            dvh.ntcp_lkb(dimensionless(1.0), AbsorbedDose::from_base(1.0), 0.0),
            Err(ResponseError::InvalidValue(source))
                if source.kind() == asclepius::ValueKind::LymanSlope
                    && source.constraint() == asclepius::ValueConstraint::FinitePositive
        ));
    }

    #[test]
    fn uniform_structure_outcome_equals_the_pointwise_model() {
        // A uniform-dose structure has gEUD = that dose for any a, so its TCP/NTCP
        // reduce to the pointwise outcome models at that dose.
        let d = 62.0;
        let dvh = Dvh::from_volume(&Volume::from_shape_fn(grid([3, 3, 3]), |_| d));
        assert_relative_eq!(
            dvh.generalized_eud(dimensionless(-10.0))
                .expect("valid response")
                .into_base(),
            d,
            max_relative = 1e-12
        );
        // NTCP with TD50 = d ⇒ t = 0 ⇒ 0.5; TCP with TCD50 = d ⇒ 0.5.
        assert_relative_eq!(
            dvh.ntcp_lkb(dimensionless(1.0), AbsorbedDose::from_base(d), 0.2)
                .expect("valid response"),
            0.5,
            epsilon = 1e-12
        );
        assert_relative_eq!(
            dvh.tcp_logistic(dimensionless(1.0), AbsorbedDose::from_base(d), 2.0)
                .expect("valid response"),
            0.5,
            epsilon = 1e-12
        );
        let geud = dvh
            .generalized_eud(dimensionless(2.0))
            .expect("valid response");
        let ntcp_model = LymanComplicationProbability::new(
            AbsorbedDose::from_base(50.0),
            LymanSlope::new(0.2).expect("positive Lyman slope"),
        )
        .expect("positive midpoint");
        let tcp_model = LogisticControlProbability::new(
            AbsorbedDose::from_base(55.0),
            Gamma50::new(2.0).expect("positive gamma50"),
        )
        .expect("positive midpoint");
        assert_relative_eq!(
            dvh.ntcp_lkb(dimensionless(2.0), AbsorbedDose::from_base(50.0), 0.2)
                .expect("valid response"),
            ntcp_model.evaluate(geud).expect("valid response").get(),
            epsilon = 1e-14
        );
        assert_relative_eq!(
            dvh.tcp_logistic(dimensionless(2.0), AbsorbedDose::from_base(55.0), 2.0)
                .expect("valid response"),
            tcp_model.evaluate(geud).expect("valid response").get(),
            epsilon = 1e-14
        );
    }

    #[test]
    fn masked_structure_outcome_reflects_only_masked_voxels() {
        // Two half-slabs at 20 and 80 Gy; masking the hot half gives gEUD ≈ 80,
        // higher NTCP than masking the cold half — the per-structure evaluation.
        let dose =
            Volume::from_shape_fn(grid([4, 4, 4]), |idx| if idx[0] < 2 { 20.0 } else { 80.0 });
        let hot = Dvh::from_volume_masked(&dose, |idx| idx[0] >= 2);
        let cold = Dvh::from_volume_masked(&dose, |idx| idx[0] < 2);
        assert_relative_eq!(
            hot.generalized_eud(dimensionless(1.0))
                .expect("valid response")
                .into_base(),
            80.0,
            epsilon = 1e-12
        );
        assert_relative_eq!(
            cold.generalized_eud(dimensionless(1.0))
                .expect("valid response")
                .into_base(),
            20.0,
            epsilon = 1e-12
        );
        assert!(
            hot.ntcp_lkb(dimensionless(1.0), AbsorbedDose::from_base(50.0), 0.2)
                .expect("valid response")
                > cold
                    .ntcp_lkb(dimensionless(1.0), AbsorbedDose::from_base(50.0), 0.2)
                    .expect("valid response")
        );
    }
}
