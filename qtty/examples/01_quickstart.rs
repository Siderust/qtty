// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Find the average speed for a trip and present it in meters per second.
//!
//! ```sh
//! cargo run -p qtty --example 01_quickstart
//! ```

use qtty::velocity::Velocity;
use qtty::{unit, Hour, Kilometer};

fn main() {
    let first_leg = Kilometer::new(54.0);
    let second_leg = Kilometer::new(36.0);
    let elapsed = Hour::new(1.5);
    let distance = first_leg + second_leg;
    let average_speed = distance / elapsed;

    // Change the presentation units at the output boundary.
    let meters_per_second: Velocity<unit::Meter, unit::Second> = average_speed.to();
    println!("{distance} in {elapsed}: {average_speed} ({meters_per_second:.2})");
    assert!((meters_per_second.value() - 50.0 / 3.0).abs() < 1e-12);
}
