// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Numerical contracts of `*` and `/` per scalar family.
//!
//! The expected values are derived independently: by hand for the named cases
//! and with arbitrary-precision integer arithmetic for the property tests.

use num_bigint::{BigInt, Sign};
use proptest::prelude::*;
use qtty_core::length::{Kilometer, Meter, Millimeter};
use qtty_core::time::{Hour, Second};
use qtty_core::units::dimensionless::Ratio;
use qtty_core::{
    ConversionError, ConversionFactor, Length, LossyPolicy, NominalUnit, Quantity, Unit,
};

type Q<U, S> = Quantity<U, S>;

// ─────────────────────────────────────────────────────────────────────────────
// Integers
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn integer_quotient_is_evaluated_after_unit_scaling() {
    // 1 km / 500 m = 2 exactly. Dividing the stored numbers first would give 0.
    let r: Q<Ratio, i32> = Q::<Kilometer, i32>::new(1) / Q::<Meter, i32>::new(500);
    assert_eq!(r.value(), 2);
    // 1 km / 1 mm = 1_000_000.
    let r: Q<Ratio, i32> = Q::<Kilometer, i32>::new(1) / Q::<Millimeter, i32>::new(1);
    assert_eq!(r.value(), 1_000_000);
    let r: Q<Ratio, i64> = Q::<Kilometer, i64>::new(3) / Q::<Meter, i64>::new(1500);
    assert_eq!(r.value(), 2);
    let r: Q<Ratio, u32> = Q::<Kilometer, u32>::new(1) / Q::<Meter, u32>::new(500);
    assert_eq!(r.value(), 2);
    let r: Q<Ratio, i128> = Q::<Kilometer, i128>::new(1) / Q::<Meter, i128>::new(500);
    assert_eq!(r.value(), 2);
}

#[test]
fn integer_operators_truncate_the_exact_quotient_toward_zero() {
    let q = |a: i32, b: i32| (Q::<Meter, i32>::new(a) / Q::<Meter, i32>::new(b)).value();
    assert_eq!((q(7, 2), q(-7, 2), q(7, -2), q(-7, -2)), (3, -3, -3, 3));
    // 500 m / 2 km = 0.25 -> 0, and 1 m / 3 m -> 0
    assert_eq!(
        (Q::<Meter, i32>::new(500) / Q::<Kilometer, i32>::new(2)).value(),
        0
    );
    assert_eq!(q(1, 3), 0);
    // 2500 m / 2 km = 1.25 -> 1
    assert_eq!(
        (Q::<Meter, i32>::new(2500) / Q::<Kilometer, i32>::new(2)).value(),
        1
    );
    // A product by a ratio in percent: 250 m * 10 % = 25 m; 7 m * 10 % = 0.7 m -> 0
    let ten_percent = Q::<Percent, i32>::new(10);
    assert_eq!((Q::<Meter, i32>::new(250) * ten_percent).value(), 25);
    assert_eq!((Q::<Meter, i32>::new(7) * ten_percent).value(), 0);
    assert_eq!(
        (Q::<Meter, i32>::new(-7) * Q::<Percent, i32>::new(-50)).value(),
        3
    );
}

#[test]
fn checked_integer_quotient_reports_what_the_operator_discards() {
    let km = Q::<Kilometer, i32>::new(1);
    let m = Q::<Meter, i32>::new(500);
    assert_eq!(km.try_div(m).unwrap().value(), 2);
    assert_eq!(m.try_div(km).unwrap_err(), ConversionError::PrecisionLoss);
    let seven = Q::<Meter, i32>::new(7);
    let two = Q::<Meter, i32>::new(2);
    assert_eq!(
        seven.try_div(two).unwrap_err(),
        ConversionError::PrecisionLoss
    );
    assert_eq!(
        seven
            .try_div_with(two, LossyPolicy::Truncate)
            .unwrap()
            .value(),
        3
    );
    assert_eq!(
        seven.try_div_with(two, LossyPolicy::Round).unwrap().value(),
        4
    );
    assert_eq!(
        seven.try_div_with(two, LossyPolicy::Exact).unwrap_err(),
        ConversionError::PrecisionLoss
    );
    let minus_seven = Q::<Meter, i32>::new(-7);
    assert_eq!(
        minus_seven
            .try_div_with(two, LossyPolicy::Round)
            .unwrap()
            .value(),
        -4
    );
    assert_eq!(
        seven
            .try_div_with(two, LossyPolicy::Saturate)
            .unwrap()
            .value(),
        3
    );
}

