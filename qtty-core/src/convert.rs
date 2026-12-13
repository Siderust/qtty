// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Numerical conversion kernel and explicit failure contracts.
//!
//! This module centralizes unit-ratio and scalar-representation conversion so
//! that [`Quantity`](crate::Quantity), generated `From` impls, const paths, and
//! future adapters ([`qtty-ffi`](https://docs.rs/qtty-ffi), PyO3, serde) share
//! one numerical policy (issue #62 / preparation for #63).
//!
//! # Contract matrix
//!
//! | Family | Operation | Contract | Failure |
//! |--------|-----------|----------|---------|
//! | `f64` | [`apply_unit_ratio_f64`] / `Quantity::to` | Ordinary IEEE-754 multiply by `src/dst` ratio; NaN/inf propagate | Infallible under the IEEE contract |
//! | `f64` | [`try_apply_unit_ratio_f64`] / `Quantity::try_to` | Same math; finite input must yield a finite result | [`ConversionError::Overflow`], [`InvalidFactor`](ConversionError::InvalidFactor) |
//! | `f32` | `Quantity::to` | Ordinary IEEE-754 after casting the `f64` ratio to `f32` | Infallible under IEEE |
//! | `f32` | `Quantity::try_to` | Finite input → finite `f32` result | Overflow / invalid factor |
//! | `f64`↔`f32` | `Quantity::cast` | Ordinary IEEE narrowing/widening | Infallible under IEEE |
//! | `f64`→`f32` | `Quantity::try_cast` | Finite input must remain finite and non-flushed-to-zero | Overflow / underflow |
//! | Integers | `Quantity::try_to` | [`LossyPolicy::Truncate`] (default): toward-zero; reject range overflow | Overflow / invalid factor |
//! | Integers | `Quantity::try_to_with` | Explicit [`LossyPolicy`] | See policy |
//! | Rationals | `try_to` / `try_to_with` | Via `f64` factor (unit ratios are `f64`); approximate | Overflow / invalid factor / non-finite |
//!
//! Identity conversions (`src_ratio == dst_ratio`) copy the scalar without an
//! intermediate `f64` round-trip, preserving values above `2^53`.
//!
//! Exact integer scale factors that are precisely representable in `f64` as
//! integers (typical SI prefixes) use checked integer arithmetic and avoid the
//! `f64` path when possible.
//!
//! # Scientific compatibility
//!
//! Numerical helpers here do **not** enforce quantity-kind or dimension checks.
//! Callers (`Quantity::to`, `try_to`, …) apply those constraints at the type
//! system before invoking the kernel.

use crate::scalar::{Exact, IntegerScalar, Real, Scalar};
use core::fmt;

/// Failure reason for a fallible numerical conversion.
///
/// Variants are stable enough for adapter translation (FFI status codes, PyO3
/// exceptions). New variants may be added; match exhaustively with a wildcard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ConversionError {
    /// The converted value exceeds the destination scalar's finite range.
    Overflow,
    /// A nonzero finite value flushed to zero in the destination representation.
    Underflow,
    /// The result is not exactly representable under an exactness policy
    /// (for example a nonzero fractional remainder with [`LossyPolicy::Exact`]).
    PrecisionLoss,
    /// A non-finite value appeared where the selected contract forbids it.
    NonFinite,
    /// The unit conversion factor is zero, non-finite, or otherwise unusable.
    InvalidFactor,
}

