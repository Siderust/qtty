# Migrating to the consolidated quantity API

Breaking changes of the public-API consolidation (issue #64).

## Division and multiplication

Dimensionless quotients and products are the canonical `Ratio`; unlike
dimensions keep structural units. `ratio_to` no longer exists.

| Before | After |
|--------|-------|
| `let r: f64 = a_m / b_m;` | `let r: f64 = (a_m / b_m).value();` (now a `Ratio`) |
| `km / m` (canonical ratio) | `(km / m).value()`, scale applied once |
| `a.ratio_to(b)` | `a / b` |
| `(m / m).to::<Ratio>()` | `m / m` is already `Ratio` |
| `Per<N, D> * D` | still `N`; any scale difference is applied |
| integer `1 km / 500 m` | `2` (the scaling is part of the operation) |

Dimensionless results of named kinds (`albedo / albedo`) are `Ratio`; use
`interpret_as::<Kind>()` to assert a named kind.

## Removed items

| Removed | Replacement |
|---------|-------------|
| `Quantity64`, `Quantity32`, `QuantityI8` ... `QuantityU32`, `QuantityRational` | `Quantity<U, S>` with an explicit scalar |
| `qtty::units` alias | the family modules (`qtty::length`, ...) or `qtty::unit` |
| `impl_unit_arithmetic_pairs*`, `impl_unit_*` re-exports from `qtty` | not needed; derived units multiply and divide automatically |
| `assert_units_are_builtin!`, `register_builtin_units*` | removed |
| `BuiltinUnit`, `SameDivOutput`, `QuantityDivOutput` | `NominalUnit`, `UnitDiv` |

## Downstream generic bounds

Code that requires a raw scalar from a same-unit quotient, for example
`Quantity<U>: Div<Quantity<U>, Output = f64>`, must now require
`Output = Quantity<Ratio>` and call `.value()` (or take `Ratio` through the
`UnitDiv` bound). Code that already builds a `Ratio`-typed result with
`.value()` divisions keeps working unchanged.

`UnitMul`, `UnitDiv` and `UnitSqrt` are imported from `qtty::unit` (they were
root items of `qtty` before), and unit markers from the family modules
(`qtty::length::Meter`) rather than `qtty::units`.

## Corrected behavior

`exp`, `ln`, `powi`, `powf` and the inverse trigonometric `*_angle` functions
previously used the stored number regardless of the unit factor; they now apply
the unit factor, which changes results for dimensionless units other than
`Ratio` (for example percent).

## Custom units

Remove any pair-registration macro calls. Keep `#[derive(qtty::Unit)]`; it now
also implements `NominalUnit`. Hand-written `Unit` impls that should multiply or
divide must add `impl NominalUnit for MyUnit {}`.
