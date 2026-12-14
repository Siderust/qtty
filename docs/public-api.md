# Public quantity API

Architecture reference for the `qtty` / `qtty-core` public surface. Numerical
conversion rules live in [`conversion-contracts.md`](conversion-contracts.md);
the result-unit policy for `*` and `/` is specified in the rustdoc of
`qtty_core::unit_arithmetic`.

## Layers

| Layer | Items | Role |
|-------|-------|------|
| Model | `Unit`, `NominalUnit`, `Quantity<U, S>`, `Dimension`, `QuantityKind`, `Per`, `Prod` | what a quantity *is* |
| Arithmetic | `UnitMul`, `UnitDiv`, `UnitSqrt`, `try_mul`, `try_div`, `try_mul_with`, `try_div_with`, Exact `try_add` / `try_sub` / `try_neg` | result-unit selection and checked arithmetic |
| Conversion | `to`, `try_to`, `try_to_with`, `to_const`, `cast`, `try_cast`, `convert::*` | explicit unit and scalar change |
| Scalars | `Scalar`, `Real`, `Transcendental`, `Exact`, `IntegerScalar` | numeric backends |
| Catalogs | `units::*` (re-exported as `qtty::length`, `qtty::time`, ...) | predefined units, feature gated |

## Result-unit policy

The result unit of `*` and `/` is selected by dimensional algebra with generic
impls (no per-unit registration, no specialization):

| Expression | Result |
|------------|--------|
| `m / km`, `km / m`, `m / m`, `s / h` | `Ratio` |
| `m / s`, `km / h` | `Per<Meter, Second>`, `Per<Kilometer, Hour>` |
| `m * m`, `m * s` | `Prod<Meter, Meter>`, `Prod<Meter, Second>` |
| `(m/s) * s`, `m / (m/s)` | `Meter`, `Second` (cancellation) |
| `(m/s) * (s/m)`, `(m/s) / (km/h)` | `Ratio` |
| `m * Ratio`, `Ratio * m`, `m / Ratio` | `Meter` |
| `Ratio * Ratio`, `Ratio / Ratio` | `Ratio` |
| `(m/s) * (kg/s)`, `(m/s) / kg`, `(m/s) * m` | structural `Prod`/`Per` |

The operator evaluates the operation and the unit scaling together, so
`1 km / 500 m` is exactly `2` for integer scalars, and a result that is
representable is not lost to an intermediate overflow or underflow. The scalar
type is never changed. Per-scalar behaviour (truncation, panics, `try_*`
variants, lossy policies) is specified in
[`conversion-contracts.md`](conversion-contracts.md#arithmetic-contracts).

Named dimensionless kinds (`OpticalDepth`, `Albedo`, ...) are not generic
scalars: scaling by a `Ratio` keeps the kind, while quotients and products of
named kinds yield the generic `Ratio`. Recovering a named kind is an explicit
`interpret_as`; `to` never changes the kind. `scale_by` multiplies by a
dimensionless factor of any kind and keeps the receiver's unit.

## Trait and macro growth

Multiplication and division rules are generic impls selected through
type-level flags derived from the operand dimensions and the `NominalUnit`
marker, so the number of impls is independent of the number of
units and downstream units (`#[derive(qtty::Unit)]`) need no registration.
`From` conversions and cross-unit comparison operators between built-in units
remain generated per catalog by `#[doc(hidden)]` macros, because the orphan
rule prevents downstream crates from adding them; downstream code uses
`Quantity::to` and `eq_unit`/`cmp_unit`.

## Scalar extraction

| Method | Use |
|--------|-----|
| `value()` | take the stored number in its own unit (boundary with raw-number code) |
| `value_ref()` | borrow the stored number for non-`Copy` scalars |
| `to::<V>().value()` | take the number in another unit |

Transcendental functions (`exp`, `ln`, `powi`, `powf`, `sin_angle`, ...) apply
the unit factor first, so they are correct for every dimensionless unit, not
only `Ratio`.

## Angular wrapping

`normalize`, `wrap_*`, separation helpers and `full_turn` / `half_turn` /
`quarter_turn` are available on `Quantity<U, S: Real>` (including `f32`).
Associated constants `FULL_TURN`, `HALF_TURN`, `QUARTER_TURN` and `TAU` remain
on the `f64` surface. Period constants used by the algorithms are formed with
`S::from_f64(U::FULL_TURN)` so `f32` paths do not promote intermediate angle
values to `f64`.

`wrap_signed` reduces with `rem_euclid` **before** any half-turn shift, and
preserves values already in `(-half, half]`. That avoids `(x + half) - half`
cancellation for tiny angles and the loss of low-order bits when
`x + half` cannot represent `x` in `f32`. `signed_separation` reduces each
operand with `wrap_pos` before subtracting so extreme opposite-sign finite
values do not overflow the difference.

### Compatibility note

Root aliases such as `qtty::Degree<S = f64>` keep a default scalar parameter.
After generalizing wrap helpers to `Real`, chains like
`Degree::new(370.0).wrap_signed()` may leave `S` as an ambiguous `{float}`
until a binding or method forces `f64` (for example `let heading: Degree = ...`
or `370.0_f64`). This is an inference regression for unannotated float
literals, not a signature break for typed `f64` quantities. Prefer explicit
`Degree` / `Quantity::<Degree, f64>` bindings in new code.

## Features

The [runnable example index](../qtty/examples/README.md) gives feature
combinations for serialization, rational scalars, unit catalogs, PyO3, Diesel
and Tiberius.

| Feature | Default | Effect |
|---------|---------|--------|
| `std` | yes | std math instead of `libm` |
| `cross-unit-ops` | yes | direct comparison operators between built-in units |
| unit-family features, `all-units` | no | extra catalogs |
| `scalar-rational` | no | `Rational32` / `Rational64` scalars via `num-rational` |
| `serde` | no | `Quantity` Serde; with `scalar-rational`, also enables `num-rational/serde` |
| `pyo3`, `tiberius`, `diesel` | no | adapters |
| `alloc` (`qtty` only) | via `std` | `qtty_vec!(vec ...)` |
| `satellite` (`qtty` only) | no | spacecraft units and constants |

The minimum supported Rust version is 1.82 and is declared by every workspace
crate. Constant functions use one concrete implementation per scalar because
stable Rust cannot call trait methods in `const` context.
