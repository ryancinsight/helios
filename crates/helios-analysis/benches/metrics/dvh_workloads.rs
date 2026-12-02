//! DVH construction and repeated queries with an unordered dose sample present.

use std::hint::black_box;

use aequitas::systems::si::{
    quantities::{AbsorbedDose, Length},
    units::Millimeter,
};
use criterion::{BenchmarkId, Criterion, Throughput};
use helios_analysis::Dvh;
use helios_domain::{Volume, VoxelGrid};
use helios_math::{Point3, ShippedScalar};

fn bench_precision<T: ShippedScalar>(criterion: &mut Criterion, precision: &str) {
    let mut group = criterion.benchmark_group(format!("dvh_workloads_{precision}"));
    for edge in [16, 64] {
        let dims = [edge; 3];
        let count = edge * edge * edge;
        let zero = T::from_count(0);
        let grid = VoxelGrid::axis_aligned(
            dims,
            [Length::from_unit::<Millimeter>(T::from_count(1)); 3],
            Point3::new(zero, zero, zero),
        )
        .expect("benchmark grid is valid");
        let dose = |[i, j, k]: [usize; 3]| {
            let flat = (i * edge + j) * edge + k;
            T::from_count(flat.wrapping_mul(4_435) % count) * T::from_count_reciprocal(count)
        };
        let volume = Volume::from_shape_fn(grid, dose);
        group.throughput(Throughput::Elements(
            u64::try_from(count).expect("benchmark size fits"),
        ));
        group.bench_function(BenchmarkId::new("build_full", edge), |b| {
            b.iter(|| black_box(Dvh::from_volume(black_box(&volume))));
        });
        group.bench_function(BenchmarkId::new("build_sparse", edge), |b| {
            b.iter(|| {
                black_box(Dvh::from_volume_masked(black_box(&volume), |[i, j, k]| {
                    (i + j + k).is_multiple_of(16)
                }))
            });
        });

        let with_nan = Volume::from_shape_fn(grid, |index| {
            if index == [0; 3] {
                -T::nan()
            } else {
                dose(index)
            }
        });
        let histogram = Dvh::from_volume(&with_nan);
        let thresholds: [_; 32] = std::array::from_fn(|index| {
            AbsorbedDose::from_base(T::from_count(index) * T::from_count_reciprocal(32))
        });
        group.throughput(Throughput::Elements(32));
        group.bench_function(BenchmarkId::new("query_with_nan", edge), |b| {
            b.iter(|| {
                let total = black_box(&thresholds)
                    .iter()
                    .fold(zero, |total, &threshold| {
                        total + histogram.volume_fraction_at_dose(threshold)
                    });
                black_box(total)
            });
        });
    }
    group.finish();
}

pub(super) fn bench_dvh_workloads(criterion: &mut Criterion) {
    bench_precision::<f32>(criterion, "f32");
    bench_precision::<f64>(criterion, "f64");
}
