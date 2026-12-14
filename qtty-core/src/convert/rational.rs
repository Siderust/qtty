// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Exact rational conversion kernel.
//!
//! The product `(vn/vd) * (num/den)` is evaluated in 128-bit unsigned
//! arithmetic after **cross-cancellation** (`gcd(|vn|, den)` and `gcd(num, vd)`),
//! so the result is exact whenever the reduced numerator and denominator fit the
//! scalar's integer type. Narrowing to the scalar's integer type happens only
//! on the final reduced result.

use super::factor::RelFactor;
use super::wide::{cancel_across, gcd};
use super::{ConversionError, LossyPolicy, Op, Plan};
use crate::unit::Unit;
use core::any::TypeId;
use num_rational::{Rational32, Rational64};

/// Crate-private view of a rational scalar as an `i128` pair.
pub(crate) trait RationalBridge: Copy {
    /// `(numerator, denominator)` with `denominator > 0`.
    fn parts(self) -> (i128, i128);
    /// Build from a reduced pair; `Overflow` if a component does not fit.
    fn from_reduced(negative: bool, num: u128, den: u128) -> Result<Self, ConversionError>;
    fn zero() -> Self;
}

macro_rules! impl_rational_bridge {
    ($r:ty, $i:ty) => {
        impl RationalBridge for $r {
            #[inline]
            fn parts(self) -> (i128, i128) {
                (i128::from(*self.numer()), i128::from(*self.denom()))
            }
            #[inline]
            fn from_reduced(negative: bool, num: u128, den: u128) -> Result<Self, ConversionError> {
                let d = <$i>::try_from(den).map_err(|_| ConversionError::Overflow)?;
                let n = if negative {
                    // Allows the signed minimum, e.g. `-2^63`.
                    let wide = -(i128::try_from(num).map_err(|_| ConversionError::Overflow)?);
                    <$i>::try_from(wide).map_err(|_| ConversionError::Overflow)?
                } else {
                    <$i>::try_from(num).map_err(|_| ConversionError::Overflow)?
                };
                Ok(<$r>::new_raw(n, d))
            }
            #[inline]
            fn zero() -> Self {
                <$r>::new_raw(0, 1)
            }
        }
    };
}

impl_rational_bridge!(Rational32, i32);
impl_rational_bridge!(Rational64, i64);

/// Convert a rational from unit `U` to unit `T`.
///
/// Only [`LossyPolicy::Exact`] applies: a rational result is exact by
/// construction, so there is nothing for a rounding policy to decide.
pub(crate) fn convert_rational<U: Unit, T: Unit, R: RationalBridge>(
    value: R,
    policy: LossyPolicy,
) -> Result<R, ConversionError> {
    let rel = Plan::<U, T>::REL_FACTOR;
    if matches!(rel, RelFactor::Invalid) {
        return Err(ConversionError::InvalidFactor);
    }
    if policy != LossyPolicy::Exact {
        return Err(ConversionError::UnsupportedPolicy);
    }
    if TypeId::of::<U>() == TypeId::of::<T>() {
        return Ok(value);
    }
    match rel {
        RelFactor::Invalid => Err(ConversionError::InvalidFactor),
        RelFactor::Approximate => Err(ConversionError::PrecisionLoss),
        RelFactor::TooWide { num, den } => scale_too_wide(value, num, den),
        RelFactor::Exact { num, den } => scale_exact(value, num, den),
    }
}

/// Exact `value * (n0 * n1) / (d0 * d1)` for relative scales wider than 128 bits.
///
/// All numerator factors are cancelled against all denominator factors, which
/// leaves the product fraction in lowest terms. If a reduced component then
/// exceeds 128 bits it also exceeds every supported rational width, so
/// `Overflow` is the exact final-result verdict, not an algorithm limit.
fn scale_too_wide<R: RationalBridge>(
    value: R,
    num: (u128, u128),
    den: (u128, u128),
) -> Result<R, ConversionError> {
    let (vn, vd) = value.parts();
    if vn == 0 {
        return Ok(R::zero());
    }
    let negative = vn < 0;
    let mut n = [vn.unsigned_abs(), num.0, num.1];
    let mut d = [vd.unsigned_abs(), den.0, den.1];
    cancel_across(&mut n, &mut d);
    // Inputs built with `new_raw` need not be reduced; the cancellation above
    // also reduces `vn/vd`, so the result is canonical.
    let n = n[0].checked_mul(n[1]).and_then(|x| x.checked_mul(n[2]));
    let d = d[0].checked_mul(d[1]).and_then(|x| x.checked_mul(d[2]));
    match (n, d) {
        (Some(n), Some(d)) => R::from_reduced(negative, n, d),
        _ => Err(ConversionError::Overflow),
    }
}

