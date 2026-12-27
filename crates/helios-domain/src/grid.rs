//! Voxel-grid geometry: the discrete-index ↔ world/patient coordinate map.

use aequitas::systems::si::quantities::Length;
use eunomia::UnitScalar;
// Gaia's quantities are those of a newer Aequitas than the rest of Helios uses.
// Both store the SI base unit, so a length crosses over by its base value.
use gaia_aequitas::systems::si::{quantities::Length as GaiaLength, units::Millimeter};
use gaia_cartesian::{CartesianSampling, CartesianSamplingError};
use helios_math::{Isometry3, Point3, Scalar, Translation3, UnitQuaternion};
use helios_quantities::HeliosError;

/// A regular, oriented 3-D voxel grid with anisotropic spacing.
///
/// The grid maps **continuous voxel-index coordinates** `(i, j, k)` — integer
/// indices land on voxel-center sample nodes — to **world/patient coordinates**
/// in millimetres:
///
/// ```text
/// world = pose · (i·sx, j·sy, k·sz)
/// ```
///
/// `pose` is an [`Isometry3`] from local scaled-index space to world/patient
/// space. [`Self::axis_aligned`] uses the identity rotation; [`Self::oriented`]
/// preserves a validated DICOM or other acquisition orientation without copying
/// volume data.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VoxelGrid<T: Scalar> {
    sampling: CartesianSampling<T, Millimeter, 3>,
    pose: Isometry3<T>,
}

const AXIS_FIELD: [&str; 3] = [
    "VoxelGrid::spacing.x",
    "VoxelGrid::spacing.y",
    "VoxelGrid::spacing.z",
];
const DIM_FIELD: [&str; 3] = [
    "VoxelGrid::dims.x",
    "VoxelGrid::dims.y",
    "VoxelGrid::dims.z",
];

impl<T: Scalar> VoxelGrid<T> {
    /// Construct an axis-aligned grid whose voxel `(0,0,0)` center sits at
    /// `origin` (world/patient mm) with per-axis `spacing`.
    ///
    /// `spacing` carries its unit explicitly: each entry is converted to
    /// millimetres at this boundary, so a caller working in metres, microns,
    /// or any other length unit cannot silently build a millimetre grid from
    /// foreign-unit values.
    ///
    /// # Errors
    /// Returns [`HeliosError::InvalidDomainValue`] if any dimension is zero, the
    /// total voxel count overflows `usize`, or any spacing is non-finite or not
    /// strictly positive.
    pub fn axis_aligned(
        dims: [usize; 3],
        spacing: [Length<T>; 3],
        origin: Point3<T>,
    ) -> Result<Self, HeliosError>
    where
        T: UnitScalar,
    {
        Self::oriented(dims, spacing, origin, UnitQuaternion::identity())
    }

    /// Construct an oriented grid whose voxel `(0,0,0)` center sits at
    /// `origin` (world/patient mm), with local-axis `spacing` rotated by
    /// `rotation` into world/patient space.
    ///
    /// Like [`Self::axis_aligned`], `spacing` is a typed length converted to
    /// the grid's millimetre storage at this boundary.
    ///
    /// The rotation is a Leto [`UnitQuaternion`], so affine scales, reflections,
    /// and non-orthogonal bases cannot enter a grid pose. External direction
    /// cosines are validated at their input boundary with
    /// [`UnitQuaternion::try_from_rotation_columns`].
    ///
    /// # Errors
    /// Returns [`HeliosError::InvalidDomainValue`] if any dimension is zero, the
    /// total voxel count overflows `usize`, or any spacing is non-finite or not
    /// strictly positive.
    pub fn oriented(
        dims: [usize; 3],
        spacing: [Length<T>; 3],
        origin: Point3<T>,
        rotation: UnitQuaternion<T>,
    ) -> Result<Self, HeliosError>
    where
        T: UnitScalar,
    {
        let sampling = CartesianSampling::try_new(
            dims,
            spacing.map(|length| GaiaLength::from_base(length.into_base())),
        )
        .map_err(|error| match error {
            CartesianSamplingError::EmptyAxis { axis } => HeliosError::InvalidDomainValue {
                field: DIM_FIELD[axis],
                value: 0.0,
                reason: "voxel-grid dimension must be non-zero",
            },
            CartesianSamplingError::SampleCountOverflow => HeliosError::InvalidDomainValue {
                field: "VoxelGrid::num_voxels",
                value: f64::INFINITY,
                reason: "total voxel count overflows usize",
            },
            CartesianSamplingError::InvalidSpacing { axis, value } => {
                HeliosError::InvalidDomainValue {
                    field: AXIS_FIELD[axis],
                    value: value.to_f64(),
                    reason: if value.is_finite() {
                        "spacing must be strictly positive"
                    } else {
                        "spacing must be finite"
                    },
                }
            }
        })?;
        Ok(Self {
            sampling,
            pose: Isometry3::from_parts(Translation3::from_vector(*origin.coords()), rotation),
        })
    }

