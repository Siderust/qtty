// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Unit types and traits.

use crate::convert::ConversionFactor;
use crate::dimension::{DimDiv, DimMul, Dimension};
use crate::quantity_kind::QuantityKind;
use crate::scalar::Scalar;
use crate::Quantity;
use core::fmt::{Debug, Display, Formatter, LowerExp, Result, UpperExp};
use core::marker::PhantomData;

/// Trait implemented by every **unit** type.
///
/// * [`FACTOR`](Self::FACTOR) is the **single authoritative** definition of the
///   unit's scale relative to the canonical scaling unit of its dimension,
///   together with an explicit declaration of whether that scale is an exact
///   rational ([`ConversionFactor::Exact`]) or an approximation
///   ([`ConversionFactor::Approximate`]). Every other numerical view is derived
///   from it; see [`UnitRatio`].
/// * `SYMBOL` is the printable string (e.g. `"m"` or `"km"`).
/// * `Dim` / `Kind` encode physical dimension and scientific quantity kind.
///
/// # Invariants
///
/// - Implementations are zero-sized marker types.
/// - `FACTOR` is *valid*: strictly positive and finite
///   ([`ConversionFactor::is_valid`]). Conversions involving an invalid factor
///   fail with [`ConversionError::InvalidFactor`](crate::ConversionError::InvalidFactor)
///   (floating-point `to` yields `NaN`); `#[derive(Unit)]` rejects an invalid
///   declaration at compile time.
/// - Exactness is a scientific declaration, never inferred from how a number is
///   written. See [`ConversionFactor`] and [`crate::convert`].
pub trait Unit: Copy + PartialEq + Debug + 'static {
    /// Authoritative unit-to-canonical conversion factor.
    const FACTOR: ConversionFactor;

    /// Dimension to which this unit belongs.
    type Dim: Dimension;

    /// Scientific quantity kind associated with this unit.
    ///
    /// Defaults to the dimension for ordinary physical units. Named
    /// dimensionless markers typically use themselves as the kind so that
    /// optical depth, albedo, and similar concepts stay distinct.
    type Kind: QuantityKind;

    /// Printable symbol, shown by [`core::fmt::Display`].
    const SYMBOL: &'static str;
}

/// Marker for every unit that is not a [`Per`]: declared units (built-in or
/// downstream) and [`Prod`] compositions.
///
/// `#[derive(Unit)]` implements this marker automatically, which is what lets
/// every declared unit (built-in or downstream) multiply and divide with every
/// other unit through the generic rules of
/// [`unit_arithmetic`](crate::unit_arithmetic) without pairwise registration.
/// [`Per`] and [`Prod`] are structural and deliberately not nominal; that
/// distinction is what keeps the structural-cancellation rules
/// (`Per<N, D> * D → N`, `N / Per<N, D> → D`) coherent with the generic rules.
///
/// A [`Prod`] is an operand-capable unit (this is how
/// `SquareMeter = Prod<Meter, Meter>` multiplies and divides like any declared
/// unit). A [`Per`] never is: its cancellation rules are structural.
///
/// Implement it by hand only when implementing [`Unit`] by hand for a marker
/// type (the orphan rules forbid implementing it for `Per`/`Prod` downstream).
pub trait NominalUnit: Unit {}

impl<A: Unit, B: Unit> NominalUnit for Prod<A, B>
where
    A::Dim: DimMul<B::Dim>,
    <A::Dim as DimMul<B::Dim>>::Output: Dimension,
{
}

/// Derived `f64` view of [`Unit::FACTOR`].
///
/// Implemented for every [`Unit`] by a blanket implementation, so the value
/// cannot disagree with the factor. For exact factors it is the correctly
/// rounded `numerator / denominator`.
pub trait UnitRatio: Unit {
    /// `f64` view of the unit's conversion factor (IEEE paths, FFI metadata).
    const RATIO: f64;
}

impl<U: Unit> UnitRatio for U {
    const RATIO: f64 = U::FACTOR.as_f64();
}

/// Unit representing the division of two other units.
///
/// `Per<N, D>` corresponds to `N / D` and carries both the
/// dimensional information and the scaling ratio between the
/// constituent units. It is generic over any numerator and
/// denominator units, which allows implementing arithmetic
/// generically for all pairs without bespoke macros.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Per<N: Unit, D: Unit>(PhantomData<(N, D)>);

impl<N: Unit, D: Unit> Unit for Per<N, D>
where
    N::Dim: DimDiv<D::Dim>,
    <N::Dim as DimDiv<D::Dim>>::Output: Dimension,
{
    const FACTOR: ConversionFactor = N::FACTOR.div(D::FACTOR);
    type Dim = <N::Dim as DimDiv<D::Dim>>::Output;
    /// Structural quotients use the resulting dimension as their kind so that
    /// `Per<Meter, Second>` converts freely among velocity representations.
    type Kind = <N::Dim as DimDiv<D::Dim>>::Output;
    // Generic const-string composition is not yet available; formatted symbols
    // are provided by Display/LowerExp/UpperExp impls for Quantity<Per<...>, S>.
    const SYMBOL: &'static str = "";
}

impl<N: Unit, D: Unit, S: Scalar + Display> Display for Quantity<Per<N, D>, S>
where
    N::Dim: DimDiv<D::Dim>,
    <N::Dim as DimDiv<D::Dim>>::Output: Dimension,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        Display::fmt(&self.value(), f)?;
        write!(f, " {}/{}", N::SYMBOL, D::SYMBOL)
    }
}

impl<N: Unit, D: Unit, S: Scalar + LowerExp> LowerExp for Quantity<Per<N, D>, S>
where
    N::Dim: DimDiv<D::Dim>,
    <N::Dim as DimDiv<D::Dim>>::Output: Dimension,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        LowerExp::fmt(&self.value(), f)?;
        write!(f, " {}/{}", N::SYMBOL, D::SYMBOL)
    }
}