#[test]
fn division_by_zero_is_a_panic_for_the_operator_and_an_error_when_checked() {
    let zero = Q::<Meter, i32>::new(0);
    let one = Q::<Meter, i32>::new(1);
    assert_eq!(
        one.try_div(zero).unwrap_err(),
        ConversionError::DivisionByZero
    );
    assert_eq!(
        one.try_div_with(zero, LossyPolicy::Truncate).unwrap_err(),
        ConversionError::DivisionByZero
    );
    let r = std::panic::catch_unwind(|| one / zero);
    assert!(r.is_err());
    // zero numerator over a nonzero divisor is zero
    assert_eq!((zero / one).value(), 0);
}

#[test]
fn integer_overflow_of_the_final_result_is_reported() {
    // 100 km / 1 m = 100 000 does not fit an i8.
    let a = Q::<Kilometer, i8>::new(100);
    let b = Q::<Meter, i8>::new(1);
    assert_eq!(a.try_div(b).unwrap_err(), ConversionError::Overflow);
    assert_eq!(
        a.try_div_with(b, LossyPolicy::Saturate).unwrap().value(),
        i8::MAX
    );
    assert_eq!(
        Q::<Kilometer, i8>::new(-100)
            .try_div_with(b, LossyPolicy::Saturate)
            .unwrap()
            .value(),
        i8::MIN
    );
    assert!(std::panic::catch_unwind(|| a / b).is_err());
    // An intermediate wider than the scalar is not an error: the final quotient fits.
    let r: Q<Ratio, i32> = Q::<Kilometer, i32>::new(i32::MAX) / Q::<Kilometer, i32>::new(i32::MAX);
    assert_eq!(r.value(), 1);
    let r: Q<Ratio, i32> = Q::<Meter, i32>::new(i32::MAX) / Q::<Millimeter, i32>::new(i32::MAX);
    assert_eq!(r.value(), 1000);
}

#[test]
fn identity_scale_matches_the_primitive_operators() {
    for (a, b) in [(7, 2), (-7, 2), (i32::MAX, 3), (i32::MIN + 1, -1), (0, 5)] {
        let q = (Q::<Meter, i32>::new(a) / Q::<Meter, i32>::new(b)).value();
        assert_eq!(q, a / b);
    }
    assert_eq!(
        (Q::<Meter, i32>::new(6) * Q::<Ratio, i32>::new(7)).value(),
        42
    );
    // overflow of the primitive product is an error, as for `i32 * i32`
    let big = Q::<Meter, i32>::new(i32::MAX);
    assert_eq!(
        big.try_mul(Q::<Ratio, i32>::new(2)).unwrap_err(),
        ConversionError::Overflow
    );
}

#[test]
fn integer_products_apply_the_scale_exactly() {
    // 3 km/h * 2 h = 6 km; 5 m/s * 1 h = 18 000 m
    let v = Q::<qtty_core::Per<Meter, Second>, i64>::new(5);
    let d: Q<Meter, i64> = v * Q::<Hour, i64>::new(1);
    assert_eq!(d.value(), 18_000);
    let w = Q::<qtty_core::Per<Kilometer, Hour>, i64>::new(36);
    let t: Q<Ratio, i64> = w / Q::<qtty_core::Per<Meter, Second>, i64>::new(10);
    assert_eq!(t.value(), 1);
}

