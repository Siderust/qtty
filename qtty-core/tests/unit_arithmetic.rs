// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Tests for the stable unit arithmetic layer (UnitDiv / UnitMul).

use qtty_core::units::length::{Kilometer, Meter};
use qtty_core::units::mass::Kilogram;
use qtty_core::units::time::Second;
use qtty_core::*;

// ─────────────────────────────────────────────────────────────────────────────
// U / U → typed dimensionless quotient Per<U, U>
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn same_unit_division_gives_typed_dimensionless_meter() {
    let a = Quantity::<Meter>::new(10.0);
    let b = Quantity::<Meter>::new(4.0);
    let ratio: Quantity<Per<Meter, Meter>> = a / b;
    assert!((ratio.value() - 2.5).abs() < 1e-12);
}

#[test]
fn same_unit_division_gives_typed_dimensionless_second() {
    let a = Quantity::<Second>::new(100.0);
    let b = Quantity::<Second>::new(50.0);
    let ratio: Quantity<Per<Second, Second>> = a / b;
    assert!((ratio.value() - 2.0).abs() < 1e-12);
}

#[test]
fn same_unit_division_gives_typed_dimensionless_kilogram() {
    let a = Quantity::<Kilogram>::new(6.0);
    let b = Quantity::<Kilogram>::new(3.0);
    let ratio: Quantity<Per<Kilogram, Kilogram>> = a / b;
    assert!((ratio.value() - 2.0).abs() < 1e-12);
}

#[test]
fn same_unit_quotient_is_the_canonical_ratio() {
    use qtty_core::units::dimensionless::Ratio;
    let q = Quantity::<Meter>::new(10.0) / Quantity::<Meter>::new(4.0);
    let r: Quantity<Ratio> = q.to();
    assert_eq!(r.value(), 2.5);
}

// ─────────────────────────────────────────────────────────────────────────────
// N / (N / D) → D
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn numerator_divided_by_per_gives_denominator() {
    let distance = Quantity::<Meter>::new(10.0);
    let velocity: Quantity<Per<Meter, Second>> = Quantity::new(2.0); // 2 m/s
    let time: Quantity<Second> = distance / velocity;
    assert!((time.value() - 5.0).abs() < 1e-12);
}

#[test]
fn kilometer_divided_by_velocity_gives_time() {
    let distance = Quantity::<Kilometer>::new(100.0);
    let velocity: Quantity<Per<Kilometer, Second>> = Quantity::new(50.0);
    let time: Quantity<Second> = distance / velocity;
    assert!((time.value() - 2.0).abs() < 1e-12);
}

// ─────────────────────────────────────────────────────────────────────────────
// N / D → Per<N, D>  (cross-unit division)
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn cross_unit_division_meter_second() {
    let d = Quantity::<Meter>::new(100.0);
    let t = Quantity::<Second>::new(10.0);
    let v: Quantity<Per<Meter, Second>> = d / t;
    assert!((v.value() - 10.0).abs() < 1e-12);
}

#[test]
fn cross_unit_division_kilometer_second() {
    let d = Quantity::<Kilometer>::new(50.0);
    let t = Quantity::<Second>::new(10.0);
    let v: Quantity<Per<Kilometer, Second>> = d / t;
    assert!((v.value() - 5.0).abs() < 1e-12);
}

#[test]
fn cross_unit_division_kilogram_meter() {
    let mass = Quantity::<Kilogram>::new(10.0);
    let length = Quantity::<Meter>::new(2.0);
    let density: Quantity<Per<Kilogram, Meter>> = mass / length;
    assert!((density.value() - 5.0).abs() < 1e-12);
}

// ─────────────────────────────────────────────────────────────────────────────
// Per<N, D> * D → N  and  D * Per<N, D> → N
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn per_times_denominator_gives_numerator() {
    let velocity: Quantity<Per<Meter, Second>> = Quantity::new(5.0);
    let time = Quantity::<Second>::new(10.0);
    let distance: Quantity<Meter> = velocity * time;
    assert!((distance.value() - 50.0).abs() < 1e-12);
}

#[test]
fn denominator_times_per_gives_numerator() {
    let velocity: Quantity<Per<Meter, Second>> = Quantity::new(5.0);
    let time = Quantity::<Second>::new(10.0);
    let distance: Quantity<Meter> = time * velocity;
    assert!((distance.value() - 50.0).abs() < 1e-12);
}

#[test]
fn per_times_denominator_commutative() {
    let rate: Quantity<Per<Kilometer, Second>> = Quantity::new(3.0);
    let t = Quantity::<Second>::new(7.0);
    let d1: Quantity<Kilometer> = rate * t;
    let d2: Quantity<Kilometer> = t * rate;
    assert!((d1.value() - d2.value()).abs() < 1e-12);
    assert!((d1.value() - 21.0).abs() < 1e-12);
}

// ─────────────────────────────────────────────────────────────────────────────
// A * B → Prod<A, B>  (plain multiplication fallback)
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn plain_multiplication_meter_meter() {
    let a = Quantity::<Meter>::new(4.0);
    let b = Quantity::<Meter>::new(5.0);
    let product: Quantity<Prod<Meter, Meter>> = a * b;
    assert!((product.value() - 20.0).abs() < 1e-12);
}

