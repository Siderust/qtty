// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Quantity-kind compatibility coverage for #61.

use core::mem::size_of;
use qtty_core::length::{Kilometer, Meter, Meters};
use qtty_core::time::Second;
use qtty_core::units::angular::{Degree, Degrees, Radian};
use qtty_core::units::dimensionless::{
    Albedo, OpticalDepth, OpticalDepths, Ratio, Ratios, Transmittance, Transmittances,
};
use qtty_core::{Per, Quantity, Unit};

#[cfg(feature = "land-area")]
use qtty_core::units::area::{Hectares, SquareMeters};

#[test]
fn same_kind_length_conversions_remain_available() {
    let meters = Meters::new(1000.0);
    let kilometers = meters.to::<Kilometer>();
    assert!((kilometers.value() - 1.0).abs() < 1e-12);
    let back: Meters = kilometers.to();
    assert!((back.value() - 1000.0).abs() < 1e-12);
}

#[test]
fn same_kind_angle_conversions_remain_available() {
    let deg = Degrees::new(180.0);
    let rad = deg.to::<Radian>();
    assert!((rad.value() - core::f64::consts::PI).abs() < 1e-12);
}

#[test]
fn structural_velocity_conversions_share_dimension_kind() {
    let v_mps: Quantity<Per<Meter, Second>> = Quantity::new(10.0);
    let v_kmps: Quantity<Per<Kilometer, Second>> = v_mps.to();
    assert!((v_kmps.value() - 0.01).abs() < 1e-12);
}

#[cfg(feature = "land-area")]
#[test]
fn structural_area_converts_to_named_area_unit() {
    let area = SquareMeters::new(10_000.0);
    let hectares: Hectares = area.to();
    assert!((hectares.value() - 1.0).abs() < 1e-12);
}

#[test]
fn dimensional_arithmetic_is_independent_of_quantity_kind() {
    // Kind checks apply to conversions/comparisons, not to UnitMul/UnitDiv.
    let distance = Meters::new(10.0);
    let duration = Quantity::<Second>::new(2.0);
    let velocity: Quantity<Per<Meter, Second>> = distance / duration;
    assert!((velocity.value() - 5.0).abs() < 1e-12);

    let area = distance * distance;
    assert!((area.value() - 100.0).abs() < 1e-12);
}

#[test]
fn scale_by_still_accepts_distinct_dimensionless_kinds() {
    let distance = Meters::new(10.0);
    let scaled = distance
        .scale_by(OpticalDepths::new(0.5))
        .scale_by(Transmittances::new(0.8));
    assert!((scaled.value() - 4.0).abs() < 1e-12);
}

#[test]
fn beer_lambert_style_exp_uses_explicit_interpret_as() {
    let tau = OpticalDepths::new(0.5);
    let transmission: Transmittances = (-tau).exp().interpret_as::<Transmittance>();
    assert!((transmission.value() - (-0.5_f64).exp()).abs() < 1e-12);
}

#[test]
fn downstream_custom_kind_is_extensible() {
    #[derive(Clone, Copy, Debug, PartialEq, PartialOrd, qtty_derive::Unit)]
    #[unit(
        crate = qtty_core,
        symbol = "η",
        dimension = qtty_core::Dimensionless,
        factor = approximate(1.0),
        kind = QuantumEfficiency
    )]
    struct QuantumEfficiency;

    let qe = Quantity::<QuantumEfficiency>::new(0.9);
    // Same-kind identity conversion works.
    let same = qe.to::<QuantumEfficiency>();
    assert!((same.value() - 0.9).abs() < 1e-12);

    // A generic dimensionless unit uses the default kind of its dimension and
    // therefore interconverts with `Ratio`.
    #[derive(Clone, Copy, Debug, PartialEq, PartialOrd, qtty_derive::Unit)]
    #[unit(
        crate = qtty_core,
        symbol = "%",
        dimension = qtty_core::Dimensionless,
        factor = exact(1, 100)
    )]
    struct Percent;

    let percent = Quantity::<Percent>::new(50.0);
    let ratio: Ratios = percent.to();
    assert!((ratio.value() - 0.5).abs() < 1e-12);
}

#[test]
fn f32_scalar_preserved_under_kind_compatible_conversion() {
    let meters: Quantity<Meter, f32> = Quantity::new(2000.0);
    let kilometers: Quantity<Kilometer, f32> = meters.to();
    assert!((kilometers.value() - 2.0).abs() < 1e-6);
}

#[test]
fn kind_markers_are_zero_sized() {
    assert_eq!(size_of::<OpticalDepth>(), 0);
    assert_eq!(size_of::<Albedo>(), 0);
    assert_eq!(size_of::<Ratio>(), 0);
    assert_eq!(size_of::<OpticalDepths>(), size_of::<f64>());
    assert_eq!(size_of::<Quantity<Meter, f32>>(), size_of::<f32>());
}

#[test]
fn named_dimensionless_kinds_are_distinct() {
    assert_ne!(
        std::any::TypeId::of::<OpticalDepth>(),
        std::any::TypeId::of::<Albedo>()
    );
    fn kind_of<U: Unit>() -> core::any::TypeId {
        core::any::TypeId::of::<U::Kind>()
    }
    assert_ne!(kind_of::<OpticalDepth>(), kind_of::<Albedo>());
    assert_eq!(kind_of::<Meter>(), kind_of::<Kilometer>());
    assert_eq!(kind_of::<Degree>(), kind_of::<Radian>());
}
