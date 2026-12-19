//! Compton scattering — the Klein–Nishina total cross-section.
//!
//! Compton (incoherent) scattering dominates photon interactions at MV energies
//! (the `TomoTherapy` 6 MV regime), so its cross-section drives attenuation and
//! energy transfer there. The Klein–Nishina total cross-section **per electron**
//! is, with `α = E / m_e c²` the photon energy in electron-rest-mass units,
//!
//! ```text
//! σ_KN = 2π r_e² { (1+α)/α² [ 2(1+α)/(1+2α) − ln(1+2α)/α ]
//!                  + ln(1+2α)/(2α) − (1+3α)/(1+2α)² }
//! ```
//!
//! As `α → 0` this reduces to the classical Thomson cross-section
//! `σ_T = (8/3)π r_e²` (the low-energy analytical oracle used in the tests).
//! Result units are m² per electron.

use aequitas::{
    systems::si::{
        dimensions,
        quantities::{Area, AreaPerMass, Energy},
        units::{Gram, Kilogram, MegaElectronVolt},
    },
    unit::LinearUnit,
};
use eunomia::UnitScalar;
use helios_math::{NumericElement, Scalar};
use helios_quantities::constants::{
    AVOGADRO_CONSTANT, CLASSICAL_ELECTRON_RADIUS, ELECTRON_REST_ENERGY,
};
use hyperion::coefficient::MassAttenuation;

/// Grams per kilogram, derived from Aequitas mass-unit scales.
const GRAMS_PER_KG: f64 = <Kilogram as LinearUnit<dimensions::Mass>>::SCALE
    / <Gram as LinearUnit<dimensions::Mass>>::SCALE;

/// Electron number density per unit mass (e⁻ per mass).
///
/// Stores the canonical SI base representation (`e⁻/kg`) so callers cannot
/// pass a per-kilogram value where per-gram is expected (a 1000× error) or
/// substitute an arbitrary scalar.
// TODO(aequitas#275): replace with `aequitas::systems::si::quantities::ReciprocalMass`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ElectronsPerMass<T> {
    per_kg: T,
}

impl<T> ElectronsPerMass<T> {
    /// Construct from electrons per kilogram (`e⁻/kg`).
    #[must_use]
    pub const fn from_per_kilogram(value: T) -> Self {
        Self { per_kg: value }
    }

    /// Construct from electrons per gram (`e⁻/g`).
    #[must_use]
    pub fn from_per_gram(value: T) -> Self
    where
        T: Scalar,
    {
        Self {
            per_kg: value * T::from_f64(GRAMS_PER_KG),
        }
    }

    /// Electron density in canonical SI base units (`e⁻/kg`).
    #[must_use]
    pub fn per_kilogram(self) -> T {
        self.per_kg
    }

    /// Electron density in `e⁻/g`.
    #[must_use]
    pub fn per_gram(self) -> T
    where
        T: Scalar,
    {
        self.per_kg * T::from_f64(GRAMS_PER_KG).recip()
    }
}

/// Classical Thomson total cross-section per electron, `σ_T = (8/3)π r_e²`.
///
/// The zero-energy limit of [`klein_nishina_cross_section`].
#[must_use]
pub fn thomson_cross_section<T: Scalar>() -> Area<T> {
    let r_e = T::from_f64(*CLASSICAL_ELECTRON_RADIUS.as_base());
    Area::from_base(T::from_f64(8.0 / 3.0) * T::PI * r_e * r_e)
}

/// Klein–Nishina total Compton cross-section per electron for a photon of
/// energy `photon_energy`.
///
/// # Panics
/// Does not panic for finite positive energies. Very small energies are handled
/// by the closed form (which is numerically stable away from `α = 0`); for the
/// exact `α → 0` limit use [`thomson_cross_section`].
#[must_use]
pub fn klein_nishina_cross_section<T: Scalar + UnitScalar>(photon_energy: Energy<T>) -> Area<T> {
    let r_e = T::from_f64(*CLASSICAL_ELECTRON_RADIUS.as_base());
    let one = <T as NumericElement>::ONE;
    let two = T::from_f64(2.0);
    let three = T::from_f64(3.0);

    let photon_energy_mev = photon_energy.in_unit::<MegaElectronVolt>();
    let alpha =
        photon_energy_mev * T::from_f64(ELECTRON_REST_ENERGY.in_unit::<MegaElectronVolt>()).recip();
    let one_plus_two_alpha = one + two * alpha;
    let ln_term = one_plus_two_alpha.ln();

    let term1 = (one + alpha)
        * (alpha * alpha).recip()
        * (two * (one + alpha) * one_plus_two_alpha.recip() - ln_term * alpha.recip());
    let term2 = ln_term * (two * alpha).recip();
    let term3 = -(one + three * alpha) * (one_plus_two_alpha * one_plus_two_alpha).recip();

    Area::from_base(two * T::PI * r_e * r_e * (term1 + term2 + term3))
}

