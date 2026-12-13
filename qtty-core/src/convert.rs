// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Numerical conversion kernel and explicit failure contracts.
//!
//! Shared by [`Quantity`](crate::Quantity), generated `From` paths, and adapters
//! (issue #62 / preparation for #63). Scientific kind/dimension checks remain
//! at the type system; this module owns only numerical policy.
//!
//! # Contract matrix (summary)
//!
//! | Family | `try_to` default | Explicit lossy |
//! |--------|------------------|----------------|
//! | `f64` / `f32` | Finite IEEE scaling | [`try_to_with`](crate::Quantity::try_to_with) → [`UnsupportedPolicy`](ConversionError::UnsupportedPolicy) |
//! | Integers | Exact integer result or error | [`LossyPolicy`] via `try_to_with` |
//! | Rationals | Exact rational result or error | Same; fractional results are not precision loss |
//!
//! Ordinary [`Quantity::to`](crate::Quantity::to) remains IEEE-754 for [`Real`]
//! scalars (NaN/inf may propagate). Significant information loss requires an
//! explicit policy (SYS-007).
//!
//! Exact unit factors are carried by [`ConversionFactor`] / [`Unit::FACTOR`](crate::Unit::FACTOR).
//! Approximate factors cannot satisfy [`LossyPolicy::Exact`].

use crate::scalar::{Exact, IntegerScalar, Real, Scalar};
use core::fmt;

// ─────────────────────────────────────────────────────────────────────────────
// Conversion factors (exact vs approximate)
// ─────────────────────────────────────────────────────────────────────────────

/// Scientific conversion factor relative to a dimension's canonical unit.
///
/// Exact factors support exact integer/rational conversion. Approximate factors
/// (irrational definitions, empirical constants, or opaque `f64` literals) cannot
/// satisfy [`LossyPolicy::Exact`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ConversionFactor {
    /// Exact rational scale `numerator / denominator` (both nonzero; sign in numerator).
    Exact {
        /// Numerator of the exact scale.
        numerator: i128,
        /// Positive denominator of the exact scale.
        denominator: i128,
    },
    /// Approximate floating-point scale.
    Approximate(f64),
}

impl ConversionFactor {
    /// Exact unity factor.
    #[inline]
    pub const fn unity() -> Self {
        Self::Exact {
            numerator: 1,
            denominator: 1,
        }
    }

    /// Exact rational factor `numerator / denominator` (denominator must be > 0).
    #[inline]
    pub const fn exact(numerator: i128, denominator: i128) -> Self {
        Self::Exact {
            numerator,
            denominator,
        }
    }

    /// Approximate factor from an `f64` scale.
    #[inline]
    pub const fn approximate(scale: f64) -> Self {
        Self::Approximate(scale)
    }

    /// True when this factor is mathematically 1.
    #[inline]
    pub const fn is_identity(self) -> bool {
        match self {
            Self::Exact {
                numerator,
                denominator,
            } => numerator == denominator,
            Self::Approximate(x) => x == 1.0,
        }
    }

    /// `f64` view of this factor (for IEEE paths and `Unit::RATIO` compatibility).
    #[inline]
    pub const fn as_f64(self) -> f64 {
        match self {
            Self::Exact {
                numerator,
                denominator,
            } => (numerator as f64) / (denominator as f64),
            Self::Approximate(x) => x,
        }
    }

    /// Relative factor `self / other`.
    #[inline]
    pub const fn div(self, other: Self) -> Result<Self, ConversionError> {
        match (self, other) {
            (
                Self::Exact {
                    numerator: n1,
                    denominator: d1,
                },
                Self::Exact {
                    numerator: n2,
                    denominator: d2,
                },
            ) => {
                if n2 == 0 || d1 == 0 || d2 == 0 {
                    return Err(ConversionError::InvalidFactor);
                }
                // (n1/d1) / (n2/d2) = (n1*d2) / (d1*n2)
                let (n, no1) = n1.overflowing_mul(d2);
                let (d, no2) = d1.overflowing_mul(n2);
                if no1 || no2 || d == 0 {
                    return Err(ConversionError::Overflow);
                }
                Ok(Self::reduce_exact(n, d))
            }
            (a, b) => {
                let x = a.as_f64();
                let y = b.as_f64();
                if !x.is_finite() || !y.is_finite() || y == 0.0 {
                    return Err(ConversionError::InvalidFactor);
                }
                Ok(Self::Approximate(x / y))
            }
        }
    }

