//! MVCT quantum (photon-counting) noise model for projection sinograms.
//!
//! A physical MVCT detector measures a transmitted photon count
//! `N = N₀·exp(−τ)` for an incident fluence of `N₀` photons per ray and a line
//! integral `τ`. Photon counting is Poisson, so `N` carries variance `N`; the
//! reconstructed line integral `τ' = −ln(N'/N₀)` inherits noise that **grows with
//! attenuation** — the hallmark of CT/MVCT quantum noise. This module injects that
//! noise deterministically (seeded) so noisy reconstructions can be produced and
//! the [`image_quality`](../../helios_analysis/image_quality/index.html) noise/CNR
//! metrics exercised end-to-end.
//!
//! Photon counts in the diagnostic/MV regime are large (`N ≫ 20`), so the Poisson
//! draw uses the Gaussian approximation `N' = N + √N·z`, `z ~ 𝒩(0,1)` (exact in
//! the large-count limit; error `O(1/√N)`). Sampling is done in `f64` — the noise
//! model's natural precision — and cast back to the sinogram's scalar type.
//! Replay fixes Tyche's stream version and the `SplitMix64` algorithm in the
//! sampler type; changing either deliberately selects a different noise field.

use crate::radon::Sinogram;
use aequitas::systems::si::quantities::Dimensionless;
use helios_math::GeometryScalar;
use helios_solver::transmission_of;
use hyperion::TransportError;
use tyche_core::{HermesSampler, Seed, SplitMix64};