/// Electron density per unit mass for a material with effective `z_over_a` = ⟨Z/A⟩
/// (`N_A · Z/A` in `e⁻/g`). Water is ≈0.5551 → ≈3.343×10²³ e⁻/g.
#[must_use]
pub fn electrons_per_gram<T: Scalar>(z_over_a: T) -> ElectronsPerMass<T> {
    ElectronsPerMass::from_per_gram(T::from_f64(*AVOGADRO_CONSTANT.as_base()) * z_over_a)
}

/// Compton contribution to the mass attenuation coefficient, derived from first
/// principles as `(μ/ρ)_C = σ_KN(E) · n_e` (in SI base `m² · kg⁻¹`).
///
/// ```compile_fail
/// use aequitas::systems::si::{quantities::Energy, units::MegaElectronVolt};
/// use helios_physics::compton_mass_attenuation;
/// let _ = compton_mass_attenuation(Energy::from_unit::<MegaElectronVolt>(1.0_f64), 3.34e23);
/// ```
#[must_use]
pub fn compton_mass_attenuation<T: Scalar + UnitScalar>(
    photon_energy: Energy<T>,
    electron_density: ElectronsPerMass<T>,
) -> MassAttenuation<T> {
    let sigma_m2 = klein_nishina_cross_section(photon_energy).into_base();
    MassAttenuation::new(AreaPerMass::from_base(
        sigma_m2 * electron_density.per_kilogram(),
    ))
    .expect("invariant: Compton cross-section and electron density are non-negative")
}

/// Klein–Nishina differential cross-section `dσ/dΩ` (`Area` per steradian) per
/// electron at scattering angle `θ` (given as `cos θ`) for photon `energy`.
///
/// `dσ/dΩ = ½ r_e² (E'/E)² (E/E' + E'/E − sin²θ)`, with the Compton scattered-to-
/// incident energy ratio `E'/E = 1 / (1 + α(1 − cosθ))`, `α = E / m_e c²`.
#[must_use]
pub fn klein_nishina_differential<T: Scalar + UnitScalar>(
    energy: Energy<T>,
    cos_theta: T,
) -> Area<T> {
    let r_e = T::from_f64(*CLASSICAL_ELECTRON_RADIUS.as_base());
    let one = <T as NumericElement>::ONE;
    let energy_mev = energy.in_unit::<MegaElectronVolt>();
    let alpha =
        energy_mev * T::from_f64(ELECTRON_REST_ENERGY.in_unit::<MegaElectronVolt>()).recip();
    let ratio = (one + alpha * (one - cos_theta)).recip();
    let sin_sq = one - cos_theta * cos_theta;
    Area::from_base(T::from_f64(0.5) * r_e * r_e * ratio * ratio * (ratio.recip() + ratio - sin_sq))
}

/// Midpoint-integrate the Klein–Nishina differential over solid angle, returning
/// `(σ_total, σ_transfer)` in SI base m²: the total cross-section and the
/// energy-transfer cross-section `σ_tr = ∫ (dσ/dΩ)(1 − E'/E) dΩ`.
fn integrate_compton<T: Scalar + UnitScalar>(energy_mev: T, steps: usize) -> (T, T) {
    let one = <T as NumericElement>::ONE;
    let zero = <T as NumericElement>::ZERO;
    let alpha =
        energy_mev * T::from_f64(ELECTRON_REST_ENERGY.in_unit::<MegaElectronVolt>()).recip();
    let d_theta = T::PI * T::from_f64(steps as f64).recip();
    let two_pi = T::from_f64(2.0) * T::PI;
    let half = T::from_f64(0.5);
    let energy = Energy::from_unit::<MegaElectronVolt>(energy_mev);

    let mut total = zero;
    let mut transfer = zero;
    for i in 0..steps {
        let theta = (T::from_f64(i as f64) + half) * d_theta;
        let cos_t = theta.cos();
        let sin_t = theta.sin();
        let diff = klein_nishina_differential(energy, cos_t).into_base();
        let ratio = (one + alpha * (one - cos_t)).recip();
        // Solid-angle element integrated over azimuth: 2π sinθ dθ.
        let weight = two_pi * sin_t * d_theta;
        total += diff * weight;
        transfer += diff * (one - ratio) * weight;
    }
    (total, transfer)
}

