// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Integer conversion kernel.
//!
//! One quotient/remainder primitive ([`mul_div_rem`]) serves every policy: the
//! exact quotient `q` and remainder `r` of `|value| * num / den` are computed
//! once without intermediate overflow, and the policy only decides what to do
//! with `r` and how to narrow the final result. Saturation is therefore always
//! derived from the *final* mathematical value, never from a partial product.

use super::factor::RelFactor;
use super::float::{apply_scale, Scale};
use super::wide::{cancel_across, div_products, mul_div_rem};
use super::{ConversionError, LossyPolicy, Op, Plan};
use crate::scalar::IntegerScalar;
use crate::unit::Unit;
use core::any::TypeId;

/// Crate-private widening bridge: every supported integer scalar fits `i128`.
pub(crate) trait IntegerBridge: IntegerScalar {
    fn to_i128(self) -> i128;
    fn from_i128_checked(v: i128) -> Result<Self, ConversionError>;
    fn from_i128_saturating(v: i128) -> Self;
}

macro_rules! impl_integer_bridge {
    ($($t:ty),*) => {$(
        impl IntegerBridge for $t {
            #[inline]
            fn to_i128(self) -> i128 { i128::from(self) }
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

impl_integer_bridge!(i8, i16, i32, i64, u32);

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

/// Signed `i128` from a magnitude, or `None` if it does not fit.
#[inline]
const fn signed_from_magnitude(mag: u128, negative: bool) -> Option<i128> {
    if negative {
        if mag <= (1u128 << 127) {
            Some((mag as i128).wrapping_neg())
        } else {
            None
        }
    } else if mag <= i128::MAX as u128 {
        Some(mag as i128)
    } else {
        None
    }
}

/// `i128` bound reached by an unrepresentable result of the given sign.
#[inline]
const fn bound(negative: bool) -> i128 {
    if negative {
        i128::MIN
    } else {
        i128::MAX
    }
}

/// Narrow a final `i128` result into the scalar, per policy.
#[inline]
fn narrow<S: IntegerBridge>(v: i128, policy: LossyPolicy) -> Result<S, ConversionError> {
    match policy {
        LossyPolicy::Saturate => Ok(S::from_i128_saturating(v)),
        _ => S::from_i128_checked(v),
    }
}

/// Convert `value` from unit `U` to unit `T` under `policy`.
///
/// Order of checks: factor validity, then identity (`U == T` is exact under
/// every policy), then the exact or approximate kernel.
pub(crate) fn convert_integer<U: Unit, T: Unit, S: IntegerBridge>(
    value: S,
    policy: LossyPolicy,
) -> Result<S, ConversionError> {
    let rel = Plan::<U, T>::REL_FACTOR;
    if matches!(rel, RelFactor::Invalid) {
        return Err(ConversionError::InvalidFactor);
    }
    if TypeId::of::<U>() == TypeId::of::<T>() {
        return Ok(value);
    }
    let v = value.to_i128();
    match rel {
        RelFactor::Invalid => Err(ConversionError::InvalidFactor),
        RelFactor::Exact { num, den } => convert_exact(v, num, den, policy),
        RelFactor::TooWide { num, den } => convert_too_wide(v, num, den, policy),
        RelFactor::Approximate => convert_approximate::<S>(
            v,
            policy,
            Plan::<U, T>::SCALE,
            Plan::<U, T>::SRC_F,
            Plan::<U, T>::DST_F,
        ),
    }
}

/// Exact path: `v * num / den` through the shared quotient/remainder primitive.
fn convert_exact<S: IntegerBridge>(
    v: i128,
    num: u128,
    den: u128,
    policy: LossyPolicy,
) -> Result<S, ConversionError> {
    if v == 0 {
        return narrow(0, policy);
    }
    let negative = v < 0;
    let mag = v.unsigned_abs();

    let (q, r) = match mul_div_rem(mag, num, den) {
        Some(qr) => qr,
        // The final quotient exceeds 128 bits: out of range for every scalar.
        None => return overflow_result(negative, policy),
    };
    // Round half away from zero: remainder >= den - remainder  <=>  2r >= den.
    finish(negative, Some(q), r != 0, r != 0 && r >= den - r, policy)
}

/// Exact path for relative scales whose reduced numerator or denominator does
/// not fit 128 bits: `v * (n0 * n1) / (d0 * d1)` is evaluated in 512-bit
/// arithmetic after cancelling the source operand and the factors against each
/// other, so the decision depends only on the final mathematical result.
fn convert_too_wide<S: IntegerBridge>(
    v: i128,
    num: (u128, u128),
    den: (u128, u128),
    policy: LossyPolicy,
) -> Result<S, ConversionError> {
    if v == 0 {
        return narrow(0, policy);
    }
    let negative = v < 0;
    let mut n = [v.unsigned_abs(), num.0, num.1];
    let mut d = [den.0, den.1];
    cancel_across(&mut n, &mut d);
    let w = div_products(&n, &d);
    finish(negative, w.quotient, w.inexact, w.half_or_more, policy)
}

/// Apply the policy to the exact quotient `q` (`None` means `>= 2^128`) and
/// the class of its remainder.
///
/// Range is decided first: an unrepresentable result is `Overflow` even when
/// it is also inexact.
fn finish<S: IntegerBridge>(
    negative: bool,
    q: Option<u128>,
    inexact: bool,
    half_or_more: bool,
    policy: LossyPolicy,
) -> Result<S, ConversionError> {
    let Some(q) = q else {
        return overflow_result(negative, policy);
    };
    let q = if policy == LossyPolicy::Round && half_or_more {
        match q.checked_add(1) {
            Some(q1) => q1,
            None => return overflow_result(negative, policy),
        }
    } else {
        q
    };
    let out = match signed_from_magnitude(q, negative) {
        Some(out) => narrow::<S>(out, policy)?,
        None => return overflow_result(negative, policy),
    };
    if policy == LossyPolicy::Exact && inexact {
        return Err(ConversionError::PrecisionLoss);
    }
    Ok(out)
}

#[inline]
fn overflow_result<S: IntegerBridge>(
    negative: bool,
    policy: LossyPolicy,
) -> Result<S, ConversionError> {
    match policy {
        LossyPolicy::Saturate => Ok(S::from_i128_saturating(bound(negative))),
        _ => Err(ConversionError::Overflow),
    }
}

/// Approximate path: the factor is a numerical approximation, so the result is
/// authorised only by an explicit rounding policy.
///
/// Contract: the input must be exactly representable as `f64`
/// (otherwise [`ConversionError::PrecisionLoss`]); the product is evaluated in
/// `f64` (relative error at most one or two units in the last place) and then
/// truncated, rounded half away from zero, or saturated to the destination.
fn convert_approximate<S: IntegerBridge>(
    v: i128,
    policy: LossyPolicy,
    scale: Scale,
    s: f64,
    d: f64,
) -> Result<S, ConversionError> {
    if policy == LossyPolicy::Exact {
        return Err(ConversionError::PrecisionLoss);
    }
    let x = exact_f64(v)?;
    approximate_result(apply_scale(x, scale, s, d), policy)
}

/// `v` as an `f64`, or `PrecisionLoss` if it is not exactly representable.
fn exact_f64(v: i128) -> Result<f64, ConversionError> {
    let x = v as f64;
    // `x as i128` saturates: `i128::MAX` rounds to 2^127 and must be rejected explicitly.
    if v == i128::MAX || x as i128 != v {
        return Err(ConversionError::PrecisionLoss);
    }
    Ok(x)
}

/// Narrow an approximate `f64` result by truncation, rounding or saturation.
fn approximate_result<S: IntegerBridge>(y: f64, policy: LossyPolicy) -> Result<S, ConversionError> {
    if y.is_nan() {
        return Err(ConversionError::NonFinite);
    }
    let negative = y < 0.0;
    if y.is_infinite() {
        return overflow_result(negative, policy);
    }
    let integral = match policy {
        LossyPolicy::Round => libm::round(y),
        _ => libm::trunc(y),
    };
    // |integral| < 2^127 is exactly representable as i128; otherwise overflow.
    const LIMIT: f64 = 170_141_183_460_469_231_731_687_303_715_884_105_728.0; // 2^127
    if integral >= LIMIT || integral < -LIMIT {
        return overflow_result(negative, policy);
    }
    narrow(integral as i128, policy)
}

// ─────────────────────────────────────────────────────────────────────────────
// Scaled products and quotients
// ─────────────────────────────────────────────────────────────────────────────

/// `a ∘ b` scaled by `Plan<F, T>` under `policy`.
///
/// The operation and the scale are one rational expression
/// `|a| ∘ |b| * num / den`: it is evaluated in exact wide arithmetic and the
/// policy decides only about the *final* quotient and remainder, so the unit
/// factors can never change the outcome (`1 km / 500 m` is exactly `2` and
/// `500 m / 2 km` is `0.25`, which integer scalars report as a remainder).
pub(crate) fn scaled_integer<F: Unit, T: Unit, S: IntegerBridge>(
    op: Op,
    a: S,
    b: S,
    policy: LossyPolicy,
) -> Result<S, ConversionError> {
    let rel = Plan::<F, T>::REL_FACTOR;
    if matches!(rel, RelFactor::Invalid) {
        return Err(ConversionError::InvalidFactor);
    }
    let (x, y) = (a.to_i128(), b.to_i128());
    if op == Op::Div && y == 0 {
        return Err(ConversionError::DivisionByZero);
    }
    if x == 0 || y == 0 {
        return narrow(0, policy);
    }
    let negative = (x < 0) != (y < 0);
    let (ax, ay) = (x.unsigned_abs(), y.unsigned_abs());
    match rel {
        RelFactor::Invalid => Err(ConversionError::InvalidFactor),
        // Identity scale: the primitive operation on magnitudes.
        RelFactor::Exact { num: 1, den: 1 } => match op {
            Op::Mul => finish(negative, ax.checked_mul(ay), false, false, policy),
            Op::Div => {
                let (q, r) = if (ax | ay) >> 64 == 0 {
                    let (p, q) = (ax as u64, ay as u64);
                    (u128::from(p / q), u128::from(p % q))
                } else {
                    (ax / ay, ax % ay)
                };
                finish(negative, Some(q), r != 0, r != 0 && r >= ay - r, policy)
            }
        },
        RelFactor::Exact { num, den } => {
            let (mut n, mut d) = match op {
                Op::Mul => ([ax, ay, num], [den, 1]),
                Op::Div => ([ax, num, 1], [ay, den]),
            };
            cancel_across(&mut n, &mut d);
            let w = div_products(&n, &d);
            finish(negative, w.quotient, w.inexact, w.half_or_more, policy)
        }
        // Four factors on one side exceed the wide-division operand limits.
        RelFactor::TooWide { .. } => Err(ConversionError::PrecisionLoss),
        RelFactor::Approximate => {
            if policy == LossyPolicy::Exact {
                return Err(ConversionError::PrecisionLoss);
            }
            let (fx, fy) = (exact_f64(x)?, exact_f64(y)?);
            let p = match op {
                Op::Mul => fx * fy,
                Op::Div => fx / fy,
            };
            approximate_result(
                apply_scale(
                    p,
                    Plan::<F, T>::SCALE,
                    Plan::<F, T>::SRC_F,
                    Plan::<F, T>::DST_F,
                ),
                policy,
            )
        }
    }
}

/// Operator contract of the integer family.
///
/// The result is the exact mathematical value truncated toward zero, which is
/// what `i32 / i32` already does, evaluated *after* unit scaling. Like the
/// primitive operators it panics on a zero divisor and when the final result
/// does not fit the scalar. Use [`scaled_integer`] (through `try_mul` /
/// `try_div`) to get an error or a different rounding policy instead.
#[inline]
pub(crate) fn scaled_integer_infallible<F: Unit, T: Unit, S: IntegerBridge>(
    op: Op,
    a: S,
    b: S,
) -> S {
    match scaled_integer::<F, T, S>(op, a, b, LossyPolicy::Truncate) {
        Ok(v) => v,
        Err(ConversionError::DivisionByZero) => panic!("attempt to divide by zero"),
        Err(ConversionError::Overflow) => panic!("attempt to compute with overflow"),
        Err(e) => panic!("integer arithmetic failed: {e}"),
    }
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use crate::convert::test_support::Rng;
    use num_bigint::{BigInt, BigUint};

    /// Independent specification of the integer contract.
    fn reference(
        v: i128,
        num: u128,
        den: u128,
        policy: LossyPolicy,
        min: &BigInt,
        max: &BigInt,
    ) -> Result<BigInt, ConversionError> {
        let negative = v < 0;
        let p = BigUint::from(v.unsigned_abs()) * BigUint::from(num);
        let d = BigUint::from(den);
        let q = &p / &d;
        let r = &p % &d;
        let r_nonzero = r != BigUint::from(0u8);
        let twice_r = &r * BigUint::from(2u8);
        let mut q = BigInt::from(q);
        if policy == LossyPolicy::Round && r_nonzero && twice_r >= d {
            q += 1;
        }
        let signed = if negative { -q } else { q };
        let out_of_range = &signed < min || &signed > max;
        // Beyond 128 bits the kernel reports the bound directly.
        if out_of_range {
            return match policy {
                LossyPolicy::Saturate => Ok(if negative { min.clone() } else { max.clone() }),
                _ => Err(ConversionError::Overflow),
            };
        }
        if policy == LossyPolicy::Exact && r_nonzero {
            return Err(ConversionError::PrecisionLoss);
        }
        Ok(signed)
    }

    fn check<S: IntegerBridge + core::fmt::Debug>(
        v: i128,
        num: u128,
        den: u128,
        policy: LossyPolicy,
    ) {
        let min = BigInt::from(S::from_i128_saturating(i128::MIN).to_i128());
        let max = BigInt::from(S::from_i128_saturating(i128::MAX).to_i128());
        let expected = reference(v, num, den, policy, &min, &max);
        // `S::from_i128_checked` is exercised through the public kernel.
        let Some(input) = S::from_i128_checked(v).ok() else {
            return;
        };
        let got = convert_exact::<S>(input.to_i128(), num, den, policy)
            .map(|s| BigInt::from(s.to_i128()));
        assert_eq!(got, expected, "v={v} num={num} den={den} {policy:?}");
    }

    const POLICIES: [LossyPolicy; 4] = [
        LossyPolicy::Exact,
        LossyPolicy::Truncate,
        LossyPolicy::Round,
        LossyPolicy::Saturate,
    ];

    fn interesting_i128() -> Vec<i128> {
        let mut v = vec![
            0,
            1,
            -1,
            2,
            -2,
            3,
            i128::MAX,
            i128::MIN,
            i128::MAX - 1,
            i128::MIN + 1,
        ];
        for k in 1..127 {
            let p = 1i128 << k;
            v.extend([p, -p, p - 1, -(p - 1), p + 1, -(p + 1)]);
        }
        v
    }

    #[test]
    fn review_counterexample_is_exact_and_saturation_uses_the_final_result() {
        let a = (1i128 << 100) + 1;
        let (num, den) = ((1u128 << 100) + 1, (1u128 << 110) + 1);
        // Final value is about 2^90: far inside i128, so no policy may saturate.
        for policy in POLICIES {
            check::<i128>(a, num, den, policy);
        }
        let got = convert_exact::<i128>(a, num, den, LossyPolicy::Saturate).unwrap();
        assert!(got > 0 && got < i128::MAX);
        let neg = convert_exact::<i128>(-a, num, den, LossyPolicy::Saturate).unwrap();
        assert_eq!(neg, -got);
    }

    #[test]
    fn i128_extremes_are_handled_without_negation_overflow() {
        for &v in &[i128::MIN, i128::MAX] {
            for policy in POLICIES {
                check::<i128>(v, 1, 1, policy);
                check::<i128>(v, 2, 1, policy);
                check::<i128>(v, 1, 2, policy);
                check::<i128>(v, u128::MAX, u128::MAX, policy);
                check::<i128>(v, u128::MAX, 1, policy);
                check::<i128>(v, 1, u128::MAX, policy);
            }
        }
        assert_eq!(
            convert_exact::<i128>(i128::MIN, 1, 1, LossyPolicy::Exact),
            Ok(i128::MIN)
        );
        assert_eq!(
            convert_exact::<i128>(i128::MIN, 1, 2, LossyPolicy::Exact),
            Ok(i128::MIN / 2)
        );
    }

    #[test]
    fn half_integers_round_away_from_zero() {
        for (v, expect) in [(1i128, 1i128), (3, 2), (-1, -1), (-3, -2), (5, 3), (-5, -3)] {
            assert_eq!(
                convert_exact::<i128>(v, 1, 2, LossyPolicy::Round),
                Ok(expect)
            );
        }
        for (v, expect) in [(1i128, 0i128), (3, 1), (-1, 0), (-3, -1)] {
            assert_eq!(
                convert_exact::<i128>(v, 1, 2, LossyPolicy::Truncate),
                Ok(expect)
            );
            assert_eq!(
                convert_exact::<i128>(v, 1, 2, LossyPolicy::Saturate),
                Ok(expect)
            );
        }
    }

    #[test]
    fn exhaustive_adversarial_against_reference() {
        let vals = interesting_i128();
        let facts: Vec<(u128, u128)> = vec![
            (1, 1),
            (1, 2),
            (3, 2),
            (1_000, 1),
            (1, 1_000),
            (u128::MAX, u128::MAX),
            (u128::MAX, 1),
            (1, u128::MAX),
            (1u128 << 127, 3),
            (3, 1u128 << 127),
            ((1u128 << 100) + 1, (1u128 << 110) + 1),
            (10u128.pow(38), 1),
            (1, 10u128.pow(38)),
        ];
        for &v in &vals {
            for &(n, d) in &facts {
                for policy in POLICIES {
                    check::<i128>(v, n, d, policy);
                    check::<i64>(v, n, d, policy);
                    check::<i32>(v, n, d, policy);
                    check::<i8>(v, n, d, policy);
                    check::<u32>(v, n, d, policy);
                }
            }
        }
    }

    #[test]
    fn randomized_against_reference() {
        let mut rng = Rng(0xDEADBEEF);
        for _ in 0..60_000 {
            let v = rng.u128() as i128;
            let v = if rng.next() & 1 == 0 {
                v
            } else {
                v.wrapping_neg()
            };
            let n = rng.u128().max(1);
            let d = rng.u128().max(1);
            for policy in POLICIES {
                check::<i128>(v, n, d, policy);
            }
            // Narrow scalars with moderate factors exercise the saturation paths.
            let (n, d) = (
                u128::from(rng.next() >> 40) + 1,
                u128::from(rng.next() >> 50) + 1,
            );
            let w = (rng.next() as i64) as i128;
            for policy in POLICIES {
                check::<i64>(w, n, d, policy);
                check::<i32>(w, n, d, policy);
                check::<i16>(w, n, d, policy);
                check::<u32>(w, n, d, policy);
            }
        }
    }
}
