# Numerical conversion contracts

Normative contract for unit and scalar conversions. The implementation is
`qtty_core::convert`; behaviour is verified through the public pipeline in
`qtty-core/tests/conversion_pipeline.rs` and `unit_factor_catalog.rs`.

## Separation of concerns

| Concern | Enforced by |
|---------|-------------|
| Physical dimension | `Unit::Dim` bounds on `to` / `try_to` |
| Scientific quantity kind | `Unit::Kind` |
| Unit scale | `Unit::FACTOR` (the only authoritative declaration) |
| Numerical representation | the scalar parameter of `Quantity<U, S>` |
| Numerical conversion policy | the `convert` kernel and `LossyPolicy` |

## Declaring a unit factor

Every unit declares `#[unit(factor = ...)]` (derive) or `const FACTOR` (manual).
Exactness is declared, never inferred from literal syntax; bare numeric literals
and the former `ratio` attribute are rejected at compile time.

| Form | Meaning |
|------|---------|
| `factor = 1` / `unity` | exactly 1 |
| `factor = exact(n)` / `exact(n, d)` | exact rational `n/d` (`i128`, reduced, positive) |
| `factor = pow10(k)` | exact `10^k`, `-38 <= k <= 38` |
| `factor = approximate(x)` | finite positive `f64`; never satisfies `LossyPolicy::Exact` |
| `factor = SomeConst` / `<Other as Unit>::FACTOR` | a named constant or another unit's factor |
| `Per<N, D>`, `Prod<A, B>` | derived: `N::FACTOR.div(D::FACTOR)` / `A::FACTOR.mul(B::FACTOR)` |

`ConversionFactor::mul`/`div` stay exact when the reduced result fits `i128`,
otherwise they degrade to `Approximate`. `FACTOR` must be finite and strictly
positive; the derive emits a compile-time assertion, and manual units are checked
at conversion time (`InvalidFactor`).

`UnitRatio::RATIO` is the `f64` view `FACTOR.as_f64()` (correctly rounded). It is
blanket-implemented and cannot be overridden.

### Catalog classification

Exact: SI prefixes, `au` (149 597 870 700 m), `ly` (9 460 730 472 580 800 m),
`Year`, `JulianYear`, the `eV`, imperial/US-customary definitions, and time and
angle units defined by exact ratios. Approximate: `Radian`/`Milliradian`
(π-based), the parsec family (irrational), Earth/lunar radii and circumferences,
`SolarMass`, `AtomicMassUnit`, Bohr radius, classical electron radius, electron
reduced Compton wavelength, Planck length, sidereal day/year, synodic month,
`PoundPerCubicFoot`, `PoundPerSquareInch`, `InchOfMercury`, `MillimeterOfMercury`
(the 101 325/760 value is the torr, not mmHg). `unit_factor_catalog.rs` freezes
this classification against the source.

## Public API

| API | Scalars | Contract |
|-----|---------|----------|
| `to` | `Real` | IEEE-754 scaling; NaN/inf propagate; identity copies |
| `try_to` | all supported | family default (below); significant loss is an error |
| `try_to_with` | integers, rationals | explicit `LossyPolicy`; `UnsupportedPolicy` for `Real` |
| `scale_by` | `Real` | multiplies by a dimensionless quantity, preserving unit and scalar |
| `cast` | `Real`→`Real` | IEEE narrowing/widening |
| `try_cast` | `Real`→`Real` | rejects finite→non-finite and flush-to-zero |
| `to_const` | `f64`, `f32` | IEEE; no fallible kernel in `const fn` |
| `From`/`Into`, `==`, `<` across units | `Real` | delegate to the `to` path |

Only `Real`→`Real` scalar casts exist. Integer and rational scalar casts are not
provided: the contract only requires fallible scalar representation changes
where they can fail in practice (finite `f64` to out-of-range `f32`), and unit
conversion is the supported way to change integer or rational
values, and `LossyPolicy` governs it.

Check order: factor validity (`InvalidFactor`) → policy applicability
(`UnsupportedPolicy`) → identity → kernel.

### Defaults and policies

| Family | `try_to` default |
|--------|------------------|
| Integers | exact result, else `PrecisionLoss` / `Overflow` |
| Rationals | exact rational result, else error |
| Floating point | finite IEEE scaling; `Overflow`/`Underflow`/`NonFinite` errors |

