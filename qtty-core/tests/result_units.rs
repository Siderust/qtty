// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Result-unit policy of `*` and `/` through the public API.
//!
//! Each test states the physical expectation independently of the
//! implementation (hand-computed values) and pins the result *type*.

#![allow(clippy::type_complexity)]

use qtty_core::angular::{Degree, Radian};
use qtty_core::length::{Kilometer, Kilometers, Meter, Meters, Millimeter};
use qtty_core::mass::{Kilogram, Kilograms};
use qtty_core::time::{Hour, Hours, Second, Seconds};
use qtty_core::units::dimensionless::{
    Airmasses, Albedo, Albedos, OpticalDepth, OpticalDepths, Ratio, Ratios, Transmittance,
    Transmittances,
};
use qtty_core::{ConversionFactor, Dimensionless, NominalUnit, Per, Prod, Quantity, Unit};

fn close(actual: f64, expected: f64) {
    let tol = 1e-12 * expected.abs().max(1.0);
    assert!(
        (actual - expected).abs() <= tol,
        "expected {expected}, got {actual}"
    );
}

/// A dimensionless unit of the generic kind with a non-unity factor (`1 % = 0.01`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Percent;
impl Unit for Percent {
    const FACTOR: ConversionFactor = ConversionFactor::exact(1, 100);
    type Dim = Dimensionless;
    type Kind = Dimensionless;
    const SYMBOL: &'static str = "%";
}
impl NominalUnit for Percent {}

// ─────────────────────────────────────────────────────────────────────────────
// The policy table
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn like_quantities_divide_into_a_ratio_whatever_their_units() {
    let r: Quantity<Ratio> = Meters::new(10.0) / Meters::new(4.0);
    close(r.value(), 2.5);
    let r: Quantity<Ratio> = Meters::new(500.0) / Kilometers::new(2.0);
    close(r.value(), 0.25);
    let r: Quantity<Ratio> = Kilometers::new(1.0) / Meters::new(500.0);
    close(r.value(), 2.0);
    let r: Quantity<Ratio> = Seconds::new(1800.0) / Hours::new(1.0);
    close(r.value(), 0.5);
    let r: Quantity<Ratio> = Quantity::<Degree>::new(90.0) / Quantity::<Radian>::new(1.0);
    close(r.value(), core::f64::consts::FRAC_PI_2);
}

#[test]
fn unlike_quantities_keep_a_structural_unit() {
    let v: Quantity<Per<Meter, Second>> = Meters::new(10.0) / Seconds::new(2.0);
    close(v.value(), 5.0);
    let v: Quantity<Per<Kilometer, Hour>> = Kilometers::new(72.0) / Hours::new(1.0);
    close(v.value(), 72.0);
    let a: Quantity<Prod<Meter, Meter>> = Meters::new(3.0) * Meters::new(4.0);
    close(a.value(), 12.0);
    let m: Quantity<Prod<Meter, Second>> = Meters::new(3.0) * Seconds::new(4.0);
    close(m.value(), 12.0);
}

#[test]
fn a_ratio_scales_a_quantity_without_changing_its_unit() {
    let a: Quantity<Meter> = Meters::new(10.0) * Ratios::new(2.0);
    close(a.value(), 20.0);
    let b: Quantity<Meter> = Ratios::new(2.0) * Meters::new(10.0);
    close(b.value(), 20.0);
    let c: Quantity<Meter> = Meters::new(10.0) / Ratios::new(4.0);
    close(c.value(), 2.5);
    // Structural units are scaled too.
    let v: Quantity<Per<Meter, Second>> = Quantity::new(6.0);
    let w: Quantity<Per<Meter, Second>> = v * Ratios::new(0.5);
    close(w.value(), 3.0);
}

