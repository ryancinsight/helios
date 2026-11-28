//! Parallel-beam Radon forward transform (MVCT projection sinogram).

use aequitas::systems::si::{
    quantities::{Angle, Length},
    units::Millimeter,
};
use helios_domain::Volume;
use helios_math::{GeometryScalar, NumericElement, Point3, Ray, Vector3};
use helios_quantities::HeliosError;
use helios_solver::forward_project_ray;

/// A parallel-beam sinogram: line integrals `p(θ, s)` over typed projection
/// angles `θ` and signed detector offsets `s`, stored row-major
/// `[angle][offset]`.
#[derive(Debug, Clone, PartialEq)]
pub struct Sinogram<T: GeometryScalar> {
    angles: Vec<Angle<T>>,
    offsets: Vec<Length<T>>,
    data: Vec<T>,
}

impl<T: GeometryScalar> Sinogram<T> {
    pub(crate) fn readings(&self) -> &[T] {
        &self.data
    }

    /// Projection angles.
    #[must_use]
    pub fn angles(&self) -> &[Angle<T>] {
        &self.angles
    }

    /// Signed detector offsets.
    #[must_use]
    pub fn offsets(&self) -> &[Length<T>] {
        &self.offsets
    }

    /// `(n_angles, n_offsets)`.
    #[must_use]
    pub fn dims(&self) -> (usize, usize) {
        (self.angles.len(), self.offsets.len())
    }

    /// Line integral at `(angle_index, offset_index)`.
    #[must_use]
    pub fn get(&self, angle_index: usize, offset_index: usize) -> T {
        self.data[angle_index * self.offsets.len() + offset_index]
    }

    /// Build a sinogram from explicit geometry and row-major `[angle][offset]`
    /// readings (e.g. measured detector data or a noise-perturbed projection).
    ///
    /// # Errors
    /// [`HeliosError::InvalidDomainValue`] for empty axes, non-finite coordinates, shape overflow, or if `data.len() != angles.len() *
    /// offsets.len()`.
    pub fn from_readings(
        angles: Vec<Angle<T>>,
        offsets: Vec<Length<T>>,
        data: Vec<T>,
    ) -> Result<Self, HeliosError>
    where
        T: eunomia::UnitScalar,
    {
        let expected = crate::geometry::acquisition_size(&angles, &offsets)?;
        if data.len() != expected {
            return Err(HeliosError::InvalidDomainValue {
                field: "Sinogram::from_readings",
                value: data.len() as f64,
                reason: "reading count does not match angles × offsets",
            });
        }
        Ok(Self {
            angles,
            offsets,
            data,
        })
    }

    /// Apply `f` to every line-integral reading, preserving the geometry.
    ///
    /// `f` is called in row-major `[angle][offset]` order, so a stateful `f`
    /// (e.g. a seeded noise generator) is deterministic.
    #[must_use]
    pub fn map_readings<F: FnMut(T) -> T>(&self, mut f: F) -> Self {
        Self {
            angles: self.angles.clone(),
            offsets: self.offsets.clone(),
            data: self.data.iter().map(|&v| f(v)).collect(),
        }
    }
}

/// Parallel-beam Radon transform of the axial centre slice of `mu`.
///
/// For each projection angle `θ` and signed detector offset `s`, integrates `μ`
/// along the line `{ centre + s·(cosθ, sinθ) + t·(−sinθ, cosθ) }` in the axial
/// plane. `source_distance` places each ray's start well outside the grid;
/// `step` is the ray-march sampling step. Rays that miss record zero. The
/// geometric quantities are converted to millimetres and radians only at the
/// scalar trigonometry and ray-marching boundaries.
///
/// # Errors
/// Returns a domain error for empty or non-finite acquisition geometry,
/// invalid march lengths, or unrepresentable ray coordinates or integrals.
pub fn parallel_beam_radon<T: GeometryScalar + eunomia::UnitScalar>(
    mu: &Volume<T>,
    angles: &[Angle<T>],
    detector_offsets: &[Length<T>],
    source_distance: Length<T>,
    step: Length<T>,
) -> Result<Sinogram<T>, HeliosError> {
    let n = crate::geometry::acquisition_size(angles, detector_offsets)?;
    let (distance, step) = crate::geometry::march(mu.grid(), source_distance, step)?;
    let trig = crate::geometry::directions(angles);
    let data = project_rows(mu, &trig, detector_offsets, distance, step, n)?;
    Ok(Sinogram {
        angles: angles.to_vec(),
        offsets: detector_offsets.to_vec(),
        data,
    })
}

pub(crate) fn project_rows<T: GeometryScalar + eunomia::UnitScalar>(
    mu: &Volume<T>,
    trig: &[(T, T)],
    offsets: &[Length<T>],
    source_distance_mm: T,
    step_mm: T,
    n: usize,
) -> Result<Vec<T>, HeliosError> {
    let zero = <T as NumericElement>::ZERO;
    let centre = mu.grid().index_centre();
    let mut data = Vec::with_capacity(n);
    for &(cos_t, sin_t) in trig {
        let dir = Vector3::new(-sin_t, cos_t, zero);
        for &offset in offsets {
            let s = offset.in_unit::<Millimeter>();
            let origin = Point3::new(
                centre.x + s * cos_t - dir.x * source_distance_mm,
                centre.y + s * sin_t - dir.y * source_distance_mm,
                centre.z,
            );
            crate::geometry::finite_values(&[origin.x, origin.y], "radon.ray_origin_mm")?;
            let ray = Ray::try_new(origin, dir).map_err(|_| {
                crate::geometry::invalid("radon.direction", s.to_f64(), "invalid ray direction")
            })?;
            data.push(forward_project_ray(mu, &ray, step_mm).unwrap_or(zero));
        }
    }
    crate::geometry::finite_values(&data, "radon.integral")?;
    Ok(data)
}

