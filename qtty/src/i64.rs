// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Re-exports of quantity types specialized to `i64` scalar.
//!
//! This module provides type aliases for all unit types using `i64` as the
//! underlying scalar type. Integer quantities provide compile-time unit safety
//! for discrete values (timestamps, counters, high-precision integer measurements, etc.).
//!
//! Integer quantities support basic arithmetic but **not** unit conversion via
//! [`to()`](crate::Quantity::to). Use [`try_to()`](crate::Quantity::try_to) or
//! [`try_to_with()`](crate::Quantity::try_to_with) for fallible conversion.
//!
//! # Example
//!
//! ```rust
//! use qtty::i64::{Meter, Nanosecond};
//!
//! let distance: Meter = Meter::new(1_000_000);
//! let time: Nanosecond = Nanosecond::new(500_000_000);
//! ```

macro_rules! _alias {
    ($($unit:ident),+ $(,)?) => {
        $(pub type $unit = $crate::Quantity<$crate::unit::$unit, i64>;)+
    };
}

crate::__qtty_invoke_all_inventories!(_alias);
crate::__qtty_invoke_optional_inventories!(_alias);
crate::dimensionless_units!(_alias);
