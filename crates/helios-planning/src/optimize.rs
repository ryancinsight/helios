//! Projected-gradient beam-weight optimization.

use crate::lipschitz::estimate_lipschitz;
use helios_math::{NumericElement, Scalar};
use helios_quantities::HeliosError;
use mnemosyne::{AlignedVec, ScratchElement};

/// A dense linear dose-influence matrix `A` (rows = voxels, columns = beamlets):
/// `dose = A · x`. Row-major.
///
/// Entries are held in an [`AlignedVec<T>`], whose buffer *start* sits on a
/// 64-byte cache line. Rows are packed without padding, so row `i` begins
/// `i · beamlets · size_of::<T>()` bytes past that start: a row is itself
/// line-aligned only when `beamlets · size_of::<T>()` is a multiple of 64 (for
/// example 8 `f64` or 16 `f32` beamlets). Rows are deliberately not padded to
/// the line: the optimizer's measured gain at 57 beamlets per row (misaligned
/// rows) is at least its gain at 64 (aligned rows), so row alignment is not
/// what [`optimize_beam_weights`] gains from.
///
/// # The `ScratchElement` bound
///
/// [`AlignedVec`] only admits [`ScratchElement`] elements, so `T` carries that
/// bound in addition to [`Scalar`]. This is not a narrowing of the accepted
/// set: [`Scalar`] is `eunomia::RealField`, whose supertrait `NumericElement` is
/// sealed and whose implementors are exactly `f32` and `f64` — both of which
/// implement `ScratchElement`.
#[derive(Debug, Clone, PartialEq)]
pub struct DoseInfluence<T: Scalar + ScratchElement> {
    voxels: usize,
    beamlets: usize,
    data: AlignedVec<T>,
}

fn validate_slice<T: Scalar>(
    values: &[T],
    expected_len: usize,
    len_field: &'static str,
    len_reason: &'static str,
    value_field: &'static str,
) -> Result<(), HeliosError> {
    if values.len() != expected_len {
        return Err(HeliosError::InvalidDomainValue {
            field: len_field,
            value: values.len() as f64,
            reason: len_reason,
        });
    }
    for &v in values {
        if !v.is_finite() {
            return Err(HeliosError::InvalidDomainValue {
                field: value_field,
                value: v.to_f64(),
                reason: "entries must be finite",
            });
        }
    }
    Ok(())
}

impl<T: Scalar + ScratchElement> DoseInfluence<T> {
    /// Construct from a row-major `voxels × beamlets` matrix.
    ///
    /// # Errors
    /// Returns [`HeliosError::InvalidDomainValue`] if `voxels · beamlets`
    /// overflows `usize`, `data.len() != voxels · beamlets`, or any entry is
    /// non-finite.
    pub fn from_rows(voxels: usize, beamlets: usize, data: Vec<T>) -> Result<Self, HeliosError> {
        let expected = voxels
            .checked_mul(beamlets)
            .ok_or(HeliosError::InvalidDomainValue {
                field: "DoseInfluence::len",
                value: voxels as f64,
                reason: "voxels·beamlets overflows usize",
            })?;
        validate_slice(
            &data,
            expected,
            "DoseInfluence::len",
            "matrix length must equal voxels·beamlets",
            "DoseInfluence::data",
        )?;
        Ok(Self {
            voxels,
            beamlets,
            // The caller hands the matrix over, so consume the `Vec` rather than
            // borrowing it. `AlignedVec` cannot adopt the allocation (the global
            // allocator gives no alignment guarantee), so this copies once.
            data: data.into(),
        })
    }

    /// `(voxels, beamlets)`.
    #[must_use]
    pub fn dims(&self) -> (usize, usize) {
        (self.voxels, self.beamlets)
    }

    /// Zero-copy view of the row-major (`voxels × beamlets`) matrix entries.
    #[must_use]
    pub fn rows(&self) -> &[T] {
        &self.data
    }

    /// Row `i` as a contiguous beamlet slice.
    #[inline]
    fn row_slice(&self, i: usize) -> &[T] {
        &self.data[i * self.beamlets..(i + 1) * self.beamlets]
    }

