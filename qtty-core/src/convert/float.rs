// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Floating-point conversion kernels.
//!
//! Floating-point conversion never depends on 128-bit integer limits: the
//! relative scale is applied as a single `f64` operation when that is
//! numerically safe, and through mantissa/exponent decomposition otherwise.
//! Exactness of the unit factor is irrelevant here; only the finite-result
//! contract matters.

use super::factor::RelFactor;
use super::wide::ratio_to_f64;
use super::{ConversionError, Plan, UnitScale};
use crate::scalar::Real;
use crate::unit::Unit;

/// How a value is brought from the source scale to the destination scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Scale {
    /// At least one factor is invalid.
    Invalid,
    /// Identical scales: the value is unchanged.
    Id,
    /// `x * c` (single rounding).
    Mul(f64),
    /// `x / c` (single rounding).
    Div(f64),
    /// The relative scale is not representable as a normal `f64`; use
    /// mantissa/exponent decomposition with the original factors.
    Slow,
}

const TWO_POW_53: u128 = 1u128 << 53;

/// Select the scaling strategy for `src / dst`.
pub(crate) const fn scale_for(rel: RelFactor, s: f64, d: f64) -> Scale {
    match rel {
        RelFactor::Invalid => Scale::Invalid,
        RelFactor::Exact { num, den } => {
            if num == 1 && den == 1 {
                Scale::Id
            } else if den == 1 {
                Scale::Mul(ratio_to_f64(num, 1))
            } else if num == 1 && den < TWO_POW_53 {
                Scale::Div(den as f64)
            } else {
                Scale::Mul(ratio_to_f64(num, den))
            }
        }
        RelFactor::TooWide { .. } | RelFactor::Approximate => {
            if s == d {
                Scale::Id
            } else if d == 1.0 {
                Scale::Mul(s)
            } else if s == 1.0 {
                Scale::Div(d)
            } else {
                let r = s / d;
                if r >= f64::MIN_POSITIVE && r <= f64::MAX {
                    Scale::Mul(r)
                } else {
                    Scale::Slow
                }
            }
        }
    }
}

#[inline]
fn is_finite(x: f64) -> bool {
    x.is_finite()
}

/// Scale a finite nonzero `x` by `s / d` without intermediate over/underflow.
#[inline]
fn scale_slow(x: f64, s: f64, d: f64) -> f64 {
    if x == 0.0 || !is_finite(x) {
        return x;
    }
    let (mx, ex) = libm::frexp(x);
    let (ms, es) = libm::frexp(s);
    let (md, ed) = libm::frexp(d);
    libm::ldexp((mx * ms) / md, ex.saturating_add(es).saturating_sub(ed))
}

/// Apply a precomputed [`Scale`].
#[inline(always)]
pub(crate) fn apply_scale(x: f64, scale: Scale, s: f64, d: f64) -> f64 {
    match scale {
        Scale::Id => x,
        Scale::Mul(c) => x * c,
        Scale::Div(c) => x / c,
        Scale::Slow => scale_slow(x, s, d),
        Scale::Invalid => f64::NAN,
    }
}

/// Compile-time counterpart of [`apply_scale`].
///
/// Mantissa/exponent decomposition is not available in `const fn`, so a
/// [`Scale::Slow`] relative scale is applied as a single product `x * (s / d)`:
/// it may overflow or underflow where the runtime path would not.
#[inline]
pub(crate) const fn apply_scale_const(x: f64, scale: Scale, s: f64, d: f64) -> f64 {
    match scale {
        Scale::Id => x,
        Scale::Mul(c) => x * c,
        Scale::Div(c) => x / c,
        Scale::Slow => x * (s / d),
        Scale::Invalid => f64::NAN,
    }
}

/// Finite-result contract shared by every floating-point operation.
///
/// Non-finite inputs pass through; a finite input must not overflow or flush a
/// nonzero value to zero.
#[inline]
pub(crate) fn check_finite_result(x: f64, y: f64) -> Result<f64, ConversionError> {
    if x.is_finite() {
        if !y.is_finite() {
            return Err(ConversionError::Overflow);
        }
        if x != 0.0 && y == 0.0 {
            return Err(ConversionError::Underflow);
        }
    }
    Ok(y)
}

/// Ordinary (IEEE) conversion of a real scalar from unit `U` to unit `T`.
#[inline]
pub(crate) fn convert_real<U: Unit, T: Unit, S: Real>(value: S) -> S {
    let y = apply_scale(
        value.to_f64(),
        Plan::<U, T>::SCALE,
        Plan::<U, T>::SRC_F,
        Plan::<U, T>::DST_F,
    );
    S::from_f64(y)
}

