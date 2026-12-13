// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Keep fractional dimensions exact with Rational64. Its reduced numerator and
//! denominator must fit in signed 64-bit components. Rational arithmetic accepts exact factors.
//!
//! Requires the `scalar-rational` feature.
//!
//! ```sh
//! cargo run -p qtty --example 09_rational_quantities --features scalar-rational
//! ```

use num_rational::Rational64;
use qtty::{unit::Ratio, Kilometer, LossyPolicy, Meter, Quantity};

fn main() {
    let ribbon = Meter::new(Rational64::new(1, 3));
    let ribbon_km: Kilometer<Rational64> = ribbon.try_to().unwrap();
    let segment = Meter::new(Rational64::new(1, 2));
    let fraction: Quantity<Ratio, Rational64> =
        ribbon.try_div_with(segment, LossyPolicy::Exact).unwrap();
    assert_eq!(ribbon_km.value(), Rational64::new(1, 3_000));
    assert_eq!(fraction.value(), Rational64::new(2, 3));
    println!("Ribbon: {ribbon} = {ribbon_km}; fraction of {segment}: {fraction}");
}
