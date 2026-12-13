// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Compile-pass and compile-fail coverage of the result-unit policy documented
//! in `qtty_core::unit_arithmetic`.

#![cfg(feature = "std")]

#[test]
fn result_unit_policy_compiles_and_rejects_invalid_operations() {
    std::env::set_current_dir(env!("CARGO_MANIFEST_DIR"))
        .expect("qtty-core manifest dir should exist during trybuild runs");
    let cases = trybuild::TestCases::new();
    cases.pass("tests/fixtures/result_unit/pass/policy.rs");
    cases.compile_fail("tests/fixtures/result_unit/fail/quotient_to_named_kind.rs");
    cases.compile_fail("tests/fixtures/result_unit/fail/exp_of_dimensionful.rs");
    cases.compile_fail("tests/fixtures/result_unit/fail/add_quotient_to_length.rs");
    cases.compile_fail("tests/fixtures/result_unit/fail/named_kind_quotient_to_named_kind.rs");
    cases.compile_fail("tests/fixtures/result_unit/fail/velocity_to_length.rs");
}
