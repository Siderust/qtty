// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Result-unit selection for quantity multiplication and division.
//!
//! The blanket `Quantity<A, S> * Quantity<B, S>` and
//! `Quantity<N, S> / Quantity<D, S>` operators delegate to [`UnitMul`] and
//! [`UnitDiv`]. Each answers three separate questions:
//!
//! 1. **Which physical dimension results?** Exponent arithmetic in
//!    [`DimMul`]/[`DimDiv`]; it is never a policy choice.
//! 2. **Which unit represents it?** The rules below (`Output`).
//! 3. **Which number is stored?** The exact value `a ∘ b` expressed in `Output`,
//!    obtained with one scaling by `F(ScaleFrom) / F(ScaleTo)` evaluated by the
//!    numerical kernel of [`convert`](crate::convert) together with the
//!    operation itself (never as an operation followed by a lossy conversion).
//!
//! Every rule is a *generic* impl selected by type-level flags, so a unit
//! declared with `#[derive(Unit)]` (built-in or downstream) takes part in all
//! arithmetic with no registration, and the number of impls does not depend on
//! the size of the unit catalog.
//!
//! # Result-unit policy
//!
//! A unit is a **scalar** when its dimension is dimensionless *and* its kind is
//! the generic dimensionless kind (`Ratio`, percent-like units, the structural
//! quotient of two like quantities). Dimensionless units of a named kind
//! (optical depth, albedo, …) are *not* scalars: they keep their meaning.
//!
//! | Operation | Result | Notes |
//! |-----------|--------|-------|
//! | scalar `*` scalar, scalar `/` scalar | `Ratio` | |
//! | `X * scalar`, `scalar * X`, `X / scalar` (`X` not a scalar) | `X` | value scaled by the scalar's factor |
//! | result dimension is dimensionless (`m/km`, `(m/s)*(s/m)`, `albedo * albedo`) | `Ratio` | factor applied once |
//! | `Per<N, D> * Y` with `Y` of the dimension of `D` | `N` | cancellation, scaled by `F(Y)/F(D)` |
//! | `Y * Per<N, D>` with `Y` of the dimension of `D` | `N` | same |
//! | `Y / Per<N, D>` with `Y` of the dimension of `N` | `D` | scaled by `F(Y)/F(N)` |
//! | any other `A * B` | [`Prod<A, B>`](Prod) | no conversion |
//! | any other `A / B` | [`Per<A, B>`](Per) | no conversion |
//!
//! The stored number never changes meaning silently: when the selected unit
//! differs in scale from the structural result, the scale factor is part of the
//! computation (`1 km / 500 m` is exactly `2`, also for integer scalars).
//!
//! # Quantity kinds
//!
//! A product or quotient is a *new* quantity, so operands of different kinds
//! may be combined: only equality of **conversion** targets is kind-checked.
//! Kind information propagates as follows.
//!
//! - Multiplying or dividing by a scalar preserves the other operand's unit and
//!   kind (`transmittance / Ratio` is a transmittance).
//! - A dimensionless result of operands that are not scalars is the generic
//!   `Ratio`; relabelling it as a named kind is an explicit modeling assertion
//!   ([`Quantity::interpret_as`](crate::Quantity::interpret_as)).
//! - A named dimensionless kind multiplied by a dimensionful quantity stays
//!   structural (`Prod<Meter, OpticalDepth>`); use
//!   [`Quantity::scale_by`](crate::Quantity::scale_by) to scale a quantity
//!   by a named dimensionless factor while keeping the receiver's unit.
//!
//! # Limits
//!
//! Only the cancellations in the table are simplified: `(m/s) * (s/kg)` is
//! `Prod<Per<m, s>, Per<s, kg>>`, not `Per<m, kg>`, and `(m/s) / m` is a
//! structural `Per`. Structural units convert to equivalent named units with
//! [`Quantity::to`](crate::Quantity::to).

use crate::dimension::{DimDiv, DimIsZero, DimMul, Dimension};
use crate::quantity_kind::KindClass;
use crate::unit::{NominalUnit, Per, Prod, Unit};
use crate::units::dimensionless::Ratio;
use typenum::{Bit, B0, B1};

/// Selects the unit of `Quantity<Self, S> / Quantity<Rhs, S>`.
///
/// Implemented generically; downstream units need no registration.
pub trait UnitDiv<Rhs: Unit>: Unit {
    /// The unit of the quotient.
    type Output: Unit;
    /// Unit whose factor is the numerator of the scale applied to `a / b`.
    #[doc(hidden)]
    type ScaleFrom: Unit;
    /// Unit whose factor is the denominator of the scale applied to `a / b`.
    #[doc(hidden)]
    type ScaleTo: Unit;
}

