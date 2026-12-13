// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Scientific quantity-kind markers.
//!
//! QTTY distinguishes four independent axes of a typed quantity:
//!
//! 1. **Physical dimension** ([`Dimension`](crate::Dimension)) — e.g. length vs time.
//! 2. **Scientific quantity kind** ([`QuantityKind`]) — e.g. optical depth vs albedo.
//! 3. **Unit representation** ([`Unit`](crate::Unit)) — e.g. metre vs kilometre.
//! 4. **Numerical representation** ([`Scalar`](crate::scalar::Scalar)) — e.g. `f64` vs `i32`.
//!
//! Units that share a dimension are not automatically scientifically interchangeable.
//! Ordinary conversions ([`Quantity::to`](crate::Quantity::to) and friends) require
//! matching `Unit::Kind` values. Dimensional arithmetic still composes freely:
//! multiplying length by time remains valid even when the operands' kinds differ.
//!
//! # Default kind policy
//!
//! - Built-in dimensionful units use their dimension alias as `Kind` (via the
//!   [`Unit`](qtty_derive::Unit) derive default).
//! - Structural [`Per`](crate::Per) / [`Prod`](crate::Prod) units use their
//!   resulting dimension as `Kind`, so `Prod<Meter, Meter>` (area) converts to
//!   other area units such as hectare.
//! - Named dimensionless markers each use **themselves** as `Kind`, so
//!   optical depth cannot be relabeled as albedo through ordinary conversion.
//!
//! Downstream units may select any `Kind` that implements [`QuantityKind`],
//! including a shared kind such as [`Ratio`](crate::units::dimensionless::Ratio)
//! for generic dimensionless ratios.
//!
//! # Explicit semantic interpretation
//!
//! When a scientifically defined model produces a generic
//! [`Ratio`](crate::units::dimensionless::Ratio) (for example `(-τ).exp()` under
//! Beer–Lambert attenuation), call
//! [`Quantity::interpret_as`](crate::Quantity::interpret_as) to assert the
//! intended named dimensionless kind. That is a modeling assertion, not a unit
//! conversion.

/// Marker trait for scientific quantity kinds.
///
/// Every [`Dimension`](crate::Dimension) is automatically a quantity kind, which
/// covers the common case where kind coincides with physical dimension.
/// Named dimensionless unit markers also implement this trait so they can serve
/// as distinct kinds.
pub trait QuantityKind: 'static {}

impl<T: crate::dimension::Dimension> QuantityKind for T {}

/// Classification of a kind for the result-unit rules of
/// [`unit_arithmetic`](crate::unit_arithmetic).
///
/// [`IsGenericDimensionless`](Self::IsGenericDimensionless) is `B1` for the
/// dimensionless dimension used as a kind, which makes a dimensionless unit of
/// that kind an ordinary *scalar* (a plain number that scales other quantities
/// without changing their unit). It is `B0` for every other kind, including
/// every named dimensionless marker.
///
/// Dimensions are classified automatically and `#[derive(Unit)]` classifies the
/// unit it derives for (a unit serving as its own kind is a named kind). Only a
/// hand-written kind marker has to implement this trait, with
/// `IsGenericDimensionless = B0`, to take part in `*` and `/`.
pub trait KindClass {
    /// `B1` for the generic dimensionless kind, `B0` otherwise.
    type IsGenericDimensionless: typenum::Bit;
}

impl<T: crate::dimension::DimIsZero> KindClass for T {
    type IsGenericDimensionless = <T as crate::dimension::DimIsZero>::Flag;
}
