//! ROI timing for the current centered implementation and the historical
//! uncentered, single-pass implementation at `ea487343c0ad`.

use std::hint::black_box;

use aequitas::systems::si::{quantities::Length, units::Millimeter};
use criterion::{BenchmarkId, Criterion, Throughput};
use helios_analysis::roi_statistics;
use helios_domain::{Volume, VoxelGrid};
use helios_math::{NumericElement, Point3, Scalar, ShippedScalar};

fn single_pass_reference<T: Scalar>(
    volume: &Volume<T>,
    min: [usize; 3],
    max: [usize; 3],
) -> (T, T) {
    let zero = <T as NumericElement>::ZERO;
    let mut sum = zero;
    let mut sum_sq = zero;
    let mut count = 0;
    for i in min[0]..max[0] {
        for j in min[1]..max[1] {
            for k in min[2]..max[2] {
                if let Some(value) = volume.get(i, j, k) {
                    sum += value;
                    sum_sq += value * value;
                    count += 1;
                }
            }
        }
    }
    if count == 0 {
        return (zero, zero);
    }
    let inv_n = T::from_count_reciprocal(count);
    let mean = sum * inv_n;
    let variance = (sum_sq * inv_n - mean * mean).max_scalar(zero);
    (mean, variance.sqrt())
}

fn bench_precision<T: ShippedScalar>(criterion: &mut Criterion, precision: &str) {
    let mut group = criterion.benchmark_group(format!("roi_statistics_{precision}"));
    for edge in [8, 32, 128] {
        let grid = VoxelGrid::axis_aligned(
            [edge; 3],
            [Length::from_unit::<Millimeter>(T::from_count(1)); 3],
            Point3::new(T::from_count(0), T::from_count(0), T::from_count(0)),
        )
        .expect("benchmark grid is valid");
        let volume = Volume::from_shape_fn(grid, |[i, j, k]| {
            T::from_count(32) + T::from_count((17 * i + 13 * j + 5 * k) % 53) / T::from_count(8)
        });
        for (window, min, max) in [
            ("full", [0; 3], [edge; 3]),
            ("interior", [edge / 4; 3], [3 * edge / 4; 3]),
        ] {
            let voxels = (0..3).map(|axis| max[axis] - min[axis]).product::<usize>();
            group.throughput(Throughput::Elements(voxels as u64));
            let id = format!("{window}/{edge}");
            group.bench_function(BenchmarkId::new("single_pass_reference", &id), |b| {
                b.iter(|| {
                    black_box(single_pass_reference(
                        black_box(&volume),
                        black_box(min),
                        black_box(max),
                    ))
                });
            });
            group.bench_function(BenchmarkId::new("production", id), |b| {
                b.iter(|| {
                    black_box(roi_statistics(
                        black_box(&volume),
                        black_box(min),
                        black_box(max),
                    ))
                });
            });
        }
    }
    group.finish();
}

pub(super) fn bench_roi_statistics(criterion: &mut Criterion) {
    bench_precision::<f32>(criterion, "f32");
    bench_precision::<f64>(criterion, "f64");
}
