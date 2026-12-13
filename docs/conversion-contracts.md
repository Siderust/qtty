# Numerical conversion contracts (issue #62)

This document is the contract matrix for QTTY unit and scalar conversions after
issue #62. The authoritative implementation is [`qtty_core::convert`].

## Separation of concerns

| Concern | Enforced by |
|---------|-------------|
| Physical dimension | `Unit::Dim` / type bounds on `to` / `try_to` |
| Scientific quantity kind | `Unit::Kind` (issue #61) |
| Unit representation | `Unit` marker + `FACTOR` / `RATIO` |
| Numerical representation | `Quantity<U, S>` scalar parameter |
| Numerical conversion policy | `convert` kernel + family-default / `LossyPolicy` |

## Conversion factors

[`ConversionFactor`](qtty_core::ConversionFactor) distinguishes:

| Variant | Meaning | Exact integer / rational paths |
|---------|---------|--------------------------------|
| `Exact { numerator, denominator }` | Mathematically exact rational scale | Supported |
| `Approximate(f64)` | Irrational, empirical, or opaque float | Cannot satisfy `LossyPolicy::Exact` |

`Unit::FACTOR` is authoritative. `Unit::RATIO` is the `f64` view for IEEE paths
and FFI. The derive macro classifies decimal / scientific ratio literals as
`Exact` when they are finite exact decimals fitting `i128`; π-based and other
opaque expressions remain `Approximate`.

Do **not** treat the binary value of an approximate `f64` as proof of scientific
exactness.

## Public API

| API | Scalars | Contract |
|-----|---------|----------|
| `Quantity::to` | `Real` | Ordinary IEEE-754; NaN/inf propagate; identity copies |
| `Quantity::try_to` | all supported | **Family default** (see matrix); significant loss is an error |
| `Quantity::try_to_with` | integers / rationals | Explicit `LossyPolicy`; **`UnsupportedPolicy` for `Real`** |
| `Quantity::cast` | `Real` → `Real` | Ordinary IEEE narrowing/widening |
| `Quantity::try_cast` | `Real` → `Real` | Reject finite→non-finite and flush-to-zero |
| `Quantity::to_const` | `f64` / `f32` | Ordinary IEEE; no shared fallible kernel in `const fn` |
| `From`/`Into` (generated) | `Real` | Delegates to `to` (IEEE) |

Removed: `to_lossy` (silent saturation) and `checked_to_lossy` (`Option` without cause).

### Default checked conversion (`try_to`)

| Scalar family | Default |
|---------------|---------|
| Integers | Exact integer result or `PrecisionLoss` / `Overflow` |
| Rationals | Exact rational result (fractions allowed) or error |
| Floating-point | Finite IEEE scaling (ordinary rounding); underflow/overflow errors |

### `LossyPolicy` (explicit authorization)

| Policy | Integers | Rationals | `Real` |
|--------|----------|-----------|--------|
| `Exact` | Zero remainder | Exact rational arithmetic | `UnsupportedPolicy` |
| `Truncate` | Toward zero | `UnsupportedPolicy` | `UnsupportedPolicy` |
| `Round` | Half away from zero | `UnsupportedPolicy` | `UnsupportedPolicy` |
| `Saturate` | Truncate then clamp **final** result | `UnsupportedPolicy` | `UnsupportedPolicy` |

Significant information loss (truncate / round / saturate) requires an explicit
policy. Ordinary floating-point rounding within the IEEE contract does not.

### `ConversionError`

`Overflow`, `Underflow`, `PrecisionLoss`, `NonFinite`, `InvalidFactor`,
`UnsupportedPolicy` — suitable for FFI/PyO3 translation in issue #63.

## Numerical kernel

- **Floating-point scaling:** mantissa/exponent (`frexp`/`ldexp`) so intermediate
  overflow/underflow does not destroy a representable final result.
- **Integer multiply-divide:** gcd reduction + bounded decomposition; saturation
  applies only to the final mathematical result.
- **Identity:** copy the scalar (preserves signed zero for floats; no `f64` for integers).

## Const evaluation

`to_const` remains ordinary IEEE. Stable Rust / MSRV 1.82 cannot share the full
`Result`-returning kernel in `const fn` without duplicating fallible logic; use
runtime `try_to` when finite checking is required.

## Interoperability (#63)

Shared surface: `ConversionFactor`, `ConversionError`, `apply_unit_ratio_f64` /
`try_apply_unit_ratio_f64`, and related helpers. Scientific kind/dimension checks
remain separate from numerical policy. Full kind-aware FFI/PyO3 redesign stays
with issue #63.

## Requirements traceability

| Requirement | Decision / evidence |
|-------------|---------------------|
| **QTY-002** | Contract matrix; `conversion_contracts`, `conversion_p0_regressions`, `convert` unit tests |
| **SYS-007** | Exact default for integers/rationals; explicit lossy policies; no silent truncation on `try_to` |
| **SYS-005** | Kind/dimension bounds unchanged |
| **VAL-002** | Extreme ratios, `2^53`, subnormals, `i128` bounds, rational exactness |
| **DOC-001** | This document + `convert` module docs |
| **SYS-010** | Single kernel; removed `to_lossy` / `checked_to_lossy` |
| **REL-003** | Breaking removal of silent-loss APIs rather than compatibility aliases |
| **PERF-002** | See performance section; correctness preferred over micro-bench noise |

## Migration

```rust
// Before (silent truncation on integers):
let km = metres.try_to::<Kilometer>()?;

// After (exact by default):
let km = metres.try_to::<Kilometer>()?; // Err(PrecisionLoss) if not exact
let km = metres.try_to_with::<Kilometer>(LossyPolicy::Truncate)?;

// Floating-point: do not pass LossyPolicy — use try_to / to.
```

## Local performance evidence (issue #62)

Host release microbench with non-constant inputs and `std::hint::black_box`
(5×10⁶ iterations unless noted):

| Path | Mean time / op |
|------|----------------|
| `f64` `Quantity::to` km→m (varying) | ≈ 7.0 ns |
| `f64` `Quantity::try_to` km→m (varying) | ≈ 7.8 ns |
| `i64` exact `try_to` km→m | ≈ 2.2 ns |
| Extreme frexp `try_apply_unit_ratio_f64` | ≈ 5.1 ns |

Earlier ~0.65 ns figures that folded into accumulator adds are not meaningful
evidence. Cold `cargo check -p qtty-core --features scalar-rational` ≈ 18.6 s
on the development host after a warm dependency graph. Keep heavy benches
outside mandatory GitHub CI.
