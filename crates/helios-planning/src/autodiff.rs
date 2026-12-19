//! coeus-autograd gradient backend for the planning objective.
//!
//! Computes `∇ₓ ½‖A·x − d‖²` by reverse-mode automatic differentiation over the
//! coeus tape (the mandated Atlas tensor/autodiff component) instead of the
//! hand-derived `Aᵀ(A·x − d)` in [`optimize_beam_weights`]. For the quadratic objective the two are
//! mathematically identical — the differential test pins them against each other
//! — and the autodiff path is what generalizes to non-quadratic (DVH/biological)
//! objectives, where no closed-form gradient exists.
//!
//! Feature-gated behind `autodiff` so the tensor/tape machinery stays out of the
//! core build. The feature gates a complete implementation, not a stub.

use crate::optimize::DoseInfluence;
use aequitas::systems::si::quantities::{AbsorbedDose, Dimensionless};
use asclepius::VolumeEffect;
use asclepius_coeus::response::radiation::generalized_equivalent_uniform_dose;
use coeus_autograd::{add, matmul, mul, relu, sub, sum, Var};
use coeus_core::{BackendError, MoiraiBackend};
use coeus_tensor::Tensor;
use helios_quantities::HeliosError;

type AutodiffVar = Var<f64, MoiraiBackend>;

/// The Helios error for a `CoeUs` backend failure.
///
/// The tensor and autodiff surfaces report allocation, shape, and
/// device-transfer failures; the reason the backend gives is carried
/// through so the message names the cause.
#[expect(
    clippy::needless_pass_by_value,
    reason = "map_err hands the error over; taking it by reference would bind the closure to a borrow the error does not outlive"
)]
fn backend_error(error: BackendError) -> HeliosError {
    HeliosError::TensorBackend {
        reason: error.to_string(),
    }
}

/// A constant (non-differentiated) scalar `Var` of shape `[1]` on `backend`.
///
/// # Errors
///
/// [`HeliosError::TensorBackend`] if the tensor or its gradient buffer
/// cannot be built.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "Tensor::from_slice_on borrows the backend; callers keep ownership"
)]
fn scalar_const(value: f64, backend: &MoiraiBackend) -> Result<AutodiffVar, HeliosError> {
    let tensor = Tensor::from_slice_on(vec![1], &[value], backend).map_err(backend_error)?;
    Var::new(tensor, false).map_err(backend_error)
}

#[inline]
fn require_beamlet_weights(
    x: &[f64],
    beamlets: usize,
    field: &'static str,
) -> Result<(), HeliosError> {
    if x.len() == beamlets {
        return Ok(());
    }
    Err(HeliosError::InvalidDomainValue {
        field,
        value: x.len() as f64,
        reason: "weight count must equal the beamlet count",
    })
}

#[inline]
fn design_and_weight_var(
    influence: &DoseInfluence<f64>,
    x: &[f64],
    backend: MoiraiBackend,
) -> Result<(AutodiffVar, AutodiffVar), HeliosError> {
    let (voxels, beamlets) = influence.dims();
    let a = Var::new(
        Tensor::from_slice_on(vec![voxels, beamlets], influence.rows(), &backend)
            .map_err(backend_error)?,
        false,
    )
    .map_err(backend_error)?;
    let xv = Var::new(
        Tensor::from_slice_on(vec![beamlets, 1], x, &backend).map_err(backend_error)?,
        true,
    )
    .map_err(backend_error)?;
    Ok((a, xv))
}

#[inline]
fn require_gradient(xv: &AutodiffVar, field: &'static str) -> Result<Vec<f64>, HeliosError> {
    let grad = xv.grad().ok_or(HeliosError::InvalidDomainValue {
        field,
        value: f64::NAN,
        reason: "autograd tape produced no gradient for x",
    })?;
    Ok(grad.as_slice().to_vec())
}

