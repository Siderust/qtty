// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Explore representative optional unit families. Enable the individual family
//! features used by your application. This survey uses the all-units bundle.
//!
//! Requires the `all-units` feature.
//!
//! ```sh
//! cargo run -p qtty --example 17_unit_catalog --features all-units
//! ```

use qtty::angular_rate::AngularRate;
use qtty::{unit, Degree, Second};
use qtty::{
    AstronomicalUnit, Foot, Hectare, Hertz, Joule, Kilogram, Kilometer, LightYear, Meter,
    NauticalMile, SolarLuminosity, SolarMass, SquareMeter, Watt,
};

fn main() {
    // 1. Navigation, customary lengths and land area
    let nautical = NauticalMile::new(1.0);
    let feet = Foot::new(10.0);
    let plot = Hectare::new(1.0);
    let nautical_km: Kilometer = nautical.to();
    let meters: Meter = feet.to();
    let area: SquareMeter = plot.to();
    assert!((nautical_km.value() - 1.852).abs() < 1e-12);
    assert!((meters.value() - 3.048).abs() < 1e-12);
    assert!((area.value() - 10_000.0).abs() < 1e-9);
    println!("{nautical} = {nautical_km}, {feet} = {meters}, {plot} = {area}");

    // 2. A motor rotating at an idealized constant rate
    let frequency = Hertz::new(2.0);
    let rate = Degree::new(720.0) / Second::new(1.0);
    let radians: AngularRate<unit::Radian, unit::Second> = rate.to();
    assert!((radians.value() - 4.0 * core::f64::consts::PI).abs() < 1e-12);
    println!("Motor at {frequency}: {radians:.3}");

    // 3. Astronomy and fundamental physics
    let mass: Kilogram = SolarMass::new(1.0).to();
    let power: Watt = SolarLuminosity::new(1.0).to();
    let light_year: AstronomicalUnit = LightYear::new(1.0).to();
    let energy: Joule = qtty::Electronvolt::new(1.0).to();
    assert!(mass.value() > 1.9e30 && mass.value() < 2.0e30);
    assert!((power.value() / 3.828e26 - 1.0).abs() < 1e-12);
    println!("Solar mass {mass:.4e}; solar luminosity {power:.4e}; 1 ly = {light_year:.2}; 1 eV = {energy:.4e}");

    // 4. Instrument readings across the remaining opt-in families.
    // Illuminance is photometric; radiance measures radiant power by area
    // and solid angle. The units encode different physical dimensions.
    let illuminance: qtty::Lux = qtty::Kilolux::new(1.0).to();
    let radiance = qtty::WattPerSquareMeterSteradian::new(0.5_f64);
    let sample: qtty::Mole = qtty::Millimole::new(25.0).to();
    let voltage: qtty::Volt = qtty::Millivolt::new(850.0).to();
    let density: qtty::KilogramPerCubicMeter = qtty::GramPerCubicCentimeter::new(1.0).to();
    let reference_duration: qtty::Day = qtty::JulianYear::new(1.0).to();
    assert!((illuminance.value() - 1_000.0).abs() < 1e-12);
    assert!((sample.value() - 0.025).abs() < 1e-12);
    assert!((voltage.value() - 0.85).abs() < 1e-12);
    assert!((density.value() - 1_000.0).abs() < 1e-12);
    assert!((reference_duration.value() - 365.25).abs() < 1e-12);
    println!("Light: {illuminance}, {radiance}; sample: {sample}, {density}; sensor: {voltage}");
    println!("Julian year: {reference_duration}");
}
