// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Result-unit selection for quantity multiplication and division.
//!
//! The blanket `Quantity<A, S> * Quantity<B, S>` and
//! `Quantity<N, S> / Quantity<D, S>` operators delegate to [`UnitMul`] and
//! [`UnitDiv`] to select the result unit. Every rule is a *generic* impl over
//! [`NominalUnit`], so units declared with `#[derive(Unit)]` (built-in or
//! downstream) participate in arithmetic with every other unit without any
//! pairwise registration, and the number of trait impls grows linearly with the
//! number of operand shapes rather than quadratically with the number of units.
//!
//! # Result-unit policy
//!
//! Arithmetic never changes the stored number except by the operation itself:
//! no operator converts an operand to a canonical unit.
//!
//! | Operation | Result unit | Value |
//! |-----------|-------------|-------|
//! | `A * B` (both nominal) | [`Prod<A, B>`](Prod) | `a * b` |
//! | `A / B` (`B` nominal, **including `A == B`**) | [`Per<A, B>`](Per) | `a / b` |
//! | `Per<N, D> * D` and `D * Per<N, D>` | `N` (structural cancellation) | `n * d` |
//! | `N / Per<N, D>` | `D` (structural cancellation) | `n / q` |
//! | `X / X` for a structural quotient `X = Per<N, D>` | [`Per<X, X>`](Per) | `a / b` |
//!
//! A [`Prod`] of nominal units (such as `SquareMeter = Prod<Meter, Meter>`) is
//! nominal for these purposes, so area, volume and solid-angle units multiply
//! and divide like any declared unit.
//!
//! A quotient whose operands share a dimension is a *typed dimensionless
//! quantity*: its dimension is [`Dimensionless`](crate::Dimensionless), its kind
//! is the generic dimensionless kind, and its [`Unit::FACTOR`] is the exact
//! ratio of the operand factors (`1` for `A / A`, `1/1000` for `m / km`).
//! The stored number is the quotient of the stored numbers, so no information is
//! lost or rounded by the operator; use
//! [`Quantity::to`](crate::Quantity::to)`::<Ratio>()` to obtain the canonical
//! ratio, or [`Quantity::ratio_to`](crate::Quantity::ratio_to) to compute it
//! directly from two quantities of the same kind.
//!
//! Dividing quantities of equal dimension but different scientific kind is
//! allowed (the result is a structural quotient) and the kind distinction is
//! preserved by `ratio_to`/`to`, which reject incompatible kinds at compile
//! time.

use crate::dimension::{DimDiv, DimMul, Dimension};
use crate::unit::{NominalUnit, Per, Prod, Unit};

/// Selects the unit of `Quantity<Self, S> / Quantity<Rhs, S>`.
///
/// Implemented generically; downstream units need no registration.
pub trait UnitDiv<Rhs: Unit>: Unit {
    /// The unit of the quotient.
    type Output: Unit;
}

/// Selects the unit of `Quantity<Self, S> * Quantity<Rhs, S>`.
///
/// Implemented generically; downstream units need no registration.
pub trait UnitMul<Rhs: Unit>: Unit {
    /// The unit of the product.
    type Output: Unit;
}

/// Inverse of squaring at the type level: maps a "squared" unit back to its
/// root unit.
///
/// Implemented for [`Prod<U, U>`](Prod), so any unit that arises as the
/// dimensional square of another unit (e.g. `Prod<Meter, Meter>`) carries a
/// `Root = U` and can be square-rooted via
/// [`Quantity::sqrt`](crate::Quantity::sqrt).
///
/// Only the **symmetric** product `Prod<U, U>` has a well-defined root; mixed
/// products such as `Prod<Meter, Second>` do not.
pub trait UnitSqrt: Unit {
    /// The unit obtained by taking the dimensional square root of `Self`.
    type Root: Unit;
}

impl<U: Unit> UnitSqrt for Prod<U, U>
where
    U::Dim: DimMul<U::Dim>,
    <U::Dim as DimMul<U::Dim>>::Output: Dimension,
{
    type Root = U;
}

// ─────────────────────────────────────────────────────────────────────────────
// Division
// ─────────────────────────────────────────────────────────────────────────────

// `A / B → Per<A, B>` for any numerator and a nominal denominator, including
// `A == B`. Disjoint from the structural rules below because `Per` and `Prod`
// are never `NominalUnit`.
impl<A: Unit, B: NominalUnit> UnitDiv<B> for A
where
    A::Dim: DimDiv<B::Dim>,
    <A::Dim as DimDiv<B::Dim>>::Output: Dimension,
{
    type Output = Per<A, B>;
}

// `N / Per<N, D> → D`
impl<N: Unit, D: Unit> UnitDiv<Per<N, D>> for N
where
    N::Dim: DimDiv<D::Dim>,
    <N::Dim as DimDiv<D::Dim>>::Output: Dimension,
    N::Dim: DimDiv<<N::Dim as DimDiv<D::Dim>>::Output>,
    <N::Dim as DimDiv<<N::Dim as DimDiv<D::Dim>>::Output>>::Output: Dimension,
{
    type Output = D;
}

// `Per<N, D> / Per<N, D> → Per<Per<N, D>, Per<N, D>>`
impl<N: Unit, D: Unit> UnitDiv<Per<N, D>> for Per<N, D>
where
    N::Dim: DimDiv<D::Dim>,
    <N::Dim as DimDiv<D::Dim>>::Output: Dimension,
    <N::Dim as DimDiv<D::Dim>>::Output: DimDiv<<N::Dim as DimDiv<D::Dim>>::Output>,
    <<N::Dim as DimDiv<D::Dim>>::Output as DimDiv<<N::Dim as DimDiv<D::Dim>>::Output>>::Output:
        Dimension,
{
    type Output = Per<Per<N, D>, Per<N, D>>;
}

// ─────────────────────────────────────────────────────────────────────────────
// Multiplication
// ─────────────────────────────────────────────────────────────────────────────

// `A * B → Prod<A, B>` for nominal operands.
impl<A: NominalUnit, B: NominalUnit> UnitMul<B> for A
where
    A::Dim: DimMul<B::Dim>,
    <A::Dim as DimMul<B::Dim>>::Output: Dimension,
{
    type Output = Prod<A, B>;
}

// `Per<N, D> * D → N`
impl<N: Unit, D: Unit> UnitMul<D> for Per<N, D>
where
    N::Dim: DimDiv<D::Dim>,
    <N::Dim as DimDiv<D::Dim>>::Output: Dimension,
    <N::Dim as DimDiv<D::Dim>>::Output: DimMul<D::Dim>,
    <<N::Dim as DimDiv<D::Dim>>::Output as DimMul<D::Dim>>::Output: Dimension,
{
    type Output = N;
}

// `D * Per<N, D> → N`
impl<N: Unit, D: Unit> UnitMul<Per<N, D>> for D
where
    N::Dim: DimDiv<D::Dim>,
    <N::Dim as DimDiv<D::Dim>>::Output: Dimension,
    D::Dim: DimMul<<N::Dim as DimDiv<D::Dim>>::Output>,
    <D::Dim as DimMul<<N::Dim as DimDiv<D::Dim>>::Output>>::Output: Dimension,
{
    type Output = N;
}
