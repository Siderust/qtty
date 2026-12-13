// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Combine two distance measurements expressed in different units.
//! Use explicit conversion and compare equivalent quantities without changing their stored units.
//!
//! ```sh
//! cargo run -p qtty --example 02_unit_conversions
//! ```

use qtty::{unit, Kilometer, Meter};

fn main() {
    let course = Kilometer::new(2.0);
    let detour = Meter::new(250.0);

    // Addition uses a common unit. Convert the detour to the unit of the course.
    let total = course + detour.to::<unit::Kilometer>();
    let original_in_meters: Meter = course.to();
    assert!(course.eq_unit(&Meter::new(2_000.0)));
    assert!((total.value() - 2.25).abs() < 1e-12);
    println!("Course: {course} ({original_in_meters}); with {detour} detour: {total}");
}