/// Gradient of the quadratic objective `½‖A·x − d‖²` with respect to `x`,
/// computed by coeus reverse-mode autodiff.
///
/// Tape: `r = A·x − d` → `loss = Σ r⊙r = ‖r‖²` → backward. The tape gradient of
/// `‖r‖²` is `2·Aᵀr`, so the returned gradient is halved to match the
/// `½‖·‖²` convention (and the exact hand gradient in
/// [`optimize_beam_weights`](crate::optimize_beam_weights)).
///
/// Values cross the coeus boundary as `f64` (the tensor backend's reference
/// precision; the same concrete-at-the-boundary convention as the PyO3/DICOM
/// boundaries).
///
/// # Errors
/// [`HeliosError::InvalidDomainValue`] if `x`/`prescription` lengths do not match
/// `influence.dims()`.
pub fn objective_gradient_autodiff(
    influence: &DoseInfluence<f64>,
    x: &[f64],
    prescription: &[f64],
) -> Result<Vec<f64>, HeliosError> {
    let (voxels, beamlets) = influence.dims();
    require_beamlet_weights(x, beamlets, "objective_gradient_autodiff::x")?;
    if prescription.len() != voxels {
        return Err(HeliosError::InvalidDomainValue {
            field: "objective_gradient_autodiff::prescription",
            value: prescription.len() as f64,
            reason: "prescription length must equal the voxel count",
        });
    }

    let backend = MoiraiBackend::new();
    // A: constants (no gradient tracked); x: the differentiated variable.
    let (a, xv) = design_and_weight_var(influence, x, backend)?;
    let d = Var::new(
        Tensor::from_slice_on(vec![voxels, 1], prescription, &backend).map_err(backend_error)?,
        false,
    )
    .map_err(backend_error)?;

    let r = sub(&matmul(&a, &xv).map_err(backend_error)?, &d).map_err(backend_error)?;
    let loss = sum(&mul(&r, &r).map_err(backend_error)?).map_err(backend_error)?;
    // ‖r‖² — tape gradient wrt x is 2·Aᵀr.
    loss.backward().map_err(backend_error)?;

    let grad = require_gradient(&xv, "objective_gradient_autodiff::grad")?;
    Ok(grad.into_iter().map(|g| 0.5 * g).collect())
}

/// One-sided DVH-style penalty band for the non-quadratic planning objective:
/// underdose below `floor` and overdose above `ceiling` are penalized
/// quadratically; dose inside the band costs nothing.
#[derive(Debug, Clone, Copy)]
pub struct DvhPenalty<'a> {
    /// Per-voxel prescription floor (underdose below it is penalized).
    pub floor: &'a [AbsorbedDose<f64>],
    /// Per-voxel dose ceiling (overdose above it is penalized).
    pub ceiling: &'a [AbsorbedDose<f64>],
    /// Weight on the underdose term.
    pub weight_under: f64,
    /// Weight on the overdose term.
    pub weight_over: f64,
}