/// Selects the unit of `Quantity<Self, S> * Quantity<Rhs, S>`.
///
/// Implemented generically; downstream units need no registration.
pub trait UnitMul<Rhs: Unit>: Unit {
    /// The unit of the product.
    type Output: Unit;
    /// Unit whose factor is the numerator of the scale applied to `a * b`.
    #[doc(hidden)]
    type ScaleFrom: Unit;
    /// Unit whose factor is the denominator of the scale applied to `a * b`.
    #[doc(hidden)]
    type ScaleTo: Unit;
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
// Type-level classification helpers
// ─────────────────────────────────────────────────────────────────────────────

/// `B1` when `Self / R` is dimensionless, i.e. the dimensions are equal.
#[doc(hidden)]
pub trait QuotientIsDimensionless<R: Dimension>: Dimension {
    type Flag: Bit;
}

impl<L, R> QuotientIsDimensionless<R> for L
where
    L: DimDiv<R>,
    R: Dimension,
    <L as DimDiv<R>>::Output: DimIsZero,
{
    type Flag = <<L as DimDiv<R>>::Output as DimIsZero>::Flag;
}

/// `B1` when `Self * R` is dimensionless.
#[doc(hidden)]
pub trait ProductIsDimensionless<R: Dimension>: Dimension {
    type Flag: Bit;
}

impl<L, R> ProductIsDimensionless<R> for L
where
    L: DimMul<R>,
    R: Dimension,
    <L as DimMul<R>>::Output: DimIsZero,
{
    type Flag = <<L as DimMul<R>>::Output as DimIsZero>::Flag;
}

/// `B1` when the unit is a scalar: dimensionless with the generic kind.
#[doc(hidden)]
pub trait IsScalarUnit: Unit {
    type Flag: Bit;
}

impl<U: Unit> IsScalarUnit for U
where
    U::Kind: KindClass,
{
    type Flag = <<U as Unit>::Kind as KindClass>::IsGenericDimensionless;
}

/// Whether a quotient `X / Self` cancels structurally (`Self = Per<N, D>` and
/// `X` has the dimension of `N`).
#[doc(hidden)]
pub trait NumeratorCancels<X: Unit>: Unit {
    type Flag: Bit;
}

impl<X: Unit, U: NominalUnit> NumeratorCancels<X> for U {
    type Flag = B0;
}

impl<X: Unit, N: Unit, D: Unit> NumeratorCancels<X> for Per<N, D>
where
    N::Dim: DimDiv<D::Dim>,
    <N::Dim as DimDiv<D::Dim>>::Output: Dimension,
    X::Dim: QuotientIsDimensionless<N::Dim>,
{
    type Flag = <X::Dim as QuotientIsDimensionless<N::Dim>>::Flag;
}

/// Whether a product `X * Self` cancels structurally (`Self = Per<N, D>` and
/// `X` has the dimension of `D`).
#[doc(hidden)]
pub trait DenominatorCancels<X: Unit>: Unit {
    type Flag: Bit;
}

impl<X: Unit, U: NominalUnit> DenominatorCancels<X> for U {
    type Flag = B0;
}

impl<X: Unit, N: Unit, D: Unit> DenominatorCancels<X> for Per<N, D>
where
    N::Dim: DimDiv<D::Dim>,
    <N::Dim as DimDiv<D::Dim>>::Output: Dimension,
    X::Dim: QuotientIsDimensionless<D::Dim>,
{
    type Flag = <X::Dim as QuotientIsDimensionless<D::Dim>>::Flag;
}

// ─────────────────────────────────────────────────────────────────────────────
// Division
// ─────────────────────────────────────────────────────────────────────────────

/// Rule selected by the flags (numerator is a scalar, denominator is a scalar,
/// result is dimensionless).
#[doc(hidden)]
pub trait DivRule<B: Unit, FA: Bit, FB: Bit, FD: Bit>: Unit {
    type Output: Unit;
    type ScaleFrom: Unit;
    type ScaleTo: Unit;
}

// scalar / scalar → Ratio
impl<A: Unit, B: Unit, FD: Bit> DivRule<B, B1, B1, FD> for A {
    type Output = Ratio;
    type ScaleFrom = A;
    type ScaleTo = B;
}

// X / scalar → X
impl<A: Unit, B: Unit, FD: Bit> DivRule<B, B0, B1, FD> for A {
    type Output = A;
    type ScaleFrom = Ratio;
    type ScaleTo = B;
}

// dimensionless result of non-scalar denominators → Ratio
impl<A: Unit, B: Unit, FA: Bit> DivRule<B, FA, B0, B1> for A {
    type Output = Ratio;
    type ScaleFrom = A;
    type ScaleTo = B;
}

// dimensionful result: structural unit, possibly cancelling.
impl<A: Unit, B: Unit, FA: Bit> DivRule<B, FA, B0, B0> for A
where
    B: NumeratorCancels<A>,
    A: DivStructural<B, <B as NumeratorCancels<A>>::Flag>,
{
    type Output = <A as DivStructural<B, <B as NumeratorCancels<A>>::Flag>>::Output;
    type ScaleFrom = <A as DivStructural<B, <B as NumeratorCancels<A>>::Flag>>::ScaleFrom;
    type ScaleTo = <A as DivStructural<B, <B as NumeratorCancels<A>>::Flag>>::ScaleTo;
}

/// Structural quotient, `Cancel` telling whether `B = Per<N, D>` cancels `A`.
#[doc(hidden)]
pub trait DivStructural<B: Unit, Cancel: Bit>: Unit {
    type Output: Unit;
    type ScaleFrom: Unit;
    type ScaleTo: Unit;
}

// `Y / Per<N, D> → D` for `Y` of the dimension of `N`.
impl<A: Unit, N: Unit, D: Unit> DivStructural<Per<N, D>, B1> for A
where
    N::Dim: DimDiv<D::Dim>,
    <N::Dim as DimDiv<D::Dim>>::Output: Dimension,
{
    type Output = D;
    type ScaleFrom = A;
    type ScaleTo = N;
}

// Non-cancelling quotient by a structural denominator.
impl<A: Unit, N: Unit, D: Unit> DivStructural<Per<N, D>, B0> for A
where
    N::Dim: DimDiv<D::Dim>,
    <N::Dim as DimDiv<D::Dim>>::Output: Dimension,
    A::Dim: DimDiv<<N::Dim as DimDiv<D::Dim>>::Output>,
    <A::Dim as DimDiv<<N::Dim as DimDiv<D::Dim>>::Output>>::Output: Dimension,
{
    type Output = Per<A, Per<N, D>>;
    type ScaleFrom = A;
    type ScaleTo = A;
}

// Quotient by a nominal denominator.
impl<A: Unit, B: NominalUnit> DivStructural<B, B0> for A
where
    A::Dim: DimDiv<B::Dim>,
    <A::Dim as DimDiv<B::Dim>>::Output: Dimension,
{
    type Output = Per<A, B>;
    type ScaleFrom = A;
    type ScaleTo = A;
}

impl<A: Unit, B: Unit> UnitDiv<B> for A
where
    <A as Unit>::Dim: QuotientIsDimensionless<<B as Unit>::Dim>,
    A: IsScalarUnit,
    B: IsScalarUnit,
    A: DivRule<
        B,
        <A as IsScalarUnit>::Flag,
        <B as IsScalarUnit>::Flag,
        <<A as Unit>::Dim as QuotientIsDimensionless<<B as Unit>::Dim>>::Flag,
    >,
{
    type Output = <A as DivRule<
        B,
        <A as IsScalarUnit>::Flag,
        <B as IsScalarUnit>::Flag,
        <<A as Unit>::Dim as QuotientIsDimensionless<<B as Unit>::Dim>>::Flag,
    >>::Output;
    type ScaleFrom = <A as DivRule<
        B,
        <A as IsScalarUnit>::Flag,
        <B as IsScalarUnit>::Flag,
        <<A as Unit>::Dim as QuotientIsDimensionless<<B as Unit>::Dim>>::Flag,
    >>::ScaleFrom;
    type ScaleTo = <A as DivRule<
        B,
        <A as IsScalarUnit>::Flag,
        <B as IsScalarUnit>::Flag,
        <<A as Unit>::Dim as QuotientIsDimensionless<<B as Unit>::Dim>>::Flag,
    >>::ScaleTo;
}

// ─────────────────────────────────────────────────────────────────────────────
// Multiplication
// ─────────────────────────────────────────────────────────────────────────────

/// Rule selected by the flags (left is a scalar, right is a scalar, result is
/// dimensionless).
#[doc(hidden)]
pub trait MulRule<B: Unit, FA: Bit, FB: Bit, FD: Bit>: Unit {
    type Output: Unit;
    type ScaleFrom: Unit;
    type ScaleTo: Unit;
}

// scalar * scalar → Ratio
impl<A: Unit, B: Unit, FD: Bit> MulRule<B, B1, B1, FD> for A
where
    A::Dim: DimMul<B::Dim>,
    <A::Dim as DimMul<B::Dim>>::Output: Dimension,
{
    type Output = Ratio;
    type ScaleFrom = Prod<A, B>;
    type ScaleTo = Ratio;
}

// scalar * X → X
impl<A: Unit, B: Unit, FD: Bit> MulRule<B, B1, B0, FD> for A {
    type Output = B;
    type ScaleFrom = A;
    type ScaleTo = Ratio;
}

// X * scalar → X
impl<A: Unit, B: Unit, FD: Bit> MulRule<B, B0, B1, FD> for A {
    type Output = A;
    type ScaleFrom = B;
    type ScaleTo = Ratio;
}

// dimensionless result of non-scalars → Ratio
impl<A: Unit, B: Unit> MulRule<B, B0, B0, B1> for A
where
    A::Dim: DimMul<B::Dim>,
    <A::Dim as DimMul<B::Dim>>::Output: Dimension,
{
    type Output = Ratio;
    type ScaleFrom = Prod<A, B>;
    type ScaleTo = Ratio;
}

// dimensionful result: structural unit, possibly cancelling.
impl<A: Unit, B: Unit> MulRule<B, B0, B0, B0> for A
where
    A: DenominatorCancels<B>,
    B: DenominatorCancels<A>,
    A: MulStructural<B, <A as DenominatorCancels<B>>::Flag, <B as DenominatorCancels<A>>::Flag>,
{
    type Output = <A as MulStructural<
        B,
        <A as DenominatorCancels<B>>::Flag,
        <B as DenominatorCancels<A>>::Flag,
    >>::Output;
    type ScaleFrom = <A as MulStructural<
        B,
        <A as DenominatorCancels<B>>::Flag,
        <B as DenominatorCancels<A>>::Flag,
    >>::ScaleFrom;
    type ScaleTo = <A as MulStructural<
        B,
        <A as DenominatorCancels<B>>::Flag,
        <B as DenominatorCancels<A>>::Flag,
    >>::ScaleTo;
}

/// Structural product; `LeftCancels` / `RightCancels` tell whether the left
/// (right) operand is a `Per<N, D>` whose denominator cancels the other operand.
#[doc(hidden)]
pub trait MulStructural<B: Unit, LeftCancels: Bit, RightCancels: Bit>: Unit {
    type Output: Unit;
    type ScaleFrom: Unit;
    type ScaleTo: Unit;
}

// `Per<N, D> * Y → N` for `Y` of the dimension of `D`.
impl<N: Unit, D: Unit, B: Unit, R: Bit> MulStructural<B, B1, R> for Per<N, D>
where
    N::Dim: DimDiv<D::Dim>,
    <N::Dim as DimDiv<D::Dim>>::Output: Dimension,
{
    type Output = N;
    type ScaleFrom = B;
    type ScaleTo = D;
}

// `Y * Per<N, D> → N` for `Y` of the dimension of `D`.
impl<A: Unit, N: Unit, D: Unit> MulStructural<Per<N, D>, B0, B1> for A
where
    N::Dim: DimDiv<D::Dim>,
    <N::Dim as DimDiv<D::Dim>>::Output: Dimension,
{
    type Output = N;
    type ScaleFrom = A;
    type ScaleTo = D;
}

// Everything else is the structural product.
impl<A: Unit, B: Unit> MulStructural<B, B0, B0> for A
where
    A::Dim: DimMul<B::Dim>,
    <A::Dim as DimMul<B::Dim>>::Output: Dimension,
{
    type Output = Prod<A, B>;
    type ScaleFrom = A;
    type ScaleTo = A;
}

impl<A: Unit, B: Unit> UnitMul<B> for A
where
    <A as Unit>::Dim: ProductIsDimensionless<<B as Unit>::Dim>,
    A: IsScalarUnit,
    B: IsScalarUnit,
    A: MulRule<
        B,
        <A as IsScalarUnit>::Flag,
        <B as IsScalarUnit>::Flag,
        <<A as Unit>::Dim as ProductIsDimensionless<<B as Unit>::Dim>>::Flag,
    >,
{
    type Output = <A as MulRule<
        B,
        <A as IsScalarUnit>::Flag,
        <B as IsScalarUnit>::Flag,
        <<A as Unit>::Dim as ProductIsDimensionless<<B as Unit>::Dim>>::Flag,
    >>::Output;
    type ScaleFrom = <A as MulRule<
        B,
        <A as IsScalarUnit>::Flag,
        <B as IsScalarUnit>::Flag,
        <<A as Unit>::Dim as ProductIsDimensionless<<B as Unit>::Dim>>::Flag,
    >>::ScaleFrom;
    type ScaleTo = <A as MulRule<
        B,
        <A as IsScalarUnit>::Flag,
        <B as IsScalarUnit>::Flag,
        <<A as Unit>::Dim as ProductIsDimensionless<<B as Unit>::Dim>>::Flag,
    >>::ScaleTo;
}