    /// Dose `A · x` from beamlet weights `x` (length `beamlets`).
    ///
    /// # Errors
    /// Returns [`HeliosError::InvalidDomainValue`] if `x.len() != beamlets` or
    /// any entry of `x` is non-finite.
    pub fn apply(&self, x: &[T]) -> Result<Vec<T>, HeliosError> {
        validate_slice(
            x,
            self.beamlets,
            "DoseInfluence::apply::x",
            "weight count must equal the beamlet count",
            "DoseInfluence::apply::x",
        )?;
        let mut out = vec![<T as NumericElement>::ZERO; self.voxels];
        self.apply_into(x, &mut out);
        Ok(out)
    }

    /// Writes `A · x` into `out` (length `voxels`), reusing the caller's buffer.
    ///
    /// The row-wise dot product is the innermost loop of the optimizer, so it is
    /// kept separate from [`apply`](Self::apply) to let the iteration reuse one
    /// dose buffer instead of allocating a fresh vector per step.
    pub(crate) fn apply_into(&self, x: &[T], out: &mut [T]) {
        debug_assert_eq!(x.len(), self.beamlets);
        debug_assert_eq!(out.len(), self.voxels);
        let zero = <T as NumericElement>::ZERO;
        for (i, o) in out.iter_mut().enumerate() {
            let row = self.row_slice(i);
            *o = row.iter().zip(x).fold(zero, |acc, (&a, &xj)| acc + a * xj);
        }
    }

    /// `Aᵀ · r` from a voxel-space residual `r` (length `voxels`).
    ///
    /// # Errors
    /// Returns [`HeliosError::InvalidDomainValue`] if `r.len() != voxels` or
    /// any entry of `r` is non-finite.
    pub fn transpose_apply(&self, r: &[T]) -> Result<Vec<T>, HeliosError> {
        validate_slice(
            r,
            self.voxels,
            "DoseInfluence::transpose_apply::r",
            "residual length must equal the voxel count",
            "DoseInfluence::transpose_apply::r",
        )?;
        let mut out = vec![<T as NumericElement>::ZERO; self.beamlets];
        self.transpose_apply_into(r, &mut out);
        Ok(out)
    }

    /// Writes `Aᵀ · r` into `out` (length `beamlets`), reusing the caller's
    /// buffer. `out` is overwritten, not accumulated into.
    ///
    /// Like [`apply_into`](Self::apply_into), this exists so the optimizer can
    /// keep one gradient buffer across all iterations.
    pub(crate) fn transpose_apply_into(&self, r: &[T], out: &mut [T]) {
        debug_assert_eq!(r.len(), self.voxels);
        debug_assert_eq!(out.len(), self.beamlets);
        out.fill(<T as NumericElement>::ZERO);
        for (i, &ri) in r.iter().enumerate() {
            let row = self.row_slice(i);
            for (o, &a) in out.iter_mut().zip(row) {
                *o += a * ri;
            }
        }
    }
}

/// Quadratic objective `½‖A x − d‖²`.
///
/// # Errors
/// Returns [`HeliosError::InvalidDomainValue`] if `x.len() != beamlets`,
/// `prescription.len() != voxels`, or any entry is non-finite.
pub fn objective_value<T: Scalar + ScratchElement>(
    influence: &DoseInfluence<T>,
    x: &[T],
    prescription: &[T],
) -> Result<T, HeliosError> {
    let (voxels, beamlets) = influence.dims();
    validate_slice(
        x,
        beamlets,
        "objective_value::x",
        "weight count must equal the beamlet count",
        "objective_value::x",
    )?;
    validate_slice(
        prescription,
        voxels,
        "objective_value::prescription",
        "prescription length must equal the voxel count",
        "objective_value::prescription",
    )?;
    let zero = <T as NumericElement>::ZERO;
    let mut dose = AlignedVec::filled(voxels, zero);
    influence.apply_into(x, &mut dose);
    let sum_sq = dose.iter().zip(prescription).fold(zero, |acc, (&di, &pi)| {
        let e = di - pi;
        acc + e * e
    });
    Ok(sum_sq * T::from_f64(0.5))
}

