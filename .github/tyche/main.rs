use mnemosyne::counting::{CountingAllocator, measure};
use std::{alloc::System, hint::black_box, io::Write, time::Instant};

#[global_allocator]
static ALLOCATOR: CountingAllocator<System> = CountingAllocator::new(System);

use aequitas::systems::si::{
    quantities::{Angle, Length},
    units::{Millimeter, Radian},
};
use helios_imaging::{Sinogram, add_quantum_noise};

fn main() {
    const ROWS: usize = 257;
    const COLS: usize = 511;
    if std::env::args().nth(1).as_deref() == Some("draws") {
        use tyche_core::{Seed, SplitMix64, StandardNormal};
        let mut out = std::io::BufWriter::new(std::io::stdout().lock());
        for seed in [0, 42, u64::MAX] {
            for index in 0..ROWS * COLS {
                let z = StandardNormal::<f64, SplitMix64>::at(Seed::new(seed), index as u64, 0);
                out.write_all(&z.to_le_bytes()).unwrap();
            }
        }
        return;
    }
    let input = Sinogram::from_readings(
        (0..ROWS)
            .map(|i| Angle::from_unit::<Radian>(i as f64 / 100.0))
            .collect(),
        (0..COLS)
            .map(|i| Length::from_unit::<Millimeter>(i as f64 - 255.0))
            .collect(),
        (0..ROWS * COLS).map(|i| (i % 997) as f64 / 128.0).collect(),
    )
    .unwrap();
    let run = |seed| add_quantum_noise(&input, 1e4, seed).unwrap();
    if std::env::args().nth(1).is_some() {
        let mut out = std::io::BufWriter::new(std::io::stdout().lock());
        for seed in [0, 42, u64::MAX] {
            let fields = run(seed);
            for i in 0..ROWS {
                for j in 0..COLS {
                    let value: f64 = fields.get(i, j);
                    assert!(value.is_finite());
                    out.write_all(&value.to_le_bytes()).unwrap();
                }
            }
        }
        return;
    }

    black_box(run(1));
    let (elapsed, counts) = measure(|| {
        let start = Instant::now();
        for seed in 2..6 {
            black_box(run(black_box(seed)));
        }
        start.elapsed()
    });
    println!(
        "{} {} {} {}",
        elapsed.as_nanos(),
        counts.allocations,
        counts.reallocations,
        counts.bytes_allocated
    );
}