impl fmt::Display for ConversionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow => f.write_str("conversion overflow"),
            Self::Underflow => f.write_str("conversion underflow"),
            Self::PrecisionLoss => f.write_str("conversion precision loss"),
            Self::NonFinite => f.write_str("non-finite conversion value"),
            Self::InvalidFactor => f.write_str("invalid conversion factor"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for ConversionError {}

/// Explicit policy for lossy conversion into an exact scalar representation.
///
/// Ordinary floating-point rounding within an IEEE contract does **not** require
/// a lossy policy. These policies apply when mapping a real conversion result
/// onto an integer or rational scalar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum LossyPolicy {
    /// Truncate toward zero; fail with [`ConversionError::Overflow`] on range
    /// overflow. Fractional truncation alone is not an error.
    #[default]
    Truncate,
    /// Round half away from zero to the nearest integer; fail on overflow.
    Round,
    /// Clamp to the destination type's minimum/maximum. Does not fail for
    /// finite in-range factor applications (still fails on invalid factors).
    Saturate,
    /// Require an exact integer result after scaling (no fractional remainder);
    /// fail with [`ConversionError::PrecisionLoss`] otherwise, or overflow.
    Exact,
}

/// Largest magnitude at which every integer is exactly representable in `f64`.
const F64_EXACT_INT_MAX: f64 = (1_u64 << 53) as f64;

/// Validate a pair of unit ratios and return `(src, dst)`.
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

/// Apply a unit conversion to an `f64` value under the ordinary IEEE-754 contract.
///
/// Scales by `src_ratio / dst_ratio` while preferring a multiply by a factor
/// ≤ 1 when that avoids intermediate overflow to infinity for representable
/// results (mirrors historical `Quantity::to` / FFI behaviour).
///
/// Identity (`src_ratio == dst_ratio`) returns `value` unchanged.
#[inline]
pub fn apply_unit_ratio_f64(value: f64, src_ratio: f64, dst_ratio: f64) -> f64 {
    if src_ratio == dst_ratio {
        return value;
    }
    if src_ratio >= dst_ratio {
        value * (src_ratio / dst_ratio)
    } else {
        value / (dst_ratio / src_ratio)
    }
}

/// Like [`apply_unit_ratio_f64`], but rejects finite inputs that produce a
/// non-finite result, and rejects invalid factors.
#[inline]
pub fn try_apply_unit_ratio_f64(
    value: f64,
    src_ratio: f64,
    dst_ratio: f64,
) -> Result<f64, ConversionError> {
    let (src, dst) = validate_unit_factors(src_ratio, dst_ratio)?;
    let out = apply_unit_ratio_f64(value, src, dst);
    if value.is_finite() && !out.is_finite() {
        return Err(ConversionError::Overflow);
    }
    Ok(out)
}

/// Narrow or widen an `f64` into another [`Real`] under the ordinary IEEE contract.
#[inline]
pub fn cast_real_f64<T: Real>(value: f64) -> T {
    T::from_f64(value)
}

/// Cast `f64` into `T` requiring that a finite input stay finite and that a
/// nonzero finite input not flush to zero.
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

/// Convert a [`Real`] scalar by unit ratios under the ordinary IEEE contract.
#[inline]
pub fn convert_real_unit<S: Real>(value: S, src_ratio: f64, dst_ratio: f64) -> S {
    if src_ratio == dst_ratio {
        return value;
    }
    let factor = src_ratio / dst_ratio;
    value * S::from_f64(factor)
}

/// Convert a [`Real`] scalar by unit ratios under the finite-result contract.
#[inline]
pub fn try_convert_real_unit<S: Real>(
    value: S,
    src_ratio: f64,
    dst_ratio: f64,
) -> Result<S, ConversionError> {
    let (src, dst) = validate_unit_factors(src_ratio, dst_ratio)?;
    if src == dst {
        return Ok(value);
    }
    // Perform the scale in f64 (unit ratios are f64), then cast back with the
    // finite-result contract so extreme ratios cannot silently become inf/zero.
    let out_f64 = try_apply_unit_ratio_f64(value.to_f64(), src, dst)?;
    try_cast_real_f64(out_f64)
}