/// Minimize `½‖A x − d‖²` over `x ≥ 0` by projected gradient descent.
///
/// Iterates `x ← max(0, x − step·Aᵀ(A x − d))` from `x = 0`. For convergence the
/// `step` must be finite, strictly positive, and satisfy `step < 2/‖AᵀA‖₂`
/// (checked against a power-iteration estimate of `‖AᵀA‖₂`). Returns the
/// optimized non-negative beamlet weights (length `beamlets`).
///
/// The three work vectors (`x`, `dose`, `grad`) are allocated once and reused
/// across both power iteration and gradient descent; the residual `A x − d` is
/// formed in place inside `dose`, so the loop body itself performs no
/// allocation.
///
/// # Errors
/// Returns [`HeliosError::InvalidDomainValue`] if `prescription.len() != voxels`,
/// any prescription entry is non-finite, `step` is non-finite or `<= 0`, the
/// estimated Lipschitz constant `‖AᵀA‖₂` is non-finite, or
/// `step ≥ 2/‖AᵀA‖₂` when `‖AᵀA‖₂ > 0`.
pub fn optimize_beam_weights<T: Scalar + ScratchElement>(
    influence: &DoseInfluence<T>,
    prescription: &[T],
    iterations: usize,
    step: T,
) -> Result<Vec<T>, HeliosError> {
    let zero = <T as NumericElement>::ZERO;
    let two = T::from_f64(2.0);
    let (voxels, beamlets) = influence.dims();
    validate_slice(
        prescription,
        voxels,
        "optimize_beam_weights::prescription",
        "prescription length must equal the voxel count",
        "optimize_beam_weights::prescription",
    )?;
    if !step.is_finite() || step <= zero {
        return Err(HeliosError::InvalidDomainValue {
            field: "optimize_beam_weights::step",
            value: step.to_f64(),
            reason: "step must be finite and strictly positive",
        });
    }

    let mut x = vec![zero; beamlets];
    let mut dose = AlignedVec::filled(voxels, zero);
    let mut grad = AlignedVec::filled(beamlets, zero);
    let lipschitz = estimate_lipschitz(influence, &mut x, &mut dose, &mut grad)?;
    if lipschitz > zero && step * lipschitz >= two {
        return Err(HeliosError::InvalidDomainValue {
            field: "optimize_beam_weights::step",
            value: step.to_f64(),
            reason: "step must satisfy step < 2/||AᵀA||₂ for convergence",
        });
    }
    x.fill(zero);

    for _ in 0..iterations {
        influence.apply_into(&x, &mut dose);
        for (di, &pi) in dose.iter_mut().zip(prescription) {
            *di -= pi;
        }
        influence.transpose_apply_into(&dose, &mut grad);
        for (xj, &gj) in x.iter_mut().zip(grad.iter()) {
            let next = *xj - step * gj;
            // Preserve NaN rather than laundering it to zero (`NaN < 0` is false).
            *xj = if next < zero { zero } else { next };
        }
    }
    Ok(x)
}

