# Public quantity API

Architecture reference for the `qtty` / `qtty-core` public surface. Numerical
conversion rules live in [`conversion-contracts.md`](conversion-contracts.md);
the result-unit policy for `*` and `/` is specified in the rustdoc of
`qtty_core::unit_arithmetic`.

## Layers

| Layer | Items | Role |
|-------|-------|------|
| Model | `Unit`, `NominalUnit`, `Quantity<U, S>`, `Dimension`, `QuantityKind`, `Per`, `Prod` | what a quantity *is* |
| Arithmetic | `UnitMul`, `UnitDiv`, `UnitSqrt` | result-unit selection (generic impls only) |
| Conversion | `to`, `try_to`, `try_to_with`, `to_const`, `cast`, `try_cast`, `convert::*` | explicit unit and scalar change |
| Scalars | `Scalar`, `Real`, `Transcendental`, `Exact`, `IntegerScalar` | numeric backends |
| Catalogs | `units::*` (re-exported as `qtty::length`, `qtty::time`, ...) | predefined units, feature gated |

## Result-unit policy

`Quantity<A> * Quantity<B>` is `Quantity<Prod<A, B>>`, `Quantity<A> / Quantity<B>`
is `Quantity<Per<A, B>>` (including `A == B`), and `Per<N, D>` cancels
structurally against `D`/`N`. Operators never convert an operand and never
change the scalar type. A quotient of like quantities is therefore a typed
dimensionless quantity whose factor is the exact ratio of the operand factors;
`Quantity::ratio_to` and `.to::<Ratio>()` yield the canonical `Ratio`.

## Trait and macro growth

Multiplication and division rules are generic impls selected through the
`NominalUnit` marker, so the number of impls is independent of the number of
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

## Features

| Feature | Default | Effect |
|---------|---------|--------|
| `std` | yes | std math instead of `libm` |
| `cross-unit-ops` | yes | direct comparison operators between built-in units |
| unit-family features, `all-units` | no | extra catalogs |
| `scalar-rational` | no | `Rational64` scalar |
| `serde`, `pyo3`, `tiberius`, `diesel` | no | adapters |
| `alloc`, `satellite` (`qtty` only) | no | `qtty_vec!(vec ...)`, spacecraft units |

The minimum supported Rust version is 1.82 and is declared by every workspace
crate. Constant functions use one concrete implementation per scalar because
stable Rust cannot call trait methods in `const` context.