    /// Grid dimensions `(nx, ny, nz)`.
    #[must_use]
    pub const fn dims(&self) -> [usize; 3] {
        self.sampling.shape()
    }

    /// Total number of voxels `nx·ny·nz` (validated non-overflowing at construction).
    #[must_use]
    pub fn num_voxels(&self) -> usize {
        self.sampling.sample_count()
    }

    /// Per-axis spacing `(sx, sy, sz)` in millimetres.
    #[must_use]
    pub fn spacing(&self) -> [T; 3] {
        self.sampling.spacing_in_unit()
    }

    /// World/patient position of voxel `(0,0,0)`'s center.
    #[must_use]
    pub fn origin(&self) -> Point3<T> {
        Point3::from_coords(self.pose.translation)
    }

    /// Local-index-to-world/patient rigid pose.
    #[must_use]
    pub fn pose(&self) -> Isometry3<T> {
        self.pose
    }

    /// Map continuous voxel-index coordinates to world/patient coordinates (mm).
    #[must_use]
    pub fn index_to_world(&self, index: Point3<T>) -> Point3<T> {
        let [x, y, z] = self.sampling.displacement_from_index(*index.as_array());
        self.pose.transform_point(Point3::new(x, y, z))
    }

    /// Map world/patient coordinates (mm) to continuous voxel-index coordinates.
    #[must_use]
    pub fn world_to_index(&self, world: Point3<T>) -> Point3<T> {
        let local = self.pose.inverse().transform_point(world);
        let [x, y, z] = self
            .sampling
            .index_from_displacement_with_reciprocal(*local.as_array());
        Point3::new(x, y, z)
    }

    /// World-space center of integer voxel `(i, j, k)`.
    #[must_use]
    pub fn voxel_center(&self, i: usize, j: usize, k: usize) -> Point3<T> {
        self.index_to_world(Point3::new(
            T::from_f64(i as f64),
            T::from_f64(j as f64),
            T::from_f64(k as f64),
        ))
    }

    /// World-space center of the **centre voxel** `((nx−1)/2, (ny−1)/2, (nz−1)/2)`
    /// — the grid's axial centre used as the isocentre/rotation point by the
    /// projectors and the gantry basis.
    #[must_use]
    pub fn index_centre(&self) -> Point3<T> {
        let [nx, ny, nz] = self.sampling.shape();
        self.voxel_center((nx - 1) / 2, (ny - 1) / 2, (nz - 1) / 2)
    }
}

#[cfg(test)]
mod tests {
    use super::{Isometry3, Length, Point3, Translation3, UnitQuaternion, VoxelGrid};
    use aequitas::systems::si::units::Millimeter;
    use eunomia::assert_relative_eq;
    use helios_math::ShippedScalar;
    use helios_math::Vector3;

    fn grid() -> VoxelGrid<f64> {
        VoxelGrid::axis_aligned(
            [4, 5, 6],
            [
                Length::from_unit::<Millimeter>(2.0),
                Length::from_unit::<Millimeter>(3.0),
                Length::from_unit::<Millimeter>(4.0),
            ],
            Point3::new(10.0, 20.0, 30.0),
        )
        .expect("valid grid")
    }

