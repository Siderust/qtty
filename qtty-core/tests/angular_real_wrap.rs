// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Angular wrap helpers for `f32` and `f64` Real scalars.

use qtty_core::angular::{Degree, Radian, Turn};
use qtty_core::Quantity;

fn assert_in_pos(y: f64, full: f64) {
    assert!(
        y.is_nan() || (y >= 0.0 && y < full),
        "pos interval: {y} full={full}"
    );
}

fn assert_in_signed(y: f64, half: f64) {
    assert!(
        y.is_nan() || (y > -half && y <= half),
        "signed interval: {y} half={half}"
    );
}

#[test]
fn f64_turn_helpers_and_normalize() {
    type Deg = Quantity<Degree, f64>;
    assert!((Deg::full_turn().value() - 360.0).abs() < 1e-12);
    assert!((Deg::half_turn().value() - 180.0).abs() < 1e-12);
    assert!((Deg::quarter_turn().value() - 90.0).abs() < 1e-12);
    assert!((Quantity::<Turn, f64>::full_turn().value() - 1.0).abs() < 1e-12);
    assert!((Deg::new(370.0).normalize().value() - 10.0).abs() < 1e-12);
}

#[test]
fn f32_turn_helpers_and_normalize() {
    type Deg = Quantity<Degree, f32>;
    assert!((Deg::full_turn().value() - 360.0).abs() < 1e-5);
    assert!((Deg::new(370.0).normalize().value() - 10.0).abs() < 1e-5);
    assert!((Deg::new(190.0).wrap_to_signed_pi().value() - (-170.0)).abs() < 1e-4);
}

#[test]
fn f64_intervals_and_aliases() {
    type Deg = Quantity<Degree, f64>;
    let full = Deg::full_turn().value();
    let half = Deg::half_turn().value();
    let quarter = Deg::quarter_turn().value();
    for x in [
        0.0, 1.0, -1.0, 179.0, 180.0, 181.0, 359.0, 360.0, 720.0, -720.0, 1.0e6,
    ] {
        let q = Deg::new(x);
        assert_in_pos(q.wrap_pos().value(), full);
        assert_in_pos(q.wrap_to_unsigned_pi().value(), full);
        assert_in_signed(q.wrap_signed().value(), half);
        assert_in_signed(q.wrap_to_signed_pi().value(), half);
        let lo = q.wrap_signed_lo().value();
        assert!(lo.is_nan() || (lo >= -half && lo < half));
        let fold = q.wrap_quarter_fold().value();
        assert!(fold.is_nan() || fold.abs() <= quarter);
        assert!((q.wrap_pos().value() - q.normalize().value()).abs() < 1e-12);
    }
}

#[test]
fn f32_intervals() {
    type Deg = Quantity<Degree, f32>;
    let full = Deg::full_turn().value();
    let half = Deg::half_turn().value();
    for x in [0.0f32, -10.0, 180.0, 360.0, 720.0, -720.0, 1.0e5] {
        let q = Deg::new(x);
        let y = q.wrap_pos().value();
        assert!(y.is_nan() || (y >= 0.0 && y < full));
        let s = q.wrap_signed().value();
        assert!(s.is_nan() || (s > -half && s <= half));
    }
}

#[test]
fn separation_symmetry_f32_f64() {
    let a64 = Quantity::<Degree, f64>::new(10.0);
    let b64 = Quantity::<Degree, f64>::new(350.0);
    let sep64 = a64.signed_separation(b64);
    assert!((sep64.value() - 20.0).abs() < 1e-12);
    assert!((b64.signed_separation(a64).value() + sep64.value()).abs() < 1e-12);
    assert!((a64.abs_separation(b64).value() - sep64.abs().value()).abs() < 1e-12);

    let a32 = Quantity::<Degree, f32>::new(10.0);
    let b32 = Quantity::<Degree, f32>::new(350.0);
    let sep32 = a32.signed_separation(b32);
    assert!((sep32.value() - 20.0).abs() < 1e-5);
}

#[test]
fn idempotence_and_non_finite() {
    let a = Quantity::<Degree, f64>::new(400.0).normalize();
    assert!((a.normalize().value() - a.value()).abs() < 1e-12);
    assert!(Quantity::<Degree, f64>::new(f64::NAN)
        .normalize()
        .value()
        .is_nan());
    assert!(Quantity::<Degree, f32>::new(f32::INFINITY)
        .wrap_signed()
        .value()
        .is_nan());
    assert!(Quantity::<Degree, f32>::new(f32::NEG_INFINITY)
        .wrap_pos()
        .value()
        .is_nan());
}

#[test]
fn radians_boundaries_f64() {
    use core::f64::consts::{PI, TAU};
    type Rad = Quantity<Radian, f64>;
    assert!((Rad::new(PI).wrap_to_signed_pi().value() - PI).abs() < 1e-12);
    assert!(Rad::new(TAU).wrap_to_unsigned_pi().value().abs() < 1e-12);
    assert!((Rad::new(PI).fold_to_pi().value() - PI).abs() < 1e-12);
}

#[test]
fn adjacent_boundary_values_degrees_f64() {
    type Deg = Quantity<Degree, f64>;
    let just_below = Deg::new(360.0 - f64::EPSILON * 360.0).wrap_pos().value();
    assert!((0.0..360.0).contains(&just_below));
    let just_above = Deg::new(360.0 + f64::EPSILON * 360.0).wrap_pos().value();
    assert!((0.0..360.0).contains(&just_above));
    assert!((Deg::new(180.0).wrap_signed().value() - 180.0).abs() < 1e-12);
    let lo = Deg::new(-180.0).wrap_signed_lo().value();
    assert!((lo + 180.0).abs() < 1e-12 || (lo - 180.0).abs() < 1e-12 || lo >= -180.0);
}

#[cfg(feature = "astro")]
#[test]
fn astro_arcsecond_wrap_f32() {
    use qtty_core::angular::Arcsecond;
    let q = Quantity::<Arcsecond, f32>::new(1_296_000.0 + 30.0);
    let w = q.normalize();
    assert!((w.value() - 30.0).abs() < 1e-2);
}

#[test]
fn signed_zero_preserves_pos_wrap() {
    let z = Quantity::<Degree, f64>::new(-0.0).wrap_pos().value();
    assert!(z == 0.0 || z.is_nan());
}
