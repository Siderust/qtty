// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Wrap a heading, compute shortest angular separation and work with typed
//! trigonometric inputs and outputs.
//!
//! ```sh
//! cargo run -p qtty --example 06_angles_and_trigonometry
//! ```

use qtty::{unit, Degree, Meter, Radian, Turn};

fn main() {
    let heading: Degree = Degree::new(370.0).wrap_signed();
    let separation: Degree = Degree::new(45.0).abs_separation(Degree::new(350.0));
    let full_turn: Turn = Degree::new(360.0).to::<unit::Turn>();
    let radians: Radian = Degree::new(180.0).to();

    // In a right triangle, rise / slope length is the sine of the incline.
    let incline: Degree = (Meter::new(1.0) / Meter::new(2.0))
        .asin_angle()
        .to::<unit::Degree>();
    assert!((heading.value() - 10.0).abs() < 1e-12);
    assert!((separation.value() - 55.0).abs() < 1e-12);
    assert!((full_turn - Turn::new(1.0)).value().abs() < 1e-12);
    assert!((radians.value() - core::f64::consts::PI).abs() < 1e-12);
    assert!((incline.value() - 30.0).abs() < 1e-12);
    assert!((incline.sin() - 0.5).abs() < 1e-12);
    println!(
        "Heading {heading}; separation {separation}; incline {incline:.1}; 180° = {radians:.6}"
    );
}
