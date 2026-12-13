// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Store a fixed set of sampling offsets and sum a vector of leg lengths.
//! The array is available in const contexts and the vector uses allocation.
//!
//! ```sh
//! cargo run -p qtty --example 14_quantity_collections
//! ```

use qtty::{Meter, Second};

const OFFSETS: [Second; 4] = qtty::qtty_vec!(Second; 0.0, 15.0, 30.0, 45.0);

fn main() {
    let traverses = qtty::qtty_vec!(vec Meter; 15.0, 20.0, 25.0);
    let total: Meter = traverses.iter().copied().sum();
    let elapsed = OFFSETS[3] - OFFSETS[0];
    assert!((total.value() - 60.0).abs() < 1e-12);
    assert!((elapsed.value() - 45.0).abs() < 1e-12);
    println!(
        "Surveyed {total} over {elapsed} with {} samples",
        OFFSETS.len()
    );
}