    /// Product `self * other` (structural unit composition).
    #[inline]
    pub const fn mul(self, other: Self) -> Self {
        match (self, other) {
            (
                Self::Exact {
                    numerator: n1,
                    denominator: d1,
                },
                Self::Exact {
                    numerator: n2,
                    denominator: d2,
                },
            ) => {
                let (n, o1) = n1.overflowing_mul(n2);
                let (d, o2) = d1.overflowing_mul(d2);
                if o1 || o2 || d == 0 {
                    return Self::Approximate(self.as_f64() * other.as_f64());
                }
                Self::reduce_exact(n, d)
            }
            (a, b) => Self::Approximate(a.as_f64() * b.as_f64()),
        }
    }

    #[inline]
    const fn reduce_exact(mut n: i128, mut d: i128) -> Self {
        if d < 0 {
            // Avoid negating i128::MIN.
            if n == i128::MIN {
                return Self::Approximate((n as f64) / (d as f64));
            }
            n = -n;
            d = -d;
        }
        let an = if n < 0 {
            if n == i128::MIN {
                return Self::Approximate((n as f64) / (d as f64));
            }
            -n
        } else {
            n
        };
        let g = gcd_i128_const(an, d);
        Self::Exact {
            numerator: n / g,
            denominator: d / g,
        }
    }
}

#[inline]
const fn gcd_i128_const(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    if a == 0 {
        1
    } else {
        a
    }
}

/// Failure reason for a fallible numerical conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ConversionError {
    /// Result exceeds the destination scalar's finite range.
    Overflow,
    /// Nonzero finite value flushed to zero in the destination representation.
    Underflow,
    /// Exactness required but not established (remainder, approximate factor, …).
    PrecisionLoss,
    /// Non-finite value where the contract forbids it.
    NonFinite,
    /// Unit conversion factor is zero, non-finite, or otherwise unusable.
    InvalidFactor,
    /// Requested [`LossyPolicy`] does not apply to this scalar family.
    UnsupportedPolicy,
}

impl fmt::Display for ConversionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow => f.write_str("conversion overflow"),
            Self::Underflow => f.write_str("conversion underflow"),
            Self::PrecisionLoss => f.write_str("conversion precision loss"),
            Self::NonFinite => f.write_str("non-finite conversion value"),
            Self::InvalidFactor => f.write_str("invalid conversion factor"),
            Self::UnsupportedPolicy => f.write_str("unsupported conversion policy for scalar"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for ConversionError {}

/// Explicit authorization for significant information loss on exact scalars.
///
/// Ordinary floating-point rounding within an IEEE contract does **not** use
/// these policies. Applying them to [`Real`] scalars yields
/// [`ConversionError::UnsupportedPolicy`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum LossyPolicy {
    /// Require a mathematically exact result in the destination representation.
    ///
    /// For integers: zero remainder after exact rational scaling.
    /// For rationals: exact rational arithmetic when the factor is exact;
    /// fractional values are allowed.
    #[default]
    Exact,
    /// Truncate toward zero; fail on range overflow.
    Truncate,
    /// Round half away from zero; fail on overflow.
    Round,
    /// Clamp the **final** mathematical result to the scalar bounds.
    Saturate,
}

// ─────────────────────────────────────────────────────────────────────────────
// Floating-point scaling (mantissa / exponent)
// ─────────────────────────────────────────────────────────────────────────────

#[inline]
fn frexp(x: f64) -> (f64, i32) {
    libm::frexp(x)
}

#[inline]
fn ldexp(x: f64, exp: i32) -> f64 {
    libm::ldexp(x, exp)
}

/// Scale `value` by `src_ratio / dst_ratio` under ordinary IEEE-754 semantics.
///
/// Uses mantissa/exponent decomposition so intermediate overflow/underflow does
/// not destroy a representable final result when the mathematical product of
/// mantissas stays in range.
///
/// Identity (`src_ratio == dst_ratio`) returns `value` unchanged (preserves
/// signed zero and payload bits for NaN only insofar as equality holds).
#[inline]
pub fn apply_unit_ratio_f64(value: f64, src_ratio: f64, dst_ratio: f64) -> f64 {
    if src_ratio == dst_ratio {
        return value;
    }
    if !src_ratio.is_finite() || !dst_ratio.is_finite() || src_ratio == 0.0 || dst_ratio == 0.0 {
        // Match IEEE: invalid factors yield NaN for the ordinary path.
        return f64::NAN;
    }
    if !value.is_finite() {
        // ±inf * finite scale, NaN propagation
        return value * (src_ratio / dst_ratio);
    }
    if value == 0.0 {
        // Preserve signed zero under a positive scale; negative scale flips sign.
        let sign = src_ratio.signum() * dst_ratio.signum();
        return if sign < 0.0 { -value } else { value };
    }

    let (mv, ev) = frexp(value);
    let (ms, es) = frexp(src_ratio);
    let (md, ed) = frexp(dst_ratio);
    // Mantissas are in (-1,-0.5]∪[0.5,1) (or 0); product/quotient stays moderate.
    let mantissa = (mv * ms) / md;
    ldexp(mantissa, ev.saturating_add(es).saturating_sub(ed))
}

