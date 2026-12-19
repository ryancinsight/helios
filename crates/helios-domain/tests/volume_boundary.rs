//! Qualification matrix for [`Volume::sample_trilinear`] boundary tolerance (#276).
//!
//! Verifies all 6 faces, 12 edges, and 8 corners within `64 * T::EPSILON` are
//! accepted and clamped to the boundary node, while genuinely outside points and
//! non-finite coordinates are rejected in both `f32` and `f64`.

use aequitas::systems::si::{quantities::Length, units::Millimeter};
use eunomia::assert_relative_eq;
use helios_domain::{Volume, VoxelGrid};
use helios_math::{FloatElement, GeometryScalar, Point3, ShippedScalar};

const BOUNDARY_TOL_ULPS: f64 = 64.0;

fn check_boundary_matrix<T>(dims: [usize; 3], nan: T, inf: T, neg_inf: T)
where
    T: ShippedScalar + GeometryScalar,
{
    let cast = <T as FloatElement>::from_f64;
    let zero = cast(0.0);
    let one = cast(1.0);
    let tol = cast(BOUNDARY_TOL_ULPS) * T::EPSILON;
    let grid = VoxelGrid::<T>::axis_aligned(
        dims,
        [Length::from_unit::<Millimeter>(cast(2.0)); 3],
        Point3::new(zero, zero, zero),
    )
    .expect("valid axis-aligned grid");

    let volume = Volume::from_shape_fn(grid, |idx| {
        cast((idx[0] * 100 + idx[1] * 10 + idx[2]) as f64)
    });
    let max_nodes = dims.map(|n| cast((n - 1) as f64));
    let mid_nodes = max_nodes.map(|m| m * cast(0.5));

    // All 26 non-zero sign directions cover 6 faces, 12 edges, and 8 corners.
    let mut visited = 0usize;
    for sx in [-1i8, 0, 1] {
        for sy in [-1i8, 0, 1] {
            for sz in [-1i8, 0, 1] {
                if sx == 0 && sy == 0 && sz == 0 {
                    continue;
                }
                visited += 1;
                let signs = [sx, sy, sz];
                let mut inside = [zero; 3];
                let mut clamped = [zero; 3];
                let mut outside_tol = [zero; 3];
                let mut far_outside = [zero; 3];

                for axis in 0..3 {
                    let scale = if max_nodes[axis] > one {
                        max_nodes[axis]
                    } else {
                        one
                    };
                    let axis_tol = tol * scale;
                    match signs[axis] {
                        -1 => {
                            inside[axis] = -axis_tol * cast(0.5);
                            clamped[axis] = zero;
                            outside_tol[axis] = -axis_tol * cast(2.0);
                            far_outside[axis] = -cast(0.1);
                        }
                        1 => {
                            inside[axis] = max_nodes[axis] + axis_tol * cast(0.5);
                            clamped[axis] = max_nodes[axis];
                            outside_tol[axis] = max_nodes[axis] + axis_tol * cast(2.0);
                            far_outside[axis] = max_nodes[axis] + cast(0.1);
                        }
                        _ => {
                            inside[axis] = mid_nodes[axis];
                            clamped[axis] = mid_nodes[axis];
                            outside_tol[axis] = mid_nodes[axis];
                            far_outside[axis] = mid_nodes[axis];
                        }
                    }
                }

                let expected = volume
                    .sample_trilinear(Point3::new(clamped[0], clamped[1], clamped[2]))
                    .expect("clamped boundary point is inside the node box");
                let got = volume
                    .sample_trilinear(Point3::new(inside[0], inside[1], inside[2]))
                    .expect("point within 64 ulps of the node box must be accepted");
                assert_relative_eq!(got, expected, epsilon = T::EPSILON * cast(16.0));

                assert_eq!(
                    volume.sample_trilinear(Point3::new(
                        outside_tol[0],
                        outside_tol[1],
                        outside_tol[2]
                    )),
                    None,
                    "point beyond boundary tolerance must be rejected"
                );
                assert_eq!(
                    volume.sample_trilinear(Point3::new(
                        far_outside[0],
                        far_outside[1],
                        far_outside[2]
                    )),
                    None,
                    "genuinely outside point must be rejected"
                );
            }
        }
    }
    assert_eq!(visited, 26);

    // Non-finite coordinates are rejected on every axis.
    for bad in [nan, inf, neg_inf] {
        assert_eq!(volume.sample_trilinear(Point3::new(bad, one, one)), None);
        assert_eq!(volume.sample_trilinear(Point3::new(zero, bad, one)), None);
        assert_eq!(volume.sample_trilinear(Point3::new(zero, zero, bad)), None);
    }
    // Negative zero lies cleanly on the lower boundary.
    assert!(volume
        .sample_trilinear(Point3::new(-zero, -zero, -zero))
        .is_some());
}

fn check_large_axis<T: ShippedScalar + GeometryScalar>() {
    let cast = <T as FloatElement>::from_f64;
    let zero = cast(0.0);
    let max_x = cast(511.0);
    let grid = VoxelGrid::<T>::axis_aligned(
        [512, 2, 2],
        [Length::from_unit::<Millimeter>(cast(1.0)); 3],
        Point3::new(zero, zero, zero),
    )
    .expect("valid large-extent grid");
    let volume = Volume::from_shape_fn(grid, |idx| cast(idx[0] as f64));
    let tol = cast(BOUNDARY_TOL_ULPS) * T::EPSILON * max_x;

    let hi_clamped = volume
        .sample_trilinear(Point3::new(max_x + tol * cast(0.5), zero, zero))
        .expect("upper face within scaled tolerance clamps");
    assert_relative_eq!(hi_clamped, max_x, epsilon = T::EPSILON * cast(16.0));
    assert_eq!(
        volume.sample_trilinear(Point3::new(max_x + tol * cast(2.0), zero, zero)),
        None
    );

    let lo_clamped = volume
        .sample_trilinear(Point3::new(-tol * cast(0.5), zero, zero))
        .expect("lower face within scaled tolerance clamps");
    assert_relative_eq!(lo_clamped, zero, epsilon = T::EPSILON * cast(16.0));
    assert_eq!(
        volume.sample_trilinear(Point3::new(-tol * cast(2.0), zero, zero)),
        None
    );
}

#[test]
fn boundary_tolerance_matrix_f32() {
    check_boundary_matrix::<f32>([4, 5, 6], f32::NAN, f32::INFINITY, f32::NEG_INFINITY);
    check_boundary_matrix::<f32>([1, 5, 6], f32::NAN, f32::INFINITY, f32::NEG_INFINITY);
    check_large_axis::<f32>();
}

#[test]
fn boundary_tolerance_matrix_f64() {
    check_boundary_matrix::<f64>([4, 5, 6], f64::NAN, f64::INFINITY, f64::NEG_INFINITY);
    check_boundary_matrix::<f64>([1, 5, 6], f64::NAN, f64::INFINITY, f64::NEG_INFINITY);
    check_large_axis::<f64>();
}
