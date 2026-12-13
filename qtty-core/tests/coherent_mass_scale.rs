// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

use qtty_core::energy::{Joule, Joules};
use qtty_core::force::Newton;
use qtty_core::length::{Meter, Meters};
use qtty_core::mass::{Grams, Kilogram, Kilograms};
use qtty_core::power::Watt;
use qtty_core::pressure::Pascal;
use qtty_core::time::{Second, Seconds};
use qtty_core::Quantity;

#[test]
fn kinetic_energy_is_in_joules_for_gram_and_kilogram_inputs() {
    // SI Brochure, table 4: 1 J = 1 kg·m²·s⁻².
    let speed = Meters::new(10.0) / Seconds::new(2.0);
    let from_kg: Joules = (Kilograms::new(12.0) * (speed * speed) / 2.0).to();
    let from_g: Joules = (Grams::new(12_000.0) * (speed * speed) / 2.0).to();

    assert_eq!(from_kg.value(), 150.0);
    assert_eq!(from_g.value(), 150.0);
}

#[test]
fn kilogram_based_mechanical_units_convert_exactly() {
    let mass = Quantity::<Kilogram, i64>::new(6);
    let span = Quantity::<Meter, i64>::new(2);
    let second = Quantity::<Second, i64>::new(1);
    let acceleration = span / (second * second);
    let force = mass * acceleration;
    let work = force * span;
    let area = span * span;

    assert_eq!(force.try_to::<Newton>().unwrap().value(), 12);
    assert_eq!(work.try_to::<Joule>().unwrap().value(), 24);
    assert_eq!((work / second).try_to::<Watt>().unwrap().value(), 24);
    assert_eq!((force / area).try_to::<Pascal>().unwrap().value(), 3);
}

#[cfg(feature = "density")]
#[test]
fn kilogram_per_cubic_meter_matches_the_named_density_unit() {
    use qtty_core::density::KilogramPerCubicMeter;

    let meter = Quantity::<Meter, i64>::new(1);
    let density = Quantity::<Kilogram, i64>::new(1_000) / (meter * meter * meter);

    assert_eq!(
        density.try_to::<KilogramPerCubicMeter>().unwrap().value(),
        1_000
    );
}
