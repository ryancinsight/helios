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
