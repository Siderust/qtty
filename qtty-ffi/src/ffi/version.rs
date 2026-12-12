// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

const fn version_component(component: &str) -> u64 {
    let digits = component.as_bytes();
    let mut value = 0;
    let mut index = 0;
    while index < digits.len() {
        // Cargo supplies nonempty decimal strings for SemVer's numeric components.
        value = value * 10 + (digits[index] - b'0') as u64;
        index += 1;
    }
    value
}

const ABI_VERSION: u32 = {
    let major = version_component(env!("CARGO_PKG_VERSION_MAJOR"));
    let minor = version_component(env!("CARGO_PKG_VERSION_MINOR"));
    let patch = version_component(env!("CARGO_PKG_VERSION_PATCH"));
    assert!(
        minor < 100 && patch < 100,
        "FFI minor and patch versions must be below 100"
    );
    assert!(
        major <= u32::MAX as u64 / 10_000,
        "FFI major version is too large"
    );
    let encoded = major * 10_000 + minor * 100 + patch;
    assert!(encoded <= u32::MAX as u64, "FFI version exceeds u32");
    encoded as u32
};

/// Returns the FFI ABI version (major*10000 + minor*100 + patch).
///
/// The 0.8.x ABI extends the FFI unit catalog to cover the full `qtty`
/// linear-unit inventory while continuing to use raw `u32` unit identifiers in
/// `QttyQuantity` and `QttyDerivedQuantity` so C callers cannot construct
/// invalid Rust enum discriminants across the FFI boundary.
#[no_mangle]
pub extern "C" fn qtty_ffi_version() -> u32 {
    ABI_VERSION
}