    #[test]
    fn rejects_zero_dimension_and_bad_spacing() {
        assert!(VoxelGrid::axis_aligned(
            [0, 1, 1],
            [Length::from_unit::<Millimeter>(1.0); 3],
            Point3::new(0.0, 0.0, 0.0),
        )
        .is_err());
        assert!(VoxelGrid::axis_aligned(
            [1, 1, 1],
            [
                Length::from_unit::<Millimeter>(0.0),
                Length::from_unit::<Millimeter>(1.0),
                Length::from_unit::<Millimeter>(1.0)
            ],
            Point3::new(0.0, 0.0, 0.0),
        )
        .is_err());
        assert!(VoxelGrid::axis_aligned(
            [1, 1, 1],
            [
                Length::from_unit::<Millimeter>(1.0),
                Length::from_unit::<Millimeter>(-1.0),
                Length::from_unit::<Millimeter>(1.0)
            ],
            Point3::new(0.0, 0.0, 0.0),
        )
        .is_err());
        assert!(VoxelGrid::axis_aligned(
            [1, 1, 1],
            [
                Length::from_unit::<Millimeter>(1.0),
                Length::from_unit::<Millimeter>(1.0),
                Length::from_unit::<Millimeter>(f64::NAN),
            ],
            Point3::new(0.0, 0.0, 0.0)
        )
        .is_err());
    }

    #[test]
    fn num_voxels_is_product_of_dims() {
        assert_eq!(grid().num_voxels(), 4 * 5 * 6);
    }

    #[test]
    fn axis_aligned_index_to_world_applies_spacing_and_origin() {
        let g = grid();
        // Voxel (1,1,1): world = origin + (1·2, 1·3, 1·4) = (12, 23, 34).
        let w = g.voxel_center(1, 1, 1);
        assert_eq!(w, Point3::new(12.0, 23.0, 34.0));
        // Origin voxel maps to the origin.
        assert_eq!(g.voxel_center(0, 0, 0), Point3::new(10.0, 20.0, 30.0));
    }

    /// The index-to-world contract applies a rotation, a scale, and a translation,
    /// then inverts them, so the round trip accumulates roughly a dozen roundings
    /// through the quaternion. Sixty-four ulps of `T` bounds it -- derived here
    /// rather than passed in, so neither instantiation can be handed a tolerance
    /// that happens to pass.
    const INDEX_WORLD_ULPS: f64 = 64.0;

    fn oriented_grid_preserves_index_world_contract<T: ShippedScalar>() {
        let tolerance = T::EPSILON * T::from_f64(INDEX_WORLD_ULPS);
        let zero = T::from_f64(0.0);
        let one = T::from_f64(1.0);
        let rotation = UnitQuaternion::try_from_rotation_columns(
            Vector3::new(zero, one, zero),
            Vector3::new(-one, zero, zero),
            Vector3::new(zero, zero, one),
            tolerance,
        )
        .expect("a right-handed quarter-turn basis is a valid grid pose");
        let grid = VoxelGrid::oriented(
            [4, 5, 6],
            [
                Length::from_unit::<Millimeter>(T::from_f64(2.0)),
                Length::from_unit::<Millimeter>(T::from_f64(3.0)),
                Length::from_unit::<Millimeter>(T::from_f64(4.0)),
            ],
            Point3::new(T::from_f64(10.0), T::from_f64(20.0), T::from_f64(30.0)),
            rotation,
        )
        .expect("valid oriented grid");

        let world = grid.voxel_center(1, 1, 1);
        let expected = [T::from_f64(7.0), T::from_f64(22.0), T::from_f64(34.0)];
        for (&actual, expected) in world.as_array().iter().zip(expected) {
            assert!((actual - expected).abs() <= tolerance);
        }

        let index = Point3::new(T::from_f64(1.5), T::from_f64(0.75), T::from_f64(2.25));
        let round_trip = grid.world_to_index(grid.index_to_world(index));
        for (&actual, &expected) in round_trip.as_array().iter().zip(index.as_array().iter()) {
            assert!((actual - expected).abs() <= tolerance);
        }
    }

    #[test]
    fn oriented_grid_preserves_index_world_contract_in_single_precision() {
        oriented_grid_preserves_index_world_contract::<f32>();
    }

