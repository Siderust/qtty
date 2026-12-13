// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Round-trip an angle through SQL Server's Tiberius column adapter in memory.
//! A floating-point column stores the number. The schema fixes its unit.
//!
//! ```sh
//! cargo run -p qtty --example 20_tiberius_integration --features tiberius
//! ```

use qtty::Degree;
use tiberius::{ColumnData, FromSql, ToSql};

fn main() {
    let altitude = Degree::new(30.0);
    let ColumnData::F64(Some(value)) = altitude.to_sql() else {
        panic!("expected a non-null FLOAT column");
    };
    let column = ColumnData::F64(Some(value));
    let restored = Degree::from_sql(&column).unwrap();
    assert_eq!(restored, Some(altitude));
    assert_eq!(
        Degree::<f64>::from_sql(&ColumnData::F64(None)).unwrap(),
        None
    );
    println!("SQL column {column:?} represents {altitude}");
}
