// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Define a survey grid unit and a derived survey rate using the facade.
//! The rate dimension is composed from length and time in qtty’s fixed dimensional basis.
//!
//! ```sh
//! cargo run -p qtty --example 13_custom_units
//! ```

use qtty::velocity::Velocity;
use qtty::{unit, Meter, Per, Quantity, Second, SquareMeter, Unit};

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Unit)]
#[unit(crate = qtty, symbol = "cell", dimension = qtty::Length, factor = exact(25))]
struct Cell;

type Cells = Quantity<Cell>;
type SurveyRate = Per<Cell, unit::Second>;

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Unit)]
#[unit(crate = qtty, symbol = "cell/min", dimension = <SurveyRate as Unit>::Dim, factor = exact(5, 12))]
struct CellsPerMinute;

fn main() {
    // 1. Arithmetic works with the downstream unit and built-in units.
    let width = Cells::new(2.0);
    let length = Meter::new(30.0);
    let area: SquareMeter = (width * length).to();
    let relative_width = width / Meter::new(25.0);
    assert!((area.value() - 1_500.0).abs() < 1e-12);
    assert!((relative_width.value() - 2.0).abs() < 1e-12);

    // 2. A named unit can share the dimension of a composed rate.
    let rate = width / Second::new(60.0);
    let named = rate.to::<CellsPerMinute>();
    let si: Velocity<unit::Meter, unit::Second> = named.to();
    assert!((named.value() - 2.0).abs() < 1e-12);
    assert!((si.value() - 5.0 / 6.0).abs() < 1e-12);
    println!(
        "Plot area: {area}; survey rate: {} {} ({si:.3})",
        named.value(),
        CellsPerMinute::SYMBOL
    );
}
