// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Express the same astronomical distance in kilometers, light-years and AU.
//! The distance is an illustrative input. AU and light-year factors are defined constants.
//!
//! Requires the `astro` feature.
//!
//! ```sh
//! cargo run -p qtty --example 15_astronomy --features astro
//! ```

use qtty::{AstronomicalUnit, Kilometer, LightYear};

fn main() {
    let distance = LightYear::new(4.24);
    let astronomical_units: AstronomicalUnit = distance.to();
    let kilometers: Kilometer = distance.to();

    // Reference: 4.24 × 9 460 730 472 580 800 m / 149 597 870 700 m per AU.
    let expected_au = 268_142.166_837_f64;
    assert!((astronomical_units.value() - expected_au).abs() < 0.01);
    println!(
        "Illustrative stellar distance: {distance} = {astronomical_units:.2} = {kilometers:.2e}"
    );
}
