// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Public-API regression tests for conversions whose reduced relative factor
//! does not fit 128 bits.
//!
//! The decision must depend only on the final mathematical result and the
//! selected policy, never on the width of an intermediate ratio. Expected
//! values come from arbitrary-precision arithmetic (`num-bigint`, dev-only).

use num_bigint::BigInt;
use qtty_core::convert::{ConversionError, LossyPolicy};
use qtty_core::length::{Yoctometer, Yottameter};
use qtty_core::{ConversionFactor, Length, Quantity, Unit};

macro_rules! length_unit {
    ($name:ident, $factor:expr) => {
        #[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
        struct $name;
        impl Unit for $name {
            const FACTOR: ConversionFactor = $factor;
            type Dim = Length;
            type Kind = Length;
            const SYMBOL: &'static str = stringify!($name);
        }
    };
}

// Source and destination whose cross-cancelled relative factor
// `7^40 * 13^30 / (11^30 * 17^30)` (about 0.4) has a numerator and a
// denominator of about 224 and 225 bits.
length_unit!(
    WideSrc,
    ConversionFactor::exact(7i128.pow(40), 11i128.pow(30))
);
length_unit!(
    WideDst,
    ConversionFactor::exact(17i128.pow(30), 13i128.pow(30))
);

fn big_pow(base: u32, exp: u32) -> BigInt {
    BigInt::from(base).pow(exp)
}

const POLICIES: [LossyPolicy; 4] = [
    LossyPolicy::Exact,
    LossyPolicy::Truncate,
    LossyPolicy::Round,
    LossyPolicy::Saturate,
];

/// Independent specification of the integer conversion contract.
fn expected(
    v: i128,
    num: &BigInt,
    den: &BigInt,
    policy: LossyPolicy,
    min: i128,
    max: i128,
) -> Result<i128, ConversionError> {
    let negative = v < 0;
    let p = BigInt::from(v.unsigned_abs()) * num;
    let mut q = &p / den;
    let r = &p % den;
    let inexact = r != BigInt::from(0);
    if policy == LossyPolicy::Round && BigInt::from(2) * &r >= *den {
        q += 1;
    }
    let signed = if negative { -q } else { q };
    let (lo, hi) = (BigInt::from(min), BigInt::from(max));
    if signed < lo || signed > hi {
        return match policy {
            LossyPolicy::Saturate => Ok(if negative { min } else { max }),
            _ => Err(ConversionError::Overflow),
        };
    }
    if policy == LossyPolicy::Exact && inexact {
        return Err(ConversionError::PrecisionLoss);
    }
    Ok(i128::try_from(signed).unwrap())
}

fn samples(min: i128, max: i128) -> Vec<i128> {
    let mut v = vec![
        0,
        1,
        -1,
        2,
        -2,
        3,
        7,
        -7,
        1000,
        -1000,
        123_456_789,
        -123_456_789,
    ];
    v.extend([min, min + 1, max, max - 1, max / 2, min / 2]);
    v.retain(|x| (min..=max).contains(x));
    v.sort_unstable();
    v.dedup();
    v
}

macro_rules! check_pair {
    ($t:ty, $src:ty, $dst:ty, $num:expr, $den:expr) => {{
        let (min, max) = (<$t>::MIN as i128, <$t>::MAX as i128);
        for v in samples(min, max) {
            let q = Quantity::<$src, $t>::new(v as $t);
            for policy in POLICIES {
                let got = q.try_to_with::<$dst>(policy).map(|x| x.value() as i128);
                let want = expected(v, &$num, &$den, policy, min, max);
                assert_eq!(
                    got,
                    want,
                    "{} {} -> {} policy {policy:?}",
                    v,
                    stringify!($src),
                    stringify!($dst)
                );
            }
            // The default checked conversion is the exact policy.
            let got = q.try_to::<$dst>().map(|x| x.value() as i128);
            assert_eq!(got, expected(v, &$num, &$den, LossyPolicy::Exact, min, max));
        }
    }};
}

macro_rules! all_integers {
    ($src:ty, $dst:ty, $num:expr, $den:expr) => {{
        check_pair!(i8, $src, $dst, $num, $den);
        check_pair!(i16, $src, $dst, $num, $den);
        check_pair!(i32, $src, $dst, $num, $den);
        check_pair!(i64, $src, $dst, $num, $den);
        check_pair!(i128, $src, $dst, $num, $den);
        check_pair!(u32, $src, $dst, $num, $den);
    }};
}

#[test]
fn yocto_to_yotta_matches_the_exact_reference_for_every_policy_and_width() {
    // 1 ym = 1e-48 Ym.
    all_integers!(Yoctometer, Yottameter, BigInt::from(1), big_pow(10, 48));
}

#[test]
fn yotta_to_yocto_matches_the_exact_reference_for_every_policy_and_width() {
    // 1 Ym = 1e48 ym.
    all_integers!(Yottameter, Yoctometer, big_pow(10, 48), BigInt::from(1));
}