#[test]
fn approximate_factors_require_a_policy_for_integers() {
    let a = Q::<ApproxLong, i32>::new(10);
    let b = Q::<ApproxLong2, i32>::new(4);
    // F(a)/F(b) = 2.5: 10 * 2.5 / 4 = 6.25
    assert_eq!(a.try_div(b).unwrap_err(), ConversionError::PrecisionLoss);
    assert_eq!(a.try_div_with(b, LossyPolicy::Truncate).unwrap().value(), 6);
    assert_eq!((a / b).value(), 6);
}

// ─────────────────────────────────────────────────────────────────────────────
// Floating point
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn float_quotients_are_correct_and_scaled_once() {
    let r: Q<Ratio, f64> = Q::<Meter, f64>::new(500.0) / Q::<Kilometer, f64>::new(2.0);
    assert_eq!(r.value(), 0.25);
    let r: Q<Ratio, f64> = Q::<Kilometer, f64>::new(1.0) / Q::<Millimeter, f64>::new(1.0);
    assert_eq!(r.value(), 1_000_000.0);
    let r: Q<Ratio, f32> = Q::<Meter, f32>::new(1.0) / Q::<Meter, f32>::new(3.0);
    assert_eq!(r.value(), 1.0_f32 / 3.0_f32);
}

#[test]
fn a_representable_ratio_survives_an_intermediate_overflow() {
    // physical values are both 1: 1e-300 * 1e300 and 1e300 * 1e-300
    let a = Q::<Huge, f64>::new(1e-300); // factor 1e300
    let b = Q::<Tiny, f64>::new(1e300); // factor 1e-300
    let r: Q<Ratio, f64> = a / b;
    assert!((r.value() - 1.0).abs() < 1e-12, "{}", r.value());
    let r: Q<Ratio, f64> = b / a;
    assert!((r.value() - 1.0).abs() < 1e-12, "{}", r.value());
    // The quotient of the stored numbers underflows/overflows; so does the factor.
    assert_eq!(1e-300_f64 / 1e300_f64, 0.0);
    assert!((1e300_f64 / 1e-300_f64).is_infinite());
}

#[test]
fn a_representable_product_survives_an_intermediate_overflow() {
    // 1e200 m * (1e200 in units of 1e-300) = 1e100 m: the stored product overflows.
    assert!((1e200_f64 * 1e200_f64).is_infinite());
    let p: Q<Meter, f64> = Q::<Meter, f64>::new(1e200) * Q::<TinyScalar, f64>::new(1e200);
    assert!((p.value() / 1e100 - 1.0).abs() < 1e-12, "{}", p.value());
    // 1e-200 m * (1e-200 in units of 1e300) = 1e-100 m: the stored product underflows.
    assert_eq!(1e-200_f64 * 1e-200_f64, 0.0);
    let p: Q<Meter, f64> = Q::<Meter, f64>::new(1e-200) * Q::<HugeScalar, f64>::new(1e-200);
    assert!((p.value() / 1e-100 - 1.0).abs() < 1e-12, "{}", p.value());
}

#[test]
fn the_final_overflow_of_a_ratio_is_reported_by_the_checked_operator() {
    let a = Q::<Huge, f64>::new(1e300); // physical 1e600: not a finite f64 factor product
    let b = Q::<Tiny, f64>::new(1e300); // physical 1
    let r: Q<Ratio, f64> = a / b;
    assert!(r.value().is_infinite());
    assert_eq!(a.try_div(b).unwrap_err(), ConversionError::Overflow);
    // Final underflow
    let c = Q::<Tiny, f64>::new(1e-300);
    let d = Q::<Huge, f64>::new(1e300);
    let r: Q<Ratio, f64> = c / d;
    assert_eq!(r.value(), 0.0);
    assert_eq!(c.try_div(d).unwrap_err(), ConversionError::Underflow);
}

