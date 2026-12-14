// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Compile-fail coverage for Exact checked negation on unsigned scalars.

#![cfg(feature = "std")]

fn rustc_is_nightly() -> bool {
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    std::process::Command::new(rustc)
        .arg("-vV")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .is_some_and(|v| {
            v.lines()
                .any(|l| l.starts_with("release:") && l.contains("nightly"))
        })
}

#[test]
fn u32_try_neg_is_unavailable() {
    // Nightly prints an extra `Neg::Output = u32` note that stable does not.
    // CI Test pins the stable `.stderr`; Coverage runs this suite on nightly.
    if rustc_is_nightly() {
        return;
    }

    std::env::set_current_dir(env!("CARGO_MANIFEST_DIR"))
        .expect("qtty-core manifest dir should exist during trybuild runs");
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/fixtures/exact_checked/u32_try_neg.rs");
}
