// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Public-pipeline regression tests for the numerical conversion architecture.
//!
//! Every test goes through the public `Quantity` API (`to`, `try_to`,
//! `try_to_with`, `scale_by`, `cast`, `try_cast`, `to_const`, `From`,
//! cross-unit comparison, structural units) with custom units so that the
//! factors are under the test's control. Expected values come from independent
//! arithmetic (decimal identities, arbitrary-precision references), not from
//! the implementation under test.

#![cfg(feature = "std")]

use num_bigint::BigInt;
use qtty_core::convert::{ConversionError, LossyPolicy};
use qtty_core::length::{Kilometer, Kilometers, Meter, Meters, Millimeter, Yoctometer, Yottameter};
use qtty_core::time::{Hour, Second};
use qtty_core::units::dimensionless::{Ratio, Ratios};
use qtty_core::{ConversionFactor, Length, Per, Prod, Quantity, QuantityKind, Unit, UnitRatio};

// ─────────────────────────────────────────────────────────────────────────────
// Custom units
// ─────────────────────────────────────────────────────────────────────────────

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

macro_rules! scalar_unit {
    ($name:ident, $factor:expr) => {
        #[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
        struct $name;
        impl Unit for $name {
            const FACTOR: ConversionFactor = $factor;
            type Dim = qtty_core::Dimensionless;
            type Kind = $name;
            const SYMBOL: &'static str = stringify!($name);
        }
        impl QuantityKind for $name {}
    };
}

length_unit!(Huge, ConversionFactor::approximate(1e300));
length_unit!(Tiny, ConversionFactor::approximate(1e-300));
length_unit!(Zero, ConversionFactor::approximate(0.0));
length_unit!(Negative, ConversionFactor::approximate(-1.0));
length_unit!(NotANumber, ConversionFactor::approximate(f64::NAN));
length_unit!(Infinite, ConversionFactor::approximate(f64::INFINITY));
length_unit!(ZeroExact, ConversionFactor::exact(0, 1));
length_unit!(ZeroDenominator, ConversionFactor::exact(1, 0));
length_unit!(NegativeExact, ConversionFactor::exact(-3, 2));
length_unit!(Half, ConversionFactor::approximate(0.5));
length_unit!(Large128, ConversionFactor::exact((1 << 100) + 1, 1));
length_unit!(Larger128, ConversionFactor::exact((1 << 110) + 1, 1));
length_unit!(ThreeHalves, ConversionFactor::exact(3, 2));
length_unit!(ByteSized, ConversionFactor::exact(i128::MAX, 1));

scalar_unit!(Tiny200, ConversionFactor::approximate(1e-200));
scalar_unit!(Huge200, ConversionFactor::approximate(1e200));
scalar_unit!(Percent, ConversionFactor::exact(1, 100));

fn ulp_distance(a: f64, b: f64) -> u64 {
    assert!(a.is_finite() && b.is_finite());
    let key = |x: f64| {
        let bits = x.to_bits() as i64;
        if bits < 0 {
            i64::MIN - bits
        } else {
            bits
        }
    };
    key(a).abs_diff(key(b))
}

// ─────────────────────────────────────────────────────────────────────────────
// §4  Source and destination factors are not combined prematurely
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn extreme_custom_units_keep_a_representable_result_in_to() {
    // 1e300 Tiny = 1e300 * 1e-300 = 1 canonical; 1 canonical = 1e-300 Huge.
    let v = Quantity::<Tiny>::new(1e300).to::<Huge>().value();
    assert!(ulp_distance(v, 1e-300) <= 2, "{v:e}");
    // 1e-300 Huge = 1 canonical = 1e300 Tiny.
    let v = Quantity::<Huge>::new(1e-300).to::<Tiny>().value();
    assert!(ulp_distance(v, 1e300) <= 2, "{v:e}");
}

#[test]
fn extreme_custom_units_keep_a_representable_result_in_try_to() {
    let v = Quantity::<Tiny>::new(1e300)
        .try_to::<Huge>()
        .unwrap()
        .value();
    assert!(ulp_distance(v, 1e-300) <= 2, "{v:e}");
    let v = Quantity::<Huge>::new(1e-300)
        .try_to::<Tiny>()
        .unwrap()
        .value();
    assert!(ulp_distance(v, 1e300) <= 2, "{v:e}");
}