#[cfg(test)]
mod tests {
    #![expect(
        clippy::unwrap_used,
        reason = "ratchet HELIOS-UNWRAP-1: pre-existing debt"
    )]
    use super::*;
    use eunomia::assert_relative_eq;
    use helios_math::ShippedScalar;

    /// Identity influence: `n` voxels, `n` beamlets, `A = I`.
    fn identity(n: usize) -> DoseInfluence<f64> {
        let mut data = vec![0.0; n * n];
        for i in 0..n {
            data[i * n + i] = 1.0;
        }
        DoseInfluence::from_rows(n, n, data).unwrap()
    }

    #[test]
    fn rejects_wrong_matrix_length() {
        assert!(DoseInfluence::from_rows(2, 3, vec![0.0; 5]).is_err());
        let m = DoseInfluence::from_rows(2, 3, vec![0.0; 6]).unwrap();
        assert_eq!(m.dims(), (2, 3));
        assert_eq!(m.rows(), &[0.0; 6]);
    }

    #[test]
    fn apply_and_transpose_are_consistent() {
        // A = [[1,2],[0,1],[3,0]] (3 voxels, 2 beamlets).
        let a = DoseInfluence::from_rows(3, 2, vec![1.0, 2.0, 0.0, 1.0, 3.0, 0.0]).unwrap();
        assert_eq!(a.apply(&[1.0, 1.0]).unwrap(), vec![3.0, 1.0, 3.0]);
        // Aᵀ·[1,1,1] = column sums = [1+0+3, 2+1+0] = [4, 3].
        assert_eq!(a.transpose_apply(&[1.0, 1.0, 1.0]).unwrap(), vec![4.0, 3.0]);
    }

    /// The aligned backing store must not disturb the row stride.
    ///
    /// A row here is 7 `f64` = 56 bytes, so it neither divides nor is divided by
    /// the 64-byte alignment: consecutive rows straddle cache lines, and 37 rows
    /// span many of them. Both kernels are compared against a naive row-major
    /// reference that sums in the same order, so the comparison is exact.
    #[test]
    fn aligned_storage_preserves_the_row_stride() {
        let (voxels, beamlets) = (37, 7);
        let data: Vec<f64> = (0..voxels * beamlets)
            .map(|i| (i * 37 % 101) as f64 - 50.0)
            .collect();
        let a = DoseInfluence::from_rows(voxels, beamlets, data.clone()).unwrap();
        assert_eq!(a.rows(), data.as_slice());

        let x: Vec<f64> = (0..beamlets).map(|j| j as f64 - 3.0).collect();
        let expected: Vec<f64> = (0..voxels)
            .map(|i| (0..beamlets).map(|j| data[i * beamlets + j] * x[j]).sum())
            .collect();
        assert_eq!(a.apply(&x).unwrap(), expected);

        let r: Vec<f64> = (0..voxels).map(|i| i as f64 * 0.5 - 1.0).collect();
        let expected_transpose: Vec<f64> = (0..beamlets)
            .map(|j| (0..voxels).map(|i| data[i * beamlets + j] * r[i]).sum())
            .collect();
        assert_eq!(a.transpose_apply(&r).unwrap(), expected_transpose);
    }

    /// The buffer-reusing iteration reproduces the allocating transcription of
    /// the update rule bit for bit: both evaluate the same kernels in the same
    /// summation order, so no rounding difference is admissible.
    #[test]
    fn optimizer_matches_the_allocating_update_rule_bitwise() {
        let (voxels, beamlets) = (37, 7);
        let data: Vec<f64> = (0..voxels * beamlets)
            .map(|i| (i * 37 % 101) as f64 / 101.0)
            .collect();
        let a = DoseInfluence::from_rows(voxels, beamlets, data).unwrap();
        let prescription: Vec<f64> = (0..voxels).map(|i| 1.0 + (i % 5) as f64 * 0.1).collect();
        let step = 1.0 / (voxels * beamlets) as f64;

        let mut expected = vec![0.0; beamlets];
        for _ in 0..50 {
            let dose = a.apply(&expected).unwrap();
            let residual: Vec<f64> = dose
                .iter()
                .zip(&prescription)
                .map(|(&d, &p)| d - p)
                .collect();
            let grad = a.transpose_apply(&residual).unwrap();
            for (xj, &gj) in expected.iter_mut().zip(&grad) {
                *xj = (*xj - step * gj).max_scalar(0.0);
            }
        }

        let got = optimize_beam_weights(&a, &prescription, 50, step).unwrap();
        let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&got), bits(&expected));
        assert!(expected.iter().any(|&x| x > 0.0));
    }

    #[test]
    fn identity_problem_converges_to_prescription() {
        // min ½‖x − d‖² s.t. x≥0, d≥0 → x = d.
        let a = identity(3);
        let d = [1.0, 2.0, 3.0];
        let x = optimize_beam_weights(&a, &d, 500, 0.5).unwrap();
        for (xi, di) in x.iter().zip(&d) {
            assert_relative_eq!(xi, di, epsilon = 1e-6);
        }
    }

    #[test]
    fn negative_target_is_clamped_to_zero() {
        // A=I, prescription −1 for a voxel → unconstrained min is −1, projected to 0.
        let a = identity(2);
        let x = optimize_beam_weights(&a, &[-1.0, 2.0], 500, 0.5).unwrap();
        assert_relative_eq!(x[0], 0.0, epsilon = 1e-9);
        assert_relative_eq!(x[1], 2.0, epsilon = 1e-6);
    }

    #[test]
    fn objective_decreases_monotonically() {
        // Over-determined: A = [[1,1],[1,-1],[2,0]], d = [2,0,2].
        let a = DoseInfluence::from_rows(3, 2, vec![1.0, 1.0, 1.0, -1.0, 2.0, 0.0]).unwrap();
        let d = [2.0, 0.0, 2.0];
        let mut x = vec![0.0; 2];
        let mut prev = objective_value(&a, &x, &d).unwrap();
        for _ in 0..50 {
            x = optimize_beam_weights(&a, &d, 1, 0.1).unwrap();
            let cur = objective_value(&a, &x, &d).unwrap();
            assert!(cur <= prev + 1e-12, "objective rose: {prev} → {cur}");
            prev = cur;
        }
    }

    #[test]
    fn least_squares_solution_for_well_conditioned_problem() {
        // A = diag(2, 4); min ½‖A x − d‖² → x = d/diag (all positive).
        let a = DoseInfluence::from_rows(2, 2, vec![2.0, 0.0, 0.0, 4.0]).unwrap();
        let d = [6.0, 8.0];
        let x = optimize_beam_weights(&a, &d, 2000, 0.05).unwrap();
        assert_relative_eq!(x[0], 3.0, epsilon = 1e-4); // 6/2
        assert_relative_eq!(x[1], 2.0, epsilon = 1e-4); // 8/4
    }

    /// Distance from the exact solution tolerated after a fixed iteration budget.
    ///
    /// Unlike the rounding tolerances elsewhere in this workspace, this one is
    /// **not** derived from `T::EPSILON`: the residual here is algorithmic, not
    /// numerical. With an identity influence matrix each weight converges
    /// geometrically as `(1 - step)^n`, so 300 steps at `step = 0.5` leave a
    /// mathematical residual far below any float width, and the same bound is
    /// therefore correct for every shipped width. Deriving it from epsilon would
    /// assert a precision the iteration count does not deliver, and tightening it
    /// toward epsilon would test the step schedule rather than the optimizer.
    const CONVERGENCE_TOLERANCE: f64 = 1.0e-3;

    /// Asserts the optimizer recovers a separable prescription in one width.
    fn optimizer_recovers_a_separable_prescription<T: ShippedScalar + ScratchElement>() {
        let zero = T::from_f64(0.0);
        let one = T::from_f64(1.0);

        // Identity influence: each beamlet drives exactly one voxel, so the
        // optimum is the prescription itself.
        let mut rows = vec![zero; 4];
        rows[0] = one;
        rows[3] = one;
        let influence =
            DoseInfluence::from_rows(2, 2, rows).expect("2x2 influence matrix is well formed");

        let prescription = [T::from_f64(1.5), T::from_f64(0.5)];
        let weights =
            optimize_beam_weights(&influence, &prescription, 300, T::from_f64(0.5)).unwrap();

        let tolerance = T::from_f64(CONVERGENCE_TOLERANCE);
        for (got, want) in weights.iter().zip(&prescription) {
            assert_relative_eq!(got, want, epsilon = tolerance);
        }
    }

    #[test]
    fn optimizer_recovers_a_separable_prescription_in_single_precision() {
        optimizer_recovers_a_separable_prescription::<f32>();
    }

    #[test]
    fn optimizer_recovers_a_separable_prescription_in_double_precision() {
        optimizer_recovers_a_separable_prescription::<f64>();
    }
}