| Policy | Integers | Rationals | `Real` |
|--------|----------|-----------|--------|
| `Exact` | zero remainder required | exact arithmetic | `UnsupportedPolicy` |
| `Truncate` | toward zero | `UnsupportedPolicy` | `UnsupportedPolicy` |
| `Round` | half away from zero | `UnsupportedPolicy` | `UnsupportedPolicy` |
| `Saturate` | truncate, clamp the **final** result to the type range | `UnsupportedPolicy` | `UnsupportedPolicy` |

Approximation authorization is separate from rounding: an `Approximate` factor on
integers requires a policy other than `Exact`; the input must be exactly
representable in `f64`, evaluation is in `f64` (error about 1–2 ulp), and the
result is range-checked against the target type. Rationals reject approximate
factors with `PrecisionLoss`.

`ConversionError`: `Overflow`, `Underflow`, `PrecisionLoss`, `NonFinite`,
`InvalidFactor`, `UnsupportedPolicy`.

## Numerical kernel

- **Relative factor.** Source and destination factors are cross-cancelled
  (`gcd`) into one exact `u128` ratio when possible, so no premature `src/dst`
  division occurs. When the reduced numerator `N` or denominator `D` needs more
  than 128 bits, the cancelled operands are kept as `N = n0*n1`, `D = d0*d1`
  and applied to the value in 512-bit arithmetic. The outcome depends only on
  the final mathematical result and the policy; the width of the intermediate
  ratio is never an error. `N` and `D` are coprime, so a nonzero exact integer
  result equals `(v/D)*N` and requires `D | v`: if `N >= 2^128` it is out of
  range, and if `D >= 2^128` the division is never exact. A wide factor
  therefore yields no nonzero exact in-range integer, but truncation and
  rounding give the correct results (`1 ym -> 0 Ym`; ratios near 1 with wide
  `N` and `D` convert normally) and saturation clamps
  (`1 Ym -> i128::MAX ym`). Rationals
  report `Overflow` for nonzero values because a reduced component of at least
  65 bits cannot fit a 32- or 64-bit component; zero converts to zero.
  Floats use mantissa/exponent scaling instead.
- **Floating point.** Independent of `i128` limits. `Yottameter→Yoctometer` is
  `1e48`. An exact `1/den` ratio with `den < 2^53` is a single division, so
  `x/1000` is correctly rounded. Otherwise `frexp`/`ldexp` scaling avoids
  intermediate overflow/underflow (`1e300` and `1e-300` custom units convert
  through `to` and `try_to`).
- **Integers.** One 256-bit multiply (512-bit for wide factors) and one quotient/remainder per conversion;
  rounding uses the remainder; overflow is decided on the final result and takes
  precedence over `PrecisionLoss`; `i128::MIN`/`MAX` are handled. Verified against
  an independent big-integer reference on adversarial and randomized inputs.
- **Rationals.** Cross-cancellation before multiplication, canonicalisation, then
  narrowing to the scalar width (signed minima supported). Only `Exact` applies.
- **`scale_by`.** Computed as `a·b·s` with mantissa/exponent fallback. A zero
  operand yields a signed zero, not NaN (`100 m × 0.0` is `0.0`); `1e200·1e200·1e-200`
  does not overflow; non-finite inputs propagate per IEEE.
- **Identity.** Copies the scalar after the validity check (signed zero kept).

`to_const` uses `apply_scale_const`; in the rare mantissa-scaling case it can
overflow where the runtime path would not.

## Arithmetic contracts

`*` and `/` reuse the conversion kernel: the result is `(a ∘ b) · F(from) / F(to)`
evaluated in one step (`ScalarUnitConvert::scaled`/`try_scaled`), where the
factors come from the unit selection in `qtty_core::unit_arithmetic`.