#[test]
fn extreme_custom_units_report_genuine_overflow_and_underflow() {
    // 1e10 Huge = 1e310 canonical: not representable.
    assert!(Quantity::<Huge>::new(1e10)
        .to::<Tiny>()
        .value()
        .is_infinite());
    assert_eq!(
        Quantity::<Huge>::new(1e10).try_to::<Tiny>().unwrap_err(),
        ConversionError::Overflow
    );
    assert_eq!(
        Quantity::<Tiny>::new(1e-10).try_to::<Huge>().unwrap_err(),
        ConversionError::Underflow
    );
}

#[test]
fn extreme_custom_units_work_in_f32_and_through_cross_unit_comparison() {
    assert_eq!(
        Quantity::<Huge, f32>::new(1.0)
            .try_to::<Tiny>()
            .unwrap_err(),
        ConversionError::Overflow
    );
    let a = Quantity::<Huge>::new(1.0);
    let b = Quantity::<Tiny>::new(f64::MAX);
    assert!(a.cmp_unit(&b).is_some());
    assert!(a.eq_unit(&a));
}

// ─────────────────────────────────────────────────────────────────────────────
// §5  Floating point does not depend on 128-bit integer limits
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn yottameter_to_yoctometer_is_ten_to_the_48th() {
    let q = Quantity::<Yottameter>::new(1.0);
    let to = q.to::<Yoctometer>().value();
    let try_to = q.try_to::<Yoctometer>().unwrap().value();
    assert!(ulp_distance(to, 1e48) <= 2, "{to:e}");
    assert_eq!(to.to_bits(), try_to.to_bits());
    let back = Quantity::<Yoctometer>::new(1.0).to::<Yottameter>().value();
    assert!(ulp_distance(back, 1e-48) <= 2, "{back:e}");
}

#[test]
fn yottameter_to_yoctometer_overflows_f32_only_when_the_result_does() {
    assert_eq!(
        Quantity::<Yottameter, f32>::new(1.0)
            .try_to::<Yoctometer>()
            .unwrap_err(),
        ConversionError::Overflow
    );
    assert!(Quantity::<Yottameter, f32>::new(1e-20)
        .try_to::<Yoctometer>()
        .is_ok());
}

