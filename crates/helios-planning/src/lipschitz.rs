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

/// Returns `(max_abs, sum((v / max_abs)^2))` without overflow or underflow.
fn max_abs_and_unit_sq<T: Scalar>(values: &[T], zero: T) -> Result<(T, T), HeliosError> {
    let mut max_abs = zero;
    for &v in values {
        let av = v.abs();
        if !av.is_finite() {
            return Err(nonfinite_lipschitz(
                v.to_f64(),
                "power iteration norm is not finite",
            ));
        }
        if av > max_abs {
            max_abs = av;
        }
    }
    if max_abs == zero {
        return Ok((zero, zero));
    }
    let unit_sq = values.iter().fold(zero, |acc, &v| {
        let s = v / max_abs;
        acc + s * s
    });
    Ok((max_abs, unit_sq))
}

fn normalize_in_place<T: Scalar>(values: &mut [T], zero: T) -> Result<bool, HeliosError> {
    let (max_abs, unit_sq) = max_abs_and_unit_sq(values, zero)?;
    if max_abs <= zero {
        return Ok(false);
    }
    let norm = max_abs * unit_sq.sqrt();
    if !norm.is_finite() {
        return Err(nonfinite_lipschitz(
            norm.to_f64(),
            "power iteration norm is not finite",
        ));
    }
    for v in values {
        *v = *v / norm;
    }
    Ok(true)
}

fn column_scaled_norm<T: Scalar>(
    rows: &[T],
    voxels: usize,
    beamlets: usize,
    col: usize,
    zero: T,
) -> Result<T, HeliosError> {
    let mut max_abs = zero;
    for i in 0..voxels {
        let av = rows[i * beamlets + col].abs();
        if !av.is_finite() {
            return Err(nonfinite_lipschitz(
                av.to_f64(),
                "column norm is not finite",
            ));
        }
        if av > max_abs {
            max_abs = av;
        }
    }
    if max_abs == zero {
        return Ok(zero);
    }
    let sum_sq = (0..voxels).fold(zero, |acc, i| {
        let s = rows[i * beamlets + col] / max_abs;
        acc + s * s
    });
    let norm = max_abs * sum_sq.sqrt();
    if !norm.is_finite() {
        return Err(nonfinite_lipschitz(
            norm.to_f64(),
            "column norm is not finite",
        ));
    }
    Ok(norm)
}

fn seed_max_norm_column<T: Scalar + ScratchElement>(
    influence: &DoseInfluence<T>,
    v: &mut [T],
    zero: T,
) -> Result<bool, HeliosError> {
    let (voxels, beamlets) = influence.dims();
    let rows = influence.rows();
    let (mut best_col, mut best_norm) = (0usize, zero);
    for j in 0..beamlets {
        let col_norm = column_scaled_norm(rows, voxels, beamlets, j, zero)?;
        if col_norm > best_norm {
            best_norm = col_norm;
            best_col = j;
        }
    }
    if best_norm <= zero {
        return Ok(false);
    }
    v.fill(zero);
    v[best_col] = <T as NumericElement>::ONE;
    Ok(true)
}

/// Non-periodic splitmix64 seed mapped strictly into `[0.5, 1.5)`.
fn seed_hash<T: Scalar>(v: &mut [T]) {
    const INV_2_53: f64 = 1.0 / (1u64 << 53) as f64;
    for (j, vj) in v.iter_mut().enumerate() {
        let mut z = (j as u64)
            .wrapping_add(1)
            .wrapping_mul(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        let unit = (z >> 11) as f64 * INV_2_53;
        *vj = T::from_f64(0.5 + unit);
    }
}

fn power_iterate<T: Scalar + ScratchElement>(
    influence: &DoseInfluence<T>,
    v: &mut [T],
    dose: &mut [T],
    grad: &mut [T],
) -> Result<T, HeliosError> {
    let zero = <T as NumericElement>::ZERO;
    if !normalize_in_place(v, zero)? {
        return Ok(zero);
    }
    let mut lipschitz = zero;
    for _ in 0..LIPSCHITZ_POWER_ITERS {
        let (v_max, v_unit_sq) = max_abs_and_unit_sq(v, zero)?;
        influence.apply_into(v, dose);
        let (dose_max, dose_unit_sq) = max_abs_and_unit_sq(dose, zero)?;
        if dose_max <= zero {
            return Ok(zero);
        }
        let ratio = dose_max / v_max;
        let scale = dose_unit_sq / v_unit_sq;
        lipschitz = (ratio * scale) * ratio;
        if !lipschitz.is_finite() {
            return Err(nonfinite_lipschitz(
                lipschitz.to_f64(),
                "estimated Lipschitz constant ||AᵀA||₂ is not finite",
            ));
        }
        influence.transpose_apply_into(dose, grad);
        if !normalize_in_place(grad, zero)? {
            break;
        }
        v.copy_from_slice(grad);
    }
    Ok(lipschitz)
}

/// Estimate `‖AᵀA‖₂` by running power iteration from both a non-periodic hash
/// seed and the largest-norm column, returning the maximum estimate. Reuses the
/// optimizer's three work buffers (`v`, `dose`, `grad`) with zero extra heap
/// allocation and uses `max_abs`-scaled norms to avoid overflow/underflow.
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
    seed_hash(v);
    let l_hash = power_iterate(influence, v, dose, grad)?;
    if !seed_max_norm_column(influence, v, zero)? {
        return Ok(zero);
    }
    let l_col = power_iterate(influence, v, dose, grad)?;
    Ok(if l_hash > l_col { l_hash } else { l_col })
}
