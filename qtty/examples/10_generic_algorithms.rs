// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Reuse one midpoint calculation for compatible positions in different units
//! and either floating-point representation.
//!
//! ```sh
//! cargo run -p qtty --example 10_generic_algorithms
//! ```

use qtty::{Kilometer, Length, Meter, Quantity, Real, Unit};

fn midpoint<U, V, S>(start: Quantity<U, S>, finish: Quantity<V, S>) -> Quantity<U, S>
where
    U: Unit<Dim = Length>,
    V: Unit<Dim = Length, Kind = U::Kind>,
    S: Real,
{
    // Express the offset in the start unit before averaging it.
    start + (finish.to::<U>() - start) / (S::ONE + S::ONE)
}

fn main() {
    let marker = midpoint(Kilometer::new(1.0_f64), Meter::new(2_000.0));
    let compact = midpoint(Meter::new(1_000.0_f32), Kilometer::new(2.0));
    assert!((marker.value() - 1.5).abs() < 1e-12);
    assert!((compact.value() - 1_500.0).abs() < 1e-4);
    println!("Midpoint: {marker} (f64) or {compact} (f32)");
}
