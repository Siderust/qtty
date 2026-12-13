// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Build a Diesel filter with a typed length as the parameter. The SQL schema
//! fixes the column's unit. Executing the filter requires a configured backend.
//!
//! ```sh
//! cargo run -p qtty --example 19_diesel_integration --features diesel
//! ```

use diesel::prelude::*;
use qtty::{Kilometer, Meter};

diesel::table! {
    stations (id) {
        id -> Integer,
        elevation_m -> Double,
    }
}

fn main() {
    let minimum: Meter = Kilometer::new(1.5).to();
    let _query = stations::table.filter(stations::elevation_m.ge(minimum));
    assert!((minimum.value() - 1_500.0).abs() < 1e-12);
    println!("Built elevation filter with a threshold of {minimum}");
}
