//! Shared voxel search for the global and local gamma normalizations.

use eunomia::convert::IntegerTarget;
use helios_domain::{Volume, VoxelGrid};
use helios_math::{NumericElement, Point3, Scalar};
use helios_quantities::HeliosError;

pub(super) struct GammaSearch<'a, T: Scalar> {
    grid: VoxelGrid<T>,
    evaluated: &'a [T],
    voxel_radii: [usize; 3],
    radius_squared: T,
    inverse_dta_squared: T,
}

impl<'a, T: Scalar> GammaSearch<'a, T> {
    pub(super) fn new(evaluated: &'a Volume<T>, dta: T, radius: T) -> Result<Self, HeliosError> {
        let grid = *evaluated.grid();
        let dims = grid.dims();
        let mut voxel_radii = [0; 3];
        for (axis, (voxel_radius, step)) in voxel_radii.iter_mut().zip(grid.spacing()).enumerate() {
            let bound = usize::try_from_rounded((radius * step.recip()).ceil()).map_err(|_| {
                HeliosError::InvalidDomainValue {
                    field: "gamma::search_radius",
                    value: radius.to_f64(),
                    reason: "search radius exceeds the representable voxel count on this grid",
                }
            })?;
            *voxel_radius = bound.min(dims[axis] - 1);
        }
        Ok(Self {
            grid,
            evaluated: evaluated.as_slice(),
            voxel_radii,
            radius_squared: radius * radius,
            inverse_dta_squared: (dta * dta).recip(),
        })
    }

    /// The caller has verified that both volumes share the same grid.
    pub(super) fn evaluate(
        &self,
        reference: &Volume<T>,
        normalization: impl Fn(T) -> Option<T>,
    ) -> Volume<T> {
        let [_, rows, columns] = self.grid.dims();
        let reference = reference.as_slice();
        Volume::from_shape_fn(self.grid, |[i, j, k]| {
            let offset = (i * rows + j) * columns + k;
            let dose = reference[offset];
            normalization(dose).map_or(<T as NumericElement>::ZERO, |inverse_dose_squared| {
                self.minimum_at([i, j, k], offset, dose, inverse_dose_squared)
            })
        })
    }

    fn minimum_at(&self, index: [usize; 3], offset: usize, dose: T, inverse_dose_squared: T) -> T {
        let [i, j, k] = index;
        let world = self.grid.voxel_center(i, j, k);
        let dose_cost = |evaluated: T| {
            let difference = evaluated - dose;
            difference * difference * inverse_dose_squared
        };
        // The same voxel is always in the neighborhood. Use the ordinary
        // spatial calculation for the seed so non-finite positions and scales
        // retain the same behavior as every other candidate.
        let mut best =
            T::infinity().min_scalar(self.score(world, world, dose_cost(self.evaluated[offset])));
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
                    // The spatial contribution is nonnegative. A NaN does
                    // not satisfy this bound and reaches the ordinary scorer.
                    if lower_bound >= best {
                        continue;
                    }
                    let point = self.grid.voxel_center(ei, ej, ek);
                    best = best.min_scalar(self.score(world, point, lower_bound));
                }
            }
        }
        best.sqrt()
    }

    fn score(&self, reference: Point3<T>, evaluated: Point3<T>, dose_cost: T) -> T {
        let distance_squared = (evaluated - reference).norm_squared();
        if distance_squared > self.radius_squared {
            T::infinity()
        } else {
            distance_squared * self.inverse_dta_squared + dose_cost
        }
    }
}
