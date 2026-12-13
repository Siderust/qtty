// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Round-trip typed measurements through a JSON schema that fixes each field’s unit.
//! Serde’s default quantity representation is the numeric scalar.
//!
//! Requires the `serde` feature.
//!
//! ```sh
//! cargo run -p qtty --example 11_serialization --features serde
//! ```

use qtty::velocity::Velocity;
use qtty::{unit, Kilometer, Meter, Second};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Trip {
    distance_m: Meter,
    elapsed_s: Second,
    mean_speed_m_per_s: Velocity<unit::Meter, unit::Second>,
    checkpoint_m: Option<Meter>,
}

fn main() -> Result<(), serde_json::Error> {
    // Normalize to the schema's units before writing the record.
    let distance_m = Kilometer::new(1.5).to::<unit::Meter>();
    let elapsed_s = Second::new(300.0);
    let sample = Trip {
        distance_m,
        elapsed_s,
        mean_speed_m_per_s: distance_m / elapsed_s,
        checkpoint_m: None,
    };

    let json = serde_json::to_string_pretty(&sample)?;
    let restored: Trip = serde_json::from_str(&json)?;
    assert_eq!(restored, sample);
    assert_eq!(serde_json::to_value(restored.mean_speed_m_per_s)?, 5.0);
    assert!(serde_json::to_value(&restored)?["checkpoint_m"].is_null());
    assert!(serde_json::from_str::<Meter>(r#""1500 m""#).is_err());
    println!("{json}");
    Ok(())
}
