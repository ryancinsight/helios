//! Allocation-free power-iteration Lipschitz estimator for `AᵀA`.

use crate::optimize::DoseInfluence;
use helios_math::{NumericElement, Scalar};
use helios_quantities::HeliosError;
use mnemosyne_arena::ScratchElement;

const LIPSCHITZ_POWER_ITERS: usize = 32;

fn nonfinite_lipschitz(value: f64, reason: &'static str) -> HeliosError {
    HeliosError::InvalidDomainValue {
        field: "optimize_beam_weights::lipschitz",
        value,
        reason,
    }
}

fn squared_norm<T: Scalar>(values: &[T], zero: T) -> T {
    values.iter().fold(zero, |acc, &v| acc + v * v)
}

fn normalize_in_place<T: Scalar>(values: &mut [T], zero: T) -> Result<bool, HeliosError> {
    let norm = squared_norm(values, zero).sqrt();
    if !norm.is_finite() {
        return Err(nonfinite_lipschitz(
            norm.to_f64(),
            "power iteration norm is not finite",
        ));
    }
    if norm <= zero {
        return Ok(false);
    }
    let inv = norm.recip();
    for v in values {
        *v *= inv;
    }
    Ok(true)
}

fn seed_max_norm_column<T: Scalar + ScratchElement>(
    influence: &DoseInfluence<T>,
    v: &mut [T],
    zero: T,
) -> Result<bool, HeliosError> {
    let (voxels, beamlets) = influence.dims();
    let rows = influence.rows();
    let (mut best_col, mut best_sq) = (0usize, zero);
    for j in 0..beamlets {
        let col_sq = (0..voxels).fold(zero, |acc, i| {
            let a = rows[i * beamlets + j];
            acc + a * a
        });
        if !col_sq.is_finite() {
            return Err(nonfinite_lipschitz(
                col_sq.to_f64(),
                "column norm squared is not finite",
            ));
        }
        if col_sq > best_sq {
            best_sq = col_sq;
            best_col = j;
        }
    }
    if best_sq <= zero {
        return Ok(false);
    }
    v.fill(zero);
    v[best_col] = <T as NumericElement>::ONE;
    Ok(true)
}

/// Estimate `‖AᵀA‖₂` via power iteration, reusing the optimizer's three work
/// buffers (`v`, `dose`, `grad`) with zero extra heap allocation.
pub(crate) fn estimate_lipschitz<T: Scalar + ScratchElement>(
    influence: &DoseInfluence<T>,
    v: &mut [T],
    dose: &mut [T],
    grad: &mut [T],
) -> Result<T, HeliosError> {
    let zero = <T as NumericElement>::ZERO;
    let (voxels, beamlets) = influence.dims();
    if voxels == 0 || beamlets == 0 {
        return Ok(zero);
    }
    // Positive, non-uniform seed aligns with the dominant eigenvector on
    // non-negative dose matrices without cancelling signed matrices like [[1, -1]].
    for (j, vj) in v.iter_mut().enumerate() {
        *vj = T::from_f64(1.0 + ((j * 37) % 101) as f64 / 101.0);
    }
    if !normalize_in_place(v, zero)? {
        return Ok(zero);
    }
    influence.apply_into(v, dose);
    let initial_sq = squared_norm(dose, zero);
    if !initial_sq.is_finite() {
        return Err(nonfinite_lipschitz(
            initial_sq.to_f64(),
            "estimated Lipschitz constant ||AᵀA||₂ is not finite",
        ));
    }
    if initial_sq <= zero && !seed_max_norm_column(influence, v, zero)? {
        return Ok(zero);
    }
    let mut lipschitz = zero;
    for _ in 0..LIPSCHITZ_POWER_ITERS {
        let v_sq = squared_norm(v, zero);
        influence.apply_into(v, dose);
        lipschitz = squared_norm(dose, zero) / v_sq;
        if !lipschitz.is_finite() {
            return Err(nonfinite_lipschitz(
                lipschitz.to_f64(),
                "estimated Lipschitz constant ||AᵀA||₂ is not finite",
            ));
        }
        if lipschitz <= zero {
            return Ok(zero);
        }
        influence.transpose_apply_into(dose, grad);
        if !normalize_in_place(grad, zero)? {
            break;
        }
        v.copy_from_slice(grad);
    }
    Ok(lipschitz)
}