/// Klein–Nishina Compton **energy-transfer** cross-section per electron for
/// `energy` — the fraction of the total cross-section weighted by the energy
/// given to the recoil electron. Feeds collision kerma. Computed by quadrature of
/// [`klein_nishina_differential`] (self-validated against the closed-form total).
#[must_use]
pub fn compton_energy_transfer_cross_section<T: Scalar + UnitScalar>(energy: Energy<T>) -> Area<T> {
    Area::from_base(
        integrate_compton(
            energy.in_unit::<MegaElectronVolt>(),
            helios_quantities::constants::COMPTON_QUADRATURE_STEPS,
        )
        .1,
    )
}

/// Mean fraction of photon energy transferred to the recoil electron per Compton
/// interaction, `σ_tr / σ_KN` (dimensionless, in `[0, 1)`).
#[must_use]
pub fn compton_mean_energy_transfer_fraction<T: Scalar + UnitScalar>(energy: Energy<T>) -> T {
    let (total, transfer) = integrate_compton(
        energy.in_unit::<MegaElectronVolt>(),
        helios_quantities::constants::COMPTON_QUADRATURE_STEPS,
    );
    transfer * total.recip()
}

/// Compton contribution to the mass **energy-transfer** coefficient,
/// `(μ_tr/ρ)_C = σ_tr(E) · n_e` — the collision-kerma coefficient. Under
/// charged-particle equilibrium and negligible bremsstrahlung (water at MV),
/// kerma ≈ dose, so this is the dose-relevant Compton coefficient.
#[must_use]
pub fn compton_mass_energy_transfer<T: Scalar + UnitScalar>(
    energy: Energy<T>,
    electron_density: ElectronsPerMass<T>,
) -> MassAttenuation<T> {
    let sigma_tr_m2 = compton_energy_transfer_cross_section(energy).into_base();
    MassAttenuation::new(AreaPerMass::from_base(
        sigma_tr_m2 * electron_density.per_kilogram(),
    ))
    .expect("invariant: energy-transfer cross-section and electron density are non-negative")
}

#[cfg(test)]
mod tests {
    use super::*;
    use aequitas::systems::si::units::{ElectronVolt, SquareCentimeter, SquareCentimeterPerGram};
    use eunomia::assert_relative_eq;

    fn photon_energy<T: Scalar + UnitScalar>(mev: T) -> Energy<T> {
        Energy::from_unit::<MegaElectronVolt>(mev)
    }

    // CODATA 2022 Thomson cross-section: 6.6524587051e-29 m². Independent numeric
    // check of the (8/3)π r_e² formula against the published value.
    #[test]
    fn thomson_matches_published_value() {
        let sigma_t = thomson_cross_section::<f64>();
        assert_relative_eq!(
            sigma_t.into_base(),
            6.652_458_705_1e-29,
            epsilon = 1e-38,
            max_relative = 1e-9
        );
        assert_relative_eq!(
            sigma_t.in_unit::<SquareCentimeter>(),
            6.652_458_705_1e-25,
            epsilon = 1e-34,
            max_relative = 1e-9
        );
    }

    #[test]
    fn low_energy_limit_approaches_thomson_from_below() {
        // At α ≈ 0.002 (E = 1 keV) Klein–Nishina must be within ~1% of Thomson and
        // strictly below it (σ_KN = σ_T(1 − 2α + …)).
        //
        // Evaluated in f64: the closed form has a (1+α)/α²·[big−big] cancellation
        // that is ill-conditioned as α→0, so this near-limit check requires f64
        // precision (f32 genericity is checked at a well-conditioned energy below).
        let sigma_t = thomson_cross_section::<f64>().into_base();
        let sigma_kn = klein_nishina_cross_section(photon_energy(0.001_f64)).into_base();
        assert!(sigma_kn < sigma_t, "KN must be below Thomson");
        assert_relative_eq!(sigma_kn / sigma_t, 1.0, max_relative = 1e-2);
    }

