// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Compare a generic scale factor with a named physical fraction.
//! The fraction’s kind survives scaling by a ratio. Domain bounds still belong to the caller.
//!
//! ```sh
//! cargo run -p qtty --example 05_dimensionless_kinds
//! ```

use qtty::dimensionless::Ratios;
use qtty::{unit, Meter, Transmittance, Watt};

fn main() {
    let half: Ratios = Meter::new(1.0) / Meter::new(2.0);
    let beam_width = Meter::new(8.0) * half;

    // Interpretation declares what the number means in this model.
    let transmission = half.interpret_as::<unit::Transmittance>();
    let aged: Transmittance = transmission * half;
    let transmitted = Watt::new(120.0).scale_by(aged);
    let relative_transmission: Ratios = aged / transmission;

    // Conversion preserves the kind. The following would fail to compile:
    // let albedo = transmission.to::<unit::Albedo>();
    assert!((beam_width.value() - 4.0).abs() < 1e-12);
    assert!((transmitted.value() - 30.0).abs() < 1e-12);
    assert!((relative_transmission.value() - 0.5).abs() < 1e-12);
    println!(
        "Half-width: {beam_width}; filter transmittance: {aged}; transmitted power: {transmitted}"
    );
}
