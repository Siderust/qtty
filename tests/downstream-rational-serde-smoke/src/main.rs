// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Downstream Serde smoke for rational quantities.
//!
//! Depends on public `qtty` with `serde` + `scalar-rational` only. The direct
//! `num-rational` dependency is **without** the `serde` feature, so a successful
//! round-trip proves qtty forwards `num-rational/serde` rather than relying on
//! consumer-side feature unification.

use num_rational::{Rational32, Rational64};
use qtty::unit::Meter;
use qtty::Quantity;

fn main() {
    // `Meter` here is the unit marker from `qtty::unit` (not the root quantity alias).
    let q64 = Quantity::<Meter, Rational64>::new(Rational64::new(1, 2));
    let json64 = serde_json::to_string(&q64).expect("serialize Rational64 quantity");
    assert_eq!(json64, "[1,2]");
    let back64: Quantity<Meter, Rational64> =
        serde_json::from_str(&json64).expect("deserialize Rational64 quantity");
    assert_eq!(back64.value(), Rational64::new(1, 2));

    let q32 = Quantity::<Meter, Rational32>::new(Rational32::new(3, 4));
    let json32 = serde_json::to_string(&q32).expect("serialize Rational32 quantity");
    assert_eq!(json32, "[3,4]");
    let back32: Quantity<Meter, Rational32> =
        serde_json::from_str(&json32).expect("deserialize Rational32 quantity");
    assert_eq!(back32.value(), Rational32::new(3, 4));

    println!("rational serde smoke ok");
}
