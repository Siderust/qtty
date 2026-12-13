// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Compute the translational kinetic energy of a cart using the classical
//! formula E = mv²/2. Keep the result in its evaluated composite unit.
//!
//! ```sh
//! cargo run -p qtty --example 16_physical_calculations
//! ```

use qtty::{Kilogram, Meter, Second};

fn main() {
    let cart = Kilogram::new(12.0_f64);
    let speed = Meter::new(10.0) / Second::new(2.0);
    let energy = cart * (speed * speed) / 2.0;

    // The product stores its value in kg·(m/s)². A named Joule conversion
    // currently uses a different mass scale and would give the wrong value.
    assert!((energy.value() - 150.0).abs() < 1e-12);
    println!(
        "Cart of mass {cart}, moving at {speed}: {:.1} kg·m²/s²",
        energy.value()
    );
}
