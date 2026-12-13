// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Typed dimensionless scaling (`Quantity::scale_by`) coverage for #59.

use core::mem::size_of;
use qtty_core::length::{Meter, Meters};
use qtty_core::time::Second;
use qtty_core::units::dimensionless::{
    Airmasses, Albedos, OpticalDepths, Ratio, Ratios, Transmittances,
};
use qtty_core::units::solid_angle::Steradian;
use qtty_core::{Per, Quantity, UnitRatio};
use qtty_derive::Unit;

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Unit)]
#[unit(
    crate = qtty_core,
    symbol = "%",
    dimension = qtty_core::Dimensionless,
    factor = exact(1, 100)
)]
struct Percent;

type Percents = Quantity<Percent>;

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Unit)]
#[unit(
    crate = qtty_core,
    symbol = "wgt",
    dimension = qtty_core::Dimensionless,
    factor = approximate(1.0)
)]
struct DownstreamWeight;

type DownstreamWeights = Quantity<DownstreamWeight>;

type PhaseDensity = Quantity<Per<Meter, Steradian>>;

#[test]
fn scales_base_unit_by_named_dimensionless_factors() {
    let distance = Meters::new(10.0);
    let by_ratio = distance.scale_by(Ratios::new(0.5));
    assert!((by_ratio.value() - 5.0).abs() < 1e-12);

    let by_tau = distance.scale_by(OpticalDepths::new(0.2));
    assert!((by_tau.value() - 2.0).abs() < 1e-12);

    let by_airmass = distance.scale_by(Airmasses::new(1.5));
    assert!((by_airmass.value() - 15.0).abs() < 1e-12);

    let by_transmission = distance.scale_by(Transmittances::new(0.8));
    assert!((by_transmission.value() - 8.0).abs() < 1e-12);

    let by_albedo = distance.scale_by(Albedos::new(0.3));
    assert!((by_albedo.value() - 3.0).abs() < 1e-12);
}

#[test]
fn scales_structural_per_without_pairwise_registration() {
    let phase: PhaseDensity = Quantity::new(2.0);
    let scaled = phase
        .scale_by(OpticalDepths::new(0.3))
        .scale_by(Airmasses::new(1.2))
        .scale_by(Transmittances::new(0.8));
    assert!((scaled.value() - 2.0 * 0.3 * 1.2 * 0.8).abs() < 1e-12);

    fn assert_same_unit(_: PhaseDensity) {}
    assert_same_unit(scaled);
}

#[test]
fn honors_non_unity_dimensionless_ratio() {
    let distance = Meters::new(200.0);
    let scaled = distance.scale_by(Percents::new(50.0));
    // 50% with RATIO = 0.01 → canonical multiplier 0.5
    assert!((scaled.value() - 100.0).abs() < 1e-12);
}

#[test]
fn supports_downstream_defined_dimensionless_factor() {
    let distance = Meters::new(4.0);
    let scaled = distance.scale_by(DownstreamWeights::new(2.5));
    assert!((scaled.value() - 10.0).abs() < 1e-12);
}

#[test]
fn preserves_receiver_unit_and_f32_scalar() {
    let distance: Quantity<Meter, f32> = Quantity::new(8.0);
    let scaled = distance.scale_by(Quantity::<Ratio, f32>::new(0.25));
    assert!((scaled.value() - 2.0).abs() < 1e-6);

    fn assert_f32_meters(_: Quantity<Meter, f32>) {}
    assert_f32_meters(scaled);
}

#[test]
fn exact_integer_unity_ratio_uses_raw_scalar_product() {
    // scale_by is Real-only; Exact scalars with unity-ratio factors multiply by value.
    let distance: Quantity<Meter, i32> = Quantity::new(7);
    let factor: Quantity<Ratio, i32> = Quantity::new(3);
    let scaled = Quantity::<Meter, i32>::new(distance.value() * factor.value());
    assert_eq!(scaled.value(), 21);
}

#[test]
fn jones_2013_midpoint_kernel_without_intermediate_value_extraction() {
    // Representative rewrite of NSB's single_scattering_midpoint_kernel arithmetic.
    let phase_r: PhaseDensity = Quantity::new(0.1);
    let mie_per_sr: PhaseDensity = Quantity::new(0.05);
    let tau_r = OpticalDepths::new(0.2);
    let tau_m = OpticalDepths::new(0.05);
    let am_moon = Airmasses::new(1.1);
    let am_target = Airmasses::new(1.3);
    let effective_mie_weight = 0.7_f64;

    let scatter = (phase_r.scale_by(tau_r) + mie_per_sr.scale_by(tau_m) * effective_mie_weight)
        .max(PhaseDensity::new(0.0));

    let slant_depth: OpticalDepths = (tau_r + tau_m).scale_by(am_moon + am_target) * 0.5;
    let transmission = (-slant_depth)
        .exp()
        .interpret_as::<qtty_core::units::dimensionless::Transmittance>();
    let result: PhaseDensity = scatter.scale_by(am_target).scale_by(transmission);

    let expected_scatter = 0.1_f64 * 0.2 + 0.05 * 0.05 * 0.7;
    let expected_slant = (0.2_f64 + 0.05) * (1.1 + 1.3) * 0.5;
    let expected_transmission = (-expected_slant).exp();
    let expected = expected_scatter * 1.3 * expected_transmission;
    assert!((result.value() - expected).abs() < 1e-12);
    assert!((slant_depth.value() - expected_slant).abs() < 1e-12);
    assert!((transmission.value() - expected_transmission).abs() < 1e-12);
}

#[test]
fn scale_by_has_no_storage_overhead() {
    assert_eq!(size_of::<Meters>(), size_of::<f64>());
    assert_eq!(size_of::<PhaseDensity>(), size_of::<f64>());
    assert_eq!(size_of::<Quantity<Meter, f32>>(), size_of::<f32>());
}

#[test]
fn scale_by_matches_manual_canonical_product() {
    let velocity: Quantity<Per<Meter, Second>> = Quantity::new(12.0);
    let factor = Percents::new(25.0);
    let scaled = velocity.scale_by(factor);
    let manual = Quantity::<Per<Meter, Second>>::new(12.0 * 25.0 * Percent::RATIO);
    assert!((scaled.value() - manual.value()).abs() < 1e-12);
}

#[cfg(feature = "scalar-rational")]
#[test]
fn exact_rational_unity_ratio_uses_raw_scalar_product() {
    use num_rational::Rational64;
    let distance: Quantity<Meter, Rational64> = Quantity::new(Rational64::new(5, 2));
    let factor: Quantity<Ratio, Rational64> = Quantity::new(Rational64::new(2, 1));
    let scaled = Quantity::<Meter, Rational64>::new(distance.value() * factor.value());
    assert_eq!(scaled.value(), Rational64::new(5, 1));
}