#[inline]
fn exact_f64_integer(x: f64) -> Option<i128> {
    if !x.is_finite() || x.fract() != 0.0 || x.abs() > F64_EXACT_INT_MAX {
        return None;
    }
    Some(x as i128)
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
        LossyPolicy::Truncate => S::checked_from_f64(approx).ok_or(ConversionError::Overflow),
        LossyPolicy::Round => {
            let rounded = round_half_away_from_zero(approx);
            S::checked_from_f64(rounded).ok_or(ConversionError::Overflow)
        }
        LossyPolicy::Saturate => Ok(S::from_f64_approx(approx)),
        LossyPolicy::Exact => {
            if approx.fract() != 0.0 {
                return Err(ConversionError::PrecisionLoss);
            }
            S::checked_from_f64(approx).ok_or(ConversionError::Overflow)
        }
    }
}

#[inline]
fn round_half_away_from_zero(x: f64) -> f64 {
    if x >= 0.0 {
        (x + 0.5).floor()
    } else {
        (x - 0.5).ceil()
    }
}

#[inline]
fn gcd_i128(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let t = b;
        b = a.rem_euclid(b);
        a = t;
    }
    a.abs()
}

/// Convert an integer scalar by an exact rational factor `src/dst`.
#[inline]
pub fn convert_integer_by_factor<S: IntegerBridge>(
    value: S,
    src: i128,
    dst: i128,
    policy: LossyPolicy,
) -> Result<S, ConversionError> {
    if dst == 0 || src == 0 {
        return Err(ConversionError::InvalidFactor);
    }
    let mut num = src;
    let mut den = dst;
    let g = gcd_i128(num, den);
    num /= g;
    den /= g;

    let v = value.to_i128();

    match policy {
        LossyPolicy::Exact => {
            let prod = v.checked_mul(num).ok_or(ConversionError::Overflow)?;
            if den != 1 && prod.rem_euclid(den) != 0 {
                return Err(ConversionError::PrecisionLoss);
            }
            let q = prod / den;
            S::from_i128_checked(q)
        }
        LossyPolicy::Truncate => {
            let prod = v.checked_mul(num).ok_or(ConversionError::Overflow)?;
            let q = prod / den; // toward zero
            S::from_i128_checked(q)
        }
        LossyPolicy::Round => {
            let prod = v.checked_mul(num).ok_or(ConversionError::Overflow)?;
            let q = div_round_half_away_from_zero(prod, den)?;
            S::from_i128_checked(q)
        }
        LossyPolicy::Saturate => {
            let widened = widening_mul_sat(v, num);
            let q = widened / den;
            Ok(S::from_i128_saturating(q))
        }
    }
}

#[inline]
fn div_round_half_away_from_zero(num: i128, den: i128) -> Result<i128, ConversionError> {
    if den == 0 {
        return Err(ConversionError::InvalidFactor);
    }
    let q = num / den;
    let r = num % den;
    if r == 0 {
        return Ok(q);
    }
    let twice = r.checked_mul(2).ok_or(ConversionError::Overflow)?;
    if twice.abs() >= den.abs() {
        Ok(q + num.signum())
    } else {
        Ok(q)
    }
}

#[inline]
fn widening_mul_sat(a: i128, b: i128) -> i128 {
    a.checked_mul(b).unwrap_or_else(|| {
        if a.signum() * b.signum() >= 0 {
            i128::MAX
        } else {
            i128::MIN
        }
    })
}

/// Bridge between integer scalars and `i128` working precision.
pub trait IntegerBridge: IntegerScalar {
    /// Lossless widen to `i128`.
    fn to_i128(self) -> i128;
    /// Checked narrow from `i128`.
    fn from_i128_checked(v: i128) -> Result<Self, ConversionError>;
    /// Saturating narrow from `i128`.
    fn from_i128_saturating(v: i128) -> Self;
}

