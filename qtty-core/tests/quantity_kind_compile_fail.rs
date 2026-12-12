// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Compile-fail coverage for scientific quantity-kind compatibility.

#![cfg(feature = "std")]

#[test]
fn incompatible_quantity_kinds_are_rejected() {
    std::env::set_current_dir(env!("CARGO_MANIFEST_DIR"))
        .expect("qtty-core manifest dir should exist during trybuild runs");
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/fixtures/quantity_kind/optical_depth_to_albedo.rs");
    cases.compile_fail("tests/fixtures/quantity_kind/optical_depth_eq_albedo.rs");
    cases.compile_fail("tests/fixtures/quantity_kind/ratio_to_optical_depth.rs");
}