    #[test]
    fn cross_section_decreases_with_energy() {
        // Compton cross-section falls monotonically across the diagnostic→MV range.
        let energies = [0.03_f64, 0.1, 0.5, 1.25, 6.0, 18.0];
        let sigmas: Vec<f64> = energies
            .iter()
            .map(|&e| klein_nishina_cross_section(photon_energy(e)).into_base())
            .collect();
        for pair in sigmas.windows(2) {
            assert!(pair[1] < pair[0], "σ must decrease with energy: {pair:?}");
            assert!(pair[1] > 0.0, "σ must stay positive");
        }
    }

    #[test]
    fn energy_unit_conversion_preserves_compton_result() {
        let one_mev = klein_nishina_cross_section(photon_energy(1.0_f64)).into_base();
        let one_mev_in_ev =
            klein_nishina_cross_section(Energy::from_unit::<ElectronVolt>(1.0e6)).into_base();
        assert_relative_eq!(one_mev_in_ev, one_mev, max_relative = 1e-12);
    }

    #[test]
    fn six_mv_is_well_below_thomson() {
        // At 6 MeV Compton is far into the relativistic regime; σ ≪ σ_T.
        let ratio = klein_nishina_cross_section(photon_energy(6.0_f64)).into_base()
            / thomson_cross_section::<f64>().into_base();
        assert!(ratio < 0.2, "σ_KN(6 MeV)/σ_T = {ratio} should be ≪ 1");
        assert!(ratio > 0.0);
    }

    #[test]
    fn electrons_per_gram_matches_water() {
        // Water ⟨Z/A⟩ = 0.5551 → 3.343×10²³ e⁻/g = 3.343×10²⁶ e⁻/kg.
        let epg = electrons_per_gram(0.5551_f64);
        assert_relative_eq!(epg.per_gram(), 3.343e23, max_relative = 1e-3);
        let from_kg = ElectronsPerMass::from_per_kilogram(epg.per_gram() * 1.0e3);
        let e = photon_energy(1.0_f64);
        assert_relative_eq!(
            compton_mass_attenuation(e, epg).in_unit::<SquareCentimeterPerGram>(),
            compton_mass_attenuation(e, from_kg).in_unit::<SquareCentimeterPerGram>(),
            max_relative = 1e-14
        );
    }

    #[test]
    fn derived_compton_mu_over_rho_matches_water_nist_at_1mev() {
        // First-principles Compton μ/ρ for water at 1 MeV vs the NIST total
        // (0.0707 cm²/g), which is Compton-dominated (~99.8%) at this energy.
        // The derived Compton-only value must match to within ~2%.
        let epg = electrons_per_gram(0.5551_f64);
        let mu_over_rho = compton_mass_attenuation(photon_energy(1.0_f64), epg)
            .in_unit::<SquareCentimeterPerGram>();
        assert_relative_eq!(mu_over_rho, 0.0707, max_relative = 2e-2);
    }

    #[test]
    fn derived_mu_over_rho_decreases_with_energy() {
        let epg = electrons_per_gram(0.5551_f64);
        let low = compton_mass_attenuation(photon_energy(0.5_f64), epg)
            .in_unit::<SquareCentimeterPerGram>();
        let high = compton_mass_attenuation(photon_energy(6.0_f64), epg)
            .in_unit::<SquareCentimeterPerGram>();
        assert!(
            high < low && high > 0.0,
            "μ/ρ Compton must fall with energy"
        );
    }

    /// Agreement required between the single- and double-precision Klein-Nishina
    /// paths, in ulps of the narrower type.
    ///
    /// This is a differential bound, not a rounding bound: the two evaluations run
    /// the same expression at different widths, so the discrepancy is whatever the
    /// narrower evaluation accumulated. The closed form applies roughly a dozen
    /// multiplies, divides, and one `ln` to the fine-structure ratio, and the
    /// fixture deliberately sits at E = 0.1 `MeV` where alpha is about 0.2, away from
    /// the near-alpha-zero cancellation. Five hundred ulps of `f32` (about 6e-5)
    /// bounds that chain; it is stated as a multiple of epsilon rather than the
    /// former bare 1e-4 so the basis is visible and scales if the width changes.
    const KLEIN_NISHINA_CROSS_WIDTH_ULPS: f32 = 500.0;

