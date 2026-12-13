// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Choose a scalar based on sample precision, sign and range.
//! The stored representation is part of the quantity type.
//!
//! ```sh
//! cargo run -p qtty --example 07_scalar_types
//! ```

use qtty::{f32, i64, u32, unit, Meter, Quantity};

fn main() {
    // Floating point represents fractions. f32 uses less storage and has fewer
    // significant digits than the default f64.
    let compact = f32::Meter::new(16_777_216.0) + f32::Meter::new(1.0);
    let wide = Meter::new(16_777_216.0) + Meter::new(1.0);
    assert_eq!(compact.value(), 16_777_216.0);
    assert_eq!(wide.value(), 16_777_217.0);
    println!("After adding 1 m: {compact} (f32), {wide} (f64)");

    // Embedded counter readings use unsigned whole millimeters. Signed
    // quantities allow offsets on either side of the zero position.
    let sample = Quantity::<unit::Millimeter, u32>::new(6_000);
    let meters: u32::Meter = sample.try_to().expect("whole meters within u32");
    let offset = i64::Meter::new(-2) + i64::Meter::new(5);
    assert_eq!(meters.value(), 6);
    assert_eq!(offset.value(), 3);
    println!("Counter: {sample} = {meters}; net offset: {offset}");
}
