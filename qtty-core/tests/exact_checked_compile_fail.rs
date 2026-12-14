// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Compile-fail coverage for Exact checked negation on unsigned scalars.

#![cfg(feature = "std")]

#[test]
fn u32_try_neg_is_unavailable() {
    std::env::set_current_dir(env!("CARGO_MANIFEST_DIR"))
        .expect("qtty-core manifest dir should exist during trybuild runs");
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/fixtures/exact_checked/u32_try_neg.rs");
}