/// Non-quadratic DVH-penalty objective and its autodiff gradient:
///
/// ```text
/// L(x) = w_u · Σ relu(floor − A·x)² + w_o · Σ relu(A·x − ceiling)²
/// ```
///
/// This is the piecewise (one-sided) clinical objective — no closed-form gradient
/// in general — computed on the coeus tape (`relu` kinks handled by reverse-mode
/// AD). For verification the sub-gradient is still hand-derivable:
/// `∇L = −2·w_u·Aᵀ relu(floor − A·x) + 2·w_o·Aᵀ relu(A·x − ceiling)`, the
/// differential oracle in the tests. Returns `(objective value, gradient)`.
///
/// # Errors
/// [`HeliosError::InvalidDomainValue`] on any length mismatch with
/// `influence.dims()`.
pub fn dvh_objective_gradient_autodiff(
    influence: &DoseInfluence<f64>,
    x: &[f64],
    penalty: &DvhPenalty<'_>,
) -> Result<(f64, Vec<f64>), HeliosError> {
    let (voxels, beamlets) = influence.dims();
    if x.len() != beamlets {
        return Err(HeliosError::InvalidDomainValue {
            field: "dvh_objective_gradient_autodiff",
            value: x.len() as f64,
            reason: "weight count must equal the beamlet count",
        });
    }
    for len in [penalty.floor.len(), penalty.ceiling.len()] {
        if len != voxels {
            return Err(HeliosError::InvalidDomainValue {
                field: "dvh_objective_gradient_autodiff",
                value: len as f64,
                reason: "penalty band length must equal the voxel count",
            });
        }
    }

    let backend = MoiraiBackend::new();
    let (a, xv) = design_and_weight_var(influence, x, backend)?;
    // The autodiff tensor is a scalar numerical boundary. Preserve the
    // physical dose type through the public contract and unwrap it once here.
    let floor_values: Vec<f64> = penalty.floor.iter().map(|dose| *dose.as_base()).collect();
    let ceiling_values: Vec<f64> = penalty.ceiling.iter().map(|dose| *dose.as_base()).collect();
    let floor = Var::new(
        Tensor::from_slice_on(vec![voxels, 1], &floor_values, &backend).map_err(backend_error)?,
        false,
    )
    .map_err(backend_error)?;
    let ceiling = Var::new(
        Tensor::from_slice_on(vec![voxels, 1], &ceiling_values, &backend).map_err(backend_error)?,
        false,
    )
    .map_err(backend_error)?;
    let wu = Var::new(
        Tensor::from_slice_on(vec![1], &[penalty.weight_under], &backend).map_err(backend_error)?,
        false,
    )
    .map_err(backend_error)?;
    let wo = Var::new(
        Tensor::from_slice_on(vec![1], &[penalty.weight_over], &backend).map_err(backend_error)?,
        false,
    )
    .map_err(backend_error)?;

    let ax = matmul(&a, &xv).map_err(backend_error)?;
    let under = relu(&sub(&floor, &ax).map_err(backend_error)?).map_err(backend_error)?; // relu(floor − dose)
    let over = relu(&sub(&ax, &ceiling).map_err(backend_error)?).map_err(backend_error)?; // relu(dose − ceiling)
    let loss = add(
        &mul(
            &sum(&mul(&under, &under).map_err(backend_error)?).map_err(backend_error)?,
            &wu,
        )
        .map_err(backend_error)?,
        &mul(
            &sum(&mul(&over, &over).map_err(backend_error)?).map_err(backend_error)?,
            &wo,
        )
        .map_err(backend_error)?,
    )
    .map_err(backend_error)?;
    let value = loss.tensor.as_slice()[0];
    loss.backward().map_err(backend_error)?;

    let grad = require_gradient(&xv, "dvh_objective_gradient_autodiff::grad")?;
    Ok((value, grad))
}

/// Projected-gradient descent on the non-quadratic DVH-penalty objective, using
/// the coeus autodiff gradient each iteration (`x ← max(0, x − step·∇L)`).
///
/// The objective is convex (a sum of squared hinges composed with a linear map),
/// so descent with a suitable step reaches the constrained optimum; the tests
/// assert the clinical semantics (target voxels raised to the floor, OAR voxels
/// held under the ceiling, weights non-negative).
///
/// # Errors
/// As [`dvh_objective_gradient_autodiff`].
pub fn optimize_beam_weights_dvh(
    influence: &DoseInfluence<f64>,
    penalty: &DvhPenalty<'_>,
    iterations: usize,
    step: f64,
) -> Result<Vec<f64>, HeliosError> {
    let (_, beamlets) = influence.dims();
    let mut x = vec![0.0f64; beamlets];
    for _ in 0..iterations {
        let (_, grad) = dvh_objective_gradient_autodiff(influence, &x, penalty)?;
        for (xj, gj) in x.iter_mut().zip(&grad) {
            *xj = (*xj - step * gj).max(0.0);
        }
    }
    Ok(x)
}

/// Which side of the gEUD reference an [`EudPenalty`] penalizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EudKind {
    /// Penalize gEUD **above** the reference (an OAR dose ceiling; `a ≥ 1`).
    UpperLimit,
    /// Penalize gEUD **below** the reference (a target dose floor; `a < 1`).
    LowerLimit,
}