/// Validate unit ratios for fallible conversion.
#[inline]
pub fn validate_unit_factors(
    src_ratio: f64,
    dst_ratio: f64,
) -> Result<(f64, f64), ConversionError> {
    if !src_ratio.is_finite() || !dst_ratio.is_finite() || src_ratio == 0.0 || dst_ratio == 0.0 {
        return Err(ConversionError::InvalidFactor);
    }
    Ok((src_ratio, dst_ratio))
}

/// Fallible IEEE scaling: finite nonzero inputs must not become non-finite or zero.
#[inline]
pub fn try_apply_unit_ratio_f64(
    value: f64,
    src_ratio: f64,
    dst_ratio: f64,
) -> Result<f64, ConversionError> {
    let (src, dst) = validate_unit_factors(src_ratio, dst_ratio)?;
    let out = apply_unit_ratio_f64(value, src, dst);
    if value.is_finite() {
        if !out.is_finite() {
            return Err(ConversionError::Overflow);
        }
        if value != 0.0 && out == 0.0 {
            return Err(ConversionError::Underflow);
        }
    } else if out.is_nan() && !value.is_nan() {
        return Err(ConversionError::NonFinite);
    }
    Ok(out)
}

/// Apply a relative [`ConversionFactor`] to an `f64` (ordinary IEEE).
#[inline]
pub fn apply_conversion_factor_f64(value: f64, relative: ConversionFactor) -> f64 {
    match relative {
        ConversionFactor::Exact {
            numerator,
            denominator,
        } => {
            if denominator == 0 || numerator == 0 && value != 0.0 {
                // 0/den is zero scale; den=0 invalid → NaN for ordinary path
                if denominator == 0 {
                    return f64::NAN;
                }
            }
            // Prefer frexp path via f64 ratios only when magnitudes need it;
            // for exact factors use scale that avoids (num/den) first when possible.
            let src = numerator as f64;
            let dst = denominator as f64;
            apply_unit_ratio_f64(value, src, dst)
        }
        ConversionFactor::Approximate(x) => apply_unit_ratio_f64(value, x, 1.0),
    }
}

/// Fallible application of a relative conversion factor to `f64`.
#[inline]
pub fn try_apply_conversion_factor_f64(
    value: f64,
    relative: ConversionFactor,
) -> Result<f64, ConversionError> {
    match relative {
        ConversionFactor::Exact {
            numerator,
            denominator,
        } => {
            if denominator == 0 {
                return Err(ConversionError::InvalidFactor);
            }
            try_apply_unit_ratio_f64(value, numerator as f64, denominator as f64)
        }
        ConversionFactor::Approximate(x) => {
            if !x.is_finite() || x == 0.0 {
                return Err(ConversionError::InvalidFactor);
            }
            try_apply_unit_ratio_f64(value, x, 1.0)
        }
    }
}

/// Cast an `f64` into a [`Real`] scalar under ordinary IEEE semantics.
#[inline]
pub fn cast_real_f64<T: Real>(value: f64) -> T {
    T::from_f64(value)
}

/// Cast an `f64` into a [`Real`] scalar, rejecting overflow and underflow of
/// finite nonzero inputs.
#[inline]
pub fn try_cast_real_f64<T: Real>(value: f64) -> Result<T, ConversionError> {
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

/// Ordinary IEEE unit conversion for [`Real`] scalars.
#[inline]
pub fn convert_real_unit<S: Real>(value: S, src: ConversionFactor, dst: ConversionFactor) -> S {
    let relative = match src.div(dst) {
        Ok(r) => r,
        Err(_) => return S::from_f64(f64::NAN),
    };
    if relative.is_identity() {
        return value;
    }
    S::from_f64(apply_conversion_factor_f64(value.to_f64(), relative))
}

/// Finite-result unit conversion for [`Real`] scalars.
#[inline]
pub fn try_convert_real_unit<S: Real>(
    value: S,
    src: ConversionFactor,
    dst: ConversionFactor,
) -> Result<S, ConversionError> {
    let relative = src.div(dst)?;
    if relative.is_identity() {
        return Ok(value);
    }
    let out_f64 = try_apply_conversion_factor_f64(value.to_f64(), relative)?;
    try_cast_real_f64(out_f64)
}

// ─────────────────────────────────────────────────────────────────────────────
// Integer multiply-divide
// ─────────────────────────────────────────────────────────────────────────────

#[inline]
fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a
}

