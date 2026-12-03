//! Gamma search workloads spanning shared normalization and exact matches.

use std::hint::black_box;

use aequitas::systems::si::{
    quantities::{AbsorbedDose, Length},
    units::Millimeter,
};
use criterion::{BenchmarkId, Criterion, Throughput};
use helios_analysis::{gamma_index_3d, gamma_index_3d_local, gamma_pass_rate};
use helios_domain::{Volume, VoxelGrid};
use helios_math::{Point3, ShippedScalar};

fn bench_precision<T: ShippedScalar>(criterion: &mut Criterion, precision: &str) {
    let mut group = criterion.benchmark_group(format!("gamma_search_{precision}"));
    let zero = T::from_count(0);
    let unit = Length::from_unit::<Millimeter>(T::from_count(1));
    let dta = Length::from_unit::<Millimeter>(T::from_count(2));
    let dose_criterion = T::from_count(3) * T::from_count_reciprocal(100);
    let scaling_dose = AbsorbedDose::from_base(T::from_count(10));
    let cutoff = AbsorbedDose::from_base(T::from_count(5));
    for (edge, radius) in [(8, 2), (20, 4)] {
        let grid = VoxelGrid::axis_aligned([edge; 3], [unit; 3], Point3::new(zero, zero, zero))
            .expect("benchmark grid is valid");
        let specimen = |[i, j, k]: [usize; 3]| {
            T::from_count(10 + (3 * i + 7 * j + 11 * k) % 60) * T::from_count_reciprocal(5)
        };
        let reference = Volume::from_shape_fn(grid, specimen);
        let evaluated = Volume::from_shape_fn(grid, |index| {
            let [i, j, k] = index;
            specimen(index) + T::from_count(1 + (i + 2 * j + k) % 4) * T::from_count_reciprocal(10)
        });
        let radius = Length::from_unit::<Millimeter>(T::from_count(radius));
        let voxels = u64::try_from(grid.num_voxels()).expect("benchmark size fits");
        group.throughput(Throughput::Elements(voxels));
        for (name, compare) in [("global", &evaluated), ("self", &reference)] {
            group.bench_function(BenchmarkId::new(name, edge), |b| {
                b.iter(|| {
                    black_box(
                        gamma_index_3d(
                            black_box(&reference),
                            black_box(compare),
                            dose_criterion,
                            dta,
                            scaling_dose,
                            radius,
                        )
                        .expect("valid gamma comparison"),
                    )
                });
            });
        }
        group.bench_function(BenchmarkId::new("local", edge), |b| {
            b.iter(|| {
                black_box(
                    gamma_index_3d_local(
                        black_box(&reference),
                        black_box(&evaluated),
                        dose_criterion,
                        dta,
                        cutoff,
                        radius,
                    )
                    .expect("valid gamma comparison"),
                )
            });
        });
    }
    group.finish();
}

pub(super) fn bench_gamma_search(criterion: &mut Criterion) {
    bench_precision::<f32>(criterion, "f32");
    bench_precision::<f64>(criterion, "f64");
}

fn bench_pass_rate_precision<T: ShippedScalar>(criterion: &mut Criterion, precision: &str) {
    let mut group = criterion.benchmark_group(format!("gamma_pass_rate_{precision}"));
    let [zero, one] = [0, 1].map(T::from_count);
    let unit = Length::from_unit::<Millimeter>(one);
    for edge in [32, 128] {
        let grid = VoxelGrid::axis_aligned([edge; 3], [unit; 3], Point3::new(zero, zero, zero))
            .expect("benchmark grid is valid");
        let reference = Volume::from_shape_fn(grid, |[i, j, k]| {
            T::from_count((i * 7 + j * 11 + k * 17) % 100)
        });
        let gamma = Volume::from_shape_fn(grid, |[i, j, k]| {
            T::from_count((i * 29 + j * 41 + k * 53) % 100) * T::from_count_reciprocal(50)
        });
        let voxels = u64::try_from(grid.num_voxels()).expect("benchmark size fits");
        group.throughput(Throughput::Elements(voxels));
        for (name, cutoff) in [("dense", 5), ("sparse", 95)] {
            let cutoff = AbsorbedDose::from_base(T::from_count(cutoff));
            group.bench_function(BenchmarkId::new(name, edge), |b| {
                b.iter(|| {
                    black_box(gamma_pass_rate(
                        black_box(&gamma),
                        black_box(&reference),
                        black_box(cutoff),
                    ))
                });
            });
        }
    }
    group.finish();
}

pub(super) fn bench_gamma_pass_rate(criterion: &mut Criterion) {
    bench_pass_rate_precision::<f32>(criterion, "f32");
    bench_pass_rate_precision::<f64>(criterion, "f64");
}
