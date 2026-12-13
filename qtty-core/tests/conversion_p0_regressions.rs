// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Regression tests for PR #72 review findings (issue #62).
//!
//! Expectations are independent SI / exact-arithmetic references.

use qtty_core::convert::{
    apply_unit_ratio_f64, try_apply_unit_ratio_f64, ConversionError, ConversionFactor, LossyPolicy,
};
use qtty_core::length::{Kilometer, Meter};
use qtty_core::{Quantity, Unit};

#[test]
fn frexp_avoids_intermediate_overflow_to_representable_result() {
    // value * (src/dst) = 1e-300 * (1e300 / 1e-300) = 1e300
    let out = try_apply_unit_ratio_f64(1e-300, 1e300, 1e-300).unwrap();
    assert!(out.is_finite());
    assert!((out - 1e300).abs() / 1e300 < 1e-12);
}

#[test]
fn frexp_avoids_intermediate_underflow_to_representable_result() {
    // value * (src/dst) = 1e300 * (1e-300 / 1e300) = 1e-300
    let out = try_apply_unit_ratio_f64(1e300, 1e-300, 1e300).unwrap();
    assert!(out.is_finite() && out != 0.0);
    assert!((out - 1e-300).abs() / 1e-300 < 1e-12);
}

#[test]
fn ordinary_apply_identity_preserves_signed_zero() {
    let neg0 = -0.0_f64;
    let out = apply_unit_ratio_f64(neg0, 1.0, 1.0);
    assert!(out.to_bits() == neg0.to_bits());
}

#[test]
fn try_to_detects_subnormal_flush_underflow_on_unit_scale() {
    // Smallest positive subnormal metre cannot survive /1000 into kilometres.
    let q = Quantity::<Meter, f64>::new(f64::from_bits(1));
    assert_eq!(
        q.try_to::<Kilometer>().unwrap_err(),
        ConversionError::Underflow
    );
}

#[test]
fn exact_policy_rejects_approximate_half_factor_above_2_pow_53() {
    // Approximate 0.5 cannot establish exactness for Exact policy (SYS-007).
    // Mathematical product 9007199254740993 * 0.5 is not an integer.
    let q = Quantity::<Meter, i64>::new(9_007_199_254_740_993);
    // Custom approximate half-metre unit.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct HalfMeter;
    impl Unit for HalfMeter {
        const FACTOR: ConversionFactor = ConversionFactor::Approximate(0.5);
        const RATIO: f64 = 0.5;
        type Dim = qtty_core::Length;
        type Kind = qtty_core::Length;
        const SYMBOL: &'static str = "½m";
    }
    assert_eq!(
        q.try_to_with::<HalfMeter>(LossyPolicy::Exact).unwrap_err(),
        ConversionError::PrecisionLoss
    );
}

#[test]
fn exact_factor_preserves_values_above_2_pow_53() {
    let v = (1_i64 << 53) + 3;
    let q = Quantity::<Kilometer, i64>::new(v);
    assert_eq!(q.try_to::<Meter>().unwrap().value(), v * 1000);
}

#[test]
fn muldiv_via_quantity_when_intermediate_would_overflow() {
    // i128::MAX/2 metres * 3/2 via Exact factor 3/2 relative (custom).
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct ThreeHalvesMeter;
    impl Unit for ThreeHalvesMeter {
        const FACTOR: ConversionFactor = ConversionFactor::Exact {
            numerator: 3,
            denominator: 2,
        };
        const RATIO: f64 = 1.5;
        type Dim = qtty_core::Length;
        type Kind = qtty_core::Length;
        const SYMBOL: &'static str = "1.5m";
    }
    let v = i128::MAX / 2;
    let q = Quantity::<ThreeHalvesMeter, i128>::new(v);
    // Convert to metres: value * (3/2) / 1 = value*3/2
    let out = q.try_to_with::<Meter>(LossyPolicy::Truncate).unwrap();
    assert_eq!(out.value(), (i128::MAX / 2) + (i128::MAX / 4));
}

#[test]
fn saturate_applies_to_final_result_via_quantity() {
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct ThreeHalvesMeter;
    impl Unit for ThreeHalvesMeter {
        const FACTOR: ConversionFactor = ConversionFactor::Exact {
            numerator: 3,
            denominator: 2,
        };
        const RATIO: f64 = 1.5;
        type Dim = qtty_core::Length;
        type Kind = qtty_core::Length;
        const SYMBOL: &'static str = "1.5m";
    }
    let q = Quantity::<ThreeHalvesMeter, i128>::new(i128::MAX);
    let out = q.try_to_with::<Meter>(LossyPolicy::Saturate).unwrap();
    assert_eq!(out.value(), i128::MAX);
}

#[test]
fn try_to_default_is_exact_for_integers() {
    let m = Quantity::<Meter, i32>::new(1500);
    assert_eq!(
        m.try_to::<Kilometer>().unwrap_err(),
        ConversionError::PrecisionLoss
    );
}

#[test]
fn float_try_to_with_rejects_lossy_policy() {
    let m = Quantity::<Meter, f64>::new(1500.0);
    assert_eq!(
        m.try_to_with::<Kilometer>(LossyPolicy::Truncate)
            .unwrap_err(),
        ConversionError::UnsupportedPolicy
    );
}

#[test]
fn kilometre_metre_factors_are_exact() {
    assert_eq!(
        Meter::FACTOR,
        ConversionFactor::Exact {
            numerator: 1,
            denominator: 1
        }
    );
    assert_eq!(
        Kilometer::FACTOR,
        ConversionFactor::Exact {
            numerator: 1000,
            denominator: 1
        }
    );
}

#[cfg(feature = "scalar-rational")]
mod rational {
    use super::*;
    use num_rational::Rational64;

    #[test]
    fn exact_rational_half_metre_to_kilometre() {
        let q = Quantity::<Meter, Rational64>::new(Rational64::new(1, 2));
        let km = q.try_to::<Kilometer>().unwrap();
        assert_eq!(km.value(), Rational64::new(1, 2000));
    }

    #[test]
    fn rational_rejects_truncate_policy() {
        let q = Quantity::<Meter, Rational64>::new(Rational64::new(1, 2));
        assert_eq!(
            q.try_to_with::<Kilometer>(LossyPolicy::Truncate)
                .unwrap_err(),
            ConversionError::UnsupportedPolicy
        );
    }
}