#[test]
fn a_scalar_in_a_non_unity_unit_applies_its_factor() {
    let p = Quantity::<Percent>::new(25.0);
    let a: Quantity<Meter> = Meters::new(8.0) * p;
    close(a.value(), 2.0);
    let b: Quantity<Meter> = p * Meters::new(8.0);
    close(b.value(), 2.0);
    let c: Quantity<Meter> = Meters::new(8.0) / p;
    close(c.value(), 32.0);
    // scalar * scalar and scalar / scalar are canonical ratios.
    let d: Quantity<Ratio> = p * Quantity::<Percent>::new(50.0);
    close(d.value(), 0.125);
    let e: Quantity<Ratio> = p / Quantity::<Percent>::new(50.0);
    close(e.value(), 0.5);
    let f: Quantity<Ratio> = Ratios::new(3.0) * p;
    close(f.value(), 0.75);
}

#[test]
fn ratio_arithmetic_is_closed() {
    let a: Quantity<Ratio> = Ratios::new(3.0) * Ratios::new(2.0);
    close(a.value(), 6.0);
    let b: Quantity<Ratio> = Ratios::new(3.0) / Ratios::new(2.0);
    close(b.value(), 1.5);
}

#[test]
fn a_dimensionless_product_of_unlike_quantities_is_a_ratio() {
    // (10 m/s) * (0.5 s/m) = 5
    let v: Quantity<Per<Meter, Second>> = Meters::new(10.0) / Seconds::new(1.0);
    let w: Quantity<Per<Second, Meter>> = Seconds::new(0.5) / Meters::new(1.0);
    let r: Quantity<Ratio> = v * w;
    close(r.value(), 5.0);
}

// ─────────────────────────────────────────────────────────────────────────────
// Structural composition
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn cancelling_the_same_unit_needs_no_conversion() {
    let v = Meters::new(10.0) / Seconds::new(2.0);
    let d: Quantity<Meter> = v * Seconds::new(4.0);
    close(d.value(), 20.0);
    let d: Quantity<Meter> = Seconds::new(4.0) * v;
    close(d.value(), 20.0);
    let t: Quantity<Second> = Meters::new(20.0) / v;
    close(t.value(), 4.0);
}

#[test]
fn cancelling_differently_scaled_units_applies_the_factor() {
    // (10 m/s) * 1 h = 36 000 m
    let v = Meters::new(10.0) / Seconds::new(1.0);
    let d: Quantity<Meter> = v * Hours::new(1.0);
    close(d.value(), 36_000.0);
    // 1 km / (10 m/s) = 100 s
    let t: Quantity<Second> = Kilometers::new(1.0) / v;
    close(t.value(), 100.0);
    // (36 km/h) / (10 m/s) = 1
    let kmh: Quantity<Per<Kilometer, Hour>> = Quantity::new(36.0);
    let r: Quantity<Ratio> = kmh / v;
    close(r.value(), 1.0);
    // 1 m / (1 km/s) = 1e-3 s
    let ks: Quantity<Per<Kilometer, Second>> = Quantity::new(1.0);
    let t: Quantity<Second> = Meters::new(1.0) / ks;
    close(t.value(), 1e-3);
}

#[test]
fn uncancelled_structural_operands_compose() {
    let v: Quantity<Per<Meter, Second>> = Quantity::new(10.0);
    let f: Quantity<Per<Kilogram, Second>> = Quantity::new(2.0);
    let _: Quantity<Prod<Per<Meter, Second>, Per<Kilogram, Second>>> = v * f;
    let _: Quantity<Per<Per<Meter, Second>, Kilogram>> = v / Kilograms::new(5.0);
    let _: Quantity<Prod<Per<Meter, Second>, Meter>> = v * Meters::new(1.0);
    let a: Quantity<Per<Per<Meter, Second>, Second>> = v / Seconds::new(5.0);
    close(a.value(), 2.0);
    // Structural results convert to the equivalent named unit.
    let named: Quantity<Per<Meter, Prod<Second, Second>>> = a.to();
    close(named.value(), 2.0);
}

