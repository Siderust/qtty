// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Compare lengths through a canonical dimensionless ratio. Division applies
//! both units’ scales as part of the operation and retains the input scalar type.
//!
//! ```sh
//! cargo run -p qtty --example 04_ratios
//! ```

use qtty::{dimensionless::Ratios, unit::Ratio, Quantity};

use qtty::{i64, Kilometer, Meter, Millimeter};

fn main() {
    let examples: [(Ratios, f64, &str); 4] = [
        (Kilometer::new(1.0) / Meter::new(500.0), 2.0, "1 km / 500 m"),
        (
            Meter::new(500.0) / Kilometer::new(2.0),
            0.25,
            "500 m / 2 km",
        ),
        (
            Kilometer::new(1.0) / Millimeter::new(1.0),
            1e6,
            "1 km / 1 mm",
        ),
        (Meter::new(1.0) / Meter::new(2.0), 0.5, "1 m / 2 m"),
    ];
    for (ratio, expected, expression) in examples {
        assert!((ratio.value() - expected).abs() <= 1e-12 * expected);
        println!("{expression} = {ratio}");
    }

    // Unit scaling comes before integer truncation. Use try_div to require exactness.
    let exact: Quantity<Ratio, i64> = i64::Kilometer::new(1) / i64::Meter::new(500);
    let truncated: Quantity<Ratio, i64> = i64::Meter::new(500) / i64::Kilometer::new(2);
    assert_eq!(exact.value(), 2);
    assert_eq!(truncated.value(), 0);
    println!("Integer ratios: {exact} (exact), {truncated} (truncated toward zero)");
}