#[test]
fn subnormal_operands_are_scaled_without_losing_the_exponent() {
    // 5e-324 (smallest subnormal) / 1e-323 in the same unit is 0.5
    let r: Q<Ratio, f64> = Q::<Meter, f64>::new(5e-324) / Q::<Meter, f64>::new(1e-323);
    assert_eq!(r.value(), 0.5);
    // 5e-324 m / 5e-324 km = 1e-3
    let r: Q<Ratio, f64> = Q::<Meter, f64>::new(5e-324) / Q::<Kilometer, f64>::new(5e-324);
    assert_eq!(r.value(), 1e-3);
    // subnormal numerator, huge factor: 5e-324 * 1e300 / 1e-300 stays finite? 5e-24 / ... check
    let r: Q<Ratio, f64> = Q::<Huge, f64>::new(5e-324) / Q::<Huge, f64>::new(1e-323);
    assert_eq!(r.value(), 0.5);
}

#[test]
fn signed_zero_and_non_finite_values_follow_ieee() {
    let pz = Q::<Meter, f64>::new(0.0);
    let nz = Q::<Meter, f64>::new(-0.0);
    let one = Q::<Meter, f64>::new(1.0);
    let km = Q::<Kilometer, f64>::new(1.0);
    assert!((pz / one).value().is_sign_positive());
    assert!((nz / one).value().is_sign_negative());
    assert!((pz / Q::<Meter, f64>::new(-1.0)).value().is_sign_negative());
    assert!((nz / km).value().is_sign_negative());
    assert_eq!((nz / km).value(), 0.0);
    // x / 0 is infinite, 0 / 0 is NaN for the operator
    assert_eq!((one / pz).value(), f64::INFINITY);
    assert_eq!((one / nz).value(), f64::NEG_INFINITY);
    assert!((pz / pz).value().is_nan());
    let inf = Q::<Meter, f64>::new(f64::INFINITY);
    let nan = Q::<Meter, f64>::new(f64::NAN);
    assert!((inf / inf).value().is_nan());
    assert_eq!((inf / km).value(), f64::INFINITY);
    assert_eq!((one / inf).value(), 0.0);
    assert!((nan / one).value().is_nan());
    // checked: division by zero is an error; non-finite operands pass through
    assert_eq!(
        one.try_div(pz).unwrap_err(),
        ConversionError::DivisionByZero
    );
    assert_eq!(
        one.try_div(nz).unwrap_err(),
        ConversionError::DivisionByZero
    );
    assert_eq!(inf.try_div(km).unwrap().value(), f64::INFINITY);
    assert!(nan.try_div(one).unwrap().value().is_nan());
    assert_eq!(pz.try_div(one).unwrap().value(), 0.0);
    // products
    assert!((pz * Q::<Ratio, f64>::new(f64::INFINITY)).value().is_nan());
    assert!((nz * Q::<Ratio, f64>::new(2.0)).value().is_sign_negative());
}

#[test]
fn float_try_with_policy_is_unsupported() {
    let a = Q::<Meter, f64>::new(1.0);
    assert_eq!(
        a.try_div_with(a, LossyPolicy::Truncate).unwrap_err(),
        ConversionError::UnsupportedPolicy
    );
    assert_eq!(
        a.try_mul_with(Q::<Ratio, f64>::new(1.0), LossyPolicy::Round)
            .unwrap_err(),
        ConversionError::UnsupportedPolicy
    );
}