/// A one-sided quadratic gEUD objective for one structure: penalize the
/// structure's gEUD for violating `reference` on the [`kind`](Self::kind) side,
/// weighted by `weight`.
#[derive(Debug, Clone, Copy)]
pub struct EudPenalty {
    /// Niemierko volume-effect parameter (`a ≠ 0`).
    pub a: Dimensionless<f64>,
    /// gEUD reference dose (ceiling for `UpperLimit`, floor for `LowerLimit`).
    pub reference: AbsorbedDose<f64>,
    /// Which side is penalized.
    pub kind: EudKind,
    /// Penalty weight.
    pub weight: f64,
}

/// Objective value and gradient of a one-sided gEUD penalty
/// `weight · relu(±(gEUD(A·x) − reference))²` with respect to the beam weights
/// `x`, computed on the coeus tape.
///
/// The dose field is passed directly to the differentiable Asclepius gEUD law,
/// so Helios owns only the planning objective while Asclepius owns its response
/// equation and stabilized tape construction. The tests pin the returned
/// gradient against a central finite-difference of the objective.
///
/// # Errors
/// [`HeliosError::InvalidDomainValue`] if `x`'s length differs from the beamlet
/// count, or `penalty.a == 0`.
pub fn eud_objective_gradient_autodiff(
    influence: &DoseInfluence<f64>,
    x: &[f64],
    penalty: &EudPenalty,
) -> Result<(f64, Vec<f64>), HeliosError> {
    let (_, beamlets) = influence.dims();
    require_beamlet_weights(x, beamlets, "eud_objective_gradient_autodiff::x")?;
    let volume_effect =
        VolumeEffect::new(*penalty.a.as_base()).map_err(|_| HeliosError::InvalidDomainValue {
            field: "eud_objective_gradient_autodiff::a",
            value: *penalty.a.as_base(),
            reason: "gEUD volume parameter must be finite and non-zero",
        })?;

    let backend = MoiraiBackend::new();
    let (a, xv) = design_and_weight_var(influence, x, backend)?;

    let dose = matmul(&a, &xv).map_err(backend_error)?;
    let geud =
        generalized_equivalent_uniform_dose(&dose, volume_effect).map_err(|error| match error {
            asclepius_coeus::AutodiffResponseError::InvalidDose { value, .. } => {
                HeliosError::InvalidDomainValue {
                    field: "eud_objective_gradient_autodiff::dose",
                    value,
                    reason: "dose observation violates the Asclepius gEUD domain",
                }
            }
            asclepius_coeus::AutodiffResponseError::EmptyObservation => {
                HeliosError::InvalidDomainValue {
                    field: "eud_objective_gradient_autodiff::dose",
                    value: f64::NAN,
                    reason: "dose observation must not be empty",
                }
            }
            asclepius_coeus::AutodiffResponseError::Backend(error) => backend_error(error),
            _ => HeliosError::InvalidDomainValue {
                field: "eud_objective_gradient_autodiff::dose",
                value: f64::NAN,
                reason: "dose observation violates the Asclepius gEUD domain",
            },
        })?;

    // One-sided hinge: violation = ±(gEUD − reference), penalized when > 0.
    let reference = scalar_const(*penalty.reference.as_base(), &backend)?;
    let violation = match penalty.kind {
        EudKind::UpperLimit => sub(&geud, &reference).map_err(backend_error)?,
        EudKind::LowerLimit => sub(&reference, &geud).map_err(backend_error)?,
    };
    let hinge = relu(&violation).map_err(backend_error)?;
    let weight = scalar_const(penalty.weight, &backend)?;
    let loss = mul(&mul(&hinge, &hinge).map_err(backend_error)?, &weight).map_err(backend_error)?;

    let value = loss.tensor.as_slice()[0];
    loss.backward().map_err(backend_error)?;
    let grad = require_gradient(&xv, "eud_objective_gradient_autodiff::grad")?;
    Ok((value, grad))
}