#[test]
fn wide_relative_factor_with_representable_results_matches_the_reference() {
    let num = big_pow(7, 40) * big_pow(13, 30);
    let den = big_pow(11, 30) * big_pow(17, 30);
    all_integers!(WideSrc, WideDst, num.clone(), den.clone());
    all_integers!(WideDst, WideSrc, den, num);
}

#[test]
fn truncation_of_a_tiny_result_is_zero() {
    let q = Quantity::<Yoctometer, i128>::new(1);
    assert_eq!(
        q.try_to_with::<Yottameter>(LossyPolicy::Truncate)
            .unwrap()
            .value(),
        0
    );
    assert_eq!(
        q.try_to_with::<Yottameter>(LossyPolicy::Round)
            .unwrap()
            .value(),
        0
    );
    let q = Quantity::<Yoctometer, i128>::new(-1);
    assert_eq!(
        q.try_to_with::<Yottameter>(LossyPolicy::Truncate)
            .unwrap()
            .value(),
        0
    );
}

#[test]
fn saturation_of_a_huge_result_clamps_to_the_range() {
    let q = Quantity::<Yottameter, i128>::new(1);
    assert_eq!(
        q.try_to_with::<Yoctometer>(LossyPolicy::Saturate)
            .unwrap()
            .value(),
        i128::MAX
    );
    let q = Quantity::<Yottameter, i128>::new(-1);
    assert_eq!(
        q.try_to_with::<Yoctometer>(LossyPolicy::Saturate)
            .unwrap()
            .value(),
        i128::MIN
    );
}

#[test]
fn exact_policy_reports_precision_loss_not_overflow_for_a_tiny_result() {
    let q = Quantity::<Yoctometer, i128>::new(1);
    assert_eq!(
        q.try_to::<Yottameter>().unwrap_err(),
        ConversionError::PrecisionLoss
    );
    assert_eq!(
        q.try_to_with::<Yottameter>(LossyPolicy::Exact).unwrap_err(),
        ConversionError::PrecisionLoss
    );
}

#[test]
fn genuine_final_overflow_is_still_reported() {
    let q = Quantity::<Yottameter, i128>::new(1);
    assert_eq!(
        q.try_to::<Yoctometer>().unwrap_err(),
        ConversionError::Overflow
    );
    assert_eq!(
        q.try_to_with::<Yoctometer>(LossyPolicy::Truncate)
            .unwrap_err(),
        ConversionError::Overflow
    );
}

#[test]
fn zero_converts_exactly_across_wide_factors() {
    for p in POLICIES {
        let z = Quantity::<Yottameter, i64>::new(0);
        assert_eq!(z.try_to_with::<Yoctometer>(p).unwrap().value(), 0);
        let z = Quantity::<WideSrc, u32>::new(0);
        assert_eq!(z.try_to_with::<WideDst>(p).unwrap().value(), 0);
    }
}

#[cfg(feature = "scalar-rational")]
mod rational {
    use super::*;
    use num_rational::{Rational32, Rational64};

    // For a rational scalar every component is below 2^64, and cancellation
    // against the source operand can remove at most that many bits. A reduced
    // relative numerator or denominator of 129 bits or more therefore always
    // leaves a component outside the scalar: `Overflow` is the exact verdict
    // for every nonzero value, and zero converts to zero.
    #[test]
    fn nonzero_values_across_wide_factors_overflow_and_zero_is_exact() {
        let tiny = Quantity::<Yoctometer, Rational64>::new(Rational64::new(1, 3));
        assert_eq!(
            tiny.try_to::<Yottameter>().unwrap_err(),
            ConversionError::Overflow
        );
        let huge = Quantity::<Yottameter, Rational64>::new(Rational64::new(1, 3));
        assert_eq!(
            huge.try_to::<Yoctometer>().unwrap_err(),
            ConversionError::Overflow
        );
        let neg = Quantity::<Yottameter, Rational32>::new(Rational32::new(-5, 7));
        assert_eq!(
            neg.try_to::<Yoctometer>().unwrap_err(),
            ConversionError::Overflow
        );

        let zero = Quantity::<Yottameter, Rational64>::new(Rational64::new(0, 1));
        assert_eq!(
            zero.try_to::<Yoctometer>().unwrap().value(),
            Rational64::new(0, 1)
        );
        let w = Quantity::<WideSrc, Rational32>::new(Rational32::new(1, 2));
        assert_eq!(
            w.try_to::<WideDst>().unwrap_err(),
            ConversionError::Overflow
        );
    }

    #[test]
    fn policies_other_than_exact_remain_unsupported_for_rationals() {
        let q = Quantity::<Yottameter, Rational64>::new(Rational64::new(1, 1));
        assert_eq!(
            q.try_to_with::<Yoctometer>(LossyPolicy::Truncate)
                .unwrap_err(),
            ConversionError::UnsupportedPolicy
        );
    }
}