#[inline]
fn i128_abs_u128(x: i128) -> Result<u128, ConversionError> {
    if x == i128::MIN {
        Ok(1u128 << 127)
    } else {
        Ok(x.unsigned_abs())
    }
}

/// Truncating `a * b / c` toward zero, succeeding when the final result fits in `i128`.
#[inline]
pub(crate) fn checked_mul_div_trunc(a: i128, b: i128, c: i128) -> Result<i128, ConversionError> {
    if c == 0 {
        return Err(ConversionError::InvalidFactor);
    }
    if a == 0 || b == 0 {
        return Ok(0);
    }

    // Reduce |a| with |c|, then |b| with |c|.
    let mut ua = i128_abs_u128(a)?;
    let mut ub = i128_abs_u128(b)?;
    let mut uc = i128_abs_u128(c)?;
    let g1 = gcd_u128(ua, uc);
    ua /= g1;
    uc /= g1;
    let g2 = gcd_u128(ub, uc);
    ub /= g2;
    uc /= g2;

    let neg = (a < 0) ^ (b < 0) ^ (c < 0);

    // |result| = floor(ua * ub / uc). Prefer a direct product; otherwise
    // decompose as floor(ua/uc)*ub + floor((ua%uc)*ub/uc) (already the quotient).
    let mag = if let Some(p) = ua.checked_mul(ub) {
        if uc == 1 {
            p
        } else {
            p / uc
        }
    } else {
        if uc == 1 {
            return Err(ConversionError::Overflow);
        }
        let q = ua / uc;
        let r = ua % uc;
        let qb = q.checked_mul(ub).ok_or(ConversionError::Overflow)?;
        let rb = r.checked_mul(ub).ok_or(ConversionError::Overflow)?;
        let t = rb / uc;
        qb.checked_add(t).ok_or(ConversionError::Overflow)?
    };

    // Fit into i128
    if !neg {
        if mag > i128::MAX as u128 {
            return Err(ConversionError::Overflow);
        }
        Ok(mag as i128)
    } else {
        // magnitude may be 2^127 for MIN
        if mag > (1u128 << 127) {
            return Err(ConversionError::Overflow);
        }
        if mag == (1u128 << 127) {
            return Ok(i128::MIN);
        }
        Ok(-(mag as i128))
    }
}

/// Rounded half-away-from-zero `a * b / c`.
#[inline]
pub(crate) fn checked_mul_div_round(a: i128, b: i128, c: i128) -> Result<i128, ConversionError> {
    if c == 0 {
        return Err(ConversionError::InvalidFactor);
    }
    // trunc + adjust from remainder of unreduced product is hard after reduction.
    // Compute q = trunc(a*b/c), r_sign-aware remainder via a*b - q*c without full product:
    let q = checked_mul_div_trunc(a, b, c)?;
    // remainder_num = a*b - q*c ; round if 2*|rem| >= |c| * |scale|...
    // Use: rem_over_c = (a*b)/c - q  → compare |a*b - q*c| * 2 ? |c|
    // Compute rem = a*b - q*c via (a*b - q*c) with checked ops on reduced form.
    let rem = mul_sub_product(a, b, q, c)?;
    if rem == 0 {
        return Ok(q);
    }
    let twice = rem.checked_mul(2);
    let round_up = match twice {
        Some(t) => t.abs() >= c.abs(),
        None => true, // |rem| huge → definitely round
    };
    if !round_up {
        return Ok(q);
    }
    let step = if (a < 0) ^ (b < 0) ^ (c < 0) { -1 } else { 1 };
    q.checked_add(step).ok_or(ConversionError::Overflow)
}

