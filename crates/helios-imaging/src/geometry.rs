//! Acquisition and algorithm-specific sampling checks at the imaging boundary.

use crate::radon::Sinogram;
use aequitas::systems::si::{
    quantities::{Angle, Length},
    units::{Millimeter, Radian},
};
use helios_domain::VoxelGrid;
use helios_math::{GeometryScalar, NumericElement};
use helios_quantities::HeliosError;

pub(crate) fn invalid(field: &'static str, value: f64, reason: &'static str) -> HeliosError {
    HeliosError::InvalidDomainValue {
        field,
        value,
        reason,
    }
}

pub(crate) fn acquisition_size<T: GeometryScalar + eunomia::UnitScalar>(
    angles: &[Angle<T>],
    offsets: &[Length<T>],
) -> Result<usize, HeliosError> {
    if angles.is_empty() || offsets.is_empty() {
        return Err(invalid(
            "sinogram.dimensions",
            0.0,
            "each axis needs at least one sample",
        ));
    }
    for angle in angles {
        let rad = angle.in_unit::<Radian>();
        if !rad.is_finite() {
            return Err(invalid(
                "sinogram.angle_rad",
                rad.to_f64(),
                "expected a finite angle",
            ));
        }
    }
    for offset in offsets {
        let mm = offset.in_unit::<Millimeter>();
        if !mm.is_finite() {
            return Err(invalid(
                "sinogram.offset_mm",
                mm.to_f64(),
                "expected a finite detector coordinate",
            ));
        }
    }
    angles
        .len()
        .checked_mul(offsets.len())
        .filter(|&n| core::alloc::Layout::array::<T>(n).is_ok())
        .ok_or_else(|| {
            invalid(
                "sinogram.dimensions",
                f64::INFINITY,
                "reading buffer size overflow",
            )
        })
}

pub(crate) fn finite_values<T: GeometryScalar>(
    values: &[T],
    field: &'static str,
) -> Result<(), HeliosError> {
    if let Some(value) = values.iter().find(|v| !v.is_finite()) {
        return Err(invalid(field, value.to_f64(), "expected finite samples"));
    }
    Ok(())
}

/// World-space corners suffice for the affine grid; reject overflow in the
/// subtraction and projection as well as a non-finite world coordinate.
pub(crate) fn grid_span<T: GeometryScalar>(grid: &VoxelGrid<T>) -> Result<T, HeliosError> {
    let [nx, ny, nz] = grid.dims();
    let c = grid.index_centre();
    let mut radius = <T as NumericElement>::ZERO;
    for i in [0, nx - 1] {
        for j in [0, ny - 1] {
            for k in [0, nz - 1] {
                let p = grid.voxel_center(i, j, k);
                let r = (p.x - c.x).abs() + (p.y - c.y).abs() + (p.z - c.z).abs();
                if !r.is_finite() {
                    return Err(invalid(
                        "grid.extent_mm",
                        r.to_f64(),
                        "world coordinates and displacements must be finite",
                    ));
                }
                if r > radius {
                    radius = r;
                }
            }
        }
    }
    let span = radius + radius;
    if !span.is_finite() {
        return Err(invalid(
            "grid.extent_mm",
            span.to_f64(),
            "grid diameter must be finite",
        ));
    }
    Ok(span)
}

pub(crate) fn march<T: GeometryScalar + eunomia::UnitScalar>(
    grid: &VoxelGrid<T>,
    source: Length<T>,
    step: Length<T>,
) -> Result<(T, T), HeliosError> {
    let distance = source.in_unit::<Millimeter>();
    let step = step.in_unit::<Millimeter>();
    for (v, field) in [
        (distance, "radon.source_distance_mm"),
        (step, "radon.step_mm"),
    ] {
        if !v.is_finite() || v <= <T as NumericElement>::ZERO {
            return Err(invalid(
                field,
                v.to_f64(),
                "expected a finite positive length",
            ));
        }
    }
    // Conservative bound for this acquisition before the solver constructs
    // ray-specific counts. H-132/H-130 own the exact per-ray count conversion.
    let count = grid_span(grid)? * step.recip();
    if !count.is_finite() || count.ceil() >= T::from_count(usize::MAX) {
        return Err(invalid(
            "radon.sample_count",
            count.to_f64(),
            "grid span divided by step must fit a march count",
        ));
    }
    Ok((distance, step))
}

pub(crate) fn directions<T: GeometryScalar + eunomia::UnitScalar>(
    angles: &[Angle<T>],
) -> Vec<(T, T)> {
    angles
        .iter()
        .map(|a| {
            let t = a.in_unit::<Radian>();
            (t.cos(), t.sin())
        })
        .collect()
}

