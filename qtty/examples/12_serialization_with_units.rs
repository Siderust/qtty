// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Label a quantity field with its unit in JSON. The adapter checks a supplied
//! symbol against the field type and also accepts an object with no unit field.
//!
//! Requires the `serde` feature.
//!
//! ```sh
//! cargo run -p qtty --example 12_serialization_with_units --features serde
//! ```

use qtty::{Meter, Second};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct SensorConfig {
    #[serde(with = "qtty::serde_with_unit")]
    max_range: Meter,
    // This field's unit is fixed by the schema.
    timeout_s: Second,
}

fn main() -> Result<(), serde_json::Error> {
    let config = SensorConfig {
        max_range: Meter::new(100.0),
        timeout_s: Second::new(2.0),
    };

    let json = serde_json::to_string_pretty(&config)?;
    let restored: SensorConfig = serde_json::from_str(&json)?;
    assert_eq!(restored, config);
    println!("{json}");

    // The adapter validates the symbol. Even a compatible unit needs an
    // explicit conversion before entering this fixed-meter schema.
    let wrong_symbol = r#"{"max_range":{"value":0.1,"unit":"km"},"timeout_s":2}"#;
    let error = serde_json::from_str::<SensorConfig>(wrong_symbol).unwrap_err();
    println!("Rejected symbol: {error}");

    let unit_omitted = r#"{"max_range":{"value":100},"timeout_s":2}"#;
    assert_eq!(serde_json::from_str::<SensorConfig>(unit_omitted)?, config);
    Ok(())
}