/// Add MVCT quantum noise to a sinogram of line integrals `τ`, returning the
/// noise-perturbed sinogram.
///
/// For each reading: `N = photons_per_ray·exp(−τ)`, draw `N' = N + √N·z`
/// (`z ~ 𝒩(0,1)`), clamp to `≥ 1` photon, and return `τ' = −ln(N'/photons_per_ray)`.
/// By error propagation the per-reading noise variance is `Var(τ') ≈ exp(τ)/N₀`,
/// so noise rises with attenuation and falls as `1/N₀` — the analytical oracle in
/// the tests. Deterministic in `seed`; row-major `[angle][offset]` order maps
/// directly to Tyche's logical sample index.
///
/// # Panics
/// Does not panic; `photons_per_ray` should be positive (a non-positive value
/// yields a degenerate all-`NaN`/`Inf` sinogram, the caller's contract).
///
/// # Errors
///
/// Returns [`TransportError`] if a sinogram reading is a negative or non-finite
/// optical depth.
pub fn add_quantum_noise<T: GeometryScalar + eunomia::UnitScalar>(
    sinogram: &Sinogram<T>,
    photons_per_ray: f64,
    seed: u64,
) -> Result<Sinogram<T>, TransportError<f64>> {
    let seed = Seed::new(seed);
    // One consecutive Tyche sample per row-major reading, always draw zero.
    // Keep scratch independent of both projection dimensions.
    let mut normals = [0.0; 128];
    let mut readings = Vec::with_capacity(sinogram.readings().len());
    for block in sinogram.readings().chunks(normals.len()) {
        let first = readings.len() as u64;
        let draws = &mut normals[..block.len()];
        HermesSampler::<f64, SplitMix64>::fill_normal(seed, first, 0, draws)
            .expect("sample indices are bounded by the sinogram slice length");
        for (&depth, &gaussian) in block.iter().zip(draws.iter()) {
            let transmission =
                transmission_of(Dimensionless::from_base(depth.to_f64()))?.into_base();
            let expected = photons_per_ray * transmission;
            let noisy = expected + expected.sqrt() * gaussian;
            let counts = noisy.max(1.0);
            readings.push(<T as GeometryScalar>::from_f64(
                -(counts / photons_per_ray).ln(),
            ));
        }
    }
    Ok(Sinogram::from_readings(
        sinogram.angles().to_vec(),
        sinogram.offsets().to_vec(),
        readings,
    )
    .expect("invariant: one noisy reading is produced for each sinogram cell"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use aequitas::systems::si::{
        quantities::{Angle, Length},
        units::{Millimeter, Radian},
    };
    use helios_math::ShippedScalar;

    #[test]
    fn row_major_noise_matches_scalar_across_blocks_and_tails() {
        let offsets = (0..91)
            .map(|i| Length::from_unit::<Millimeter>(f64::from(i)))
            .collect();
        let angles = (0..3)
            .map(|i| Angle::from_unit::<Radian>(f64::from(i)))
            .collect();
        let clean = Sinogram::from_readings(
            angles,
            offsets,
            (0..273).map(|i| f64::from(i) / 128.0).collect(),
        )
        .expect("valid sinogram");
        for seed in [0, 42, u64::MAX] {
            let noisy = add_quantum_noise(&clean, 1e4, seed).expect("valid depths");
            for (i, &reading) in noisy.readings().iter().enumerate() {
                let expected = 1e4
                    * transmission_of(Dimensionless::from_base(clean.get(i / 91, i % 91)))
                        .expect("valid depth")
                        .into_base();
                let z =
                    tyche_core::StandardNormal::<f64, SplitMix64>::at(Seed::new(seed), i as u64, 0);
                let reference = -((expected + expected.sqrt() * z).max(1.0) / 1e4).ln();
                assert_eq!(reading.to_bits(), reference.to_bits());
            }
        }
    }

    // Constant-τ sinogram of `n` readings (1 angle × n offsets), for statistics.
    fn constant_sinogram(tau: f64, n: usize) -> Sinogram<f64> {
        let offsets: Vec<Length<f64>> = (0..n)
            .map(|i| Length::from_unit::<Millimeter>(i as f64))
            .collect();
        Sinogram::from_readings(vec![Angle::from_unit::<Radian>(0.0)], offsets, vec![tau; n])
            .expect("valid sinogram")
    }

    fn mean_and_var(sino: &Sinogram<f64>) -> (f64, f64) {
        let (_, n_off) = sino.dims();
        let vals: Vec<f64> = (0..n_off).map(|j| sino.get(0, j)).collect();
        let n = vals.len() as f64;
        let mean = vals.iter().sum::<f64>() / n;
        let var = vals.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / n;
        (mean, var)
    }

    #[test]
    fn same_seed_is_deterministic_different_seed_differs() {
        let clean = constant_sinogram(0.5, 256);
        let a = add_quantum_noise(&clean, 1.0e4, 42).expect("valid optical depths");
        let b = add_quantum_noise(&clean, 1.0e4, 42).expect("valid optical depths");
        let c = add_quantum_noise(&clean, 1.0e4, 43).expect("valid optical depths");
        assert_eq!(a, b, "same seed must reproduce exactly");
        assert_ne!(a, c, "different seed must differ");
    }

    #[test]
    fn tyche_seed_mapping_is_pinned() {
        let clean = constant_sinogram(0.5, 1);
        let noisy = add_quantum_noise(&clean, 1.0e4, 42).expect("valid optical depths");
        assert_eq!(SplitMix64::VERSION.get(), 2);
        assert_eq!(noisy.get(0, 0).to_bits(), 0x3FDE_CF39_220D_DC6B);
    }

    #[test]
    fn stream_v2_product_noise_matches_independent_reference() {
        // Independent integer Mix13 and Box-Muller evaluation, followed by
        // N=10000 exp(-0.5), N'=N+sqrt(N)z, and -ln(N'/10000).
        // No bounded rejection occurs in this path; the v1 bits stay valid.
        let expected = [
            0.481_397_898_918_152_4,
            0.481_665_333_703_032_16,
            0.509_714_387_328_227_7,
            0.496_820_148_940_035_46,
        ];
        let noisy =
            add_quantum_noise(&constant_sinogram(0.5, 4), 1.0e4, 42).expect("valid optical depths");
        assert_eq!(SplitMix64::VERSION.get(), 2);
        for (index, target) in expected.into_iter().enumerate() {
            let actual = noisy.get(0, index);
            assert!(
                (actual - target).abs() <= 32.0 * f64::EPSILON,
                "reading {index}: {actual} versus {target}"
            );
        }
    }

    #[test]
    fn high_flux_limit_recovers_clean_line_integrals() {
        // As N₀ → ∞ the relative noise 1/√N → 0, so τ' → τ.
        let clean = constant_sinogram(0.7, 128);
        let noisy = add_quantum_noise(&clean, 1.0e14, 7).expect("valid optical depths");
        for j in 0..128 {
            assert!(
                (noisy.get(0, j) - 0.7).abs() < 1e-5,
                "reading {j} not ~clean"
            );
        }
    }

    #[test]
    fn noise_variance_matches_photon_statistics() {
        // Var(τ') ≈ exp(τ)/N₀. Ensemble of n independent readings; sample variance
        // has relative error √(2/n) ≈ 1% at n = 20000 → 10% tolerance is safe.
        let tau0 = 0.5;
        let n0 = 1.0e4;
        let noisy = add_quantum_noise(&constant_sinogram(tau0, 20_000), n0, 2024)
            .expect("valid optical depths");
        let (mean, var) = mean_and_var(&noisy);
        let expected_var = tau0.exp() / n0;
        assert!(
            (var / expected_var - 1.0).abs() < 0.10,
            "sample var {var:.3e} vs analytical {expected_var:.3e}"
        );
        // Mean is ~unbiased (bias ~ 1/2N ≪ std/√n).
        assert!((mean - tau0).abs() < 3e-3, "mean {mean} biased from {tau0}");
    }

    #[test]
    fn noise_grows_with_attenuation() {
        // Var(τ') = exp(τ)/N₀ increases with τ: a thicker path is noisier.
        let n0 = 1.0e4;
        let low = add_quantum_noise(&constant_sinogram(0.2, 20_000), n0, 1)
            .expect("valid optical depths");
        let high = add_quantum_noise(&constant_sinogram(1.5, 20_000), n0, 1)
            .expect("valid optical depths");
        let (_, var_low) = mean_and_var(&low);
        let (_, var_high) = mean_and_var(&high);
        assert!(
            var_high > var_low * 2.0,
            "high-τ noise {var_high:.3e} should dominate low-τ {var_low:.3e}"
        );
    }

    /// Departure from the clean sinogram tolerated at the high-flux limit.
    ///
    /// This is a **statistical** bound, not a rounding one, so it is not derived
    /// from `T::EPSILON`. Quantum noise on `N` detected photons has relative
    /// standard deviation `1/sqrt(N)`; at flux 1e12 through optical depth 0.5,
    /// `N ~ 6e11`, so one sigma is about 1.3e-6. A bound of 1e-3 is several
    /// hundred sigma, chosen deliberately loose so a seeded draw cannot flake,
    /// and it is still three orders of magnitude below the 0.5 signal.
    const HIGH_FLUX_TOLERANCE: f64 = 1.0e-3;

    /// Asserts noise determinism and the high-flux limit in one scalar width.
    fn quantum_noise_is_seeded_and_vanishes_at_high_flux<T>()
    where
        T: ShippedScalar + helios_math::GeometryScalar,
    {
        // GeometryScalar and FloatElement both define `from_f64`; name the
        // one that performs the literal conversion so the call is unambiguous.
        let cast = <T as helios_math::FloatElement>::from_f64;
        let offsets: Vec<Length<T>> = (0..64)
            .map(|i| Length::from_unit::<Millimeter>(cast(f64::from(i))))
            .collect();
        let optical_depth = cast(0.5);
        let clean = Sinogram::from_readings(
            vec![Angle::from_unit::<Radian>(cast(0.0))],
            offsets,
            vec![optical_depth; 64],
        )
        .expect("well-formed sinogram readings");

        // Same seed, same draw: the generator is reproducible.
        let first = add_quantum_noise(&clean, 1.0e4, 99).expect("valid optical depths");
        let second = add_quantum_noise(&clean, 1.0e4, 99).expect("valid optical depths");
        assert_eq!(first, second);

        // As flux grows the noisy sinogram converges on the clean one.
        let high_flux = add_quantum_noise(&clean, 1.0e12, 99).expect("valid optical depths");
        let departure = (high_flux.get(0, 0) - optical_depth).abs();
        assert!(
            departure < cast(HIGH_FLUX_TOLERANCE),
            "high-flux departure {departure:?} exceeds the statistical bound"
        );
    }

    #[test]
    fn quantum_noise_is_seeded_and_vanishes_at_high_flux_in_single_precision() {
        quantum_noise_is_seeded_and_vanishes_at_high_flux::<f32>();
    }

    #[test]
    fn quantum_noise_is_seeded_and_vanishes_at_high_flux_in_double_precision() {
        quantum_noise_is_seeded_and_vanishes_at_high_flux::<f64>();
    }

    #[test]
    fn negative_optical_depth_is_rejected() {
        let error = add_quantum_noise(&constant_sinogram(-0.1, 1), 1.0e4, 7)
            .expect_err("negative optical depth must fail");
        assert!(matches!(
            error,
            TransportError::InvalidValue {
                field: hyperion::ValueKind::OpticalDepth,
                ..
            }
        ));
    }
}