#[test]
fn composite_units_beyond_128_bits_still_convert_in_floating_point() {
    type SqYm = Prod<Yottameter, Yottameter>;
    type SqYoctom = Prod<Yoctometer, Yoctometer>;
    // 10^24 * 10^24 = 10^48 > i128::MAX: the factor degrades to approximate.
    assert!(!<SqYm as Unit>::FACTOR.is_exact());
    let v = Quantity::<SqYm>::new(1.0).to::<SqYoctom>().value();
    assert!(ulp_distance(v, 1e96) <= 4, "{v:e}");
    // And it can no longer satisfy an exact integer conversion.
    assert_eq!(
        Quantity::<SqYm, i64>::new(1)
            .try_to::<SqYoctom>()
            .unwrap_err(),
        ConversionError::PrecisionLoss
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// §6  Bounded integer multiply-divide
// ─────────────────────────────────────────────────────────────────────────────

fn reference_trunc(v: i128, num: i128, den: i128) -> (BigInt, BigInt) {
    let p = BigInt::from(v) * BigInt::from(num);
    let d = BigInt::from(den);
    (&p / &d, &p % &d)
}

#[test]
fn review_counterexample_through_the_public_api() {
    let a = (1i128 << 100) + 1;
    let (num, den) = ((1i128 << 100) + 1, (1i128 << 110) + 1);
    let q = Quantity::<Large128, i128>::new(a);
    let (expected, remainder) = reference_trunc(a, num, den);
    assert!(remainder != BigInt::from(0));
    let expected: i128 = i128::try_from(expected).unwrap();
    assert!(expected > 0 && expected < i128::MAX);

    for policy in [LossyPolicy::Truncate, LossyPolicy::Saturate] {
        assert_eq!(
            q.try_to_with::<Larger128>(policy).unwrap().value(),
            expected,
            "{policy:?}"
        );
    }
    assert_eq!(
        q.try_to::<Larger128>().unwrap_err(),
        ConversionError::PrecisionLoss
    );
    // Round half away from zero: the fractional part decides.
    let rounded = q
        .try_to_with::<Larger128>(LossyPolicy::Round)
        .unwrap()
        .value();
    let two_r_ge_den = BigInt::from(2) * &remainder >= BigInt::from(den);
    assert_eq!(rounded, expected + i128::from(two_r_ge_den));
    // Negative values mirror positive ones.
    let neg = Quantity::<Large128, i128>::new(-a);
    assert_eq!(
        neg.try_to_with::<Larger128>(LossyPolicy::Truncate)
            .unwrap()
            .value(),
        -expected
    );
}

#[test]
fn saturation_is_derived_from_the_final_result_only() {
    // i128::MAX * 3/2 does overflow: saturate to the bound.
    let q = Quantity::<ThreeHalves, i128>::new(i128::MAX);
    assert_eq!(
        q.try_to_with::<Meter>(LossyPolicy::Saturate)
            .unwrap()
            .value(),
        i128::MAX
    );
    let q = Quantity::<ThreeHalves, i128>::new(i128::MIN);
    assert_eq!(
        q.try_to_with::<Meter>(LossyPolicy::Saturate)
            .unwrap()
            .value(),
        i128::MIN
    );
    // i128::MAX * (i128::MAX / i128::MAX) fits: the huge product is irrelevant.
    let q = Quantity::<ByteSized, i128>::new(i128::MAX);
    assert_eq!(
        q.try_to_with::<ByteSized>(LossyPolicy::Saturate)
            .unwrap()
            .value(),
        i128::MAX
    );
    // Converting out of the huge unit: product 2^127 * (2^127-1) / 1 overflows.
    assert_eq!(
        q.try_to_with::<Meter>(LossyPolicy::Truncate).unwrap_err(),
        ConversionError::Overflow
    );
}

#[test]
fn i128_extremes_round_trip_through_unit_conversion() {
    let q = Quantity::<Kilometer, i128>::new(i128::MIN / 1000);
    assert_eq!(
        q.try_to::<Meter>().unwrap().value(),
        i128::MIN / 1000 * 1000
    );
    let q = Quantity::<Meter, i128>::new(i128::MIN);
    assert_eq!(q.try_to::<Meter>().unwrap().value(), i128::MIN);
    assert_eq!(
        q.try_to_with::<Kilometer>(LossyPolicy::Truncate)
            .unwrap()
            .value(),
        i128::MIN / 1000
    );
    let q = Quantity::<Meter, i128>::new(i128::MAX);
    assert_eq!(
        q.try_to_with::<Kilometer>(LossyPolicy::Round)
            .unwrap()
            .value(),
        i128::MAX / 1000 + i128::from(i128::MAX % 1000 >= 500)
    );
}

#[test]
fn narrow_scalars_saturate_to_their_own_bounds() {
    let q = Quantity::<Kilometer, i8>::new(i8::MAX);
    assert_eq!(
        q.try_to_with::<Meter>(LossyPolicy::Saturate)
            .unwrap()
            .value(),
        i8::MAX
    );
    let q = Quantity::<Kilometer, i8>::new(i8::MIN);
    assert_eq!(
        q.try_to_with::<Meter>(LossyPolicy::Saturate)
            .unwrap()
            .value(),
        i8::MIN
    );
    assert_eq!(q.try_to::<Meter>().unwrap_err(), ConversionError::Overflow);
    let q = Quantity::<Meter, u32>::new(u32::MAX);
    assert_eq!(
        q.try_to_with::<Kilometer>(LossyPolicy::Round)
            .unwrap()
            .value(),
        4_294_967
    );
}

#[test]
fn half_integers_round_away_from_zero_in_both_directions() {
    for (v, expected) in [
        (500i64, 1i64),
        (499, 0),
        (1500, 2),
        (-500, -1),
        (-499, 0),
        (-1500, -2),
    ] {
        let got = Quantity::<Meter, i64>::new(v)
            .try_to_with::<Kilometer>(LossyPolicy::Round)
            .unwrap()
            .value();
        assert_eq!(got, expected, "{v} m");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// §7  scale_by
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn scaling_by_a_zero_ratio_gives_zero_not_nan() {
    let out = Meters::new(100.0).scale_by(Ratios::new(0.0));
    assert_eq!(out.value(), 0.0);
    assert!(out.value().is_sign_positive());
    let out = Meters::new(-100.0).scale_by(Ratios::new(0.0));
    assert!(out.value() == 0.0 && out.value().is_sign_negative());
    let out = Meters::new(100.0).scale_by(Ratios::new(-0.0));
    assert!(out.value() == 0.0 && out.value().is_sign_negative());
    let out = Meters::new(0.0).scale_by(Ratios::new(5.0));
    assert_eq!(out.value(), 0.0);
}

#[test]
fn scaling_avoids_intermediate_overflow_and_underflow() {
    // 1e200 * 1e200 * 1e-200 = 1e200
    let out = Meters::new(1e200).scale_by(Quantity::<Tiny200>::new(1e200));
    assert!(ulp_distance(out.value(), 1e200) <= 2, "{:e}", out.value());
    // 1e-200 * 1e-200 * 1e200 = 1e-200
    let out = Meters::new(1e-200).scale_by(Quantity::<Huge200>::new(1e-200));
    assert!(ulp_distance(out.value(), 1e-200) <= 2, "{:e}", out.value());
    // Negative values keep their sign.
    let out = Meters::new(-1e200).scale_by(Quantity::<Tiny200>::new(1e200));
    assert!(out.value() < 0.0 && ulp_distance(out.value(), -1e200) <= 2);
    // A genuinely out-of-range result overflows.
    assert!(Meters::new(1e300)
        .scale_by(Ratios::new(1e300))
        .value()
        .is_infinite());
}

#[test]
fn scaling_preserves_unit_and_scalar_and_non_finite_semantics() {
    let out: Quantity<Meter, f32> =
        Quantity::<Meter, f32>::new(200.0).scale_by(Quantity::<Percent, f32>::new(50.0));
    assert_eq!(out.value(), 100.0_f32);
    let percent = Meters::new(200.0).scale_by(Quantity::<Percent>::new(50.0));
    assert_eq!(percent.value(), 100.0);
    assert!(Meters::new(f64::INFINITY)
        .scale_by(Ratios::new(0.5))
        .value()
        .is_infinite());
    assert!(Meters::new(f64::NAN)
        .scale_by(Ratios::new(0.5))
        .value()
        .is_nan());
    assert!(Meters::new(f64::INFINITY)
        .scale_by(Ratios::new(0.0))
        .value()
        .is_nan());
    assert!(Meters::new(1.0)
        .scale_by(Ratios::new(f64::NAN))
        .value()
        .is_nan());
}

#[test]
fn structural_units_scale_without_pairwise_registration() {
    let q = Quantity::<Per<Meter, Second>>::new(3.0).scale_by(Quantity::<Percent>::new(50.0));
    assert_eq!(q.value(), 1.5);
}

// ─────────────────────────────────────────────────────────────────────────────
// §8  Rational arithmetic
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(feature = "scalar-rational")]
mod rational {
    use super::*;
    use num_rational::{Rational32, Rational64};
    use qtty_core::length::Terameter;

    #[test]
    fn one_billionth_of_a_terameter_is_a_thousand_metres() {
        let q = Quantity::<Terameter, Rational32>::new(Rational32::new(1, 1_000_000_000));
        let m = q.try_to::<Meter>().unwrap();
        assert_eq!(m.value(), Rational32::from_integer(1000));
        let q = Quantity::<Terameter, Rational64>::new(Rational64::new(1, 1_000_000_000));
        assert_eq!(
            q.try_to::<Meter>().unwrap().value(),
            Rational64::from_integer(1000)
        );
    }

    #[test]
    fn cross_cancellation_keeps_results_representable() {
        // (2^62 / 3) km -> m  =  (2^62 * 1000 / 3): overflows i64 honestly.
        let q = Quantity::<Kilometer, Rational64>::new(Rational64::new(1 << 62, 3));
        assert_eq!(q.try_to::<Meter>().unwrap_err(), ConversionError::Overflow);
        // (1/1000) km * 1000 is 1 m without ever forming 1000/1000 in i32.
        let q = Quantity::<Kilometer, Rational32>::new(Rational32::new(1, 1000));
        assert_eq!(
            q.try_to::<Meter>().unwrap().value(),
            Rational32::from_integer(1)
        );
    }

    #[test]
    fn signed_minima_convert_without_overflowing_their_negation() {
        let q = Quantity::<Meter, Rational32>::new(Rational32::from_integer(i32::MIN));
        assert_eq!(
            q.try_to::<Meter>().unwrap().value(),
            Rational32::from_integer(i32::MIN)
        );
        let q = Quantity::<Meter, Rational64>::new(Rational64::from_integer(i64::MIN));
        assert_eq!(
            q.try_to::<Meter>().unwrap().value(),
            Rational64::from_integer(i64::MIN)
        );
        let q = Quantity::<Millimeter, Rational64>::new(Rational64::from_integer(i64::MIN));
        assert_eq!(
            q.try_to::<Meter>().unwrap().value(),
            Rational64::new(i64::MIN, 1000)
        );
    }

    #[test]
    fn rational_policies_and_approximate_factors() {
        let q = Quantity::<Meter, Rational64>::new(Rational64::new(1, 3));
        for policy in [
            LossyPolicy::Truncate,
            LossyPolicy::Round,
            LossyPolicy::Saturate,
        ] {
            assert_eq!(
                q.try_to_with::<Kilometer>(policy).unwrap_err(),
                ConversionError::UnsupportedPolicy
            );
        }
        assert_eq!(
            q.try_to_with::<Kilometer>(LossyPolicy::Exact)
                .unwrap()
                .value(),
            Rational64::new(1, 3000)
        );
        assert_eq!(
            q.try_to::<Half>().unwrap_err(),
            ConversionError::PrecisionLoss
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// §10  Centralised validity
// ─────────────────────────────────────────────────────────────────────────────

macro_rules! invalid_factor_is_rejected_everywhere {
    ($name:ident, $unit:ty) => {
        #[test]
        fn $name() {
            assert!(!<$unit as Unit>::FACTOR.is_valid());
            // Floating point: `to` yields NaN, `try_to` reports the factor. Neither
            // the identity conversion nor `From`-style shortcuts hide it.
            for v in [1.0_f64, 0.0] {
                assert!(Quantity::<$unit>::new(v).to::<Meter>().value().is_nan());
                assert!(Quantity::<Meter>::new(v).to::<$unit>().value().is_nan());
                assert!(Quantity::<$unit>::new(v).to::<$unit>().value().is_nan());
            }
            assert_eq!(
                Quantity::<$unit>::new(1.0).try_to::<Meter>().unwrap_err(),
                ConversionError::InvalidFactor
            );
            assert_eq!(
                Quantity::<$unit>::new(1.0).try_to::<$unit>().unwrap_err(),
                ConversionError::InvalidFactor
            );
            assert_eq!(
                Quantity::<$unit, f32>::new(1.0)
                    .try_to::<Meter>()
                    .unwrap_err(),
                ConversionError::InvalidFactor
            );
            // Integers: every policy, identity included.
            for policy in [
                LossyPolicy::Exact,
                LossyPolicy::Truncate,
                LossyPolicy::Round,
                LossyPolicy::Saturate,
            ] {
                assert_eq!(
                    Quantity::<$unit, i64>::new(0)
                        .try_to_with::<Meter>(policy)
                        .unwrap_err(),
                    ConversionError::InvalidFactor,
                    "{policy:?}"
                );
                assert_eq!(
                    Quantity::<$unit, i64>::new(5)
                        .try_to_with::<$unit>(policy)
                        .unwrap_err(),
                    ConversionError::InvalidFactor,
                    "{policy:?} identity"
                );
            }
            // Floating-point with an explicit policy reports the factor first.
            assert_eq!(
                Quantity::<$unit>::new(1.0)
                    .try_to_with::<Meter>(LossyPolicy::Round)
                    .unwrap_err(),
                ConversionError::InvalidFactor
            );
        }
    };
}

invalid_factor_is_rejected_everywhere!(zero_factor_is_invalid, Zero);
invalid_factor_is_rejected_everywhere!(negative_factor_is_invalid, Negative);
invalid_factor_is_rejected_everywhere!(nan_factor_is_invalid, NotANumber);
invalid_factor_is_rejected_everywhere!(infinite_factor_is_invalid, Infinite);
invalid_factor_is_rejected_everywhere!(zero_exact_factor_is_invalid, ZeroExact);
invalid_factor_is_rejected_everywhere!(zero_denominator_is_invalid, ZeroDenominator);
invalid_factor_is_rejected_everywhere!(negative_exact_factor_is_invalid, NegativeExact);

#[cfg(feature = "scalar-rational")]
#[test]
fn invalid_factors_are_rejected_for_rationals() {
    use num_rational::Rational64;
    let q = Quantity::<Zero, Rational64>::new(Rational64::from_integer(1));
    assert_eq!(
        q.try_to::<Meter>().unwrap_err(),
        ConversionError::InvalidFactor
    );
    assert_eq!(
        q.try_to::<Zero>().unwrap_err(),
        ConversionError::InvalidFactor
    );
    assert_eq!(
        q.try_to_with::<Meter>(LossyPolicy::Round).unwrap_err(),
        ConversionError::InvalidFactor
    );
}

#[test]
fn composition_overflow_is_an_invalid_factor() {
    // 1e300 / 1e-300 = inf: the composed factor is invalid.
    type Overflowing = Per<Huge, Tiny>;
    assert!(!<Overflowing as Unit>::FACTOR.is_valid());
    assert_eq!(
        Quantity::<Overflowing>::new(1.0)
            .try_to::<Per<Meter, Meter>>()
            .unwrap_err(),
        ConversionError::InvalidFactor
    );
}

#[test]
fn derived_ratio_is_never_independent_of_the_factor() {
    assert_eq!(<Kilometer as UnitRatio>::RATIO, 1000.0);
    assert_eq!(<Millimeter as UnitRatio>::RATIO, 1e-3);
    assert_eq!(<Huge as UnitRatio>::RATIO, 1e300);
    assert_eq!(
        <Per<Kilometer, Hour> as UnitRatio>::RATIO,
        <Per<Kilometer, Hour> as Unit>::FACTOR.as_f64()
    );
    assert_eq!(<Zero as UnitRatio>::RATIO, 0.0);
    assert!(<ZeroExact as UnitRatio>::RATIO.is_nan());
}

// ─────────────────────────────────────────────────────────────────────────────
// §11  Approximation authorisation is separate from rounding
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn approximate_factors_require_an_explicit_policy() {
    let q = Quantity::<Meter, i64>::new(10);
    assert_eq!(
        q.try_to::<Half>().unwrap_err(),
        ConversionError::PrecisionLoss
    );
    assert_eq!(
        q.try_to_with::<Half>(LossyPolicy::Exact).unwrap_err(),
        ConversionError::PrecisionLoss
    );
    // 10 m = 20 half-metres, evaluated with the approximate factor.
    for policy in [
        LossyPolicy::Truncate,
        LossyPolicy::Round,
        LossyPolicy::Saturate,
    ] {
        assert_eq!(
            q.try_to_with::<Half>(policy).unwrap().value(),
            20,
            "{policy:?}"
        );
    }
}

#[test]
fn approximate_rounding_is_half_away_from_zero_not_floor_plus_half() {
    // 0.5 Half = 0.25 m; the result of the rounding policy decides, not the value.
    for (v, trunc, round) in [
        (1i64, 0i64, 1i64),
        (-1, 0, -1),
        (3, 1, 2),
        (-3, -1, -2),
        (2, 1, 1),
    ] {
        let q = Quantity::<Half, i64>::new(v);
        // Half -> Meter: v * 0.5
        assert_eq!(
            q.try_to_with::<Meter>(LossyPolicy::Truncate)
                .unwrap()
                .value(),
            trunc,
            "{v}"
        );
        assert_eq!(
            q.try_to_with::<Meter>(LossyPolicy::Round).unwrap().value(),
            round,
            "{v}"
        );
    }
    // 0.49999999999999994 + 0.5 == 1.0 in naive floor(x + 0.5): not for this path.
    let q = Quantity::<Meter, i64>::new(1);
    assert_eq!(
        q.try_to_with::<Half>(LossyPolicy::Round).unwrap().value(),
        2
    );
}

#[test]
fn approximate_integer_inputs_must_be_exactly_representable() {
    let big = (1i64 << 53) + 1;
    let q = Quantity::<Meter, i64>::new(big);
    assert_eq!(
        q.try_to_with::<Half>(LossyPolicy::Round).unwrap_err(),
        ConversionError::PrecisionLoss
    );
    assert!(Quantity::<Meter, i64>::new(1 << 53)
        .try_to_with::<Half>(LossyPolicy::Round)
        .is_ok());
    // i128::MAX is not representable as f64.
    assert_eq!(
        Quantity::<Meter, i128>::new(i128::MAX)
            .try_to_with::<Half>(LossyPolicy::Truncate)
            .unwrap_err(),
        ConversionError::PrecisionLoss
    );
}

#[test]
fn approximate_results_obey_range_and_saturation() {
    use qtty_core::units::angular::{Degree, Radian};
    // 180 deg = pi rad
    let d = Quantity::<Degree, i32>::new(180);
    assert_eq!(
        d.try_to_with::<Radian>(LossyPolicy::Round).unwrap().value(),
        3
    );
    assert_eq!(
        d.try_to_with::<Radian>(LossyPolicy::Truncate)
            .unwrap()
            .value(),
        3
    );
    assert_eq!(
        d.try_to::<Radian>().unwrap_err(),
        ConversionError::PrecisionLoss
    );
    // Out of range: 1 Huge = 1e300 m
    let h = Quantity::<Huge, i32>::new(1);
    assert_eq!(
        h.try_to_with::<Meter>(LossyPolicy::Round).unwrap_err(),
        ConversionError::Overflow
    );
    assert_eq!(
        h.try_to_with::<Meter>(LossyPolicy::Saturate)
            .unwrap()
            .value(),
        i32::MAX
    );
    let h = Quantity::<Huge, i32>::new(-1);
    assert_eq!(
        h.try_to_with::<Meter>(LossyPolicy::Saturate)
            .unwrap()
            .value(),
        i32::MIN
    );
    // Identity under an approximate factor is exact and policy-independent.
    let r = Quantity::<Radian, i32>::new(7);
    for policy in [
        LossyPolicy::Exact,
        LossyPolicy::Truncate,
        LossyPolicy::Round,
        LossyPolicy::Saturate,
    ] {
        assert_eq!(r.try_to_with::<Radian>(policy).unwrap().value(), 7);
    }
    assert_eq!(r.try_to::<Radian>().unwrap().value(), 7);
}

// ─────────────────────────────────────────────────────────────────────────────
// Remaining public entry points
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn exact_decimal_conversions_are_correctly_rounded_in_floating_point() {
    // x / 1000 and x * 1000 are single correctly rounded operations.
    for x in [0.1_f64, 1.0, 123.456, 1e-7, 987_654.321, f64::MAX / 4096.0] {
        assert_eq!(Meters::new(x).to::<Kilometer>().value(), x / 1000.0);
        assert_eq!(
            Kilometers::new(x / 1e6).to::<Meter>().value(),
            (x / 1e6) * 1000.0
        );
        assert_eq!(
            Meters::new(x).try_to::<Kilometer>().unwrap().value(),
            x / 1000.0
        );
    }
}

#[test]
fn const_conversion_matches_the_runtime_conversion() {
    const KM: Quantity<Kilometer> = Quantity::new(1.5);
    const M: Quantity<Meter> = KM.to_const::<Meter>();
    assert_eq!(M.value(), 1500.0);
    assert_eq!(M.value(), KM.to::<Meter>().value());
    const KM1: Quantity<Kilometer> = Quantity::new(1.0);
    const M1: Quantity<Meter> = KM1.to_const::<Meter>();
    assert_eq!(M1.value(), 1000.0);
    const F32: Quantity<Meter, f32> = Quantity::<Kilometer, f32>::new(2.0).to_const::<Meter>();
    assert_eq!(F32.value(), 2000.0_f32);
}

#[test]
fn from_conversions_use_the_same_kernel() {
    let m: Meters = Kilometers::new(1.25).into();
    assert_eq!(m.value(), 1250.0);
    let km: Kilometers = Meters::new(1250.0).into();
    assert_eq!(km.value(), 1.25);
}

#[test]
fn cross_unit_comparisons_are_exact_for_exact_factors_and_symmetric() {
    let km = Quantity::<Kilometer>::new(1.0);
    let m = Quantity::<Meter>::new(1000.0);
    assert!(km.eq_unit(&m) && m.eq_unit(&km));
    assert_eq!(km.cmp_unit(&m), Some(core::cmp::Ordering::Equal));
    assert_eq!(
        km.cmp_unit(&Quantity::<Meter>::new(999.0)),
        Some(core::cmp::Ordering::Greater)
    );
    assert_eq!(
        Quantity::<Meter>::new(999.0).cmp_unit(&km),
        Some(core::cmp::Ordering::Less)
    );
    // Near-MAX values do not collapse into spurious equality.
    let a = Quantity::<Yottameter>::new(1e300);
    let b = Quantity::<Yottameter>::new(2e300);
    assert!(a != b);
    assert!(a.eq_unit(&a));
}

#[cfg(feature = "cross-unit-ops")]
#[test]
fn cross_unit_operators_use_the_same_comparison() {
    let km = Quantity::<Kilometer>::new(1.0);
    let m = Quantity::<Meter>::new(1000.0);
    assert!(km == m && m == km);
    assert!(km > Quantity::<Meter>::new(999.0));
    assert!(Quantity::<Meter>::new(999.0) < km);
}

#[test]
fn cast_and_try_cast_preserve_the_unit() {
    let q = Quantity::<Kilometer>::new(1e300);
    let c: Quantity<Kilometer, f32> = q.cast();
    assert!(c.value().is_infinite());
    assert_eq!(q.try_cast::<f32>().unwrap_err(), ConversionError::Overflow);
    let tiny = Quantity::<Kilometer>::new(1e-300);
    assert_eq!(
        tiny.try_cast::<f32>().unwrap_err(),
        ConversionError::Underflow
    );
    let ok: Quantity<Kilometer, f32> = Quantity::<Kilometer>::new(0.5).try_cast().unwrap();
    assert_eq!(ok.value(), 0.5);
}

#[test]
fn structural_units_convert_exactly_for_integers() {
    // 3 km/s = 3000 m/s; 7200 m/h = 2 m/s.
    let v = Quantity::<Per<Kilometer, Second>, i64>::new(3);
    assert_eq!(v.try_to::<Per<Meter, Second>>().unwrap().value(), 3000);
    let h = Quantity::<Per<Meter, Hour>, i64>::new(7200);
    assert_eq!(h.try_to::<Per<Meter, Second>>().unwrap().value(), 2);
    assert_eq!(
        Quantity::<Per<Meter, Hour>, i64>::new(7201)
            .try_to::<Per<Meter, Second>>()
            .unwrap_err(),
        ConversionError::PrecisionLoss
    );
    assert!(<Per<Kilometer, Hour> as Unit>::FACTOR.is_exact());
    assert_eq!(
        <Per<Kilometer, Hour> as Unit>::FACTOR,
        ConversionFactor::Exact {
            numerator: 5,
            denominator: 18
        }
    );
    assert_eq!(
        <Prod<Kilometer, Kilometer> as Unit>::FACTOR,
        ConversionFactor::Exact {
            numerator: 1_000_000,
            denominator: 1
        }
    );
}

#[test]
fn identity_conversions_are_exact_for_every_family() {
    assert_eq!(
        Quantity::<Meter, i64>::new(i64::MAX)
            .try_to::<Meter>()
            .unwrap()
            .value(),
        i64::MAX
    );
    assert_eq!(
        Quantity::<Ratio, f64>::new(f64::MAX)
            .try_to::<Ratio>()
            .unwrap()
            .value(),
        f64::MAX
    );
    assert!(Quantity::<Ratio, f64>::new(f64::NAN)
        .try_to::<Ratio>()
        .unwrap()
        .value()
        .is_nan());
    let neg_zero = Quantity::<Meter>::new(-0.0).to::<Meter>().value();
    assert!(neg_zero == 0.0 && neg_zero.is_sign_negative());
    let neg_zero = Quantity::<Meter>::new(-0.0).to::<Kilometer>().value();
    assert!(neg_zero == 0.0 && neg_zero.is_sign_negative());
}

#[test]
fn subnormal_inputs_are_scaled_or_reported() {
    let tiny = Quantity::<Meter>::new(f64::from_bits(1));
    // Dividing the smallest subnormal flushes it to zero: reported by try_to.
    assert_eq!(
        tiny.try_to::<Kilometer>().unwrap_err(),
        ConversionError::Underflow
    );
    // Multiplying it is fine.
    assert!(Quantity::<Kilometer>::new(f64::from_bits(1))
        .try_to::<Meter>()
        .is_ok());
}
