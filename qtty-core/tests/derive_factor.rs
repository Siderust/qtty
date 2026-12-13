// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Compile-pass and compile-fail contracts of the `#[derive(Unit)]` factor DSL.
//!
//! Exactness is declared explicitly (`exact`, `pow10`, `approximate`, or a
//! named `ConversionFactor` constant) and never inferred from literal syntax;
//! invalid factors are rejected at compile time.

#![cfg(feature = "std")]

#[test]
fn derive_factor_declarations() {
    std::env::set_current_dir(env!("CARGO_MANIFEST_DIR"))
        .expect("qtty-core manifest dir should exist during trybuild runs");
    let cases = trybuild::TestCases::new();
    cases.pass("tests/fixtures/derive_factor/pass/*.rs");
    cases.compile_fail("tests/fixtures/derive_factor/fail/*.rs");
}
