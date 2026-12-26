//! Range-safe scalar arithmetic for the shared gamma search.
//!
//! Keep the ordinary dose residual a multiply by a precomputed reciprocal.
//! Carry binary exponents separately when the denominator is outside a
//! conservative native range. The scalar provider owns exponent operations.

use helios_math::{NumericElement, Scalar};

#[derive(Clone, Copy)]
pub(super) struct Denominator<T> {
    inverse: T,
    exponent: i32,
}

impl<T: Scalar> Denominator<T> {
    /// The caller supplies positive finite factors, except for excluded or
    /// non-finite local reference samples (which never reach the scorer).
    pub(super) fn new(first: T, second: T) -> Self {
        let product = first * second;
        let one = <T as NumericElement>::ONE;
        // This conservative interval is normal in both shipped precisions,
        // as is its reciprocal. Keep common workloads on the multiply path.
        if product >= T::EPSILON && product <= one / T::EPSILON {
            return Self {
                inverse: product.recip(),
                exponent: 0,
            };
        }
        match (first.binary_exponent(), second.binary_exponent()) {
            (Some(a), Some(b)) => Self {
                inverse: (first.scale_binary(-a) * second.scale_binary(-b)).recip(),
                exponent: a + b,
            },
            _ => Self {
                inverse: T::nan(),
                exponent: 0,
            },
        }
    }

    /// Nonnegative numerator times 2^shift, divided by the denominator.
    #[inline]
    pub(super) fn ratio(self, value: T, shift: i32) -> T {
        if self.exponent == 0 && shift == 0 {
            return value * self.inverse;
        }
        match value.binary_exponent() {
            Some(e) => {
                (value.scale_binary(-e) * self.inverse).scale_binary(e + shift - self.exponent)
            }
            None => value,
        }
    }

    /// Absolute dose difference, avoiding overflow in subtraction of two
    /// finite opposite-sign values when the normalized result can be finite.
    #[inline]
    pub(super) fn difference(self, evaluated: T, reference: T) -> T {
        if !evaluated.is_finite() {
            return T::infinity();
        }
        let delta = (evaluated - reference).abs();
        if delta.is_finite() {
            self.ratio(delta, 0)
        } else {
            let half = T::from_count_reciprocal(2);
            self.ratio((evaluated * half - reference * half).abs(), 1)
        }
    }
}

/// Euclidean norm with an inexpensive ordinary path and a max-scaled
/// fallback. Never square an extreme dimensional quantity as the final
/// representation. Clamp the result to its largest component so the
/// rounded norm also respects the pruning lower bound.
#[inline]
pub(super) fn stable_norm<T: Scalar, const N: usize>(values: [T; N]) -> T {
    let zero = <T as NumericElement>::ZERO;
    let mut maximum = zero;
    let mut sum = zero;
    for value in values {
        if !value.is_finite() {
            return T::infinity();
        }
        let magnitude = value.abs();
        if magnitude > maximum {
            maximum = magnitude;
        }
        sum += magnitude * magnitude;
    }
    if maximum == zero {
        return zero;
    }
    let norm = if sum.is_finite() && sum >= T::EPSILON {
        sum.sqrt()
    } else {
        let mut scaled = zero;
        for value in values {
            let relative = value / maximum;
            scaled += relative * relative;
        }
        maximum * scaled.sqrt()
    };
    if norm < maximum {
        maximum
    } else {
        norm
    }
}