/// Exact `value * num / den` with cross-cancellation before narrowing.
pub(crate) fn scale_exact<R: RationalBridge>(
    value: R,
    num: u128,
    den: u128,
) -> Result<R, ConversionError> {
    let (vn, vd) = value.parts();
    if vn == 0 {
        return Ok(R::zero());
    }
    let negative = vn < 0;
    let a = vn.unsigned_abs();
    let b = vd.unsigned_abs();

    // (a/b) * (num/den): cancel across before multiplying.
    let g1 = gcd(a, den);
    let g2 = gcd(num, b);
    let (a, den) = (a / g1, den / g1);
    let (num, b) = (num / g2, b / g2);

    let n = a.checked_mul(num).ok_or(ConversionError::Overflow)?;
    let d = b.checked_mul(den).ok_or(ConversionError::Overflow)?;
    // Canonicalise (inputs built with `new_raw` need not be reduced).
    let g = gcd(n, d);
    R::from_reduced(negative, n / g, d / g)
}

/// Checked same-unit rational addition: final-result overflow only.
///
/// Computes `a + b` with cross-cancellation and wide intermediates so that a
/// representable reduced result is never rejected because an intermediate
/// product overflowed (e.g. `MAX/2 + MAX/2 == MAX`).
#[inline]
pub(crate) fn checked_add_rational<R: RationalBridge>(a: R, b: R) -> Option<R> {
    checked_addsub_rational(a, b, false)
}

/// Checked same-unit rational subtraction: final-result overflow only.
#[inline]
pub(crate) fn checked_sub_rational<R: RationalBridge>(a: R, b: R) -> Option<R> {
    checked_addsub_rational(a, b, true)
}

/// Checked rational negation: final-result overflow only.
///
/// Handles `iN::MIN` numerators by reducing `|n|/d` before narrowing, so
/// values such as `MIN/2` negate successfully to a representable positive
/// rational while `MIN/1` still overflows.
#[inline]
pub(crate) fn checked_neg_rational<R: RationalBridge>(a: R) -> Option<R> {
    let (n, d) = a.parts();
    if n == 0 {
        return Some(R::zero());
    }
    // Negation flips the sign; reduce before narrowing.
    canonicalize_parts::<R>(-n, d)
}

/// `a ± b` for rationals with denominators already positive (`Ratio` invariant).
///
/// Algorithm (`g = gcd(b, d)`, `b₁ = b/g`, `d₁ = d/g`):
///
/// ```text
/// a/b ± c/d = (a·d₁ ± c·b₁) / (b₁·d)
/// ```
///
/// Each product `|a|·d₁` and `|c|·b₁` fits in `u128` for the supported
/// `Rational32` / `Rational64` widths. Their signed sum is formed in 256 bits,
/// reduced against the denominator, then narrowed with [`RationalBridge::from_reduced`].
fn checked_addsub_rational<R: RationalBridge>(a: R, b: R, subtract: bool) -> Option<R> {
    let (an, ad) = a.parts();
    let (bn0, bd) = b.parts();
    // `|bn0| ≤ 2^63` for Rational64, so negation always fits in `i128`.
    let bn = if subtract { -bn0 } else { bn0 };

    if an == 0 && bn == 0 {
        return Some(R::zero());
    }
    if bn == 0 {
        return canonicalize_parts::<R>(an, ad);
    }
    if an == 0 {
        return canonicalize_parts::<R>(bn, bd);
    }

    let (ad_u, bd_u) = (ad as u128, bd as u128);
    let g = gcd(ad_u, bd_u);
    let ad1 = ad_u / g;
    let bd1 = bd_u / g;

    let (s1, m1) = mul_signed_abs(an, bd1)?;
    let (s2, m2) = mul_signed_abs(bn, ad1)?;
    let (neg, n_hi, n_lo) = add_signed_mags(s1, m1, s2, m2);
    let den = ad1.checked_mul(bd_u)?;

    reduce_wide_rational::<R>(neg, n_hi, n_lo, den)
}

