//! Only this test thread contributes events. Neither callback allocates.
use helios_planning::{objective_value, optimize_beam_weights, DoseInfluence};
use mnemosyne::counting::measure;
use std::{cell::Cell, ffi::c_void, sync::Once};
#[derive(Clone, Copy, Default)]
struct Events {
    requests: [(usize, usize); 2],
    releases: [usize; 2],
    acquired: usize,
    freed: usize,
}
thread_local! { static EVENTS: Cell<Events> = Cell::new(Events::default()); }
extern "C" fn acquire(p: *mut c_void, size: usize) {
    let _ = EVENTS.try_with(|cell| {
        let mut e = cell.get();
        if let Some(slot) = e.requests.get_mut(e.acquired) {
            *slot = (p.addr(), size);
        }
        e.acquired = e.acquired.saturating_add(1);
        cell.set(e);
    });
}
extern "C" fn release(p: *mut c_void, _: usize) {
    let _ = EVENTS.try_with(|cell| {
        let mut e = cell.get();
        if let Some(slot) = e.releases.get_mut(e.freed) {
            *slot = p.addr();
        }
        e.freed = e.freed.saturating_add(1);
        cell.set(e);
    });
}
fn reset() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        mnemosyne::register_alloc_hook(Some(acquire));
        mnemosyne::register_free_hook(Some(release));
    });
    EVENTS.set(Events::default());
}
use mnemosyne::counting::CountingAllocator;
#[global_allocator]
static HOST: CountingAllocator<std::alloc::System> = CountingAllocator::new(std::alloc::System);
fn assert_scratch(events: Events, rows: usize, columns: usize) {
    assert_eq!((events.acquired, events.freed), (2, 2));
    let [(dose, dose_size), (grad, grad_size)] = events.requests;
    assert_eq!((dose_size, grad_size), (8 * rows, 8 * columns));
    assert!(dose != 0 && grad != 0 && dose != grad);
    assert_eq!(events.releases, [grad, dose]);
}

