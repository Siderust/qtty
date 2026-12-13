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
}