    #[test]
    fn oriented_grid_preserves_index_world_contract_in_double_precision() {
        oriented_grid_preserves_index_world_contract::<f64>();
    }

    fn gaia_sampling_preserves_the_legacy_voxel_face_decisions<T: ShippedScalar>(
        next_down: impl Fn(T) -> T,
        next_up: impl Fn(T) -> T,
    ) {
        use aequitas::systems::si::units::{Centimeter, Meter};

        let s = T::from_f64;
        let rotation = UnitQuaternion::try_from_rotation_columns(
            Vector3::new(s(0.6), s(0.8), s(0.0)),
            Vector3::new(s(-0.8), s(0.6), s(0.0)),
            Vector3::new(s(0.0), s(0.0), s(1.0)),
            T::EPSILON * s(INDEX_WORLD_ULPS),
        )
        .expect("fixture has a proper rotation");
        let origin = Point3::new(s(103.0), s(-37.0), s(25.0));
        let lengths = [
            Length::from_unit::<Meter>(s(0.002)),
            Length::from_unit::<Centimeter>(s(0.3)),
            Length::from_unit::<Millimeter>(s(4.0)),
        ];
        let [sx, sy, sz] = lengths.map(|length| length.in_unit::<Millimeter>());
        let pose = Isometry3::from_parts(Translation3::from_vector(*origin.coords()), rotation);
        let inverse = pose.inverse();
        let bits = |p: Point3<T>| p.as_array().map(|value| value.to_f64().to_bits());

        for dims in [[5, 7, 9], [5, 1, 9]] {
            let grid = VoxelGrid::oriented(dims, lengths, origin, rotation)
                .expect("fixture has valid dimensions and spacing");
            let volume =
                crate::Volume::from_shape_fn(grid, |[i, j, k]| T::from_count(i + 2 * j + 3 * k));
            for i in 0..dims[0] {
                for j in 0..dims[1] {
                    for k in 0..dims[2] {
                        let [x, y, z] = [i, j, k].map(T::from_count);
                        let world = pose.transform_point(Point3::new(x * sx, y * sy, z * sz));
                        assert_eq!(bits(grid.voxel_center(i, j, k)), bits(world));

                        let check_world = |world| {
                            let local = inverse.transform_point(world);
                            let legacy = Point3::new(
                                local.x * sx.recip(),
                                local.y * sy.recip(),
                                local.z * sz.recip(),
                            );
                            assert_eq!(bits(grid.world_to_index(world)), bits(legacy));
                            assert_eq!(
                                volume
                                    .sample_world(world)
                                    .map(|value| value.to_f64().to_bits()),
                                volume
                                    .sample_trilinear(legacy)
                                    .map(|value| value.to_f64().to_bits()),
                            );
                        };
                        check_world(world);
                        // Check representable points on either side in world
                        // coordinates, including edges, corners and singleton axes.
                        for axis in 0..3 {
                            for adjacent in [
                                next_down(world.as_array()[axis]),
                                next_up(world.as_array()[axis]),
                            ] {
                                let mut neighbor = *world.as_array();
                                neighbor[axis] = adjacent;
                                check_world(Point3::new(neighbor[0], neighbor[1], neighbor[2]));
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn gaia_sampling_keeps_single_precision_voxel_faces() {
        gaia_sampling_preserves_the_legacy_voxel_face_decisions(f32::next_down, f32::next_up);
    }

    #[test]
    fn gaia_sampling_keeps_double_precision_voxel_faces() {
        gaia_sampling_preserves_the_legacy_voxel_face_decisions(f64::next_down, f64::next_up);
    }

    #[test]
    fn world_index_round_trip_is_identity() {
        let g = grid();
        let idx = Point3::new(2.5, 1.25, 3.75);
        let back = g.world_to_index(g.index_to_world(idx));
        assert_relative_eq!(back.x, idx.x, epsilon = 1e-12);
        assert_relative_eq!(back.y, idx.y, epsilon = 1e-12);
        assert_relative_eq!(back.z, idx.z, epsilon = 1e-12);
    }
}