/// Finite-result conversion of a real scalar from unit `U` to unit `T`.
#[inline]
pub(crate) fn try_convert_real<U: Unit, T: Unit, S: Real>(value: S) -> Result<S, ConversionError> {
    if matches!(Plan::<U, T>::SCALE, Scale::Invalid) {
        return Err(ConversionError::InvalidFactor);
    }
    let x = value.to_f64();
    let y = apply_scale(
        x,
        Plan::<U, T>::SCALE,
        Plan::<U, T>::SRC_F,
        Plan::<U, T>::DST_F,
    );
    let y = check_finite_result(x, y)?;
    try_cast_real_f64(y)
}

/// Cast an `f64` into a [`Real`] scalar, rejecting overflow and underflow of
/// finite nonzero inputs.
#[inline]
pub(crate) fn try_cast_real_f64<T: Real>(value: f64) -> Result<T, ConversionError> {
    let out = T::from_f64(value);
    if value.is_finite() {
        if !out.is_finite() {
            return Err(ConversionError::Overflow);
        }
        if value != 0.0 && out == T::ZERO {
            return Err(ConversionError::Underflow);
        }
    }
    Ok(out)
}

/// `base * factor * scale(V)` for a dimensionless unit `V`, without intermediate
/// overflow or underflow.
///
/// The scalar ratio is `V.FACTOR / 1`: the quantity `base · (factor · V)` is
/// expressed in the unit of `base`.
#[inline]
pub(crate) fn scale_real<V: Unit, S: Real>(base: S, factor: S) -> S {
    let a = base.to_f64();
    let b = factor.to_f64();
    let scale = UnitScale::<V>::SCALE;
    let s = UnitScale::<V>::SRC_F;
    if matches!(scale, Scale::Invalid) {
        return S::from_f64(f64::NAN);
    }
    let p = a * b;
    // A product that overflowed, flushed to zero, or became subnormal has lost
    // information that the final scale may recover: redo it by decomposition.
    let ordinary = if p.is_finite() {
        p.is_normal() || (p == 0.0 && (a == 0.0 || b == 0.0))
    } else {
        !(a.is_finite() && b.is_finite())
    };
    let y = if ordinary {
        apply_scale(p, scale, s, 1.0)
    } else {
        scale_product_slow(a, b, s)
    };
    S::from_f64(y)
}

/// `a * b * s` through mantissa/exponent decomposition (finite nonzero `a`, `b`).
fn scale_product_slow(a: f64, b: f64, s: f64) -> f64 {
    let (ma, ea) = libm::frexp(a);
    let (mb, eb) = libm::frexp(b);
    let (ms, es) = libm::frexp(s);
    let e = ea.saturating_add(eb).saturating_add(es);
    libm::ldexp((ma * mb) * ms, e)
}

/// Scale `value` by `src_ratio / dst_ratio`, both positive finite `f64`
/// scales, under ordinary IEEE-754 semantics.
///
/// Intended for registries that carry unit scales as runtime `f64` values.
/// Intermediate overflow or underflow does not destroy a representable final
/// result. Invalid scales (non-finite, zero, or negative) yield `NaN`.
#[inline]
pub fn apply_unit_ratio_f64(value: f64, src_ratio: f64, dst_ratio: f64) -> f64 {
    let valid = |r: f64| r.is_finite() && r > 0.0;
    if !valid(src_ratio) || !valid(dst_ratio) {
        return f64::NAN;
    }
    let scale = scale_for(RelFactor::Approximate, src_ratio, dst_ratio);
    apply_scale(value, scale, src_ratio, dst_ratio)
}

/// Fallible counterpart of [`apply_unit_ratio_f64`].
///
/// # Errors
///
/// - [`ConversionError::InvalidFactor`] for a non-finite, zero, or negative scale.
/// - [`ConversionError::Overflow`] / [`ConversionError::Underflow`] when a finite
///   nonzero input produces a non-finite or zero result.
#[inline]
pub fn try_apply_unit_ratio_f64(
    value: f64,
    src_ratio: f64,
    dst_ratio: f64,
) -> Result<f64, ConversionError> {
    let valid = |r: f64| r.is_finite() && r > 0.0;
    if !valid(src_ratio) || !valid(dst_ratio) {
        return Err(ConversionError::InvalidFactor);
    }
    check_finite_result(value, apply_unit_ratio_f64(value, src_ratio, dst_ratio))
}

// ─────────────────────────────────────────────────────────────────────────────
// Scaled products and quotients
// ─────────────────────────────────────────────────────────────────────────────

/// The two-operand operation evaluated by the scaled kernels.
#[doc(hidden)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// Product.
    Mul,
    /// Quotient.
    Div,
}

