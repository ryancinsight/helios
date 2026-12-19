//! Validation and step-bound regression tests for `helios_planning::optimize`
//! (#273, #283).

use eunomia::assert_relative_eq;
use helios_planning::{objective_value, optimize_beam_weights, DoseInfluence};
use helios_quantities::HeliosError;

fn identity(n: usize) -> DoseInfluence<f64> {
    let mut data = vec![0.0; n * n];
    for i in 0..n {
        data[i * n + i] = 1.0;
    }
    DoseInfluence::from_rows(n, n, data).expect("valid identity matrix")
}

#[test]
fn from_rows_rejects_overflow_and_nonfinite_entries() {
    let overflow = DoseInfluence::<f64>::from_rows(usize::MAX, 2, Vec::new());
    assert!(matches!(
        overflow,
        Err(HeliosError::InvalidDomainValue { .. })
    ));

    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let err = DoseInfluence::from_rows(1, 2, vec![1.0, bad]);
        assert!(matches!(err, Err(HeliosError::InvalidDomainValue { .. })));
    }
}

#[test]
fn apply_transpose_and_objective_validate_lengths_and_finiteness() {
    let a = identity(3);

    assert!(matches!(
        a.apply(&[1.0, 1.0]),
        Err(HeliosError::InvalidDomainValue {
            field: "DoseInfluence::apply::x",
            ..
        })
    ));
    assert!(matches!(
        a.apply(&[1.0, f64::NAN, 1.0]),
        Err(HeliosError::InvalidDomainValue {
            field: "DoseInfluence::apply::x",
            ..
        })
    ));
    assert!(matches!(
        a.transpose_apply(&[1.0]),
        Err(HeliosError::InvalidDomainValue {
            field: "DoseInfluence::transpose_apply::r",
            ..
        })
    ));
    assert!(matches!(
        a.transpose_apply(&[1.0, 1.0, 1.0, 1.0]),
        Err(HeliosError::InvalidDomainValue {
            field: "DoseInfluence::transpose_apply::r",
            ..
        })
    ));
    assert!(matches!(
        a.transpose_apply(&[1.0, f64::INFINITY, 1.0]),
        Err(HeliosError::InvalidDomainValue {
            field: "DoseInfluence::transpose_apply::r",
            ..
        })
    ));
    assert!(matches!(
        objective_value(&a, &[1.0, 2.0, 3.0], &[1.0, 2.0]),
        Err(HeliosError::InvalidDomainValue {
            field: "objective_value::prescription",
            ..
        })
    ));
    assert!(matches!(
        objective_value(&a, &[1.0, 2.0], &[1.0, 2.0, 3.0]),
        Err(HeliosError::InvalidDomainValue {
            field: "objective_value::x",
            ..
        })
    ));
    assert!(matches!(
        objective_value(&a, &[1.0, 2.0, 3.0], &[1.0, f64::NAN, 3.0]),
        Err(HeliosError::InvalidDomainValue {
            field: "objective_value::prescription",
            ..
        })
    ));
}

#[test]
fn optimize_rejects_mismatched_and_nonfinite_inputs() {
    let a = identity(3);

    for bad_rx in [
        vec![1.0, 2.0],
        vec![1.0, 2.0, 3.0, 100.0],
        vec![1.0, f64::NAN, 3.0],
        vec![1.0, f64::INFINITY, 3.0],
    ] {
        assert!(matches!(
            optimize_beam_weights(&a, &bad_rx, 50, 0.5),
            Err(HeliosError::InvalidDomainValue {
                field: "optimize_beam_weights::prescription",
                ..
            })
        ));
    }

    for bad_step in [0.0, -0.5, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            optimize_beam_weights(&a, &[1.0, 2.0, 3.0], 50, bad_step),
            Err(HeliosError::InvalidDomainValue {
                field: "optimize_beam_weights::step",
                ..
            })
        ));
    }
}

#[test]
fn optimize_enforces_lipschitz_step_bound() {
    let one = DoseInfluence::from_rows(1, 1, vec![1.0]).expect("valid 1x1 matrix");
    for bad_step in [2.0, 3.0] {
        assert!(matches!(
            optimize_beam_weights(&one, &[1.0], 10, bad_step),
            Err(HeliosError::InvalidDomainValue {
                field: "optimize_beam_weights::step",
                ..
            })
        ));
    }

    let w = optimize_beam_weights(&one, &[1.0], 200, 1.9).expect("step < 2/L converges");
    assert_relative_eq!(w[0], 1.0, epsilon = 1e-4);

    // Signed matrix [[1, -1]] has ||A^T A||_2 = 2, so step = 1.0 is at 2/L.
    let signed = DoseInfluence::from_rows(1, 2, vec![1.0, -1.0]).expect("valid 1x2 matrix");
    assert!(matches!(
        optimize_beam_weights(&signed, &[1.0], 10, 1.0),
        Err(HeliosError::InvalidDomainValue {
            field: "optimize_beam_weights::step",
            ..
        })
    ));

    // Identity 2x2 has ||A^T A||_2 = 1 exactly, so step = 2.0 must fail.
    let id2 = identity(2);
    assert!(matches!(
        optimize_beam_weights(&id2, &[2.0, 3.0], 10, 2.0),
        Err(HeliosError::InvalidDomainValue {
            field: "optimize_beam_weights::step",
            ..
        })
    ));
}

