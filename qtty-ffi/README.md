# qtty-ffi

C-compatible ABI bridge for [`qtty`](https://crates.io/crates/qtty).

`qtty-ffi` exposes stable carrier structs, unit identifiers, status codes, and
conversion/formatting functions so C and C++ consumers can use `qtty`'s unit
registry without reimplementing conversion logic.

## Highlights

- `QttyQuantity` and `QttyDerivedQuantity` POD carriers
- stable `UnitId` and `DimensionId` discriminants
- `extern "C"` entry points for construction, conversion, inspection, and
  formatting
- generated header at `include/qtty_ffi.h`
- optional Rust-side `qtty_serde` and `pyo3` helpers

## Compatibility with qtty 0.10

This workspace builds `qtty-ffi` against `qtty` 0.10. Same-unit division
produces a dimensionless `Ratio` with C identifier `UNIT_ID_RATIO` (330006).
Use the header and library from the same release. When loading an older
library, check `qtty_unit_is_valid(330006)` before passing the new unit.
The 0.8.2 registry package predates this identifier.

The FFI crate follows the workspace version. Publication requires a separate
approved workflow run on an eligible release tag.

## Install

```sh
cargo add qtty-ffi
```

## PyO3 compatibility

PyO3 support is optional. The currently supported compatibility baseline for
Rust/Python bindings is **PyO3 0.29.x**.

Downstream extension crates that enable `qtty-ffi`'s `pyo3` feature should
use a compatible PyO3 0.29.x release as well. Keeping both sides on the same
minor series lets Cargo unify `pyo3` / `pyo3-ffi` and avoids native
`links = "python"` conflicts.

```sh
cargo add pyo3@0.29
cargo add qtty-ffi --features pyo3
```

## C example

```c
#include "qtty_ffi.h"

qtty_quantity_t meters;
qtty_quantity_make(1000.0, UNIT_ID_METER, &meters);

qtty_quantity_t kilometers;
if (qtty_quantity_convert(meters, UNIT_ID_KILOMETER, &kilometers) == QTTY_STATUS_OK) {
    /* kilometers.value == 1.0 */
}
```

## Rust example

```rust
use qtty::Meter;
use qtty_ffi::{QttyQuantity, UnitId};

let qty: QttyQuantity = Meter::new(12.5).into();
assert_eq!(qty.unit, UnitId::Meter as u32);
```

## Publishing Policy

Publish this crate only for intentional C API or ABI changes. The automatic tag workflow excludes it, even when the manifest permits publication.

1. In the approved release PR, change `publish = false` to `publish = true` in `qtty-ffi/Cargo.toml`. Ensure every `unsafe` block in `src/` has a `// SAFETY:` rationale.
2. Prepare and land the Commitizen release as described in [Contributing](../CONTRIBUTING.md). Use the same validated tag as the workspace release and wait for its Rust crates to be available.
3. Run **Publish qtty-ffi to crates.io** from `main` in GitHub Actions. Supply the release tag and full tagged commit SHA. Leave **Approve uploading qtty-ffi after validation** unchecked to rehearse publication. The workflow checks release eligibility, FFI soundness markers, all-feature tests, and Clippy before Cargo verification.
4. After release approval, run the workflow again with the same tag and SHA and select **Approve uploading qtty-ffi after validation**. Restore `publish = false` in a follow-up PR.

## Related crates

- `qtty`: user-facing Rust facade
- `qtty-core`: low-level unit type system
- `qtty-derive`: proc-macro for custom unit markers
