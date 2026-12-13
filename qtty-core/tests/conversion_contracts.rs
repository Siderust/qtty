// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Independent reference and boundary tests for numerical conversion contracts
//! (issue #62 / QTY-002 / SYS-007).
//!
//! Expected values are derived from SI definitions and exact integer arithmetic,
//! not from reading back the conversion implementation under test.

use qtty_core::convert::{ConversionError, LossyPolicy};
use qtty_core::length::{Kilometer, Meter};
use qtty_core::Quantity;

// ── Independent SI references ────────────────────────────────────────────────

#[test]
fn kilometre_to_metre_f64_matches_si() {
    // SI: 1 km = 1000 m (exact).
    let km = Quantity::<Kilometer, f64>::new(1.25);
    let m = km.to::<Meter>();
    assert!((m.value() - 1250.0).abs() < 1e-12);
}

#[test]
fn degree_to_radian_matches_pi_definition() {
    use qtty_core::angular::{Degree, Radian};
    // 180° = π rad by definition of the degree.
    let deg = Quantity::<Degree, f64>::new(180.0);
    let rad = deg.to::<Radian>();
    assert!((rad.value() - core::f64::consts::PI).abs() < 1e-12);
}

#[test]
fn identity_preserves_i64_near_max() {
    let v = i64::MAX - 7;
    let q = Quantity::<Meter, i64>::new(v);
    let out = q.try_to::<Meter>().unwrap();
    assert_eq!(out.value(), v);
}

#[test]
fn identity_preserves_above_2_pow_53() {
    // 2^53 + 3 is not exactly representable in f64; identity must not round-trip
    // through f64.
    let v: i64 = (1_i64 << 53) + 3;
    let q = Quantity::<Meter, i64>::new(v);
    assert_eq!(q.try_to::<Meter>().unwrap().value(), v);
}

#[test]
fn kilometre_to_metre_i32_exact_integer_path() {
    // 7 km = 7000 m by exact integer scaling (1000:1), not f64 approximation.
    let km = Quantity::<Kilometer, i32>::new(7);
    assert_eq!(km.try_to::<Meter>().unwrap().value(), 7000);
}

// ── Boundary / negative cases ────────────────────────────────────────────────

#[test]
fn one_kilometre_into_i8_metres_overflows() {
    let km = Quantity::<Kilometer, i8>::new(1);
    assert_eq!(km.try_to::<Meter>().unwrap_err(), ConversionError::Overflow);
}

#[test]
fn one_kilometre_into_i8_metres_saturates_when_requested() {
    let km = Quantity::<Kilometer, i8>::new(1);
    let m = km.try_to_with::<Meter>(LossyPolicy::Saturate).unwrap();
    assert_eq!(m.value(), i8::MAX);
}

#[test]
fn finite_f64_to_out_of_range_f32_overflows() {
    let q = Quantity::<Meter, f64>::new(1e40);
    assert_eq!(q.try_cast::<f32>().unwrap_err(), ConversionError::Overflow);
}

#[test]
fn finite_f64_to_f32_underflow() {
    let q = Quantity::<Meter, f64>::new(1e-50);
    assert_eq!(q.try_cast::<f32>().unwrap_err(), ConversionError::Underflow);
}

#[test]
fn f32_try_to_overflow_on_extreme_ratio() {
    let km = Quantity::<Kilometer, f32>::new(f32::MAX);
    assert_eq!(km.try_to::<Meter>().unwrap_err(), ConversionError::Overflow);
}

#[test]
fn signed_unsigned_limits_u32() {
    let m = Quantity::<Meter, u32>::new(1500);
    assert_eq!(
        m.try_to::<Kilometer>().unwrap_err(),
        ConversionError::PrecisionLoss
    );
    assert_eq!(
        m.try_to_with::<Kilometer>(LossyPolicy::Truncate)
            .unwrap()
            .value(),
        1
    );
    let km = Quantity::<Kilometer, u32>::new(u32::MAX);
    assert_eq!(km.try_to::<Meter>().unwrap_err(), ConversionError::Overflow);
}

#[test]
fn exact_policy_rejects_fractional_metre_to_kilometre() {
    let m = Quantity::<Meter, i32>::new(1500);
    assert_eq!(
        m.try_to_with::<Kilometer>(LossyPolicy::Exact).unwrap_err(),
        ConversionError::PrecisionLoss
    );
}

#[test]
fn round_policy_half_away_from_zero() {
    let m = Quantity::<Meter, i32>::new(1500);
    assert_eq!(
        m.try_to_with::<Kilometer>(LossyPolicy::Round)
            .unwrap()
            .value(),
        2
    );
    let m = Quantity::<Meter, i32>::new(1499);
    assert_eq!(
        m.try_to_with::<Kilometer>(LossyPolicy::Round)
            .unwrap()
            .value(),
        1
    );
}

#[test]
fn subnormal_f64_identity_cast() {
    let v = f64::from_bits(1); // smallest positive subnormal
    let q = Quantity::<Meter, f64>::new(v);
    let out = q.try_cast::<f64>().unwrap();
    assert_eq!(out.value().to_bits(), v.to_bits());
}

#[test]
fn nan_and_infinity_propagate_on_ordinary_to() {
    let nan = Quantity::<Meter, f64>::new(f64::NAN).to::<Kilometer>();
    assert!(nan.value().is_nan());
    let inf = Quantity::<Meter, f64>::new(f64::INFINITY).to::<Kilometer>();
    assert!(inf.value().is_infinite());
}

#[test]
fn try_to_rejects_finite_to_infinite_f64() {
    // Yottametre scale is 1e24; 1e300 Ym → metres overflows f64.
    use qtty_core::length::Yottameter;
    let q = Quantity::<Yottameter, f64>::new(1e300);
    assert_eq!(q.try_to::<Meter>().unwrap_err(), ConversionError::Overflow);
}

// ── Scientific kind preservation (runtime smoke; compile-fail covers rejection)

#[test]
fn try_to_preserves_kind_compatible_units() {
    use qtty_core::units::dimensionless::Ratios;
    let r = Ratios::new(2.0_f64);
    // Identity kind-compatible conversion.
    let same = r
        .try_to::<qtty_core::units::dimensionless::Ratio>()
        .unwrap();
    assert_eq!(same.value(), 2.0);
}

#[test]
fn scale_by_non_unity_ratio_still_normalizes() {
    // Custom dimensionless unit with RATIO = 0.01 (percent-like).
    #[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
    struct Percent;
    impl qtty_core::Unit for Percent {
        const FACTOR: qtty_core::ConversionFactor = qtty_core::ConversionFactor::approximate(0.01);
        type Dim = qtty_core::Dimensionless;
        type Kind = Percent;
        const SYMBOL: &'static str = "%";
    }
    impl qtty_core::QuantityKind for Percent {}

    let metres = Quantity::<Meter, f64>::new(200.0);
    let factor = Quantity::<Percent, f64>::new(50.0); // 50% → 0.5
    let scaled = metres.scale_by(factor);
    assert!((scaled.value() - 100.0).abs() < 1e-12);
}