    #[test]
    fn single_precision_cross_section_tracks_the_double_precision_reference() {
        let narrow = klein_nishina_cross_section(photon_energy(0.1_f32)).into_base();
        let wide = klein_nishina_cross_section(photon_energy(0.1_f64)).into_base();

        // Compton scattering never exceeds the Thomson limit.
        assert!(
            narrow < thomson_cross_section::<f32>().into_base(),
            "Klein-Nishina must stay below the Thomson cross-section"
        );

        // The two widths must agree to the narrower one's accumulated precision.
        assert_relative_eq!(
            f64::from(narrow) / wide,
            1.0,
            max_relative = f64::from(f32::EPSILON * KLEIN_NISHINA_CROSS_WIDTH_ULPS)
        );
    }

    #[test]
    fn numeric_total_matches_closed_form_cross_section() {
        // Quadrature of the KN differential must reproduce the closed-form total
        // cross-section — a differential validation of both the differential form
        // and the integrator.
        for &e in &[0.05_f64, 0.5, 1.25, 6.0] {
            let (numeric_total, _) = integrate_compton(e, 8192);
            assert_relative_eq!(
                numeric_total,
                klein_nishina_cross_section(photon_energy(e)).into_base(),
                max_relative = 1e-4
            );
        }
    }

    #[test]
    fn energy_transfer_is_bounded_and_grows_with_energy() {
        // σ_tr ≤ σ_total, the transfer fraction is in (0,1), and more energy is
        // transferred (fractionally) at higher photon energy.
        for &e in &[0.1_f64, 1.0, 6.0] {
            let (total, transfer) = integrate_compton(e, 4096);
            assert!(transfer > 0.0 && transfer < total, "E={e}");
        }
        let f_low = compton_mean_energy_transfer_fraction(photon_energy(0.1_f64));
        let f_high = compton_mean_energy_transfer_fraction(photon_energy(6.0_f64));
        assert!(f_low > 0.0 && f_low < 1.0);
        assert!(f_high > f_low, "transfer fraction must grow with energy");
    }

    #[test]
    fn derived_compton_mu_tr_matches_water_nist_at_1mev() {
        // First-principles Compton μ_tr/ρ for water at 1 MeV vs the NIST value
        // (≈0.0310 cm²/g, Compton-dominated). Validates the energy-transfer
        // integral against a published coefficient — within ~5%.
        let epg = electrons_per_gram(0.5551_f64);
        let mu_tr = compton_mass_energy_transfer(photon_energy(1.0_f64), epg)
            .in_unit::<SquareCentimeterPerGram>();
        assert_relative_eq!(mu_tr, 0.0310, max_relative = 5e-2);
    }

    proptest::proptest! {
        /// Klein–Nishina is positive and never exceeds the Thomson cross-section
        /// across the diagnostic→therapy energy range.
        #[test]
        fn kn_is_positive_and_below_thomson(e in 1e-3_f64..25.0) {
            let sigma = klein_nishina_cross_section(photon_energy(e)).into_base();
            let sigma_t = thomson_cross_section::<f64>().into_base();
            // Small tolerance on the upper bound for the near-α=0 cancellation.
            proptest::prop_assert!(sigma > 0.0 && sigma <= sigma_t * (1.0 + 1e-6), "σ={sigma}");
        }

        /// The cross-section decreases monotonically with photon energy.
        #[test]
        fn kn_decreases_with_energy(e in 0.05_f64..25.0, delta in 1e-3_f64..25.0) {
            let lo = klein_nishina_cross_section(photon_energy(e)).into_base();
            let hi = klein_nishina_cross_section(photon_energy(e + delta)).into_base();
            proptest::prop_assert!(hi <= lo);
        }

        /// Derived Compton μ/ρ is positive and scales linearly with electron
        /// density (doubling electrons/gram doubles μ/ρ).
        #[test]
        fn compton_mu_over_rho_scales_with_electron_density(
            e in 0.1_f64..25.0,
            epg in 1e22_f64..1e24,
        ) {
            let single = compton_mass_attenuation(photon_energy(e), ElectronsPerMass::from_per_gram(epg))
                .in_unit::<SquareCentimeterPerGram>();
            let double = compton_mass_attenuation(photon_energy(e), ElectronsPerMass::from_per_gram(epg * 2.0))
                .in_unit::<SquareCentimeterPerGram>();
            proptest::prop_assert!(single > 0.0);
            proptest::prop_assert!((double - 2.0 * single).abs() <= 1e-9 * (1.0 + double));
        }
    }
}
