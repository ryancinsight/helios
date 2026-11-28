//! Filtered back-projection (FBP) reconstruction of a parallel-beam sinogram.
//!
//! Inverts the [`Sinogram`] Radon transform: each projection is convolved with
//! the Ram-Lak ramp filter, then back-projected across all angles onto the
//! reconstruction grid. Detector pitch is converted to **cm** for the ramp to
//! match the projector's cm line integral, so the reconstruction recovers the
//! linear attenuation `μ` (cm⁻¹) directly.
//!
//! Accepts a complete uniform half-turn modulo π, in any row order, and equally spaced
//! detector offsets in either direction — the standard parallel-beam FBP sampling.
//!
//! The ramp-filter stage — the reconstruction's only super-linear-cost step — is
//! performed in the frequency domain through the Atlas transform provider; see
//! the `ramp` module. It runs in `f64` regardless of the sinogram's storage
//! width, which enters only at the boundary conversion.

use crate::radon::Sinogram;
use crate::ramp::{ram_lak_kernel, ramp_filter_rows, RampMethod};
use helios_domain::{Volume, VoxelGrid};
use helios_math::GeometryScalar;
use helios_quantities::constants::MM_PER_CM;
use helios_quantities::HeliosError;

/// Reconstruct the axial `μ` slice from `sinogram` onto `recon` by filtered
/// back-projection.
///
/// The reconstruction grid's axial centre is taken as the rotation centre (the
/// same centre the forward projection used). Values recover linear attenuation
/// `μ` (cm⁻¹).
///
/// # Errors
/// Returns a domain error for unsupported detector or angular sampling, invalid
/// world coordinates, or non-finite readings, filter values or output voxels.
pub fn filtered_back_projection<T: GeometryScalar + eunomia::UnitScalar>(
    sinogram: &Sinogram<T>,
    recon: &VoxelGrid<T>,
) -> Result<Volume<T>, HeliosError> {
    let plan = crate::geometry::ReconstructionPlan::new(sinogram, recon)?;
    let weight = plan.fbp_weight()?;
    let (n_ang, n_off) = sinogram.dims();
    let ds_cm = plan.pitch_mm.to_f64().abs() / MM_PER_CM;
    let inv_sq = (ds_cm * ds_cm).recip();
    if !inv_sq.is_finite() || inv_sq == 0.0 {
        return Err(crate::geometry::invalid(
            "fbp.pitch_cm",
            ds_cm,
            "ramp normalization must be representable",
        ));
    }

    // Ramp-filter the projections: rows[a * n_off + i] = Δs · Σ_k p[a][k]·h[i−k].
    if isize::try_from(n_off - 1)
        .ok()
        .and_then(|lag| lag.checked_mul(lag))
        .is_none()
        || n_off
            .checked_mul(3)
            .and_then(|len| core::alloc::Layout::array::<f64>(len).ok())
            .is_none()
        || core::alloc::Layout::array::<f64>(sinogram.readings().len()).is_err()
    {
        return Err(crate::geometry::invalid(
            "fbp.dimensions",
            T::from_count(n_off).to_f64(),
            "ramp workspace or squared tap index overflows",
        ));
    }
    let mut rows: Vec<_> = sinogram.readings().iter().map(|v| v.to_f64()).collect();
    let kernel = ram_lak_kernel(n_off, ds_cm);
    ramp_filter_rows(&mut rows, n_ang, n_off, &kernel, ds_cm, RampMethod::Auto);
    let filtered: Vec<T> = rows
        .iter()
        .map(|v| <T as GeometryScalar>::from_f64(*v))
        .collect();

    // Back-project the ramp-filtered rows, weighted by the angular step Δθ.
    crate::geometry::finite_values(&filtered, "fbp.filtered_reading")?;
    let volume = crate::backproject::back_project_rows(&plan, &filtered, recon, weight);
    crate::geometry::finite_values(volume.as_slice(), "fbp.voxel")?;
    Ok(volume)
}