#[test]
fn optimize_handles_zero_matrix_and_lipschitz_overflow() {
    let zero = DoseInfluence::from_rows(2, 2, vec![0.0; 4]).expect("valid zero matrix");
    let w = optimize_beam_weights(&zero, &[1.0, 2.0], 10, 1.0)
        .expect("L == 0 admits any finite positive step");
    assert_eq!(w, vec![0.0, 0.0]);

    let huge = DoseInfluence::from_rows(1, 1, vec![1.0e200]).expect("finite matrix entry");
    assert!(matches!(
        optimize_beam_weights(&huge, &[1.0], 10, 1.0e-300),
        Err(HeliosError::InvalidDomainValue {
            field: "optimize_beam_weights::lipschitz",
            ..
        })
    ));
}

#[test]
fn optimize_defeats_periodic_seed_cancellation_and_close_eigenvalues() {
    // 2x102 matrix where row 0 cancels any period-101 seed ([100, 0, ..., 0, -100])
    // and row 1 has a tiny 1e-12 entry; true ||A^T A||_2 = 20_000.
    let mut rows = vec![0.0; 2 * 102];
    rows[0] = 100.0;
    rows[101] = -100.0;
    rows[102 + 1] = 1.0e-12;
    let cancel = DoseInfluence::from_rows(2, 102, rows).expect("valid 2x102 matrix");
    assert!(matches!(
        optimize_beam_weights(&cancel, &[1.0, 0.0], 10, 1.0),
        Err(HeliosError::InvalidDomainValue {
            field: "optimize_beam_weights::step",
            ..
        })
    ));
    assert!(optimize_beam_weights(&cancel, &[1.0, 0.0], 10, 0.5e-4).is_ok());

    // diag(1.5, 1.0) has ||A^T A||_2 = 2.25, so step = 1.8 must be rejected.
    let diag = DoseInfluence::from_rows(2, 2, vec![1.5, 0.0, 0.0, 1.0]).expect("valid 2x2 diag");
    assert!(matches!(
        optimize_beam_weights(&diag, &[1.0, 1.0], 10, 1.8),
        Err(HeliosError::InvalidDomainValue {
            field: "optimize_beam_weights::step",
            ..
        })
    ));
}

#[test]
fn optimize_scales_norms_to_prevent_underflow_and_spurious_overflow() {
    // Underflow regime: L = 4e-166 (f64) and 4e-24 (f32).
    let tiny64 =
        DoseInfluence::from_rows(2, 2, vec![1.0e-83, 0.0, 0.0, 2.0e-83]).expect("valid f64 tiny");
    assert!(matches!(
        optimize_beam_weights(&tiny64, &[1.0, 1.0], 10, 0.6e166),
        Err(HeliosError::InvalidDomainValue {
            field: "optimize_beam_weights::step",
            ..
        })
    ));

    let tiny32 = DoseInfluence::from_rows(2, 2, vec![1.0e-12_f32, 0.0, 0.0, 2.0e-12_f32])
        .expect("valid f32 tiny");
    assert!(matches!(
        optimize_beam_weights(&tiny32, &[1.0_f32, 1.0_f32], 10, 0.6e24_f32),
        Err(HeliosError::InvalidDomainValue {
            field: "optimize_beam_weights::step",
            ..
        })
    ));

    // Finite-L large regime: L = 1e200 (f64) and 1e30 (f32) where L^2 overflows.
    let big64 =
        DoseInfluence::from_rows(2, 2, vec![1.0e100, 0.0, 0.0, 1.0e100]).expect("valid f64 big");
    assert!(optimize_beam_weights(&big64, &[1.0, 1.0], 10, 1.0e-200).is_ok());
    assert!(matches!(
        optimize_beam_weights(&big64, &[1.0, 1.0], 10, 2.1e-200),
        Err(HeliosError::InvalidDomainValue {
            field: "optimize_beam_weights::step",
            ..
        })
    ));

    let big32 = DoseInfluence::from_rows(2, 2, vec![1.0e15_f32, 0.0, 0.0, 1.0e15_f32])
        .expect("valid f32 big");
    assert!(optimize_beam_weights(&big32, &[1.0_f32, 1.0_f32], 10, 1.0e-30_f32).is_ok());
    assert!(matches!(
        optimize_beam_weights(&big32, &[1.0_f32, 1.0_f32], 10, 2.1e-30_f32),
        Err(HeliosError::InvalidDomainValue {
            field: "optimize_beam_weights::step",
            ..
        })
    ));
}