#[test]
fn nested_composition_round_trips() {
    let d = Meters::new(100.0);
    let t = Seconds::new(20.0);
    let m = Kilograms::new(3.0);
    let p = m * (d / t); // Prod<Kilogram, Per<Meter, Second>>
    close(p.value(), 15.0);
    // A product is not cancelled structurally; `to` names the equivalent unit.
    let quotient: Quantity<Per<Prod<Kilogram, Per<Meter, Second>>, Kilogram>> = p / m;
    let back: Quantity<Per<Meter, Second>> = quotient.to();
    close(back.value(), 5.0);
}

// ─────────────────────────────────────────────────────────────────────────────
// Scalar preservation
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn the_scalar_type_is_preserved() {
    let a: Quantity<Ratio, f32> =
        Quantity::<Meter, f32>::new(500.0) / Quantity::<Kilometer, f32>::new(2.0);
    assert!((a.value() - 0.25).abs() < 1e-7);
    let b: Quantity<Ratio, i64> =
        Quantity::<Kilometer, i64>::new(3) / Quantity::<Meter, i64>::new(1500);
    assert_eq!(b.value(), 2);
    let c: Quantity<Meter, i32> = Quantity::<Meter, i32>::new(6) * Quantity::<Ratio, i32>::new(7);
    assert_eq!(c.value(), 42);
}

// ─────────────────────────────────────────────────────────────────────────────
// Quantity kinds
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn a_named_kind_survives_scaling_by_a_scalar() {
    let a: Quantity<Albedo> = Albedos::new(0.5) / Ratios::new(2.0);
    close(a.value(), 0.25);
    let b: Quantity<Albedo> = Ratios::new(2.0) * Albedos::new(0.25);
    close(b.value(), 0.5);
    let c: Quantity<Transmittance> = Transmittances::new(0.5) * Quantity::<Percent>::new(50.0);
    close(c.value(), 0.25);
}

#[test]
fn quotients_and_products_of_named_kinds_are_new_generic_quantities() {
    let a: Quantity<Ratio> = Albedos::new(0.5) / OpticalDepths::new(2.0);
    close(a.value(), 0.25);
    let b: Quantity<Ratio> = Albedos::new(0.5) / Albedos::new(0.25);
    close(b.value(), 2.0);
    let c: Quantity<Ratio> = Albedos::new(0.5) * OpticalDepths::new(0.5);
    close(c.value(), 0.25);
    let d: Quantity<Ratio> = Ratios::new(1.0) / Airmasses::new(4.0);
    close(d.value(), 0.25);
}

#[test]
fn a_named_kind_is_only_recovered_by_an_explicit_interpretation() {
    let tau = OpticalDepths::new(0.5);
    let generic: Quantity<Ratio> = tau / OpticalDepths::new(1.0);
    let albedo: Quantity<Albedo> = generic.interpret_as::<Albedo>();
    close(albedo.value(), 0.5);
}

#[test]
fn a_named_kind_times_a_dimensionful_quantity_stays_structural() {
    let p: Quantity<Prod<Meter, OpticalDepth>> = Meters::new(2.0) * OpticalDepths::new(3.0);
    close(p.value(), 6.0);
    // `scale_by` keeps the receiver's unit.
    let m: Quantity<Meter> = Meters::new(2.0).scale_by(OpticalDepths::new(3.0));
    close(m.value(), 6.0);
}

#[test]
fn unlike_dimensions_never_become_a_ratio() {
    let _: Quantity<Per<Meter, Second>> = Meters::new(1.0) / Seconds::new(1.0);
    let _: Quantity<Per<Kilogram, Meter>> = Kilograms::new(1.0) / Meters::new(1.0);
}

// ─────────────────────────────────────────────────────────────────────────────
// Millimetres to kilometres: the scale is applied once
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn one_kilometre_per_millimetre() {
    let r: Quantity<Ratio> = Quantity::<Kilometer>::new(1.0) / Quantity::<Millimeter>::new(1.0);
    close(r.value(), 1_000_000.0);
}