| Scalar | Operator (`*`, `/`) | Checked (`try_mul`, `try_div`) |
|--------|---------------------|--------------------------------|
| `f64`, `f32` | IEEE result; the mantissa/exponent fallback keeps a representable result when `a ∘ b` or the factor alone would overflow or underflow; signed zero, subnormals, NaN and infinities follow IEEE; `x / 0` is `±∞` | `DivisionByZero`, `Overflow`, `Underflow` on a non-representable result; non-finite operands pass through; `_with` policies are `UnsupportedPolicy` |
| signed and unsigned integers | exact wide arithmetic, truncation toward zero; panics on division by zero or when the final result does not fit | `PrecisionLoss` for a remainder, `Overflow`, `DivisionByZero`; `try_*_with` accepts `Truncate`, `Round`, `Saturate`, `Exact` |
| `Rational64` (`scalar-rational`) | exact; panics on division by zero or overflow | `DivisionByZero`, `Overflow`; only `Exact` |
| downstream scalars | implement `ScalarUnitConvert` | as implemented |

Same-unit Exact addition, subtraction and signed negation also have checked
forms (`try_add`, `try_sub`, `try_neg`) that map scalar overflow to
`ConversionError::Overflow`, consistent with `try_mul` / `try_to`. Integer
families use the primitive checked ops. Rational families reduce with
cross-cancellation and wide intermediates so overflow means the final reduced
numerator/denominator cannot fit the scalar (not an intermediate product
overflow). Signed `try_neg` is unavailable for unsigned Exact scalars.

Integers are never promoted to floating point, and an integer quotient is
computed after scaling (`1 km / 500 m == 2`, `500 m / 2 km == 0`). Operators
and checked variants coexist; reference tests use arbitrary-precision integers
(`tests/scaled_arithmetic.rs`).

## Interoperability (#63)

`ConversionFactor`, `ConversionError`, `UnitRatio`, `apply_unit_ratio_f64` and
`try_apply_unit_ratio_f64` are the shared surface for FFI and PyO3. The adapter
functions require finite positive ratios (`NaN` / `InvalidFactor` otherwise).
Kind-aware binding design remains with #63.

## Requirements coverage

| Requirement | Evidence |
|-------------|----------|
| QTY-002 | contract matrix; `conversion_pipeline`, `conversion_contracts` tests |
| SYS-007 | exact default for integers/rationals; explicit lossy policies |
| SYS-005 | `Dim`/`Kind` bounds unchanged |
| SYS-009 | factor declaration, derive compile-pass/fail fixtures |
| SYS-010 | one kernel per scalar family; no silent-loss APIs |
| VAL-001 | independent big-integer reference, deterministic property tests |
| VAL-002 | extreme ratios, `2^53`, subnormals, `i128` bounds, rational minima |
| DOC-001 | this document and the `convert` module docs |
| REL-003 | breaking changes: `ratio` attribute, `Unit::RATIO` override, `to_lossy` |
| SYS-009, SYS-010 | arithmetic contracts above; `result_units`, `scaled_arithmetic`, trybuild result-unit fixtures |
| PERF-002 | measurements below |

## Migration

```rust,ignore
// derive: ratio literals become declared factors
#[unit(symbol = "km", dimension = Length, factor = pow10(3))]
// manual units: replace `const RATIO` by
const FACTOR: ConversionFactor = ConversionFactor::approximate(1.5);
```

## Local performance evidence

Release microbenchmark (non-constant inputs, `black_box`, 5×10⁶ iterations),
baseline `ec8c774` against this branch, same host:

| Path | Baseline | Current |
|------|----------|---------|
| `f64` `to` km→m | 8.9 ns | 3.7 ns |
| `f64` `try_to` km→m | 5.5 ns | 2.9 ns |
| `i64` exact `try_to` km→m | 2.2 ns | 2.8 ns |
| extreme `try_apply_unit_ratio_f64` | 5.0 ns | 11.7 ns |

The extreme path now performs full mantissa/exponent scaling and is not a
hot path. Cold `cargo check -p qtty-core --features all-units`: 2 m 09 s
baseline, 2 m 04 s current. Timings are noisy single runs; keep benchmarks
outside CI.

## Mass basis for compound units

Mass factors are relative to the kilogram. This makes the factors composed
from kilograms, meters and seconds consistent with named SI units such as the
joule, newton, watt and pascal. For example, `1 kg·m²/s² = 1 J` and
`1 g·m²/s² = 0.001 J`. See [the SI Brochure, table 4](https://www.bipm.org/en/publications/si-brochure).

Downstream mass units that declare literal factors in grams must express them
in kilograms. For custom compound units, update literals that used the gram
basis to reflect the kilogram raised to the mass exponent. Factors composed
from built-in unit factors already inherit the correct scale.
