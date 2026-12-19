//! CT-number to relative-density calibration.

use aequitas::systems::si::quantities::MassDensity;
use helios_math::{NumericElement, Scalar};
use helios_quantities::constants::HU_SCALE_DENOMINATOR;

/// Relative electron and mass density from a CT number, `max(0, 1 + HU/1000)`.
///
/// This first-order calibration maps air (`-1000 HU`) to zero and water
/// (`0 HU`) to one. Scanner-specific stoichiometric calibration remains a
/// Helios imaging concern rather than a photon-transport law.
#[must_use]
pub fn relative_electron_density_from_hu<T: Scalar>(hu: T) -> T {
    let ratio = T::ONE + hu * T::from_f64(HU_SCALE_DENOMINATOR).recip();
    ratio.max_scalar(<T as NumericElement>::ZERO)
}

/// Mass density from CT number (`HU`) and reference water density.
///
/// ```compile_fail
/// use helios_physics::mass_density_from_hu;
/// let _ = mass_density_from_hu(1.0_f64, 0.0_f64);
/// ```
#[must_use]
pub fn mass_density_from_hu<T: Scalar>(hu: T, water_density: MassDensity<T>) -> MassDensity<T> {
    MassDensity::from_base(relative_electron_density_from_hu(hu) * water_density.into_base())
}

#[cfg(test)]
mod tests {
    use super::*;
    use aequitas::systems::si::units::{GramPerCubicCentimeter, KilogramPerCubicMeter};
    use eunomia::assert_relative_eq;

    #[test]
    fn calibration_hits_air_water_and_dense_reference_points() {
        assert_relative_eq!(
            relative_electron_density_from_hu(-1000.0_f64),
            0.0,
            epsilon = 1e-15
        );
        assert_relative_eq!(
            relative_electron_density_from_hu(0.0_f64),
            1.0,
            epsilon = 1e-15
        );
        assert_relative_eq!(
            relative_electron_density_from_hu(1000.0_f64),
            2.0,
            epsilon = 1e-15
        );
        assert_relative_eq!(
            relative_electron_density_from_hu(-1200.0_f64),
            0.0,
            epsilon = 1e-15
        );
    }

    #[test]
    fn mass_density_scales_by_reference_water_density() {
        let water = MassDensity::from_unit::<GramPerCubicCentimeter>(1.0_f64);
        let water_si = MassDensity::from_unit::<KilogramPerCubicMeter>(1000.0_f64);
        assert_relative_eq!(
            mass_density_from_hu(0.0_f64, water).in_unit::<GramPerCubicCentimeter>(),
            1.0,
            epsilon = 1e-15
        );
        assert_relative_eq!(
            mass_density_from_hu(1000.0_f64, water).in_unit::<GramPerCubicCentimeter>(),
            2.0,
            epsilon = 1e-15
        );
        assert_relative_eq!(
            mass_density_from_hu(1000.0_f64, water_si).in_unit::<KilogramPerCubicMeter>(),
            2000.0,
            epsilon = 1e-12
        );
    }

    proptest::proptest! {
        /// The first-order calibration is monotone in its valid clinical range.
        #[test]
        fn density_is_monotonic_in_hu(a in -1000.0_f64..3000.0, b in -1000.0_f64..3000.0) {
            let water = MassDensity::from_unit::<GramPerCubicCentimeter>(1.0_f64);
            let (da, db) = (
                mass_density_from_hu(a, water).in_unit::<GramPerCubicCentimeter>(),
                mass_density_from_hu(b, water).in_unit::<GramPerCubicCentimeter>(),
            );
            proptest::prop_assert_eq!(a <= b, da <= db);
        }
    }
}
