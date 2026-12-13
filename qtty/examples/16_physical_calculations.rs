// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Compute the translational kinetic energy of a cart using the classical
//! formula E = mv²/2. Convert the resulting composite unit to joules.
//!
//! ```sh
//! cargo run -p qtty --example 16_physical_calculations
//! ```

use qtty::{Joule, Kilogram, Meter, Second};

fn main() {
    let cart = Kilogram::new(12.0_f64);
    let speed = Meter::new(10.0) / Second::new(2.0);
    let energy: Joule = (cart * (speed * speed) / 2.0).to();

    assert!((energy.value() - 150.0).abs() < 1e-12);
    println!("Cart of mass {cart}, moving at {speed}: {energy} of kinetic energy");
}