#[cfg(test)]
mod tests {
    use super::*;
    use eunomia::assert_relative_eq;

    fn dose(value: f64) -> AbsorbedDose<f64> {
        AbsorbedDose::from_base(value)
    }

    fn dimensionless(value: f64) -> Dimensionless<f64> {
        Dimensionless::from_base(value)
    }

    // Independent scalar gEUD oracle for the coeus-tape gEUD — deliberately a
    // separate implementation from both the tape and helios-analysis's
    // `generalized_eud` (a differential test must not check code against itself).
    fn geud_ref(doses: &[f64], a: f64) -> f64 {
        let n = doses.len() as f64;
        (doses.iter().map(|&d| d.powf(a)).sum::<f64>() / n).powf(1.0 / a)
    }

    /// 3×2 influence with distinct entries; the differential oracle is the exact
    /// hand gradient Aᵀ(A·x − d) from the projected-gradient solver.
    fn influence() -> DoseInfluence<f64> {
        DoseInfluence::from_rows(3, 2, vec![1.0, 2.0, 0.5, -1.0, 3.0, 4.0])
            .expect("synthetic dose-influence matrix is well-formed")
    }

    // All-positive 3×2 influence so `A·x > 0` for positive `x` (gEUD with a
    // non-integer `a` needs positive dose).
    fn positive_influence() -> DoseInfluence<f64> {
        DoseInfluence::from_rows(3, 2, vec![1.0, 0.5, 2.0, 1.0, 0.5, 1.5])
            .expect("synthetic dose-influence matrix is well-formed")
    }

    #[test]
    fn tape_geud_value_matches_the_analytic_geud() {
        // UpperLimit with reference 0 makes the objective L = gEUD², so √L is the
        // tape's gEUD — cross-check it against the independent geud_ref oracle.
        let inf = positive_influence();
        let x = [0.8, 0.6];
        let a = 2.5;
        let penalty = EudPenalty {
            a: dimensionless(a),
            reference: dose(0.0),
            kind: EudKind::UpperLimit,
            weight: 1.0,
        };
        let (value, _) = eud_objective_gradient_autodiff(&inf, &x, &penalty)
            .expect("planning fixture round-trips");
        let analytic = geud_ref(&inf.apply(&x).expect("valid weights"), a);
        assert_relative_eq!(value.sqrt(), analytic, max_relative = 1e-10);
    }

    #[test]
    fn eud_gradient_matches_central_finite_difference() {
        // Active upper hinge: pin the tape gradient against a central finite
        // difference of the objective (the differential oracle over the whole
        // gEUD-plus-penalty tape).
        let inf = positive_influence();
        let x = [0.8, 0.6];
        let a = 3.0;
        let geud = geud_ref(&inf.apply(&x).expect("valid weights"), a);
        let penalty = EudPenalty {
            a: dimensionless(a),
            reference: dose(0.5 * geud), // strictly below gEUD ⇒ hinge active
            kind: EudKind::UpperLimit,
            weight: 2.0,
        };
        let value_at = |x: &[f64]| {
            eud_objective_gradient_autodiff(&inf, x, &penalty)
                .expect("finite sample points keep the objective solvable")
                .0
        };
        let (_, grad) = eud_objective_gradient_autodiff(&inf, &x, &penalty)
            .expect("planning fixture round-trips");
        let h = 1e-6;
        for k in 0..x.len() {
            let (mut xp, mut xm) = (x, x);
            xp[k] += h;
            xm[k] -= h;
            let fd = (value_at(&xp) - value_at(&xm)) / (2.0 * h);
            assert_relative_eq!(grad[k], fd, max_relative = 1e-5, epsilon = 1e-7);
        }
    }

