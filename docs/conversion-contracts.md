# Numerical conversion contracts (issue #62)

This document is the contract matrix for QTTY unit and scalar conversions after
issue #62. The authoritative implementation is [`qtty_core::convert`].

## Separation of concerns

| Concern | Enforced by |
|---------|-------------|
| Physical dimension | `Unit::Dim` / type bounds on `to` / `try_to` |
| Scientific quantity kind | `Unit::Kind` (issue #61) |
| Unit representation | `Unit` marker + `RATIO` |
| Numerical representation | `Quantity<U, S>` scalar parameter |
| Numerical conversion policy | `convert` kernel + `LossyPolicy` |

## Public API

| API | Scalars | Contract |
|-----|---------|----------|
| `Quantity::to` | `Real` | Ordinary IEEE-754; NaN/inf propagate; identity copies |
| `Quantity::try_to` | all supported | Finite / truncating fallible default (see below) |
| `Quantity::try_to_with` | all supported | Explicit `LossyPolicy` (ignored for `Real`) |
| `Quantity::cast` | `Real` → `Real` | Ordinary IEEE narrowing/widening |
| `Quantity::try_cast` | `Real` → `Real` | Reject finite→non-finite and flush-to-zero |
| `Quantity::to_const` | `f64` / `f32` | Ordinary IEEE; no `Result` on stable const |
| `From`/`Into` (generated) | `Real` | Delegates to `to` (IEEE) |

Removed: `to_lossy` (silent saturation) and `checked_to_lossy` (`Option` without cause).

### `LossyPolicy` (exact scalars)

| Policy | Fractional results | Out of range |
|--------|--------------------|--------------|
| `Truncate` (default `try_to`) | Toward zero | `Overflow` |
| `Round` | Half away from zero | `Overflow` |
| `Saturate` | Toward zero then clamp | Clamp to min/max |
| `Exact` | `PrecisionLoss` if nonzero remainder | `Overflow` |

### `ConversionError`

`Overflow`, `Underflow`, `PrecisionLoss`, `NonFinite`, `InvalidFactor` — suitable
for FFI/PyO3 translation in issue #63.

## Scalar family matrix

### `f64`

- **Ordinary `to`:** multiply by `src/dst` with intermediate-overflow avoidance; identity copies.
- **`try_to`:** same math; finite input must yield finite output.
- **NaN/inf:** propagate on `to`; `try_to` only errors when a *finite* input becomes non-finite.

### `f32`

- Same as `f64`, after casting the `f64` ratio to `f32` for ordinary `to`.
- **`try_to` / `try_cast`:** reject overflow to inf and flush-to-zero underflow.

### Signed integers (`i8`…`i128`) and `u32`

- Identity: bitwise/value copy (no `f64`).
- Exact integer ratios: checked `i128` multiply/divide with gcd reduction.
- Otherwise: approximate via `f64` under the selected policy.
- Silent saturation is **not** part of ordinary `try_to`.

### Rationals (`scalar-rational`)

- Identity: copy.
- Non-identity: approximate factor via `f64` (limitation of `Unit::RATIO`), then policy.

## Const evaluation

`to_const` remains ordinary IEEE. Stable Rust / MSRV 1.82 cannot share the full
`Result`-returning kernel in `const fn` without duplicating fallible logic; use
runtime `try_to` when finite checking is required. No unchecked const path that
violates the runtime finite contract is provided.

## Interoperability (#63)

`apply_unit_ratio_f64` / `try_apply_unit_ratio_f64` and `ConversionError` are the
shared numerical surface. `qtty-ffi` already delegates f64 unit scaling to
`apply_unit_ratio_f64`. Remaining work for #63: kind-aware dynamic checks, status
mapping for all error variants, PyO3/serde self-describing transports.

## Requirements traceability

| Requirement | Decision / evidence |
|-------------|---------------------|
| **QTY-002** | Contract matrix above; tests in `qtty-core/tests/conversion_contracts.rs`, `convert` unit tests, updated `audit_regressions` |
| **SYS-007** | `Result<T, ConversionError>` on fallible APIs; no silent saturation on ordinary conversion |
| **SYS-005** | Kind/dimension bounds unchanged on all conversion entry points |
| **VAL-002** | Boundary/negative cases (i8 km→m, f64→f32, `2^53`, subnormals, extreme ratios) |
| **DOC-001** | This document + `convert` module docs + migration notes in the PR |
| **SYS-010** | Single kernel; `try_to` / `try_to_with` instead of parallel legacy methods |
| **REL-003** | Removed `to_lossy` / `checked_to_lossy` rather than keeping compatibility aliases |

Marreq project 5 identifiers cited by issue #62 (QTY-002 req 130 v246, SYS-007
req 112 v245, supporting SYS-005/VAL-002/DOC-001/SYS-010/REL-003) were not
re-fetched live in this change (no Marreq connector in the agent environment).
Statuses were not modified.

## Local performance evidence (issue #62)

Toolchain: host `cargo` stable, `--release`, 5×10⁶ iterations, warm process.

| Path | Mean time / op |
|------|----------------|
| `f64` `Quantity::to` (km→m) | ≈ 0.66 ns |
| `f64` `Quantity::try_to` (km→m) | ≈ 0.65 ns |
| `i64` identity `try_to` | ≈ 0.65 ns |
| `i32` km→m integer factor `try_to` | ≈ 0.65 ns |

Values are at the timing noise floor (operations optimized to a register add
into an accumulator). No material overhead observed for the finite-check or
integer-factor paths relative to ordinary `to` in this micro-harness.

Cold `cargo check -p qtty-core` after the change: ≈ 20 s on the development
host (dominated by dependency graph; not a regression claim against a recorded
pre-change baseline on the same machine).