#[test]
fn scratch_lifetimes() {
    let _trace = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .without_time()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    );
    // A finite 1x1 matrix with A^T A outside the scalar range must
    // release both scratch regions on the estimator's early return.
    let huge = tracing::info_span!("arrange")
        .in_scope(|| DoseInfluence::from_rows(1, 1, vec![f64::MAX]).expect("finite coefficient"));
    let (error, host) = tracing::info_span!("act").in_scope(|| {
        reset();
        measure(|| optimize_beam_weights(&huge, &[1.], 1, 1.))
    });
    let events = EVENTS.get();
    tracing::info_span!("assert").in_scope(|| {
        assert!(
            matches!(error, Err(helios_quantities::HeliosError::InvalidDomainValue {
            field: "optimize_beam_weights::lipschitz", value, ..
        }) if value == f64::INFINITY)
        );
        assert_scratch(events, 1, 1);
        assert_eq!(
            (
                host.allocations,
                host.deallocations,
                host.reallocations,
                host.bytes_allocated,
                host.bytes_deallocated
            ),
            (1, 1, 0, 8, 8)
        );
    });
    for rows in [2, 3] {
        let a = tracing::info_span!("arrange", rows).in_scope(|| {
            let mut values = vec![0.; 2 * rows];
            values[0] = 1.;
            values[3] = 1.;
            DoseInfluence::from_rows(rows, 2, values).expect("two columns with optional zero row")
        });
        let (objective, host) = tracing::info_span!("act", rows).in_scope(|| {
            reset();
            measure(|| objective_value(&a, &[7., 0.], &[8., -2., 5.][..rows]))
        });
        let events = EVENTS.get();
        tracing::info_span!("assert", rows).in_scope(|| {
            // Squared residuals are 1 and 4, plus 25 for the optional zero row.
            assert_eq!(
                objective.expect("finite weights and target"),
                if rows == 2 { 2.5 } else { 15. }
            );
            assert_eq!((events.acquired, events.freed), (1, 1));
            assert_ne!(events.requests[0].0, 0);
            assert_eq!(events.requests[0], (events.releases[0], 8 * rows));
            assert_eq!(
                (host.allocations, host.deallocations, host.reallocations),
                (0, 0, 0)
            );
        });
        for (iterations, step) in [(0, 0.5), (1, 0.5), (3, 0.5), (8, 0.5), (3, 2.), (3, -1.)] {
            let (answer, host) = tracing::info_span!("act", iterations, step).in_scope(|| {
                reset();
                measure(|| optimize_beam_weights(&a, &[8_f64, -2., 5.][..rows], iterations, step))
            });
            let events = EVENTS.get();
            tracing::info_span!("assert", iterations, step).in_scope(|| {
                let expected = if step > 0. { 2 } else { 0 };
                assert_eq!((events.acquired, events.freed), (expected, expected));
                if expected > 0 {
                    assert_scratch(events, rows, 2);
                }
                let output = usize::from(step > 0.);
                assert_eq!(
                    (host.allocations, host.bytes_allocated, host.reallocations),
                    (output, 16 * output, 0)
                );
                assert_eq!(host.deallocations, usize::from(step == 2.));
                if step == 0.5 {
                    // AᵀA = I. The first component halves the distance to 8 at each step.
                    assert_eq!(
                        answer.expect("step below two"),
                        [
                            8. * (1.
                                - 0.5_f64
                                    .powi(i32::try_from(iterations).expect("at most eight steps"))),
                            0.
                        ]
                    );
                } else {
                    assert!(answer.is_err());
                }
            });
        }
    }

    let (influence, prescription) = tracing::info_span!("arrange").in_scope(|| {
        let (voxels, beamlets) = (32, 8);
        let rows: Vec<f64> = (0..voxels * beamlets)
            .map(|i| f64::from(u32::try_from(i % 13).expect("invariant: i % 13 < 13")) * 0.05)
            .collect();
        let influence = DoseInfluence::from_rows(voxels, beamlets, rows)
            .expect("invariant: rows.len() == voxels * beamlets");
        let prescription = vec![1.0; voxels];

        (influence, prescription)
    });
    for n in [1, 10, 1000] {
        let (weights, host) = tracing::info_span!("act", n).in_scope(|| {
            reset();
            measure(|| optimize_beam_weights(&influence, &prescription, n, 1.0e-3))
        });
        let events = EVENTS.get();
        tracing::info_span!("assert", n).in_scope(|| {
            assert_eq!(weights.expect("valid convergent step").len(), 8);
            assert_eq!(
                (
                    host.allocations,
                    host.deallocations,
                    host.reallocations,
                    host.bytes_allocated
                ),
                (1, 0, 0, 64)
            );
            assert_eq!((events.acquired, events.freed), (2, 2));
            assert_scratch(events, 32, 8);
        });
    }
}
#[test]
fn matrix_owns_packed_rows_across_threads() {
    let _trace = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .without_time()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    );
    for columns in [57_usize, 64] {
        let input = tracing::info_span!("arrange", columns).in_scope(|| {
            (0..3 * columns)
                .map(|i| f64::from(u32::try_from(i).expect("bounded matrix")))
                .collect::<Vec<_>>()
        });
        let (matrix, host) = tracing::info_span!("act", columns).in_scope(|| {
            reset();
            measure(|| DoseInfluence::from_rows(3, columns, input).expect("packed matrix"))
        });
        let events = EVENTS.get();
        tracing::info_span!("assert", columns).in_scope(|| {
            let bytes = 3 * columns * 8;
            assert_eq!(
                (
                    host.allocations,
                    host.deallocations,
                    host.reallocations,
                    host.bytes_deallocated
                ),
                (0, 1, 0, bytes)
            );
            assert_eq!((events.acquired, events.freed), (1, 0));
            let address = matrix.rows().as_ptr().addr();
            assert_eq!(events.requests[0], (address, bytes));
            assert_eq!(address % 64, 0);
            assert_eq!(matrix.dims(), (3, columns));
            assert_eq!(matrix.rows().len(), 3 * columns);
            for (index, &entry) in matrix.rows().iter().enumerate() {
                assert_eq!(
                    entry,
                    f64::from(u32::try_from(index).expect("bounded matrix"))
                );
            }
            let mut weights = vec![0.; columns];
            weights[columns - 1] = 1.;
            let last = matrix.apply(&weights).expect("unit column");
            assert_eq!(last.len(), 3);
            for (i, &value) in last.iter().enumerate() {
                assert_eq!(
                    value,
                    f64::from(u32::try_from((i + 1) * columns - 1).expect("bounded index"))
                );
            }
            let (released, traffic) = std::thread::spawn(move || {
                reset();
                let ((), traffic) = measure(|| drop(matrix));
                (EVENTS.get(), traffic)
            })
            .join()
            .expect("drop thread");
            assert_eq!(
                (released.acquired, released.freed, released.releases[0]),
                (0, 1, address)
            );
            assert_eq!(
                (
                    traffic.allocations,
                    traffic.deallocations,
                    traffic.reallocations
                ),
                (0, 0, 0)
            );
        });
    }
    reset();
    assert!(DoseInfluence::<f64>::from_rows(usize::MAX, 2, vec![]).is_err());
    assert!(DoseInfluence::<f64>::from_rows(1, 2, vec![1.]).is_err());
    assert_eq!((EVENTS.get().acquired, EVENTS.get().freed), (0, 0));
}
