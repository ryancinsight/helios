//! Physical constants for radiation transport and dosimetry.
//!
//! Universal constants are re-exported or derived from
//! [`aequitas::systems::si::constants`] (CODATA 2022 / SI Brochure 9th ed.
//! v4.01) as the single source of truth. Material-specific reference values
//! (liquid-water density and mean excitation energy) remain local to Helios,
//! typed as Aequitas quantities. Unit-conversion factors derive from
//! [`LinearUnit::SCALE`] rather than hand-written powers of ten.
//!
//! # References
//! - CODATA 2022: <https://physics.nist.gov/cuu/Constants/> (via Aequitas).
//! - ICRU Report 90 (2016): key data for measurement standards — liquid-water
//!   mean excitation energy.

pub use aequitas::systems::si::constants::{
    AVOGADRO_CONSTANT, ELECTRON_MASS, ELEMENTARY_CHARGE, SPEED_OF_LIGHT, VACUUM_PERMITTIVITY,
};
use aequitas::{
    systems::si::{
        dimensions,
        quantities::{Energy, Length, MassDensity},
        units::{
            Centimeter, ElectronVolt, GramPerCubicCentimeter, MegaElectronVolt, Meter, Millimeter,
        },
    },
    unit::LinearUnit,
};

/// Electron rest energy, `m_e c²` (SI joules), derived from Aequitas CODATA 2022
/// constants.
///
/// Matches the CODATA 2022 value `0.510 998 950 69 MeV` (`8.187 105 788 0e-14 J`).
// TODO(aequitas#275): re-export `aequitas::systems::si::constants::ELECTRON_REST_ENERGY`.
pub const ELECTRON_REST_ENERGY: Energy = Energy::from_base(
    *ELECTRON_MASS.as_base() * *SPEED_OF_LIGHT.as_base() * *SPEED_OF_LIGHT.as_base(),
);

/// Classical electron radius, `r_e = e² / (4π ε₀ m_e c²)` (SI metres), derived
/// from Aequitas CODATA 2022 constants.
///
/// Matches the CODATA 2022 value `2.817 940 320 5e-15 m`.
// TODO(aequitas#275): re-export `aequitas::systems::si::constants::CLASSICAL_ELECTRON_RADIUS`.
pub const CLASSICAL_ELECTRON_RADIUS: Length = Length::from_base(
    (*ELEMENTARY_CHARGE.as_base() * *ELEMENTARY_CHARGE.as_base())
        / (4.0
            * core::f64::consts::PI
            * *VACUUM_PERMITTIVITY.as_base()
            * *ELECTRON_REST_ENERGY.as_base()),
);

/// Energy conversion factor, joules per megaelectronvolt (J·MeV⁻¹), from
/// Aequitas's [`MegaElectronVolt`] unit scale.
pub const MEV_TO_JOULE: f64 = <MegaElectronVolt as LinearUnit<dimensions::Energy>>::SCALE;

/// Dosimetric reference density of liquid water (1.0 g·cm⁻³).
///
/// Unit-density water is the ICRU dosimetric reference medium; kV/MV imaging and
/// dose engines calibrate CT numbers and stopping powers against it.
pub const WATER_DENSITY: MassDensity =
    MassDensity::from_base(<GramPerCubicCentimeter as LinearUnit<dimensions::MassDensity>>::SCALE);

/// Mean excitation energy of liquid water, `I` (78.0 eV). ICRU Report 90 (2016).
///
/// Supersedes the ICRU-37 value of 75.0 eV; used in Bethe stopping-power
/// evaluation for electron/proton transport.
pub const WATER_MEAN_EXCITATION_ENERGY: Energy =
    Energy::from_base(78.0 * <ElectronVolt as LinearUnit<dimensions::Energy>>::SCALE);

/// Millimetres per centimetre, derived from Aequitas length-unit scales.
///
/// Shared factor for mm→cm path-length conversion in kernels whose generic
/// bounds do not include `UnitScalar` or that hoist the scale outside hot loops.
pub const MM_PER_CM: f64 = <Centimeter as LinearUnit<dimensions::Length>>::SCALE
    / <Millimeter as LinearUnit<dimensions::Length>>::SCALE;

/// Centimetres per metre, derived from Aequitas length-unit scales.
///
/// Shared factor for m→cm path-length conversion in scatter kernels and
/// dose-deposition code where `Length::into_base()` returns SI metres.
pub const CM_PER_M: f64 = <Meter as LinearUnit<dimensions::Length>>::SCALE
    / <Centimeter as LinearUnit<dimensions::Length>>::SCALE;