proptest! {
    /// The float quotient agrees with the exact rational value to a few ulps.
    #[test]
    fn float_quotient_matches_the_exact_value(
        a in -1e12f64..1e12, b in prop_oneof![-1e12f64..-1e-6, 1e-6f64..1e12],
    ) {
        // Meter / Kilometer: exact ratio = a / (b * 1000)
        let got = (Q::<Meter, f64>::new(a) / Q::<Kilometer, f64>::new(b)).value();
        let expect = a / (b * 1000.0);
        prop_assert!((got - expect).abs() <= 4.0 * f64::EPSILON * expect.abs());
        // reciprocal
        let got = (Q::<Kilometer, f64>::new(b) / Q::<Meter, f64>::new(a.max(1e-9))).value();
        let expect = b * 1000.0 / a.max(1e-9);
        prop_assert!((got - expect).abs() <= 4.0 * f64::EPSILON * expect.abs());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Property tests against arbitrary-precision references
// ─────────────────────────────────────────────────────────────────────────────

fn factor<U: Unit>() -> (BigInt, BigInt) {
    match U::FACTOR {
        ConversionFactor::Exact {
            numerator,
            denominator,
        } => (BigInt::from(numerator), BigInt::from(denominator)),
        _ => unreachable!("reference tests use exact factors"),
    }
}

/// Truncate toward zero: `BigInt` division already does.
fn reference_div<A: Unit, B: Unit>(a: i64, b: i64) -> BigInt {
    let (an, ad) = factor::<A>();
    let (bn, bd) = factor::<B>();
    // (a * an/ad) / (b * bn/bd) = a * an * bd / (b * ad * bn)
    let num = BigInt::from(a) * an * bd;
    let den = BigInt::from(b) * ad * bn;
    num / den
}

fn reference_mul<A: Unit, B: Unit, T: Unit>(a: i64, b: i64) -> BigInt {
    let (an, ad) = factor::<A>();
    let (bn, bd) = factor::<B>();
    let (tn, td) = factor::<T>();
    // a * b * (fa * fb) / ft
    let num = BigInt::from(a) * BigInt::from(b) * an * bn * td;
    let den = ad * bd * tn;
    num / den
}

fn to_i64(v: &BigInt) -> Option<i64> {
    i64::try_from(v).ok()
}

macro_rules! div_property {
    ($name:ident, $a:ty, $b:ty) => {
        proptest! {
            #[test]
            fn $name(x in any::<i64>(), y in any::<i64>().prop_filter("nonzero", |v| *v != 0)) {
                let expect = reference_div::<$a, $b>(x, y);
                let got = Q::<$a, i64>::new(x).try_div_with(Q::<$b, i64>::new(y), LossyPolicy::Truncate);
                match to_i64(&expect) {
                    Some(v) => prop_assert_eq!(got.unwrap().value(), v),
                    None => prop_assert_eq!(got.unwrap_err(), ConversionError::Overflow),
                }
                // Exact policy: error exactly when there is a remainder.
                let exact = Q::<$a, i64>::new(x).try_div(Q::<$b, i64>::new(y));
                let (an, ad) = factor::<$a>();
                let (bn, bd) = factor::<$b>();
                let num = BigInt::from(x) * an * bd;
                let den = BigInt::from(y) * ad * bn;
                let remainder_is_zero = (&num % &den).sign() == Sign::NoSign;
                match (to_i64(&expect), remainder_is_zero) {
                    (Some(v), true) => prop_assert_eq!(exact.unwrap().value(), v),
                    (Some(_), false) => prop_assert_eq!(exact.unwrap_err(), ConversionError::PrecisionLoss),
                    (None, _) => prop_assert_eq!(exact.unwrap_err(), ConversionError::Overflow),
                }
            }
        }
    };
}

div_property!(div_meter_meter, Meter, Meter);
div_property!(div_km_m, Kilometer, Meter);
div_property!(div_m_km, Meter, Kilometer);
div_property!(div_km_mm, Kilometer, Millimeter);
div_property!(div_hour_second, Hour, Second);
div_property!(div_second_hour, Second, Hour);

proptest! {
    #[test]
    fn mul_by_percent_matches_the_reference(x in any::<i64>(), p in -1_000_000i64..1_000_000) {
        let expect = reference_mul::<Meter, Percent, Meter>(x, p);
        // `Meter * Percent` selects (ScaleFrom = Percent, ScaleTo = Ratio).
        let got = Q::<Meter, i64>::new(x).try_mul_with(Q::<Percent, i64>::new(p), LossyPolicy::Truncate);
        match to_i64(&expect) {
            Some(v) => prop_assert_eq!(got.unwrap().value(), v),
            None => prop_assert_eq!(got.unwrap_err(), ConversionError::Overflow),
        }
    }

    #[test]
    fn identity_division_is_the_primitive_division(x in any::<i32>(), y in any::<i32>().prop_filter("nonzero", |v| *v != 0)) {
        prop_assume!(!(x == i32::MIN && y == -1));
        let got = (Q::<Meter, i32>::new(x) / Q::<Meter, i32>::new(y)).value();
        prop_assert_eq!(got, x / y);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Rational scalars
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(feature = "scalar-rational")]
mod rational {
    use super::*;
    use num_rational::Rational64;

    fn r(n: i64, d: i64) -> Rational64 {
        Rational64::new(n, d)
    }

    #[test]
    fn fractional_ratios_are_exact() {
        // (1/3 m) / (2/3 km) = 1/2000
        let q: Q<Ratio, Rational64> =
            Q::<Meter, Rational64>::new(r(1, 3)) / Q::<Kilometer, Rational64>::new(r(2, 3));
        assert_eq!(q.value(), r(1, 2000));
        let q: Q<Ratio, Rational64> =
            Q::<Kilometer, Rational64>::new(r(1, 1)) / Q::<Meter, Rational64>::new(r(500, 1));
        assert_eq!(q.value(), r(2, 1));
        let q: Q<Ratio, Rational64> =
            Q::<Meter, Rational64>::new(r(1, 1)) / Q::<Meter, Rational64>::new(r(3, 1));
        assert_eq!(q.value(), r(1, 3));
    }

    #[test]
    fn rational_products_and_zero() {
        let p: Q<Meter, Rational64> =
            Q::<Meter, Rational64>::new(r(7, 1)) * Q::<Percent, Rational64>::new(r(10, 1));
        assert_eq!(p.value(), r(7, 10));
        let z = Q::<Meter, Rational64>::new(r(0, 1)) * Q::<Percent, Rational64>::new(r(10, 1));
        assert_eq!(z.value(), r(0, 1));
        let one = Q::<Meter, Rational64>::new(r(1, 1));
        let zero = Q::<Meter, Rational64>::new(r(0, 1));
        assert_eq!(
            one.try_div(zero).unwrap_err(),
            ConversionError::DivisionByZero
        );
        assert_eq!(
            one.try_div_with(one, LossyPolicy::Truncate).unwrap_err(),
            ConversionError::UnsupportedPolicy
        );
    }

    #[test]
    fn a_result_that_does_not_fit_is_an_error_when_checked() {
        let big = Q::<Meter, Rational64>::new(r(i64::MAX, 1));
        assert_eq!(
            big.try_mul(Q::<Percent, Rational64>::new(r(i64::MAX, 1)))
                .unwrap_err(),
            ConversionError::Overflow
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Test units
// ─────────────────────────────────────────────────────────────────────────────

macro_rules! test_unit {
    ($name:ident, $factor:expr, $dim:ty) => {
        #[derive(Clone, Copy, Debug, PartialEq)]
        struct $name;
        impl Unit for $name {
            const FACTOR: ConversionFactor = $factor;
            type Dim = $dim;
            type Kind = $dim;
            const SYMBOL: &'static str = stringify!($name);
        }
        impl NominalUnit for $name {}
    };
}

test_unit!(Huge, ConversionFactor::approximate(1e300), Length);
test_unit!(
    HugeScalar,
    ConversionFactor::approximate(1e300),
    qtty_core::Dimensionless
);
test_unit!(
    TinyScalar,
    ConversionFactor::approximate(1e-300),
    qtty_core::Dimensionless
);
test_unit!(Tiny, ConversionFactor::approximate(1e-300), Length);
test_unit!(
    Percent,
    ConversionFactor::exact(1, 100),
    qtty_core::Dimensionless
);
test_unit!(ApproxLong, ConversionFactor::approximate(2.5), Length);
test_unit!(ApproxLong2, ConversionFactor::approximate(1.0), Length);