#[cfg(test)]
mod tests {
    #![expect(
        clippy::unwrap_used,
        reason = "ratchet HELIOS-UNWRAP-1: pre-existing debt"
    )]
    use super::*;
    use aequitas::systems::si::units::Radian;
    use eunomia::assert_relative_eq;
    use helios_domain::VoxelGrid;
    use helios_math::Point3;

    fn angle(value: f64) -> Angle<f64> {
        Angle::from_unit::<Radian>(value)
    }

    fn length_mm(value: f64) -> Length<f64> {
        Length::from_unit::<Millimeter>(value)
    }

    /// Uniform-μ disk of radius `radius_mm` centred in a 0.5 mm grid, single axial
    /// slice. The fine voxel keeps the voxelized-circle vs analytical-circle
    /// staircase error below ~1% so the sinogram tolerance can be tight.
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
        let centre = (n - 1) as f64 * spacing / 2.0; // world centre (mm)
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

    #[test]
    fn disk_sinogram_matches_analytical_chord() {
        // p(θ,s) = μ₀·2√(R²−s²) (mm) · 0.1 (mm→cm), independent of θ.
        let mu0 = 0.04;
        let radius = 25.0;
        let vol = disk_phantom(mu0, radius);
        let angles = [
            angle(0.0),
            angle(std::f64::consts::FRAC_PI_4),
            angle(std::f64::consts::FRAC_PI_2),
        ];
        let offsets = [length_mm(-15.0), length_mm(0.0), length_mm(10.0)];
        let sino = parallel_beam_radon(&vol, &angles, &offsets, length_mm(400.0), length_mm(0.25))
            .expect("valid acquisition geometry");

        for (ai, _) in angles.iter().enumerate() {
            for (di, &offset) in offsets.iter().enumerate() {
                let s = offset.in_unit::<Millimeter>();
                let chord_mm = 2.0 * (radius * radius - s * s).sqrt();
                let expected = mu0 * chord_mm * 0.1;
                // ~2% tolerance: voxelized disk edge vs the analytical circle.
                assert_relative_eq!(sino.get(ai, di), expected, max_relative = 2e-2);
            }
        }
    }

    #[test]
    fn sinogram_is_angle_independent_for_a_disk() {
        let vol = disk_phantom(0.04, 25.0);
        let angles = [angle(0.0), angle(0.3), angle(1.1), angle(2.0)];
        let offsets = [length_mm(0.0)];
        let sino = parallel_beam_radon(&vol, &angles, &offsets, length_mm(400.0), length_mm(0.25))
            .expect("valid acquisition geometry");
        let central = sino.get(0, 0);
        for ai in 1..angles.len() {
            assert_relative_eq!(sino.get(ai, 0), central, max_relative = 2e-2);
        }
    }

    #[test]
    fn ray_outside_the_disk_reads_zero() {
        let vol = disk_phantom(0.04, 25.0);
        // Offset beyond the disk radius → the line misses the object.
        let sino = parallel_beam_radon(
            &vol,
            &[angle(0.0)],
            &[length_mm(30.0)],
            length_mm(400.0),
            length_mm(0.25),
        )
        .expect("valid acquisition geometry");
        assert_relative_eq!(sino.get(0, 0), 0.0, epsilon = 1e-9);
    }

    #[test]
    fn dims_and_indexing_are_consistent() {
        let vol = disk_phantom(0.04, 20.0);
        let sino = parallel_beam_radon(
            &vol,
            &[angle(0.0), angle(1.0)],
            &[length_mm(-5.0), length_mm(0.0), length_mm(5.0)],
            length_mm(400.0),
            length_mm(0.5),
        )
        .expect("valid acquisition geometry");
        assert_eq!(sino.dims(), (2, 3));
        assert_eq!(sino.angles().len(), 2);
        assert_eq!(sino.offsets().len(), 3);
    }

    #[test]
    fn from_readings_validates_length_and_map_preserves_geometry() {
        // Correct length constructs; wrong length errors.
        let ok = Sinogram::from_readings(
            vec![angle(0.0), angle(1.0)],
            vec![length_mm(-1.0), length_mm(1.0)],
            vec![1.0, 2.0, 3.0, 4.0],
        );
        let ok = ok.expect("matching angle, offset, and reading counts construct a sinogram");
        let bad = Sinogram::from_readings(
            vec![angle(0.0)],
            vec![length_mm(-1.0), length_mm(1.0)],
            vec![1.0],
        );
        match bad {
            Err(HeliosError::InvalidDomainValue {
                field,
                value,
                reason,
            }) => {
                assert_eq!(field, "Sinogram::from_readings");
                assert_eq!(value, 1.0);
                assert_eq!(reason, "reading count does not match angles × offsets");
            }
            Err(error) => panic!("unexpected error variant: {error:?}"),
            Ok(_) => panic!("mismatched reading count must be rejected"),
        }
        // map_readings preserves geometry and applies f in order.
        let doubled = ok.map_readings(|v| v * 2.0);
        assert_eq!(doubled.dims(), (2, 2));
        assert_eq!(doubled.get(1, 1), 8.0);
    }
}