macro_rules! impl_integer_bridge_signed {
    ($($t:ty),*) => {$(
        impl IntegerBridge for $t {
            #[inline]
            fn to_i128(self) -> i128 {
                self as i128
            }

            #[inline]
            fn from_i128_checked(v: i128) -> Result<Self, ConversionError> {
                <$t>::try_from(v).map_err(|_| ConversionError::Overflow)
            }

            #[inline]
            fn from_i128_saturating(v: i128) -> Self {
                if v > i128::from(<$t>::MAX) {
                    <$t>::MAX
                } else if v < i128::from(<$t>::MIN) {
                    <$t>::MIN
                } else {
                    v as $t
                }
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

/// Convert an [`IntegerScalar`] value by unit ratios under an explicit policy.
#[inline]
pub fn convert_integer_unit<S: IntegerBridge>(
    value: S,
    src_ratio: f64,
    dst_ratio: f64,
    policy: LossyPolicy,
) -> Result<S, ConversionError> {
    let (src, dst) = validate_unit_factors(src_ratio, dst_ratio)?;
    if src == dst {
        return Ok(value);
    }
    match (exact_f64_integer(src), exact_f64_integer(dst)) {
        (Some(s), Some(d)) => convert_integer_by_factor(value, s, d, policy),
        _ => {
            let approx = apply_unit_ratio_f64(value.to_f64_approx(), src, dst);
            apply_policy_from_f64(approx, policy)
        }
    }
}

/// Convert a non-integer [`Exact`] scalar (e.g. rational) by unit ratios.
///
/// Unit ratios remain `f64`, so this path is inherently approximate except for
/// identity conversions.
#[inline]
pub fn convert_exact_approx_unit<S: Exact>(
    value: S,
    src_ratio: f64,
    dst_ratio: f64,
    policy: LossyPolicy,
) -> Result<S, ConversionError> {
    let (src, dst) = validate_unit_factors(src_ratio, dst_ratio)?;
    if src == dst {
        return Ok(value);
    }
    let approx = apply_unit_ratio_f64(value.to_f64_approx(), src, dst);
    apply_policy_from_f64(approx, policy)
}

/// Scalar-family dispatch for fallible unit conversion.
///
/// Implemented for every supported scalar so [`Quantity`](crate::Quantity) can
/// expose a single inherent [`try_to`](crate::Quantity::try_to) without
/// overlapping `Real` / `Exact` inherent impls.
pub trait ScalarUnitConvert: Scalar {
    /// Whether [`LossyPolicy`] is meaningful for this scalar family.
    const SUPPORTS_LOSSY_POLICY: bool;

    /// Convert `self` by `src_ratio / dst_ratio` under `policy`.
    ///
    /// For [`Real`] scalars the policy is ignored and the finite-result IEEE
    /// contract of [`try_convert_real_unit`] applies.
    fn convert_unit(
        self,
        src_ratio: f64,
        dst_ratio: f64,
        policy: LossyPolicy,
    ) -> Result<Self, ConversionError>;
}

impl ScalarUnitConvert for f64 {
    const SUPPORTS_LOSSY_POLICY: bool = false;

    #[inline]
    fn convert_unit(
        self,
        src_ratio: f64,
        dst_ratio: f64,
        _policy: LossyPolicy,
    ) -> Result<Self, ConversionError> {
        try_convert_real_unit(self, src_ratio, dst_ratio)
    }
}

impl ScalarUnitConvert for f32 {
    const SUPPORTS_LOSSY_POLICY: bool = false;

    #[inline]
    fn convert_unit(
        self,
        src_ratio: f64,
        dst_ratio: f64,
        _policy: LossyPolicy,
    ) -> Result<Self, ConversionError> {
        try_convert_real_unit(self, src_ratio, dst_ratio)
    }
}

macro_rules! impl_scalar_unit_convert_int {
    ($($t:ty),*) => {$(
        impl ScalarUnitConvert for $t {
            const SUPPORTS_LOSSY_POLICY: bool = true;

            #[inline]
            fn convert_unit(
                self,
                src_ratio: f64,
                dst_ratio: f64,
                policy: LossyPolicy,
            ) -> Result<Self, ConversionError> {
                convert_integer_unit(self, src_ratio, dst_ratio, policy)
            }
        }
    )*};
}

impl_scalar_unit_convert_int!(i8, i16, i32, i64, i128, u32);

#[cfg(feature = "scalar-rational")]
impl ScalarUnitConvert for num_rational::Rational64 {
    const SUPPORTS_LOSSY_POLICY: bool = true;

    #[inline]
    fn convert_unit(
        self,
        src_ratio: f64,
        dst_ratio: f64,
        policy: LossyPolicy,
    ) -> Result<Self, ConversionError> {
        convert_exact_approx_unit(self, src_ratio, dst_ratio, policy)
    }
}

#[cfg(feature = "scalar-rational")]
impl ScalarUnitConvert for num_rational::Rational32 {
    const SUPPORTS_LOSSY_POLICY: bool = true;

    #[inline]
    fn convert_unit(
        self,
        src_ratio: f64,
        dst_ratio: f64,
        policy: LossyPolicy,
    ) -> Result<Self, ConversionError> {
        convert_exact_approx_unit(self, src_ratio, dst_ratio, policy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_preserves_large_i64() {
        let v = i64::MAX - 1024;
        let out = convert_integer_unit(v, 1.0, 1.0, LossyPolicy::Truncate).unwrap();
        assert_eq!(out, v);
    }

    #[test]
    fn km_to_m_i8_overflows_on_truncate() {
        let err = convert_integer_unit(1_i8, 1000.0, 1.0, LossyPolicy::Truncate).unwrap_err();
        assert_eq!(err, ConversionError::Overflow);
    }

    #[test]
    fn km_to_m_i8_saturates() {
        let out = convert_integer_unit(1_i8, 1000.0, 1.0, LossyPolicy::Saturate).unwrap();
        assert_eq!(out, 127);
    }

    #[test]
    fn m_to_km_truncates() {
        let out = convert_integer_unit(1500_i32, 1.0, 1000.0, LossyPolicy::Truncate).unwrap();
        assert_eq!(out, 1);
    }

    #[test]
    fn m_to_km_exact_rejects_fraction() {
        let err = convert_integer_unit(1500_i32, 1.0, 1000.0, LossyPolicy::Exact).unwrap_err();
        assert_eq!(err, ConversionError::PrecisionLoss);
    }

    #[test]
    fn m_to_km_exact_accepts_multiple() {
        let out = convert_integer_unit(3000_i32, 1.0, 1000.0, LossyPolicy::Exact).unwrap();
        assert_eq!(out, 3);
    }

    #[test]
    fn try_f64_overflow() {
        let err = try_apply_unit_ratio_f64(1e300, 1e24, 1.0).unwrap_err();
        assert_eq!(err, ConversionError::Overflow);
    }

    #[test]
    fn ordinary_f64_may_be_inf() {
        let v = apply_unit_ratio_f64(1e300, 1e24, 1.0);
        assert!(v.is_infinite());
    }

    #[test]
    fn try_cast_f64_to_f32_overflow() {
        let err = try_cast_real_f64::<f32>(1e40).unwrap_err();
        assert_eq!(err, ConversionError::Overflow);
    }

    #[test]
    fn try_cast_f64_to_f32_underflow() {
        let err = try_cast_real_f64::<f32>(1e-50).unwrap_err();
        assert_eq!(err, ConversionError::Underflow);
    }

    #[test]
    fn round_policy() {
        let out = convert_integer_unit(1499_i32, 1.0, 1000.0, LossyPolicy::Round).unwrap();
        assert_eq!(out, 1);
        let out = convert_integer_unit(1500_i32, 1.0, 1000.0, LossyPolicy::Round).unwrap();
        assert_eq!(out, 2);
    }

    #[test]
    fn safe_intermediate_large_scales() {
        // 1e292 Ym → ly should stay finite (dst/src handling).
        let ym = 1e24_f64;
        let ly = 9.4607304725808e15_f64;
        let out = apply_unit_ratio_f64(1e292, ym, ly);
        assert!(out.is_finite(), "got {out}");
    }
}