#[inline]
fn canonicalize_parts<R: RationalBridge>(n: i128, d: i128) -> Option<R> {
    if n == 0 {
        return Some(R::zero());
    }
    // `-n` for `n = i64::MIN as i128` is `2^63`, which fits in `i128`.
    let neg = n < 0;
    let mut num = n.unsigned_abs();
    let mut den = d.unsigned_abs();
    let g = gcd(num, den);
    num /= g;
    den /= g;
    R::from_reduced(neg, num, den).ok()
}

/// `|n| * k` as `(negative, magnitude)`, or `None` if the product exceeds `u128`.
#[inline]
fn mul_signed_abs(n: i128, k: u128) -> Option<(bool, u128)> {
    let mag = n.unsigned_abs().checked_mul(k)?;
    Some((n < 0, mag))
}

/// Signed sum of two `(sign, u128)` magnitudes into a 256-bit `(neg, hi, lo)`.
#[inline]
fn add_signed_mags(s1: bool, m1: u128, s2: bool, m2: u128) -> (bool, u128, u128) {
    if s1 == s2 {
        let (sum, carry) = m1.overflowing_add(m2);
        (s1, u128::from(carry), sum)
    } else if m1 > m2 {
        (s1, 0, m1 - m2)
    } else if m2 > m1 {
        (s2, 0, m2 - m1)
    } else {
        (false, 0, 0)
    }
}

/// Remainder of the 256-bit value `hi·2^128 + lo` modulo `d` (`d > 0`).
#[inline]
fn rem_wide_u128(hi: u128, lo: u128, d: u128) -> u128 {
    debug_assert!(d != 0);
    let hi_mod = hi % d;
    // `div_wide` requires `hi < d`; `hi_mod` satisfies that.
    match super::wide::div_wide(hi_mod, lo, d) {
        Some((_, r)) => r,
        None => 0, // unreachable when `hi_mod < d`
    }
}

/// Reduce `(±(hi:lo))/den` and narrow to `R`.
///
/// Supported `Rational32` / `Rational64` add/sub produce `|num| < 2^128` (the
/// high limb is at most `1`). When `hi == 1` and `g == 1`, the unreduced
/// numerator does not fit in 128 bits and the final result cannot fit the
/// scalar either, so this returns `None`.
fn reduce_wide_rational<R: RationalBridge>(
    negative: bool,
    hi: u128,
    lo: u128,
    den: u128,
) -> Option<R> {
    if hi == 0 && lo == 0 {
        return Some(R::zero());
    }
    debug_assert!(den != 0);
    let g = gcd(rem_wide_u128(hi, lo, den), den);
    let n_lo = if g == 1 {
        if hi != 0 {
            return None;
        }
        lo
    } else if hi == 0 {
        lo / g
    } else {
        // `g ≥ 2` and `hi ≤ 1` ⇒ quotient fits in `u128`; `div_wide` needs `hi < g`.
        let (q, r) = super::wide::div_wide(hi, lo, g)?;
        debug_assert!(r == 0);
        q
    };
    R::from_reduced(negative, n_lo, den / g).ok()
}