#[test]
fn plain_multiplication_meter_second() {
    let a = Quantity::<Meter>::new(3.0);
    let b = Quantity::<Second>::new(4.0);
    let product: Quantity<Prod<Meter, Second>> = a * b;
    assert!((product.value() - 12.0).abs() < 1e-12);
}

#[test]
fn plain_multiplication_converts_to_named_unit() {
    use qtty_core::units::area::SquareMeter;
    let a = Quantity::<Meter>::new(4.0);
    let b = Quantity::<Meter>::new(5.0);
    let area: Quantity<SquareMeter> = (a * b).to();
    assert!((area.value() - 20.0).abs() < 1e-12);
}

// ─────────────────────────────────────────────────────────────────────────────
// Custom units participate without any registration
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum CustomLengthA {}
impl Unit for CustomLengthA {
    const FACTOR: qtty_core::ConversionFactor = qtty_core::ConversionFactor::approximate(1.0);
    type Dim = Length;
    type Kind = Length;
    const SYMBOL: &'static str = "cla";
}
impl NominalUnit for CustomLengthA {}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum CustomLengthB {}
impl Unit for CustomLengthB {
    const FACTOR: qtty_core::ConversionFactor = qtty_core::ConversionFactor::approximate(10.0);
    type Dim = Length;
    type Kind = Length;
    const SYMBOL: &'static str = "clb";
}
impl NominalUnit for CustomLengthB {}

#[test]
fn custom_unit_same_division_is_typed_dimensionless() {
    let a = Quantity::<CustomLengthA>::new(10.0);
    let b = Quantity::<CustomLengthA>::new(5.0);
    let ratio: Quantity<Per<CustomLengthA, CustomLengthA>> = a / b;
    assert!((ratio.value() - 2.0).abs() < 1e-12);
}

#[test]
fn custom_unit_cross_division() {
    let a = Quantity::<CustomLengthA>::new(100.0);
    let b = Quantity::<CustomLengthB>::new(10.0);
    let ratio: Quantity<Per<CustomLengthA, CustomLengthB>> = a / b;
    assert!((ratio.value() - 10.0).abs() < 1e-12);
}

#[test]
fn custom_unit_cross_multiplication() {
    let a = Quantity::<CustomLengthA>::new(3.0);
    let b = Quantity::<CustomLengthB>::new(4.0);
    let product: Quantity<Prod<CustomLengthA, CustomLengthB>> = a * b;
    assert!((product.value() - 12.0).abs() < 1e-12);
}

#[test]
fn custom_unit_self_multiplication() {
    let a = Quantity::<CustomLengthA>::new(3.0);
    let b = Quantity::<CustomLengthA>::new(4.0);
    let product: Quantity<Prod<CustomLengthA, CustomLengthA>> = a * b;
    assert!((product.value() - 12.0).abs() < 1e-12);
}

#[test]
fn custom_unit_composes_with_builtin_units() {
    let distance = Quantity::<Meter>::new(10.0);
    let custom = Quantity::<CustomLengthA>::new(2.0);
    let ratio: Quantity<Per<Meter, CustomLengthA>> = distance / custom;
    assert!((ratio.value() - 5.0).abs() < 1e-12);

    let product: Quantity<Prod<CustomLengthA, Kilometer>> =
        Quantity::<CustomLengthA>::new(3.0) * Quantity::<Kilometer>::new(4.0);
    assert!((product.value() - 12.0).abs() < 1e-12);

    let speed: Quantity<Per<CustomLengthB, Second>> =
        Quantity::<CustomLengthB>::new(6.0) / Quantity::<Second>::new(3.0);
    let back: Quantity<CustomLengthB> = speed * Quantity::<Second>::new(3.0);
    assert!((back.value() - 6.0).abs() < 1e-12);
}

// ─────────────────────────────────────────────────────────────────────────────
// Structural operands
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn structural_numerator_divides_by_nominal_denominator() {
    // (m/s) / s : acceleration as a structural quotient.
    let v: Quantity<Per<Meter, Second>> = Quantity::new(30.0);
    let a: Quantity<Per<Per<Meter, Second>, Second>> = v / Quantity::<Second>::new(10.0);
    assert!((a.value() - 3.0).abs() < 1e-12);
}

#[test]
fn structural_quotient_divides_by_itself() {
    let v: Quantity<Per<Meter, Second>> = Quantity::new(30.0);
    let w: Quantity<Per<Meter, Second>> = Quantity::new(10.0);
    let r: Quantity<Per<Per<Meter, Second>, Per<Meter, Second>>> = v / w;
    assert!((r.value() - 3.0).abs() < 1e-12);

    // Prod of nominal units is nominal: SquareMeter / SquareMeter.
    let p: Quantity<Prod<Meter, Meter>> = Quantity::new(8.0);
    let q: Quantity<Prod<Meter, Meter>> = Quantity::new(2.0);
    let r: Quantity<Per<Prod<Meter, Meter>, Prod<Meter, Meter>>> = p / q;
    assert!((r.value() - 4.0).abs() < 1e-12);
}