#[cfg(test)]
mod tests {
    #![expect(
        clippy::unwrap_used,
        reason = "ratchet HELIOS-UNWRAP-1: pre-existing debt"
    )]
    use super::*;
    use crate::radon::parallel_beam_radon;
    use aequitas::systems::si::quantities::{Angle, Length};
    use aequitas::systems::si::units::{Millimeter, Radian};
    use eunomia::assert_relative_eq;
    use helios_math::Point3;
    use helios_math::ShippedScalar;

    fn disk_phantom(mu0: f64, radius_mm: f64) -> Volume<f64> {
        let n = 161;
        let spacing = 0.5;
        let grid = VoxelGrid::axis_aligned(
            [n, n, 1],
            [
                Length::from_unit::<Millimeter>(spacing),
                Length::from_unit::<Millimeter>(spacing),
                Length::from_unit::<Millimeter>(spacing),
            ],
            Point3::new(0.0, 0.0, 0.0),
        )
        .unwrap();
        let centre = (n - 1) as f64 * spacing / 2.0;
        Volume::from_shape_fn(grid, move |idx| {
            let dx = idx[0] as f64 * spacing - centre;
            let dy = idx[1] as f64 * spacing - centre;
            if (dx * dx + dy * dy).sqrt() <= radius_mm {
                mu0
            } else {
                0.0
            }
        })
    }

    // Recon grid: 2 mm slice, centre aligned with the phantom centre (40 mm).
    fn recon_grid() -> VoxelGrid<f64> {
        VoxelGrid::axis_aligned(
            [41, 41, 1],
            [Length::from_unit::<Millimeter>(2.0); 3],
            Point3::new(0.0, 0.0, 0.0),
        )
        .unwrap()
    }

    fn uniform_angles(n: usize) -> Vec<Angle<f64>> {
        (0..n)
            .map(|a| Angle::from_unit::<Radian>(a as f64 * std::f64::consts::PI / n as f64))
            .collect()
    }

    fn uniform_offsets(half_mm: f64, n: usize) -> Vec<Length<f64>> {
        let ds = 2.0 * half_mm / (n - 1) as f64;
        (0..n)
            .map(|j| Length::from_unit::<Millimeter>(-half_mm + j as f64 * ds))
            .collect()
    }

    #[test]
    fn fbp_round_trip_recovers_disk_attenuation() {
        // disk μ=0.04 cm⁻¹, R=25 mm → radon → FBP recovers μ at the centre and
        // ~0 in the background.
        let mu0 = 0.04;
        let phantom = disk_phantom(mu0, 25.0);
        let angles = uniform_angles(180);
        let offsets = uniform_offsets(45.0, 181);
        let sino = parallel_beam_radon(
            &phantom,
            &angles,
            &offsets,
            Length::from_unit::<Millimeter>(400.0),
            Length::from_unit::<Millimeter>(0.25),
        )
        .expect("valid acquisition geometry");
        let recon =
            filtered_back_projection(&sino, &recon_grid()).expect("valid acquisition geometry");

        // Centre pixel (world 40,40) ≈ μ₀ within FBP tolerance.
        let centre = recon.get(20, 20, 0).unwrap();
        assert_relative_eq!(centre, mu0, max_relative = 0.15);
        // A pixel well inside the disk is also ≈ μ₀ (uniform interior).
        let inner = recon.get(23, 20, 0).unwrap(); // world (46,40), ~6 mm off-centre
        assert_relative_eq!(inner, mu0, max_relative = 0.2);
        // Background well outside the disk is near zero.
        let background = recon.get(2, 2, 0).unwrap(); // world (4,4)
        assert!(
            background.abs() < 0.1 * mu0,
            "background {background} not ~0"
        );
    }

    #[test]
    fn mvct_reconstruction_quality_metrics() {
        // End-to-end MVCT image-quality gate: reconstruct the disk and quantify
        // accuracy (interior mean vs μ₀), background suppression, contrast, and CNR
        // with the helios-analysis metrics.
        use helios_analysis::{contrast_to_noise_ratio, michelson_contrast, roi_statistics};
        let mu0 = 0.04;
        let phantom = disk_phantom(mu0, 25.0);
        let angles = uniform_angles(180);
        let offsets = uniform_offsets(45.0, 181);
        let sino = parallel_beam_radon(
            &phantom,
            &angles,
            &offsets,
            Length::from_unit::<Millimeter>(400.0),
            Length::from_unit::<Millimeter>(0.25),
        )
        .expect("valid acquisition geometry");
        let recon =
            filtered_back_projection(&sino, &recon_grid()).expect("valid acquisition geometry");

        // Interior ROI (well inside the 25 mm disk around centre voxel 20,20):
        // reconstruction accuracy — mean recovers μ₀ within FBP tolerance.
        let interior = roi_statistics(&recon, [18, 18, 0], [23, 23, 1]);
        assert_relative_eq!(interior.mean, mu0, max_relative = 0.15);

        // Background ROI (corner, far outside the disk): near zero.
        let background = roi_statistics(&recon, [0, 0, 0], [5, 5, 1]);
        assert!(
            background.mean.abs() < 0.1 * mu0,
            "background mean {} not ~0",
            background.mean
        );

        // Contrast disk-vs-air is near 1; CNR shows the disk is clearly detectable
        // above the interior reconstruction ripple.
        let contrast = michelson_contrast(interior.mean, background.mean.abs());
        assert!(
            contrast > 0.85,
            "disk/background contrast {contrast} too low"
        );
        let cnr = contrast_to_noise_ratio(interior.mean, background.mean, interior.std);
        assert!(cnr > 1.0, "cnr {cnr} indicates the disk is not detectable");
    }

    #[test]
    fn quantum_noise_degrades_recon_and_scales_with_flux() {
        // End-to-end MVCT noise: inject quantum noise into the disk sinogram, then
        // measure the reconstructed interior noise (roi std). Noise must exceed the
        // (near-zero) noiseless recon ripple, and higher photon flux must lower it.
        use crate::noise::add_quantum_noise;
        use helios_analysis::roi_statistics;
        let mu0 = 0.04;
        let phantom = disk_phantom(mu0, 25.0);
        let angles = uniform_angles(180);
        let offsets = uniform_offsets(45.0, 181);
        let clean_sino = parallel_beam_radon(
            &phantom,
            &angles,
            &offsets,
            Length::from_unit::<Millimeter>(400.0),
            Length::from_unit::<Millimeter>(0.25),
        )
        .expect("valid acquisition geometry");

        let interior = [18usize, 18, 0];
        let interior_hi = [23usize, 23, 1];
        let clean_std = roi_statistics(
            &filtered_back_projection(&clean_sino, &recon_grid())
                .expect("valid acquisition geometry"),
            interior,
            interior_hi,
        )
        .std;

        // Low flux → visible noise; high flux → less. Both exceed the clean ripple.
        let low = add_quantum_noise(&clean_sino, 1.0e4, 20_260_701)
            .expect("forward projection produces valid optical depths");
        let high = add_quantum_noise(&clean_sino, 1.0e6, 20_260_701)
            .expect("forward projection produces valid optical depths");
        let std_low = roi_statistics(
            &filtered_back_projection(&low, &recon_grid()).expect("valid acquisition geometry"),
            interior,
            interior_hi,
        )
        .std;
        let std_high = roi_statistics(
            &filtered_back_projection(&high, &recon_grid()).expect("valid acquisition geometry"),
            interior,
            interior_hi,
        )
        .std;

        assert!(
            std_low > clean_std,
            "noisy recon std {std_low} not > clean {clean_std}"
        );
        assert!(
            std_low > std_high,
            "lower flux must be noisier: {std_low} !> {std_high}"
        );
    }

    /// Reconstruction accuracy tolerated at the centre of a uniform disk.
    ///
    /// This is a **reconstruction** bound, not a rounding bound, so it is not
    /// derived from `T::EPSILON`. Filtered back-projection from 90 views over 121
    /// offsets onto a coarser 41x41 grid carries discretization and ramp-filter
    /// error orders of magnitude above any float width, and the same bound is
    /// therefore correct for every shipped width. Tightening it toward epsilon
    /// would test the sampling geometry rather than the reconstruction.
    const RECONSTRUCTION_TOLERANCE: f64 = 0.2;

    /// Asserts FBP recovers a disk phantom's attenuation in one scalar width.
    fn filtered_back_projection_recovers_disk_attenuation<T>()
    where
        T: ShippedScalar + helios_math::GeometryScalar,
    {
        let cast = <T as helios_math::FloatElement>::from_f64;
        let zero = cast(0.0);
        let n = 161;
        let spacing = cast(0.5);
        let grid = VoxelGrid::<T>::axis_aligned(
            [n, n, 1],
            [Length::from_unit::<Millimeter>(spacing); 3],
            Point3::new(zero, zero, zero),
        )
        .expect("valid axis-aligned grid");

        let mu = cast(0.04);
        let centre_offset = cast((n - 1) as f64 * 0.5 / 2.0);
        let radius = cast(25.0);
        let phantom = Volume::from_shape_fn(grid, move |idx| {
            let dx = cast(idx[0] as f64) * spacing - centre_offset;
            let dy = cast(idx[1] as f64) * spacing - centre_offset;
            if (dx * dx + dy * dy).sqrt() <= radius {
                mu
            } else {
                zero
            }
        });

        let angles: Vec<Angle<T>> = (0..90)
            .map(|a| Angle::from_unit::<Radian>(cast(f64::from(a) * std::f64::consts::PI / 90.0)))
            .collect();
        let offsets: Vec<Length<T>> = (0..121)
            .map(|j| Length::from_unit::<Millimeter>(cast(-45.0 + f64::from(j) * 90.0 / 120.0)))
            .collect();
        let sinogram = parallel_beam_radon(
            &phantom,
            &angles,
            &offsets,
            Length::from_unit::<Millimeter>(cast(400.0)),
            Length::from_unit::<Millimeter>(cast(0.5)),
        )
        .expect("valid acquisition geometry");

        let recon_grid = VoxelGrid::<T>::axis_aligned(
            [41, 41, 1],
            [Length::from_unit::<Millimeter>(cast(2.0)); 3],
            Point3::new(zero, zero, zero),
        )
        .expect("valid reconstruction grid");
        let recon =
            filtered_back_projection(&sinogram, &recon_grid).expect("valid acquisition geometry");

        assert_relative_eq!(
            recon.get(20, 20, 0).unwrap(),
            mu,
            max_relative = cast(RECONSTRUCTION_TOLERANCE)
        );
    }

    #[test]
    fn filtered_back_projection_recovers_disk_attenuation_in_single_precision() {
        filtered_back_projection_recovers_disk_attenuation::<f32>();
    }

    #[test]
    fn filtered_back_projection_recovers_disk_attenuation_in_double_precision() {
        filtered_back_projection_recovers_disk_attenuation::<f64>();
    }
}