/// Rounding allowance in bins, capped independently of acquisition size.
/// This admits roundoff in quantity conversion without fitting away detector jitter.
fn tolerance<T: GeometryScalar>(n: usize) -> f64 {
    (16.0 * T::EPSILON.to_f64() * T::from_count(n).to_f64()).min(1e-3)
}

pub(crate) struct ReconstructionPlan<T: GeometryScalar> {
    pub(crate) trig: Vec<(T, T)>,
    pub(crate) first_mm: T,
    pub(crate) last_mm: T,
    pub(crate) pitch_mm: T,
    pub(crate) inverse_pitch: T,
    pub(crate) detectors: usize,
}

impl<T: GeometryScalar + eunomia::UnitScalar> ReconstructionPlan<T> {
    pub(crate) fn new(sino: &Sinogram<T>, grid: &VoxelGrid<T>) -> Result<Self, HeliosError> {
        grid_span(grid)?;
        let zero = <T as NumericElement>::ZERO;
        let one = <T as NumericElement>::ONE;
        let normal = grid
            .pose()
            .transform_vector(helios_math::Vector3::new(zero, zero, one));
        if grid.dims()[2] != 1 || normal.x != zero || normal.y != zero {
            return Err(invalid(
                "reconstruction.axial_grid",
                T::from_count(grid.dims()[2]).to_f64(),
                "the current projector reconstructs a single world-axial slice",
            ));
        }
        let offsets = sino.offsets();
        let n = offsets.len();
        if n < 2 {
            return Err(invalid(
                "reconstruction.detectors",
                T::from_count(n).to_f64(),
                "linear interpolation requires at least two detectors",
            ));
        }
        if T::from_count(n) * T::EPSILON > one + one {
            return Err(invalid(
                "reconstruction.detectors",
                T::from_count(n).to_f64(),
                "detector indices must be exactly representable in the geometry scalar",
            ));
        }
        let first_mm = offsets[0].in_unit::<Millimeter>();
        let last_mm = offsets[n - 1].in_unit::<Millimeter>();
        let pitch_mm = (last_mm - first_mm) / T::from_count(n - 1);
        let inverse_pitch = pitch_mm.recip();
        if !pitch_mm.is_finite()
            || !inverse_pitch.is_finite()
            || inverse_pitch == <T as NumericElement>::ZERO
        {
            return Err(invalid(
                "reconstruction.pitch_mm",
                pitch_mm.to_f64(),
                "pitch and reciprocal must be finite and nonzero",
            ));
        }
        let mut previous = first_mm;
        let tol = tolerance::<T>(n);
        for (i, offset) in offsets.iter().enumerate().skip(1) {
            let mm = offset.in_unit::<Millimeter>();
            let pos = (mm - first_mm) * inverse_pitch;
            let delta = (pos.to_f64() - T::from_count(i).to_f64()).abs();
            if (mm > previous) != (pitch_mm > <T as NumericElement>::ZERO)
                || mm == previous
                || !delta.is_finite()
                || delta > tol
            {
                return Err(invalid(
                    "reconstruction.offset_mm",
                    mm.to_f64(),
                    "detector centres must form a strictly monotone uniform lattice",
                ));
            }
            previous = mm;
        }
        finite_values(sino.readings(), "reconstruction.reading")?;
        Ok(Self {
            trig: directions(sino.angles()),
            first_mm,
            last_mm,
            pitch_mm,
            inverse_pitch,
            detectors: n,
        })
    }

    /// Check the sorted *directions*, leaving all data rows and the signed
    /// trigonometric values in acquisition order. Include the closing gap.
    pub(crate) fn fbp_weight(&self) -> Result<T, HeliosError> {
        let n = self.trig.len();
        if n < 2 {
            return Err(invalid(
                "fbp.angles",
                1.0,
                "at least two distinct directions required",
            ));
        }
        let pi = core::f64::consts::PI;
        let step = pi / T::from_count(n).to_f64();
        let mut phases: Vec<_> = self
            .trig
            .iter()
            .map(|&(c, s)| s.to_f64().atan2(c.to_f64()).rem_euclid(pi))
            .collect();
        phases.sort_unstable_by(f64::total_cmp);
        let tol = tolerance::<T>(n);
        for (i, &phase) in phases.iter().enumerate() {
            let bins = (phase - phases[0]) / step;
            if (bins - T::from_count(i).to_f64()).abs() > tol {
                return Err(invalid(
                    "fbp.angle_rad",
                    phase,
                    "expected one equally spaced full half-turn modulo pi",
                ));
            }
        }
        Ok(T::PI / T::from_count(n))
    }
}