    #[test]
    fn eud_gradient_is_zero_within_the_limit() {
        // gEUD strictly below the upper reference ⇒ hinge inactive ⇒ L = 0, ∇ = 0.
        let inf = positive_influence();
        let x = [0.8, 0.6];
        let a = 3.0;
        let geud = geud_ref(&inf.apply(&x).expect("valid weights"), a);
        let penalty = EudPenalty {
            a: dimensionless(a),
            reference: dose(geud * 2.0), // well above ⇒ no violation
            kind: EudKind::UpperLimit,
            weight: 5.0,
        };
        let (value, grad) = eud_objective_gradient_autodiff(&inf, &x, &penalty)
            .expect("planning fixture round-trips");
        assert_relative_eq!(value, 0.0, epsilon = 1e-12);
        for g in grad {
            assert_relative_eq!(g, 0.0, epsilon = 1e-12);
        }
    }

    #[test]
    fn eud_zero_a_and_shape_mismatch_are_typed_errors() {
        let inf = positive_influence();
        let bad_a = EudPenalty {
            a: dimensionless(0.0),
            reference: dose(1.0),
            kind: EudKind::UpperLimit,
            weight: 1.0,
        };
        assert_eq!(
            eud_objective_gradient_autodiff(&inf, &[0.8, 0.6], &bad_a),
            Err(HeliosError::InvalidDomainValue {
                field: "eud_objective_gradient_autodiff::a",
                value: 0.0,
                reason: "gEUD volume parameter must be finite and non-zero",
            })
        );
        let ok = EudPenalty {
            a: dimensionless(2.0),
            reference: dose(1.0),
            kind: EudKind::UpperLimit,
            weight: 1.0,
        };
        assert_eq!(
            eud_objective_gradient_autodiff(&inf, &[0.8], &ok),
            Err(HeliosError::InvalidDomainValue {
                field: "eud_objective_gradient_autodiff::x",
                value: 1.0,
                reason: "weight count must equal the beamlet count",
            })
        );
    }

    #[test]
    fn autodiff_gradient_matches_the_exact_hand_gradient() {
        let inf = influence();
        let x = [0.7, -0.3];
        let d = [1.0, 0.5, 2.0];

        // Exact: Aᵀ(A·x − d).
        let ax = inf.apply(&x).expect("valid weights");
        let residual: Vec<f64> = ax.iter().zip(&d).map(|(&a, &b)| a - b).collect();
        let exact = inf.transpose_apply(&residual).expect("valid residual");

        let auto = objective_gradient_autodiff(&inf, &x, &d).expect("gradient");
        assert_eq!(auto.len(), exact.len());
        for (i, (&g, &e)) in auto.iter().zip(&exact).enumerate() {
            // Same values through a different summation route: bound at 1e-12
            // relative (f64; tiny fixed dims, reduction depth ≤ 3).
            assert_relative_eq!(g, e, max_relative = 1e-12, epsilon = 1e-14);
            let _ = i;
        }
    }

    #[test]
    fn gradient_is_zero_at_the_least_squares_optimum() {
        // Identity influence: optimum x* = d exactly → ∇ = 0.
        let inf = DoseInfluence::from_rows(2, 2, vec![1.0, 0.0, 0.0, 1.0])
            .expect("planning fixture round-trips");
        let d = [2.0, -1.5];
        let grad = objective_gradient_autodiff(&inf, &d, &d).expect("gradient");
        for &g in &grad {
            assert_relative_eq!(g, 0.0, epsilon = 1e-14);
        }
    }

