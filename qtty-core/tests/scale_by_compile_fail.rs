// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Compile-fail coverage for `Quantity::scale_by`.

#![cfg(feature = "std")]

#[test]
fn scale_by_rejects_dimensionful_factors() {
    std::env::set_current_dir(env!("CARGO_MANIFEST_DIR"))
        .expect("qtty-core manifest dir should exist during trybuild runs");
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/fixtures/scale_by/dimensionful_factor.rs");
}