impl Op {
    #[inline(always)]
    fn apply(self, x: f64, y: f64) -> f64 {
        match self {
            Op::Mul => x * y,
            Op::Div => x / y,
        }
    }
}

/// `x ∘ y` scaled by `Plan<F, T>`, evaluated as one mathematical expression.
///
/// The ordinary path is one operation followed by one scaling. When the
/// intermediate `x ∘ y` over- or underflowed although both operands are finite
/// and nonzero, the whole expression is redone through mantissa/exponent
/// decomposition, so a representable final result is never lost to an
/// intermediate value (for example `1e-300 * 1e300 * 1e300`, or the ratio of two
/// quantities whose unit factors are `1e300` and `1e-300`).
#[inline]
pub(crate) fn scaled_real<F: Unit, T: Unit, S: Real>(op: Op, a: S, b: S) -> S {
    let (x, y) = (a.to_f64(), b.to_f64());
    S::from_f64(scaled_f64(
        op,
        x,
        y,
        Plan::<F, T>::SCALE,
        Plan::<F, T>::SRC_F,
        Plan::<F, T>::DST_F,
    ))
}

#[inline(always)]
fn scaled_f64(op: Op, x: f64, y: f64, scale: Scale, s: f64, d: f64) -> f64 {
    if matches!(scale, Scale::Invalid) {
        return f64::NAN;
    }
    let p = op.apply(x, y);
    // With no scaling the plain IEEE result is already correctly rounded (the
    // decomposed path could only add a second rounding in the subnormal range).
    if matches!(scale, Scale::Id) {
        return p;
    }
    // A finite nonzero pair whose product or quotient is not a normal number has
    // lost information that the final scale may recover.
    let degraded = x.is_finite() && y.is_finite() && x != 0.0 && y != 0.0 && !p.is_normal();
    if degraded {
        scaled_slow(op, x, y, scale, s, d)
    } else {
        apply_scale(p, scale, s, d)
    }
}

/// Decomposed evaluation of `x ∘ y * scale` for finite nonzero `x`, `y`.
fn scaled_slow(op: Op, x: f64, y: f64, scale: Scale, s: f64, d: f64) -> f64 {
    let (mx, ex) = libm::frexp(x);
    let (my, ey) = libm::frexp(y);
    let (m, e) = match op {
        Op::Mul => (mx * my, ex.saturating_add(ey)),
        Op::Div => (mx / my, ex.saturating_sub(ey)),
    };
    // Mantissas are in [0.5, 1), so `m` is in [0.25, 2): scaling it by the
    // mantissa of the factor cannot overflow or underflow.
    let (m, e) = match scale {
        Scale::Id => (m, e),
        Scale::Mul(c) => {
            let (mc, ec) = libm::frexp(c);
            (m * mc, e.saturating_add(ec))
        }
        Scale::Div(c) => {
            let (mc, ec) = libm::frexp(c);
            (m / mc, e.saturating_sub(ec))
        }
        Scale::Slow => {
            let (ms, es) = libm::frexp(s);
            let (md, ed) = libm::frexp(d);
            ((m * ms) / md, e.saturating_add(es).saturating_sub(ed))
        }
        Scale::Invalid => return f64::NAN,
    };
    libm::ldexp(m, e)
}

/// Finite-result counterpart of [`scaled_real`].
///
/// Division by zero is [`ConversionError::DivisionByZero`]; non-finite operands
/// pass through under IEEE-754; a finite nonzero pair must produce a finite
/// nonzero result.
#[inline]
pub(crate) fn try_scaled_real<F: Unit, T: Unit, S: Real>(
    op: Op,
    a: S,
    b: S,
) -> Result<S, ConversionError> {
    if matches!(Plan::<F, T>::SCALE, Scale::Invalid) {
        return Err(ConversionError::InvalidFactor);
    }
    let (x, y) = (a.to_f64(), b.to_f64());
    if op == Op::Div && y == 0.0 {
        return Err(ConversionError::DivisionByZero);
    }
    let r = scaled_f64(
        op,
        x,
        y,
        Plan::<F, T>::SCALE,
        Plan::<F, T>::SRC_F,
        Plan::<F, T>::DST_F,
    );
    let r = if x.is_finite() && y.is_finite() {
        let nonzero_inputs = x != 0.0 && y != 0.0 || (op == Op::Div && x != 0.0);
        if !r.is_finite() {
            return Err(ConversionError::Overflow);
        }
        if nonzero_inputs && r == 0.0 {
            return Err(ConversionError::Underflow);
        }
        r
    } else {
        r
    };
    try_cast_real_f64(r)
}
