// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Compute average speed and recover the original distance and duration.
//! Calculate the area and volume of a rectangular tank from its dimensions.
//!
//! ```sh
//! cargo run -p qtty --example 03_dimensional_arithmetic
//! ```

use qtty::dimensionless::Ratios;
use qtty::velocity::Velocity;
use qtty::{unit, CubicMeter, Kilometer, Meter, Second, SquareMeter};

fn main() {
    // 1. Speed and cancellation
    let distance = Kilometer::new(100.0);
    let elapsed = Second::new(3_600.0);
    let speed = distance / elapsed;
    let recovered: Kilometer = speed * elapsed;
    let recovered_time: Second = Meter::new(100_000.0) / speed;
    let km_per_hour: Velocity<unit::Kilometer, unit::Hour> = speed.to();
    let comparison: Ratios = speed / km_per_hour;

    println!("{distance} in {elapsed}: {speed:.6} = {km_per_hour:.2}");
    println!("Recovered {recovered:.2} and {recovered_time:.2}; speed ratio {comparison}");
    assert!((recovered.value() - 100.0).abs() < 1e-12);
    assert!((recovered_time.value() - 3_600.0).abs() < 1e-9);
    assert!((km_per_hour.value() - 100.0).abs() < 1e-12);
    assert!((comparison.value() - 1.0).abs() < 1e-12);

    // 2. Area and volume
    let width = Meter::new(4.0);
    let length = Meter::new(5.0);
    let depth = Meter::new(3.0);
    let floor = width * length;
    let area: SquareMeter = floor.to();
    let volume: CubicMeter = (floor * depth).to();
    println!("Tank floor: {area}; capacity: {volume}");
    assert!((area.value() - 20.0).abs() < 1e-12);
    assert!((volume.value() - 60.0).abs() < 1e-12);
}