impl<N: Unit, D: Unit, S: Scalar + UpperExp> UpperExp for Quantity<Per<N, D>, S>
where
    N::Dim: DimDiv<D::Dim>,
    <N::Dim as DimDiv<D::Dim>>::Output: Dimension,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        UpperExp::fmt(&self.value(), f)?;
        write!(f, " {}/{}", N::SYMBOL, D::SYMBOL)
    }
}

/// Unit representing the product of two other units.
///
/// `Prod<A, B>` corresponds to `A * B` and carries both the
/// dimensional information and the scaling ratio between the
/// constituent units.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Prod<A: Unit, B: Unit>(PhantomData<(A, B)>);

impl<A: Unit, B: Unit> Unit for Prod<A, B>
where
    A::Dim: DimMul<B::Dim>,
    <A::Dim as DimMul<B::Dim>>::Output: Dimension,
{
    const FACTOR: ConversionFactor = A::FACTOR.mul(B::FACTOR);
    type Dim = <A::Dim as DimMul<B::Dim>>::Output;
    /// Structural products use the resulting dimension as their kind so that
    /// `Prod<Meter, Meter>` converts freely among area representations.
    type Kind = <A::Dim as DimMul<B::Dim>>::Output;
    // Generic const-string composition is not yet available; formatted symbols
    // are provided by Display/LowerExp/UpperExp impls for Quantity<Prod<...>, S>.
    const SYMBOL: &'static str = "";
}

impl<A: Unit, B: Unit, S: Scalar + Display> Display for Quantity<Prod<A, B>, S>
where
    A::Dim: DimMul<B::Dim>,
    <A::Dim as DimMul<B::Dim>>::Output: Dimension,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        Display::fmt(&self.value(), f)?;
        write!(f, " {}·{}", A::SYMBOL, B::SYMBOL)
    }
}

impl<A: Unit, B: Unit, S: Scalar + LowerExp> LowerExp for Quantity<Prod<A, B>, S>
where
    A::Dim: DimMul<B::Dim>,
    <A::Dim as DimMul<B::Dim>>::Output: Dimension,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        LowerExp::fmt(&self.value(), f)?;
        write!(f, " {}·{}", A::SYMBOL, B::SYMBOL)
    }
}

impl<A: Unit, B: Unit, S: Scalar + UpperExp> UpperExp for Quantity<Prod<A, B>, S>
where
    A::Dim: DimMul<B::Dim>,
    <A::Dim as DimMul<B::Dim>>::Output: Dimension,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        UpperExp::fmt(&self.value(), f)?;
        write!(f, " {}·{}", A::SYMBOL, B::SYMBOL)
    }
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use crate::units::length::{Kilometer, Meter};
    use crate::units::time::Second;
    use crate::Quantity;

    // ── Per: Display, LowerExp, UpperExp ──────────────────────────────────────

    #[test]
    fn per_display_formats_value_and_symbol() {
        // 10 m/s with Display
        let qty: Quantity<Per<Meter, Second>> = Quantity::new(10.0);
        let s = format!("{qty}");
        assert_eq!(s, "10 m/s");
    }

    #[test]
    fn per_display_with_precision() {
        let qty: Quantity<Per<Meter, Second>> = Quantity::new(1.5);
        let s = format!("{qty:.2}");
        assert_eq!(s, "1.50 m/s");
    }

    #[test]
    fn per_lower_exp_formats_correctly() {
        let qty: Quantity<Per<Meter, Second>> = Quantity::new(1000.0);
        let s = format!("{qty:e}");
        assert!(s.contains("e"), "Expected scientific notation, got: {s}");
        assert!(s.ends_with("m/s"), "Expected 'm/s' suffix, got: {s}");
    }

    #[test]
    fn per_upper_exp_formats_correctly() {
        let qty: Quantity<Per<Meter, Second>> = Quantity::new(1000.0);
        let s = format!("{qty:E}");
        assert!(s.contains("E"), "Expected uppercase-E notation, got: {s}");
        assert!(s.ends_with("m/s"), "Expected 'm/s' suffix, got: {s}");
    }

    // ── Prod: Display, LowerExp, UpperExp ─────────────────────────────────────

    #[test]
    fn prod_display_formats_value_and_symbol() {
        let qty: Quantity<Prod<Meter, Second>> = Quantity::new(3.0);
        let s = format!("{qty}");
        assert_eq!(s, "3 m·s");
    }

    #[test]
    fn prod_display_with_precision() {
        let qty: Quantity<Prod<Meter, Second>> = Quantity::new(2.5);
        let s = format!("{qty:.3}");
        assert_eq!(s, "2.500 m·s");
    }

    #[test]
    fn prod_lower_exp_formats_correctly() {
        let qty: Quantity<Prod<Kilometer, Second>> = Quantity::new(5000.0);
        let s = format!("{qty:.2e}");
        assert!(s.contains("e"), "Expected scientific notation, got: {s}");
        assert!(s.ends_with("km·s"), "Expected 'km·s' suffix, got: {s}");
    }

    #[test]
    fn prod_upper_exp_formats_correctly() {
        let qty: Quantity<Prod<Kilometer, Second>> = Quantity::new(5000.0);
        let s = format!("{qty:.2E}");
        assert!(s.contains("E"), "Expected uppercase-E notation, got: {s}");
        assert!(s.ends_with("km·s"), "Expected 'km·s' suffix, got: {s}");
    }

    // ── Unitless: LowerExp, UpperExp ──────────────────────────────────────────
    // (tests removed — Unitless is no longer a type; same-unit division returns S)
}