    #[test]
    fn dvh_gradient_matches_the_hand_subgradient() {
        // ∇L = −2·w_u·Aᵀ relu(f − Ax) + 2·w_o·Aᵀ relu(Ax − c). Choose x so both
        // hinges are strictly active somewhere (no kink ambiguity).
        let inf = influence();
        let x = [0.4, -0.2];
        let floor = [dose(1.0), dose(0.2), dose(0.5)];
        let ceiling = [dose(1.5), dose(0.4), dose(0.9)];
        let penalty = DvhPenalty {
            floor: &floor,
            ceiling: &ceiling,
            weight_under: 2.0,
            weight_over: 3.0,
        };
        let ax = inf.apply(&x).expect("valid weights");
        let floor_values: Vec<f64> = floor.iter().map(|value| *value.as_base()).collect();
        let ceiling_values: Vec<f64> = ceiling.iter().map(|value| *value.as_base()).collect();
        let under: Vec<f64> = ax
            .iter()
            .zip(&floor_values)
            .map(|(&d, &f)| (f - d).max(0.0))
            .collect();
        let over: Vec<f64> = ax
            .iter()
            .zip(&ceiling_values)
            .map(|(&d, &c)| (d - c).max(0.0))
            .collect();
        let gu = inf.transpose_apply(&under).expect("valid residual");
        let go = inf.transpose_apply(&over).expect("valid residual");
        let hand: Vec<f64> = gu
            .iter()
            .zip(&go)
            .map(|(&u, &o)| -2.0 * 2.0 * u + 2.0 * 3.0 * o)
            .collect();

        let (value, auto) = dvh_objective_gradient_autodiff(&inf, &x, &penalty).expect("grad");
        // Objective value cross-check.
        let expected_value = 2.0 * under.iter().map(|u| u * u).sum::<f64>()
            + 3.0 * over.iter().map(|o| o * o).sum::<f64>();
        assert_relative_eq!(value, expected_value, max_relative = 1e-12);
        for (&g, &h) in auto.iter().zip(&hand) {
            assert_relative_eq!(g, h, max_relative = 1e-12, epsilon = 1e-14);
        }
    }

    #[test]
    fn gradient_is_zero_inside_the_penalty_band() {
        // Dose strictly between floor and ceiling everywhere → both hinges
        // inactive → L = 0 and ∇L = 0 (the band is free).
        let inf = DoseInfluence::from_rows(2, 2, vec![1.0, 0.0, 0.0, 1.0])
            .expect("planning fixture round-trips");
        let x = [1.0, 1.0]; // dose = [1, 1]
        let penalty = DvhPenalty {
            floor: &[dose(0.5), dose(0.5)],
            ceiling: &[dose(2.0), dose(2.0)],
            weight_under: 1.0,
            weight_over: 1.0,
        };
        let (value, grad) = dvh_objective_gradient_autodiff(&inf, &x, &penalty).expect("grad");
        assert_relative_eq!(value, 0.0, epsilon = 1e-14);
        for &g in &grad {
            assert_relative_eq!(g, 0.0, epsilon = 1e-14);
        }
    }

    #[test]
    fn dvh_optimizer_meets_target_floor_and_oar_ceiling() {
        // Voxel 0 is the target (floor 1.0), voxel 1 the OAR (ceiling 0.3).
        // Beamlet 0 doses both (target 1.0, OAR 0.5/unit); beamlet 1 doses only
        // the target. The optimum uses beamlet 1 (OAR-sparing) to reach the floor
        // while keeping the OAR under its ceiling.
        let inf = DoseInfluence::from_rows(2, 2, vec![1.0, 1.0, 0.5, 0.0])
            .expect("planning fixture round-trips");
        let penalty = DvhPenalty {
            floor: &[dose(1.0), dose(0.0)],
            ceiling: &[dose(10.0), dose(0.3)],
            weight_under: 1.0,
            weight_over: 10.0,
        };
        let x = optimize_beam_weights_dvh(&inf, &penalty, 500, 0.05).expect("optimize");
        let dose = inf.apply(&x).expect("valid weights");
        assert!(x.iter().all(|&w| w >= 0.0), "weights must be non-negative");
        assert!(dose[0] > 0.95, "target dose {} below floor", dose[0]);
        assert!(dose[1] < 0.35, "OAR dose {} above ceiling", dose[1]);
    }

    #[test]
    fn shape_mismatches_are_typed_errors() {
        let inf = influence();
        assert!(objective_gradient_autodiff(&inf, &[1.0], &[1.0, 1.0, 1.0]).is_err());
        assert!(objective_gradient_autodiff(&inf, &[1.0, 2.0], &[1.0]).is_err());
    }
}
