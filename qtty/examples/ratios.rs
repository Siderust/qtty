// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Derived-unit example: typed dimensionless quotients and ratios.

use qtty::dimensionless::Ratios;
use qtty::{Kilometer, Meter, Radian, Second};

fn main() {
    // A quotient of like quantities is a canonical `Ratio`.
    let half: Ratios = Meter::new(1.0_f64) / Meter::new(2.0);
    assert!((half.value() - 0.5).abs() < 1e-12);

    // Inverse trigonometry accepts any dimensionless quantity and returns a typed angle.
    let angle: Radian = (Second::new(1.0) / Second::new(1.0)).asin_angle();
    assert!((angle.value() - core::f64::consts::FRAC_PI_2).abs() < 1e-12);

    // Mixed units need no explicit conversion: the scale factor is part of the division.
    let r: Ratios = Meter::new(500.0) / Kilometer::new(2.0);
    assert!((r.value() - 0.25).abs() < 1e-15);
}
