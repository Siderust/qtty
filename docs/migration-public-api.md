# Migrating to the consolidated quantity API

Breaking changes of the public-API consolidation (issue #64).

## Division and multiplication

`Quantity<A> / Quantity<A>` and mixed-unit quotients of like dimension no longer
return a raw scalar or a canonical ratio; they return `Quantity<Per<A, B>>`.

| Before | After |
|--------|-------|
| `let r: f64 = a_m / b_m;` | `let r: f64 = (a_m / b_m).to::<Ratio>().value();` or `a_m.ratio_to(b_m).value()` |
| `km / m` (canonical ratio) | `km.ratio_to(m)` |

For same-unit division `(a / b).value()` is the plain quotient, as before.

## Removed items

| Removed | Replacement |
|---------|-------------|
| `Quantity64`, `Quantity32`, `QuantityI8` ... `QuantityU32`, `QuantityRational` | `Quantity<U, S>` with an explicit scalar |
| `qtty::units` alias | the family modules (`qtty::length`, ...) or `qtty::unit` |
| `impl_unit_arithmetic_pairs*`, `impl_unit_*` re-exports from `qtty` | not needed; derived units multiply and divide automatically |
| `assert_units_are_builtin!`, `register_builtin_units*` | removed |
| `BuiltinUnit`, `SameDivOutput`, `QuantityDivOutput` | `NominalUnit`, `UnitDiv` |

## Corrected behavior

`exp`, `ln`, `powi`, `powf` and the inverse trigonometric `*_angle` functions
previously used the stored number regardless of the unit factor; they now apply
the unit factor, which changes results for dimensionless units other than
`Ratio` (for example percent).

## Custom units

Remove any pair-registration macro calls. Keep `#[derive(qtty::Unit)]`; it now
also implements `NominalUnit`. Hand-written `Unit` impls that should multiply or
divide must add `impl NominalUnit for MyUnit {}`.