/// Compute `a*b - q*c` without unnecessary overflow when the mathematical rem fits.
#[inline]
fn mul_sub_product(a: i128, b: i128, q: i128, c: i128) -> Result<i128, ConversionError> {
    // rem = a*b - q*c. Try direct; else use (a*b/c - q)*c + something — fall back to
    // a*(b) - q*c with partial products.
    if let Some(ab) = a.checked_mul(b) {
        let qc = q.checked_mul(c).ok_or(ConversionError::Overflow)?;
        return ab.checked_sub(qc).ok_or(ConversionError::Overflow);
    }
    // a*b overflows: rem = c * (a*b/c - q) but we need exact rem for rounding.
    // rem = a*b - q*c = c*((a*b)/c - q) + (a*b % c). Use unsigned wide when possible.
    let ua = i128_abs_u128(a)?;
    let ub = i128_abs_u128(b)?;
    let uq = i128_abs_u128(q)?;
    let uc = i128_abs_u128(c)?;
    // We only need |a*b - q*c| comparison scale; compute (ua*ub - uq*uc) with u256-ish
    // via checking if ua*ub and uq*uc individually fit in u128 after noting overflow cases.
    let ab = ua.checked_mul(ub);
    let qc = uq.checked_mul(uc);
    match (ab, qc) {
        (Some(ab), Some(qc)) => {
            let urem = ab.abs_diff(qc);
            if urem > i128::MAX as u128 {
                return Err(ConversionError::Overflow);
            }
            let s_ab = (a < 0) ^ (b < 0);
            let s_qc = (q < 0) ^ (c < 0);
            // rem sign follows a*b - q*c
            let rem = urem as i128;
            if s_ab == s_qc {
                // same sign terms: rem sign = sign(ab) if ab>qc else -sign(ab)
                if ab >= qc {
                    Ok(if s_ab { -rem } else { rem })
                } else {
                    Ok(if s_ab { rem } else { -rem })
                }
            } else {
                // opposite signs: magnitudes add
                Ok(if s_ab { -rem } else { rem })
            }
        }
        _ => Err(ConversionError::Overflow),
    }
}

/// Exact `a * b / c` requiring zero remainder.
#[inline]
pub(crate) fn checked_mul_div_exact(a: i128, b: i128, c: i128) -> Result<i128, ConversionError> {
    if c == 0 {
        return Err(ConversionError::InvalidFactor);
    }
    let q = checked_mul_div_trunc(a, b, c)?;
    let rem = mul_sub_product(a, b, q, c)?;
    if rem != 0 {
        return Err(ConversionError::PrecisionLoss);
    }
    Ok(q)
}

/// Saturating final `a * b / c` (saturation applies to the mathematical result only).
#[inline]
pub(crate) fn saturating_mul_div_trunc(a: i128, b: i128, c: i128) -> Result<i128, ConversionError> {
    if c == 0 {
        return Err(ConversionError::InvalidFactor);
    }
    match checked_mul_div_trunc(a, b, c) {
        Ok(v) => Ok(v),
        Err(ConversionError::Overflow) => {
            let neg = (a < 0) ^ (b < 0) ^ (c < 0);
            Ok(if neg { i128::MIN } else { i128::MAX })
        }
        Err(e) => Err(e),
    }
}