// ─────────────────────────────────────────────────────────────────────────────
// Dimensionless quotients: factor semantics
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn mixed_unit_quotient_keeps_stored_number_and_exact_factor() {
    use qtty_core::units::dimensionless::Ratio;
    // 500 m / 2 km: the operator divides stored numbers and does not convert.
    let q = Quantity::<Meter>::new(500.0) / Quantity::<Kilometer>::new(2.0);
    assert_eq!(q.value(), 250.0);
    // The unit `Per<m, km>` has factor 1/1000, so the canonical ratio is 0.25.
    let r: Quantity<Ratio> = q.to();
    assert!((r.value() - 0.25).abs() < 1e-15);
    // `ratio_to` is the kind-checked single-step equivalent.
    let r2: Quantity<Ratio> =
        Quantity::<Meter>::new(500.0).ratio_to(Quantity::<Kilometer>::new(2.0));
    assert!((r2.value() - 0.25).abs() < 1e-15);
}

#[test]
fn inverse_trig_applies_the_dimensionless_unit_factor() {
    let ratio = Quantity::<Meter>::new(1.0) / Quantity::<Meter>::new(2.0);
    let asin = ratio.asin_angle();
    let acos = ratio.acos_angle();
    assert!((asin.value() - core::f64::consts::FRAC_PI_6).abs() < 1e-12);
    assert!((acos.value() - core::f64::consts::FRAC_PI_3).abs() < 1e-12);
    let unit = Quantity::<Meter>::new(1.0) / Quantity::<Meter>::new(1.0);
    assert!((unit.atan_angle().value() - core::f64::consts::FRAC_PI_4).abs() < 1e-12);

    // Per<km, m> stored 5e-4 denotes 0.5.
    let q = Quantity::<Kilometer>::new(1.0) / Quantity::<Meter>::new(2000.0);
    assert!((q.asin_angle().value() - core::f64::consts::FRAC_PI_6).abs() < 1e-12);
}

#[test]
fn transcendental_functions_apply_the_dimensionless_unit_factor() {
    // m / km storing 500 denotes 0.5.
    let q = Quantity::<Meter>::new(500.0) / Quantity::<Kilometer>::new(1.0);
    assert!((q.exp().value() - 0.5_f64.exp()).abs() < 1e-12);
    assert!((q.ln().value() - 0.5_f64.ln()).abs() < 1e-12);
    assert!((q.powi(2).value() - 0.25).abs() < 1e-12);
    let e = Quantity::<Meter>::new(2000.0) / Quantity::<Kilometer>::new(1.0); // stored 2000, denotes 2
    assert!((q.powf(e).value() - 0.5_f64.powf(2.0)).abs() < 1e-12);
}

// ─────────────────────────────────────────────────────────────────────────────
// Compile-time type assignment checks
// ─────────────────────────────────────────────────────────────────────────────

/// Compile-time check: U / U → Per<U, U>, preserving the scalar type.
fn _check_u_div_u_typed() {
    fn assert_per(_: Quantity<Per<Meter, Meter>>) {}
    assert_per(Quantity::<Meter>::new(1.0) / Quantity::<Meter>::new(1.0));
    fn assert_per_f32(_: Quantity<Per<Meter, Meter>, f32>) {}
    assert_per_f32(Quantity::<Meter, f32>::new(1.0) / Quantity::<Meter, f32>::new(1.0));
    fn assert_per_i32(_: Quantity<Per<Meter, Meter>, i32>) {}
    assert_per_i32(Quantity::<Meter, i32>::new(4) / Quantity::<Meter, i32>::new(2));
}

/// Compile-time check: N / (N / D) → D
fn _check_n_div_per_n_d() {
    fn assert_second(_: Quantity<Second>) {}
    assert_second(Quantity::<Meter>::new(1.0) / Quantity::<Per<Meter, Second>>::new(1.0));
}

/// Compile-time check: N / D → Per<N, D>
fn _check_cross_div() {
    fn assert_per_m_s(_: Quantity<Per<Meter, Second>>) {}
    assert_per_m_s(Quantity::<Meter>::new(1.0) / Quantity::<Second>::new(1.0));
}

/// Compile-time check: Per<N, D> * D → N  and  D * Per<N, D> → N
fn _check_per_mul_recovery() {
    fn assert_meter(_: Quantity<Meter>) {}
    assert_meter(Quantity::<Per<Meter, Second>>::new(1.0) * Quantity::<Second>::new(1.0));
    assert_meter(Quantity::<Second>::new(1.0) * Quantity::<Per<Meter, Second>>::new(1.0));
}

/// Compile-time check: A * B → Prod<A, B>
fn _check_prod_fallback() {
    fn assert_prod_m_m(_: Quantity<Prod<Meter, Meter>>) {}
    assert_prod_m_m(Quantity::<Meter>::new(1.0) * Quantity::<Meter>::new(1.0));

    fn assert_prod_m_s(_: Quantity<Prod<Meter, Second>>) {}
    assert_prod_m_s(Quantity::<Meter>::new(1.0) * Quantity::<Second>::new(1.0));
}