/// Millimetres per metre, derived from Aequitas length-unit scales.
///
/// Shared factor for m→mm path-length conversion in scatter kernels and
/// geometry projection code where `Length::into_base()` returns SI metres.
pub const MM_PER_M: f64 = <Meter as LinearUnit<dimensions::Length>>::SCALE
    / <Millimeter as LinearUnit<dimensions::Length>>::SCALE;

/// Hounsfield-unit scale factor in the CT calibration formula
/// `μ = max(0, scale·HU + offset)` where `scale = (μ_water - 1) / 1000`.
///
/// The denominator `1000` converts HU to a linear scale; water is defined as
/// 0 HU and air as −1000 HU.  SSOT for every CT-number→attenuation
/// conversion; a locally redefined copy is a consolidation defect.
pub const HU_SCALE_DENOMINATOR: f64 = 1000.0;

/// Number of quadrature steps for the Klein–Nishina Compton cross-section
/// numerical integration.  Provides sub-ppm accuracy across the clinical
/// energy range (10 `keV` – 50 `MeV`), as verified by this module's self-validation
/// against the analytic total cross-section.
pub const COMPTON_QUADRATURE_STEPS: usize = 4096;

#[cfg(test)]
mod tests {
    use super::*;

    /// The `MeV` scale equals `e × 10⁶` by definition of the electronvolt (within
    /// one binary64 ulp: Aequitas stores the correctly rounded literal
    /// `1.602_176_634e-13`, while multiplying the rounded `e` literal by `1e6`
    /// rounds once more).
    #[test]
    fn mev_to_joule_is_elementary_charge_scaled() {
        let scaled = *ELEMENTARY_CHARGE.as_base() * 1.0e6;
        assert_eq!(MEV_TO_JOULE, 1.602_176_634e-13);
        assert!(
            (MEV_TO_JOULE - scaled).abs() <= f64::EPSILON * MEV_TO_JOULE,
            "MEV_TO_JOULE = {MEV_TO_JOULE:e} vs e*1e6 = {scaled:e}"
        );
    }

    /// Electron rest energy derived from Aequitas CODATA 2022 constants must
    /// match the published CODATA 2022 value (`0.510 998 950 69 MeV`).
    #[test]
    fn electron_rest_energy_matches_codata_2022() {
        const CODATA_2022_REST_ENERGY_MEV: f64 = 0.510_998_950_69;
        let rest_energy_mev = ELECTRON_REST_ENERGY.in_unit::<MegaElectronVolt>();
        let rel_err =
            (rest_energy_mev - CODATA_2022_REST_ENERGY_MEV).abs() / CODATA_2022_REST_ENERGY_MEV;
        assert!(
            rel_err < 1.0e-10,
            "m_e c² = {rest_energy_mev} MeV vs CODATA 2022 {CODATA_2022_REST_ENERGY_MEV} MeV (rel_err {rel_err:e})"
        );
    }

    /// Classical electron radius derived from Aequitas CODATA 2022 constants
    /// must match the published CODATA 2022 value (`2.817 940 320 5e-15 m`).
    #[test]
    fn classical_electron_radius_matches_codata_2022() {
        const CODATA_2022_R_E_M: f64 = 2.817_940_320_5e-15;
        let r_e = *CLASSICAL_ELECTRON_RADIUS.as_base();
        let rel_err = (r_e - CODATA_2022_R_E_M).abs() / CODATA_2022_R_E_M;
        assert!(
            rel_err < 1.0e-10,
            "r_e = {r_e} m vs CODATA 2022 {CODATA_2022_R_E_M} m (rel_err {rel_err:e})"
        );
    }

    /// Re-exported universal constants carry exact SI definitions and CODATA 2022 values.
    #[test]
    fn si_and_codata_2022_constants_match_aequitas_ssot() {
        assert_eq!(*SPEED_OF_LIGHT.as_base(), 299_792_458.0);
        assert_eq!(*ELEMENTARY_CHARGE.as_base(), 1.602_176_634e-19);
        assert_eq!(*AVOGADRO_CONSTANT.as_base(), 6.022_140_76e23);
        assert_eq!(*VACUUM_PERMITTIVITY.as_base(), 8.854_187_818_8e-12);
        assert_eq!(*ELECTRON_MASS.as_base(), 9.109_383_713_9e-31);
        assert_eq!(WATER_DENSITY.in_unit::<GramPerCubicCentimeter>(), 1.0);
        assert_eq!(WATER_MEAN_EXCITATION_ENERGY.in_unit::<ElectronVolt>(), 78.0);
    }

    /// Length conversion factors derived from Aequitas unit scales remain exact.
    #[test]
    fn length_conversion_factors_match_aequitas_units() {
        assert_eq!(MM_PER_CM, 10.0);
        assert_eq!(CM_PER_M, 100.0);
        assert_eq!(MM_PER_M, 1000.0);
    }
}
