# Example: Compton Scattering Physics

<!-- generated-figure-start -->
![Figure 9.2 — Example: Compton Scattering Physics](../figures/ch09/fig02_example_compton_scattering_physics.svg)
*Figure 9.2 — Example: Compton Scattering Physics*
<!-- generated-figure-end -->

> **Source:** `crates/helios-physics/examples/compton_physics.rs`
>
> **Run:** `cargo run -p helios-physics --example compton_physics`

## Overview

Demonstrates the Klein–Nishina cross-section model that underpins MV photon transport in `helios-physics`. At megavoltage beam energies Compton scattering dominates (photoelectric and pair-production are secondary), so the Klein–Nishina formula is the central physics primitive.

| Verification | Expected result |
|---|---|
| KN → Thomson at 1 keV | ratio ≈ 1.0 (within 1 %) |
| Cross section monotonically decreasing | σ_KN(E₁) > σ_KN(E₂) for E₁ < E₂ |
| Energy-transfer fraction > 0.5 at 6 MeV | `f_tr(6 MeV) ≈ 0.644` |

## Key APIs

```text
use aequitas::systems::si::{quantities::Energy, units::MegaElectronVolt};
use helios_physics::{
    thomson_cross_section, klein_nishina_cross_section,
    compton_mean_energy_transfer_fraction, compton_mass_attenuation,
    compton_energy_transfer_cross_section, electrons_per_gram,
};

fn photon_energy(mev: f64) -> Energy<f64> {
    Energy::from_unit::<MegaElectronVolt>(mev)
}

let sigma_t = thomson_cross_section::<f64>();                           // Area (6.65e-29 m²/e⁻)
let sigma_kn = klein_nishina_cross_section(photon_energy(6.0));        // Area at 6 MeV
let f_tr = compton_mean_energy_transfer_fraction(photon_energy(6.0));  // ≈ 0.64
let e_per_g = electrons_per_gram(0.5551_f64);                          // ElectronsPerMass (water Z/A)
let mu_rho = compton_mass_attenuation(photon_energy(0.1), e_per_g);     // cm²/g at 100 keV
```

## Physics Background

The Klein–Nishina total cross-section per electron is:
```text
σ_KN = 2πr_e² { (1+α)/α² [ 2(1+α)/(1+2α) - ln(1+2α)/α ]
                + ln(1+2α)/(2α) - (1+3α)/(1+2α)² }
```
where `α = E / m_e c²` (photon energy in electron-rest-mass units, `m_e c² = 0.511 MeV`) and `r_e = 2.818 × 10⁻¹⁵ m` is the classical electron radius.

As `α → 0` this reduces to the Thomson limit `σ_T = (8/3)π r_e² ≈ 6.652 × 10⁻²⁹ m²`.

The limiting value is independently checkable with a self-contained Rust
calculation:

```rust
fn main() {
    let electron_radius_m = 2.817_940_320_5e-15_f64;
    let sigma_t = 8.0 * std::f64::consts::PI * electron_radius_m.powi(2) / 3.0;

    // The 1e-38 bound exceeds the 2.4e-39 first-order uncertainty from the
    // final supplied electron-radius digit and covers f64 rounding.
    assert!((sigma_t - 6.652_458_705_1e-29).abs() < 1e-38);
}
```

## Book Chapter

[← Mass Attenuation and Photon Cross Sections](../dose_attenuation.md)
