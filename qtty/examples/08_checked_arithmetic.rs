// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Compute with integer quantities where failed operations must be handled.
//! Select a rounding or saturation policy only where the application permits it.
//!
//! ```sh
//! cargo run -p qtty --example 08_checked_arithmetic
//! ```

use qtty::{
    i64::{Kilometer, Meter},
    ConversionError, LossyPolicy,
};

fn main() {
    // 1. Exact division and explicit rounding
    let distance = Meter::new(1_500);
    let segment = Kilometer::new(1);
    let exact = Meter::new(2_000).try_div(segment).unwrap();
    let fractional = distance.try_div(segment);
    let whole = distance
        .try_div_with(segment, LossyPolicy::Truncate)
        .unwrap();
    let nearest = distance.try_div_with(segment, LossyPolicy::Round).unwrap();
    assert_eq!(exact.value(), 2);
    assert_eq!(fractional, Err(ConversionError::PrecisionLoss));
    assert_eq!(whole.value(), 1);
    assert_eq!(nearest.value(), 2);
    println!("Segments covered: {exact} exactly for 2 km; {whole} whole or {nearest} rounded for {distance}");

    // 2. Final range and zero-divisor checks
    let overflow = Meter::new(i64::MAX).try_mul(Meter::new(2));
    let clamped = Meter::new(i64::MAX)
        .try_mul_with(Meter::new(2), LossyPolicy::Saturate)
        .unwrap();
    let zero_divisor = distance.try_div(Meter::new(0));
    assert_eq!(overflow, Err(ConversionError::Overflow));
    assert_eq!(clamped.value(), i64::MAX);
    assert_eq!(zero_divisor, Err(ConversionError::DivisionByZero));
    println!("Excess area: {overflow:?}; clamped area: {clamped}; zero divisor: {zero_divisor:?}");
}