/// Exact `(a ∘ b) * rel` for rational operands, `rel = F / T`.
///
/// Every numerator and denominator factor (the two operands and the relative
/// scale) is cancelled against the others before multiplying, so the result is
/// exact whenever its reduced components fit the scalar, and `Overflow` is the
/// verdict on the final result. Only [`LossyPolicy::Exact`] applies.
pub(crate) fn scaled_rational<F: Unit, T: Unit, R: RationalBridge>(
    op: Op,
    a: R,
    b: R,
    policy: LossyPolicy,
) -> Result<R, ConversionError> {
    let rel = Plan::<F, T>::REL_FACTOR;
    if matches!(rel, RelFactor::Invalid) {
        return Err(ConversionError::InvalidFactor);
    }
    if policy != LossyPolicy::Exact {
        return Err(ConversionError::UnsupportedPolicy);
    }
    let (rn, rd) = match rel {
        RelFactor::Invalid => return Err(ConversionError::InvalidFactor),
        RelFactor::Approximate => return Err(ConversionError::PrecisionLoss),
        RelFactor::Exact { num, den } => ((num, 1), (den, 1)),
        RelFactor::TooWide { num, den } => (num, den),
    };
    let ((an, ad), (bn, bd)) = (a.parts(), b.parts());
    if op == Op::Div && bn == 0 {
        return Err(ConversionError::DivisionByZero);
    }
    if an == 0 {
        return Ok(R::zero());
    }
    let negative = (an < 0) != (bn < 0);
    let (mut n, mut d) = match op {
        Op::Mul => (
            [an.unsigned_abs(), bn.unsigned_abs(), rn.0, rn.1],
            [ad.unsigned_abs(), bd.unsigned_abs(), rd.0, rd.1],
        ),
        Op::Div => (
            [an.unsigned_abs(), bd.unsigned_abs(), rn.0, rn.1],
            [ad.unsigned_abs(), bn.unsigned_abs(), rd.0, rd.1],
        ),
    };
    if bn == 0 {
        // Zero product: only reachable for `Mul`.
        return Ok(R::zero());
    }
    cancel_across(&mut n, &mut d);
    let num = n.iter().try_fold(1u128, |acc, &x| acc.checked_mul(x));
    let den = d.iter().try_fold(1u128, |acc, &x| acc.checked_mul(x));
    match (num, den) {
        (Some(n), Some(d)) => R::from_reduced(negative, n, d),
        _ => Err(ConversionError::Overflow),
    }
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use crate::convert::test_support::Rng;
    use num_bigint::{BigInt, BigUint, Sign};

    fn big_gcd(mut a: BigUint, mut b: BigUint) -> BigUint {
        let zero = BigUint::from(0u8);
        while b != zero {
            let t = &a % &b;
            a = b;
            b = t;
        }
        a
    }

    /// Reference: reduce `(vn * num) / (vd * den)` in arbitrary precision and
    /// range-check the reduced components.
    fn reference(
        vn: i128,
        vd: i128,
        num: u128,
        den: u128,
        min_n: i128,
        max_n: i128,
        max_d: i128,
    ) -> Result<(BigInt, BigInt), ConversionError> {
        if vn == 0 {
            return Ok((BigInt::from(0), BigInt::from(1)));
        }
        let n = BigUint::from(vn.unsigned_abs()) * BigUint::from(num);
        let d = BigUint::from(vd.unsigned_abs()) * BigUint::from(den);
        let g = big_gcd(n.clone(), d.clone());
        let (n, d) = (n / &g, d / &g);
        let n = BigInt::from_biguint(if vn < 0 { Sign::Minus } else { Sign::Plus }, n);
        let d = BigInt::from(d);
        if n < BigInt::from(min_n) || n > BigInt::from(max_n) || d > BigInt::from(max_d) {
            return Err(ConversionError::Overflow);
        }
        Ok((n, d))
    }

    fn check<R: RationalBridge + core::fmt::Debug>(
        vn: i128,
        vd: i128,
        num: u128,
        den: u128,
        lim: (i128, i128, i128),
    ) {
        let value = R::from_reduced(vn < 0, vn.unsigned_abs(), vd as u128);
        let Ok(value) = value else { return };
        let got = scale_exact(value, num, den).map(|r| {
            let (n, d) = r.parts();
            (BigInt::from(n), BigInt::from(d))
        });
        let expected = reference(vn, vd, num, den, lim.0, lim.1, lim.2);
        assert_eq!(got, expected, "{vn}/{vd} * {num}/{den}");
    }

    const L32: (i128, i128, i128) = (i32::MIN as i128, i32::MAX as i128, i32::MAX as i128);
    const L64: (i128, i128, i128) = (i64::MIN as i128, i64::MAX as i128, i64::MAX as i128);

    #[test]
    fn review_regression_one_billionth_tm_to_1000_m() {
        // Rational32 1/1_000_000_000 Tm  ->  1000 m  (factor 10^12): needs
        // cancellation before narrowing.
        let v = Rational32::new_raw(1, 1_000_000_000);
        let out = scale_exact(v, 1_000_000_000_000, 1).unwrap();
        assert_eq!((*out.numer(), *out.denom()), (1000, 1));
        let v = Rational64::new_raw(1, 1_000_000_000);
        let out = scale_exact(v, 1_000_000_000_000, 1).unwrap();
        assert_eq!((*out.numer(), *out.denom()), (1000, 1));
    }

    #[test]
    fn signed_minima_are_supported() {
        let v = Rational32::new_raw(i32::MIN, 1);
        assert_eq!(scale_exact(v, 1, 1).unwrap(), v);
        let v = Rational64::new_raw(i64::MIN, 1);
        assert_eq!(scale_exact(v, 1, 1).unwrap(), v);
        // -2^31 / 2^31 -> -1
        let v = Rational32::new_raw(i32::MIN, 1);
        let out = scale_exact(v, 1, 1u128 << 31).unwrap();
        assert_eq!((*out.numer(), *out.denom()), (-1, 1));
        // Magnitude overflow of the negative minimum's negation must not occur.
        let v = Rational64::new_raw(i64::MIN, 3);
        let out = scale_exact(v, 3, 1).unwrap();
        assert_eq!(*out.numer(), i64::MIN);
        // Beyond the minimum overflows.
        let v = Rational32::new_raw(i32::MIN, 1);
        assert_eq!(scale_exact(v, 2, 1), Err(ConversionError::Overflow));
    }

    #[test]
    fn cross_cancellation_between_value_and_factor() {
        // (6/35) * (7/12) = 1/10
        let v = Rational32::new_raw(6, 35);
        let out = scale_exact(v, 7, 12).unwrap();
        assert_eq!((*out.numer(), *out.denom()), (1, 10));
        // (i32::MAX / 7) * (7 / i32::MAX) = 1
        let v = Rational32::new_raw(i32::MAX, 7);
        let out = scale_exact(v, 7, i32::MAX as u128).unwrap();
        assert_eq!((*out.numer(), *out.denom()), (1, 1));
    }

    #[test]
    fn unreduced_inputs_are_canonicalised() {
        let v = Rational32::new_raw(4, 8);
        let out = scale_exact(v, 1, 1).unwrap();
        assert_eq!((*out.numer(), *out.denom()), (1, 2));
    }

    #[test]
    fn exhaustive_adversarial_against_reference() {
        let comps: Vec<i128> = vec![
            0,
            1,
            -1,
            2,
            -2,
            3,
            7,
            1000,
            -1000,
            i32::MAX as i128,
            i32::MIN as i128,
            i32::MAX as i128 - 1,
            1 << 31,
            i64::MAX as i128,
            i64::MIN as i128,
            i64::MAX as i128 - 1,
            1_000_000_007,
        ];
        let dens: Vec<i128> = comps.iter().copied().filter(|&c| c > 0).collect();
        let facts: Vec<(u128, u128)> = vec![
            (1, 1),
            (1000, 1),
            (1, 1000),
            (1_000_000_000_000, 1),
            (1, 1_000_000_000_000),
            (u128::from(u32::MAX), 3),
            (3, u128::from(u32::MAX)),
            (1u128 << 64, 1),
            (1, 1u128 << 64),
            (10u128.pow(24), 1),
            (1, 10u128.pow(24)),
            (u128::MAX / 3, 7),
        ];
        for &vn in &comps {
            for &vd in &dens {
                for &(n, d) in &facts {
                    check::<Rational32>(vn, vd, n, d, L32);
                    check::<Rational64>(vn, vd, n, d, L64);
                }
            }
        }
    }

    #[test]
    fn randomized_against_reference() {
        let mut rng = Rng(0xABCDEF);
        for _ in 0..40_000 {
            let vn = (rng.next() as i64) as i128;
            let vd = ((rng.next() >> 1) as i64).max(1) as i128;
            let num = u128::from(rng.next() >> (rng.next() % 64)).max(1);
            let den = u128::from(rng.next() >> (rng.next() % 64)).max(1);
            check::<Rational64>(vn, vd, num, den, L64);
            let (vn32, vd32) = (i128::from(vn as i32), i128::from(vd as i32).max(1));
            check::<Rational32>(vn32, vd32, num, den, L32);
        }
    }

    fn add_reference(
        an: i128,
        ad: i128,
        bn: i128,
        bd: i128,
        lim: (i128, i128, i128),
    ) -> Result<(BigInt, BigInt), ConversionError> {
        // (an/ad) + (bn/bd) in BigInt, then range-check reduced components.
        let num = BigInt::from(an) * BigInt::from(bd) + BigInt::from(bn) * BigInt::from(ad);
        let den = BigInt::from(ad) * BigInt::from(bd);
        if num == BigInt::from(0) {
            return Ok((BigInt::from(0), BigInt::from(1)));
        }
        let g = big_gcd(
            num.to_biguint()
                .unwrap_or_else(|| (-&num).to_biguint().unwrap()),
            den.to_biguint().unwrap(),
        );
        let n = &num / BigInt::from(g.clone());
        let d = &den / BigInt::from(g);
        if n < BigInt::from(lim.0) || n > BigInt::from(lim.1) || d > BigInt::from(lim.2) {
            return Err(ConversionError::Overflow);
        }
        Ok((n, d))
    }

    #[test]
    fn checked_add_intermediate_overflow_with_representable_result() {
        let a = Rational64::new(i64::MAX, 2);
        let out = checked_add_rational(a, a).unwrap();
        assert_eq!(out, Rational64::from_integer(i64::MAX));

        let a = Rational32::new(i32::MAX, 2);
        let out = checked_add_rational(a, a).unwrap();
        assert_eq!(out, Rational32::from_integer(i32::MAX));
    }

    #[test]
    fn checked_neg_min_over_two_is_representable() {
        let a = Rational64::new_raw(i64::MIN, 2);
        let out = checked_neg_rational(a).unwrap();
        assert_eq!(out, Rational64::new(1i64 << 62, 1));
        assert!(checked_neg_rational(Rational64::from_integer(i64::MIN)).is_none());

        let a = Rational32::new_raw(i32::MIN, 2);
        let out = checked_neg_rational(a).unwrap();
        assert_eq!(out, Rational32::new(1i32 << 30, 1));
    }

    #[test]
    fn checked_addsub_matches_bigint_reference() {
        let dens = [1i128, 2, 3, 7, 64, i32::MAX as i128, (1i128 << 31)];
        let nums = [
            0i128,
            1,
            -1,
            2,
            -2,
            1000,
            -1000,
            i32::MAX as i128,
            i32::MIN as i128,
            i64::MAX as i128,
            i64::MIN as i128,
            i64::MAX as i128 / 2,
            i64::MIN as i128 / 2,
        ];
        for &an in &nums {
            for &ad in &dens {
                for &bn in &nums {
                    for &bd in &dens {
                        let Ok(a) = Rational64::from_reduced(an < 0, an.unsigned_abs(), ad as u128)
                        else {
                            continue;
                        };
                        let Ok(b) = Rational64::from_reduced(bn < 0, bn.unsigned_abs(), bd as u128)
                        else {
                            continue;
                        };
                        let got = checked_add_rational(a, b).map(|r| {
                            let (n, d) = r.parts();
                            (BigInt::from(n), BigInt::from(d))
                        });
                        let expected = add_reference(an, ad, bn, bd, L64).ok();
                        assert_eq!(got, expected, "{an}/{ad} + {bn}/{bd}");

                        let got = checked_sub_rational(a, b).map(|r| {
                            let (n, d) = r.parts();
                            (BigInt::from(n), BigInt::from(d))
                        });
                        let expected = add_reference(an, ad, -bn, bd, L64).ok();
                        assert_eq!(got, expected, "{an}/{ad} - {bn}/{bd}");
                    }
                }
            }
        }
    }
}
