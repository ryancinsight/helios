//! Shared parallel-beam back-projector.
//!
//! Smear each projection reading
//! back across the reconstruction grid along its ray. Used by both filtered
//! back-projection ([`crate::filtered_back_projection`], on ramp-filtered rows
//! scaled by Δθ) and SIRT ([`crate::sirt_reconstruction`], on raw residual rows),
//! so the interpolation geometry lives in exactly one place.

use crate::geometry::ReconstructionPlan;
use helios_domain::{Volume, VoxelGrid};
use helios_math::{GeometryScalar, NumericElement};

/// Back-project projection `rows` (row-major `[angle][offset]`) onto `recon`,
/// scaling every voxel by `scale`.
///
/// For each voxel the detector coordinate at each angle is computed in mm and the
/// row is sampled by linear interpolation; contributions are summed over angles.
/// The grid's axial centre is the rotation centre (matching the forward
/// projector). Requires ≥ 2 detector offsets (uniformly spaced).
pub(crate) fn back_project_rows<T: GeometryScalar + eunomia::UnitScalar>(
    plan: &ReconstructionPlan<T>,
    rows: &[T],
    recon: &VoxelGrid<T>,
    scale: T,
) -> Volume<T> {
    let zero = <T as NumericElement>::ZERO;
    let n_off = plan.detectors;
    let grid = *recon;
    let centre = grid.index_centre();

    let last_index = T::from_count(n_off - 1);
    let low = plan.first_mm.min(plan.last_mm);
    let high = plan.first_mm.max(plan.last_mm);
    Volume::from_shape_fn(grid, |idx| {
        let world = grid.voxel_center(idx[0], idx[1], idx[2]);
        let dx = world.x - centre.x;
        let dy = world.y - centre.y;
        let mut sum = zero;
        for (a, &(cos_t, sin_t)) in plan.trig.iter().enumerate() {
            let s = dx * cos_t + dy * sin_t;
            if s < low || s > high {
                continue;
            }
            let pos = (s - plan.first_mm) * plan.inverse_pitch;
            if s == plan.last_mm || pos >= last_index {
                sum += rows[(a + 1) * n_off - 1];
                continue;
            }
            let floor = pos.floor();
            let j0 = floor.to_f64() as isize;
            if j0 >= 0 && (j0 as usize) + 1 < n_off {
                let frac = pos - floor;
                let j = j0 as usize;
                let lo = rows[a * n_off + j];
                let hi = rows[a * n_off + j + 1];
                sum += lo + (hi - lo) * frac;
            }
        }
        sum * scale
    })
}
