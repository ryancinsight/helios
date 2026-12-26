//! Shared voxel search for the global and local gamma normalizations.

use eunomia::convert::IntegerTarget;
use helios_domain::{Volume, VoxelGrid};
use helios_math::{NumericElement, Point3, Scalar};
use helios_quantities::HeliosError;

use super::numeric::{stable_norm, Denominator};

pub(super) struct GammaSearch<'a, T: Scalar> {
    grid: VoxelGrid<T>,
    evaluated: &'a [T],
    voxel_radii: [usize; 3],
    radius: T,
    dta: Denominator<T>,
}

impl<'a, T: Scalar> GammaSearch<'a, T> {
    pub(super) fn new(evaluated: &'a Volume<T>, dta: T, radius: T) -> Result<Self, HeliosError> {
        let grid = *evaluated.grid();
        let dims = grid.dims();
        let mut voxel_radii = [0; 3];
        for (axis, (voxel_radius, step)) in voxel_radii.iter_mut().zip(grid.spacing()).enumerate() {
            let bound = usize::try_from_rounded((radius / step).ceil()).map_err(|_| {
                HeliosError::InvalidDomainValue {
                    field: "gamma::search_radius",
                    value: radius.to_f64(),
                    reason: "search radius exceeds the representable voxel count on this grid",
                }
            })?;
            // A positive quotient can round to zero at extreme scales.
            *voxel_radius = bound.max(1).min(dims[axis] - 1);
        }
        Ok(Self {
            grid,
            evaluated: evaluated.as_slice(),
            voxel_radii,
            radius,
            dta: Denominator::new(dta, <T as NumericElement>::ONE),
        })
    }

    /// The caller has verified that both volumes share the same grid.
    pub(super) fn evaluate(
        &self,
        reference: &Volume<T>,
        normalization: impl Fn(T) -> Option<Denominator<T>>,
    ) -> Volume<T> {
        let [_, rows, columns] = self.grid.dims();
        let reference = reference.as_slice();
        Volume::from_shape_fn(self.grid, |[i, j, k]| {
            let offset = (i * rows + j) * columns + k;
            let dose = reference[offset];
            normalization(dose).map_or(<T as NumericElement>::ZERO, |denominator| {
                self.minimum_at([i, j, k], offset, dose, denominator)
            })
        })
    }

    fn minimum_at(
        &self,
        index: [usize; 3],
        offset: usize,
        dose: T,
        denominator: Denominator<T>,
    ) -> T {
        let [i, j, k] = index;
        let world = self.grid.voxel_center(i, j, k);
        if !dose.is_finite() || !world.x.is_finite() || !world.y.is_finite() || !world.z.is_finite()
        {
            return T::infinity();
        }
        let dose_cost = |evaluated: T| denominator.difference(evaluated, dose);
        // Finite co-located positions have exactly zero spatial residual.
        let mut best = dose_cost(self.evaluated[offset]);
        if best == <T as NumericElement>::ZERO {
            return best;
        }

        let dims = self.grid.dims();
        let [_, rows, columns] = dims;
        let [range_i, range_j, range_k] = std::array::from_fn::<_, 3, _>(|axis| {
            let origin = index[axis];
            let radius = self.voxel_radii[axis];
            let low = origin.saturating_sub(radius);
            let high = origin.saturating_add(radius).min(dims[axis] - 1);
            low..=high
        });
        for ei in range_i {
            let plane = ei * rows * columns;
            for ej in range_j.clone() {
                let row = plane + ej * columns;
                let candidates = &self.evaluated[row + *range_k.start()..=row + *range_k.end()];
                for (ek, &candidate) in range_k.clone().zip(candidates) {
                    let lower_bound = dose_cost(candidate);
                    // The combined norm is at least its dose component,
                    // including after rounding. Invalid candidates cost infinity.
                    if lower_bound >= best {
                        continue;
                    }
                    let point = self.grid.voxel_center(ei, ej, ek);
                    best = best.min_scalar(self.score(world, point, lower_bound));
                }
            }
        }
        best
    }

    fn score(&self, reference: Point3<T>, evaluated: Point3<T>, dose_cost: T) -> T {
        let distance = stable_norm([
            evaluated.x - reference.x,
            evaluated.y - reference.y,
            evaluated.z - reference.z,
        ]);
        if distance > self.radius {
            T::infinity()
        } else {
            stable_norm([dose_cost, self.dta.ratio(distance, 0)])
        }
    }
}