/// Convert by an exact rational factor `src/dst` (both nonzero).
#[inline]
pub(crate) fn convert_i128_by_exact_factor(
    value: i128,
    src_num: i128,
    dst_num: i128,
    policy: LossyPolicy,
) -> Result<i128, ConversionError> {
    // value * src / dst
    match policy {
        LossyPolicy::Exact => checked_mul_div_exact(value, src_num, dst_num),
        LossyPolicy::Truncate => checked_mul_div_trunc(value, src_num, dst_num),
        LossyPolicy::Round => checked_mul_div_round(value, src_num, dst_num),
        LossyPolicy::Saturate => saturating_mul_div_trunc(value, src_num, dst_num),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// IntegerBridge (crate-private working precision)
// ─────────────────────────────────────────────────────────────────────────────

pub(crate) trait IntegerBridge: IntegerScalar {
    fn to_i128(self) -> i128;
    fn from_i128_checked(v: i128) -> Result<Self, ConversionError>;
    fn from_i128_saturating(v: i128) -> Self;
}

macro_rules! impl_integer_bridge_signed {
    ($($t:ty),*) => {$(
        impl IntegerBridge for $t {
            #[inline]
            fn to_i128(self) -> i128 { self as i128 }
            #[inline]
            fn from_i128_checked(v: i128) -> Result<Self, ConversionError> {
                <$t>::try_from(v).map_err(|_| ConversionError::Overflow)
            }
            #[inline]
            fn from_i128_saturating(v: i128) -> Self {
                if v > i128::from(<$t>::MAX) { <$t>::MAX }
                else if v < i128::from(<$t>::MIN) { <$t>::MIN }
                else { v as $t }
            }
        }
    )*};
}

impl_integer_bridge_signed!(i8, i16, i32, i64);

impl IntegerBridge for i128 {
    #[inline]
    fn to_i128(self) -> i128 {
        self
    }
    #[inline]
    fn from_i128_checked(v: i128) -> Result<Self, ConversionError> {
        Ok(v)
    }
    #[inline]
    fn from_i128_saturating(v: i128) -> Self {
        v
    }
}

impl IntegerBridge for u32 {
    #[inline]
    fn to_i128(self) -> i128 {
        i128::from(self)
    }
    #[inline]
    fn from_i128_checked(v: i128) -> Result<Self, ConversionError> {
        u32::try_from(v).map_err(|_| ConversionError::Overflow)
    }
    #[inline]
    fn from_i128_saturating(v: i128) -> Self {
        if v > i128::from(u32::MAX) {
            u32::MAX
        } else if v < 0 {
            0
        } else {
            v as u32
        }
    }
}

/// Convert an integer scalar using unit conversion factors.
#[inline]
pub(crate) fn convert_integer_unit<S: IntegerBridge>(
    value: S,
    src: ConversionFactor,
    dst: ConversionFactor,
    policy: LossyPolicy,
) -> Result<S, ConversionError> {
    let relative = src.div(dst)?;
    if relative.is_identity() {
        return Ok(value);
    }
    match relative {
        ConversionFactor::Exact {
            numerator,
            denominator,
        } => {
            let out =
                convert_i128_by_exact_factor(value.to_i128(), numerator, denominator, policy)?;
            match policy {
                LossyPolicy::Saturate => Ok(S::from_i128_saturating(out)),
                _ => S::from_i128_checked(out),
            }
        }
        ConversionFactor::Approximate(_) => match policy {
            // Cannot establish mathematical exactness from an approximate factor.
            LossyPolicy::Exact => Err(ConversionError::PrecisionLoss),
            LossyPolicy::Truncate | LossyPolicy::Round | LossyPolicy::Saturate => {
                let approx = apply_conversion_factor_f64(value.to_f64_approx(), relative);
                apply_policy_from_f64::<S>(approx, policy)
            }
        },
    }
}

#[inline]
fn apply_policy_from_f64<S: Exact>(approx: f64, policy: LossyPolicy) -> Result<S, ConversionError> {
    if !approx.is_finite() {
        return match policy {
            LossyPolicy::Saturate => Ok(S::from_f64_approx(approx)),
            _ => {
                if approx.is_nan() {
                    Err(ConversionError::NonFinite)
                } else {
                    Err(ConversionError::Overflow)
                }
            }
        };
    }
    match policy {
        LossyPolicy::Exact => Err(ConversionError::PrecisionLoss),
        LossyPolicy::Truncate => S::checked_from_f64(approx).ok_or(ConversionError::Overflow),
        LossyPolicy::Round => {
            let rounded = if approx >= 0.0 {
                (approx + 0.5).floor()
            } else {
                (approx - 0.5).ceil()
            };
            S::checked_from_f64(rounded).ok_or(ConversionError::Overflow)
        }
        LossyPolicy::Saturate => Ok(S::from_f64_approx(approx)),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Rational conversion
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(feature = "scalar-rational")]
mod rational_convert {
    use super::*;
    use num_rational::{Rational32, Rational64};

    #[inline]
    fn gcd_i64(mut a: i64, mut b: i64) -> i64 {
        a = a.saturating_abs();
        b = b.saturating_abs();
        while b != 0 {
            let t = b;
            b = a % b;
            a = t;
        }
        if a == 0 {
            1
        } else {
            a
        }
    }

    #[inline]
    fn gcd_i32(mut a: i32, mut b: i32) -> i32 {
        a = a.saturating_abs();
        b = b.saturating_abs();
        while b != 0 {
            let t = b;
            b = a % b;
            a = t;
        }
        if a == 0 {
            1
        } else {
            a
        }
    }

    #[inline]
    fn checked_mul_rational64(
        value: Rational64,
        n: i64,
        d: i64,
    ) -> Result<Rational64, ConversionError> {
        if d == 0 {
            return Err(ConversionError::InvalidFactor);
        }
        // (vn/vd) * (n/d) with cross-gcd reduction before multiplying.
        let vn = *value.numer();
        let vd = *value.denom();
        let g_ad = gcd_i64(vn, d);
        let g_bc = gcd_i64(vd, n);
        let numer = (vn / g_ad)
            .checked_mul(n / g_bc)
            .ok_or(ConversionError::Overflow)?;
        let denom = (vd / g_bc)
            .checked_mul(d / g_ad)
            .ok_or(ConversionError::Overflow)?;
        if denom == 0 {
            return Err(ConversionError::Overflow);
        }
        Ok(Rational64::new(numer, denom))
    }

    #[inline]
    fn checked_mul_rational32(
        value: Rational32,
        n: i32,
        d: i32,
    ) -> Result<Rational32, ConversionError> {
        if d == 0 {
            return Err(ConversionError::InvalidFactor);
        }
        let vn = *value.numer();
        let vd = *value.denom();
        let g_ad = gcd_i32(vn, d);
        let g_bc = gcd_i32(vd, n);
        let numer = (vn / g_ad)
            .checked_mul(n / g_bc)
            .ok_or(ConversionError::Overflow)?;
        let denom = (vd / g_bc)
            .checked_mul(d / g_ad)
            .ok_or(ConversionError::Overflow)?;
        if denom == 0 {
            return Err(ConversionError::Overflow);
        }
        Ok(Rational32::new(numer, denom))
    }

    #[inline]
    pub fn convert_rational64(
        value: Rational64,
        src: ConversionFactor,
        dst: ConversionFactor,
        policy: LossyPolicy,
    ) -> Result<Rational64, ConversionError> {
        let relative = src.div(dst)?;
        if relative.is_identity() {
            return Ok(value);
        }
        match relative {
            ConversionFactor::Exact {
                numerator,
                denominator,
            } => {
                let n = i64::try_from(numerator).map_err(|_| ConversionError::Overflow)?;
                let d = i64::try_from(denominator).map_err(|_| ConversionError::Overflow)?;
                match policy {
                    LossyPolicy::Exact => checked_mul_rational64(value, n, d),
                    LossyPolicy::Truncate | LossyPolicy::Round | LossyPolicy::Saturate => {
                        Err(ConversionError::UnsupportedPolicy)
                    }
                }
            }
            ConversionFactor::Approximate(_) => match policy {
                LossyPolicy::Exact => Err(ConversionError::PrecisionLoss),
                _ => Err(ConversionError::UnsupportedPolicy),
            },
        }
    }

    #[inline]
    pub fn convert_rational32(
        value: Rational32,
        src: ConversionFactor,
        dst: ConversionFactor,
        policy: LossyPolicy,
    ) -> Result<Rational32, ConversionError> {
        let relative = src.div(dst)?;
        if relative.is_identity() {
            return Ok(value);
        }
        match relative {
            ConversionFactor::Exact {
                numerator,
                denominator,
            } => {
                let n = i32::try_from(numerator).map_err(|_| ConversionError::Overflow)?;
                let d = i32::try_from(denominator).map_err(|_| ConversionError::Overflow)?;
                match policy {
                    LossyPolicy::Exact => checked_mul_rational32(value, n, d),
                    LossyPolicy::Truncate | LossyPolicy::Round | LossyPolicy::Saturate => {
                        Err(ConversionError::UnsupportedPolicy)
                    }
                }
            }
            ConversionFactor::Approximate(_) => match policy {
                LossyPolicy::Exact => Err(ConversionError::PrecisionLoss),
                _ => Err(ConversionError::UnsupportedPolicy),
            },
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Scalar family dispatch (crate-private)
// ─────────────────────────────────────────────────────────────────────────────

/// Dispatch trait for representation-aware unit conversion.
///
/// Not part of the stable consumer API; kept public only so
/// [`Quantity::try_to`](crate::Quantity::try_to) can name it in bounds.
#[doc(hidden)]
pub trait ScalarUnitConvert: Scalar {
    /// Default checked conversion for this scalar family.
    fn convert_unit_default(
        self,
        src: ConversionFactor,
        dst: ConversionFactor,
    ) -> Result<Self, ConversionError>;

    /// Conversion under an explicit [`LossyPolicy`].
    fn convert_unit_with_policy(
        self,
        src: ConversionFactor,
        dst: ConversionFactor,
        policy: LossyPolicy,
    ) -> Result<Self, ConversionError>;
}

impl ScalarUnitConvert for f64 {
    #[inline]
    fn convert_unit_default(
        self,
        src: ConversionFactor,
        dst: ConversionFactor,
    ) -> Result<Self, ConversionError> {
        try_convert_real_unit(self, src, dst)
    }

    #[inline]
    fn convert_unit_with_policy(
        self,
        _src: ConversionFactor,
        _dst: ConversionFactor,
        _policy: LossyPolicy,
    ) -> Result<Self, ConversionError> {
        Err(ConversionError::UnsupportedPolicy)
    }
}

impl ScalarUnitConvert for f32 {
    #[inline]
    fn convert_unit_default(
        self,
        src: ConversionFactor,
        dst: ConversionFactor,
    ) -> Result<Self, ConversionError> {
        try_convert_real_unit(self, src, dst)
    }

    #[inline]
    fn convert_unit_with_policy(
        self,
        _src: ConversionFactor,
        _dst: ConversionFactor,
        _policy: LossyPolicy,
    ) -> Result<Self, ConversionError> {
        Err(ConversionError::UnsupportedPolicy)
    }
}

macro_rules! impl_scalar_unit_convert_int {
    ($($t:ty),*) => {$(
        impl ScalarUnitConvert for $t {
            #[inline]
            fn convert_unit_default(
                self,
                src: ConversionFactor,
                dst: ConversionFactor,
            ) -> Result<Self, ConversionError> {
                convert_integer_unit(self, src, dst, LossyPolicy::Exact)
            }
            #[inline]
            fn convert_unit_with_policy(
                self,
                src: ConversionFactor,
                dst: ConversionFactor,
                policy: LossyPolicy,
            ) -> Result<Self, ConversionError> {
                convert_integer_unit(self, src, dst, policy)
            }
        }
    )*};
}

impl_scalar_unit_convert_int!(i8, i16, i32, i64, i128, u32);

#[cfg(feature = "scalar-rational")]
impl ScalarUnitConvert for num_rational::Rational64 {
    #[inline]
    fn convert_unit_default(
        self,
        src: ConversionFactor,
        dst: ConversionFactor,
    ) -> Result<Self, ConversionError> {
        rational_convert::convert_rational64(self, src, dst, LossyPolicy::Exact)
    }
    #[inline]
    fn convert_unit_with_policy(
        self,
        src: ConversionFactor,
        dst: ConversionFactor,
        policy: LossyPolicy,
    ) -> Result<Self, ConversionError> {
        rational_convert::convert_rational64(self, src, dst, policy)
    }
}

#[cfg(feature = "scalar-rational")]
impl ScalarUnitConvert for num_rational::Rational32 {
    #[inline]
    fn convert_unit_default(
        self,
        src: ConversionFactor,
        dst: ConversionFactor,
    ) -> Result<Self, ConversionError> {
        rational_convert::convert_rational32(self, src, dst, LossyPolicy::Exact)
    }
    #[inline]
    fn convert_unit_with_policy(
        self,
        src: ConversionFactor,
        dst: ConversionFactor,
        policy: LossyPolicy,
    ) -> Result<Self, ConversionError> {
        rational_convert::convert_rational32(self, src, dst, policy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frexp_scale_avoids_intermediate_overflow() {
        let out = try_apply_unit_ratio_f64(1e-300, 1e300, 1e-300).unwrap();
        assert!(out.is_finite(), "{out}");
        assert!((out - 1e300).abs() / 1e300 < 1e-12);
    }

    #[test]
    fn frexp_scale_avoids_intermediate_underflow() {
        let out = try_apply_unit_ratio_f64(1e300, 1e-300, 1e300).unwrap();
        assert!(out.is_finite() && out != 0.0, "{out}");
        assert!((out - 1e-300).abs() / 1e-300 < 1e-12);
    }

    #[test]
    fn try_apply_detects_true_underflow() {
        let err = try_apply_unit_ratio_f64(f64::from_bits(1), 1.0, 1000.0).unwrap_err();
        assert_eq!(err, ConversionError::Underflow);
    }

    #[test]
    fn muldiv_representable_despite_intermediate() {
        let v = i128::MAX / 2;
        let out = checked_mul_div_trunc(v, 3, 2).unwrap();
        // Mathematical result (v*3)/2 is representable; do not form v*3 in i128.
        assert_eq!(out, (i128::MAX / 2) + (i128::MAX / 4));
    }

    #[test]
    fn saturate_uses_final_result() {
        let out = saturating_mul_div_trunc(i128::MAX, 3, 2).unwrap();
        assert_eq!(out, i128::MAX);
    }

    #[test]
    fn exact_rejects_approximate_half_factor() {
        let err = convert_integer_unit(
            9_007_199_254_740_993_i64,
            ConversionFactor::Approximate(0.5),
            ConversionFactor::Exact {
                numerator: 1,
                denominator: 1,
            },
            LossyPolicy::Exact,
        )
        .unwrap_err();
        assert_eq!(err, ConversionError::PrecisionLoss);
    }

    #[test]
    fn exact_integer_km_m() {
        let out = convert_integer_unit(
            3_i32,
            ConversionFactor::Exact {
                numerator: 1000,
                denominator: 1,
            },
            ConversionFactor::Exact {
                numerator: 1,
                denominator: 1,
            },
            LossyPolicy::Exact,
        )
        .unwrap();
        assert_eq!(out, 3000);
    }

    #[test]
    fn identity_preserves_i64() {
        let v = i64::MAX - 7;
        let out = convert_integer_unit(
            v,
            ConversionFactor::unity(),
            ConversionFactor::unity(),
            LossyPolicy::Exact,
        )
        .unwrap();
        assert_eq!(out, v);
    }
}
