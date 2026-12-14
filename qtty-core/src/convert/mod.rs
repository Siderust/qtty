// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Numerical conversion kernel and explicit failure contracts.
//!
//! This module owns the numerical policy of unit conversion; dimensions and
//! quantity kinds are checked by the type system. It is shared by
//! [`Quantity`](crate::Quantity), the generated `From` conversions, and
//! adapters.
//!
//! # Single source of truth
//!
//! Every unit declares one [`ConversionFactor`] ([`Unit::FACTOR`]): its scale
//! relative to the canonical unit of its dimension, together with an explicit
//! declaration of whether that scale is an exact rational by definition. All
//! other views (`RATIO`, relative scales, plans) are derived from it.
//!
//! The source and destination factors are kept separate until the scalar
//! family decides how to combine them, so that floating-point conversion never
//! depends on the range of 128-bit integers and exact conversion never depends
//! on a rounded `f64`.
//!
//! # Contract matrix
//!
//! | Family | `to` | `try_to` | `try_to_with` |
//! |--------|------|----------|---------------|
//! | `f64`, `f32` | IEEE-754 result; `NaN` for an invalid factor | finite result, or [`Overflow`](ConversionError::Overflow) / [`Underflow`](ConversionError::Underflow) | [`UnsupportedPolicy`](ConversionError::UnsupportedPolicy) |
//! | Integers | not provided | exact result, or an error | [`LossyPolicy`] |
//! | Rationals | not provided | exact result, or an error | only [`LossyPolicy::Exact`] |
//!
//! # Exact integer arithmetic
//!
//! For an exact relative scale `num / den` (lowest terms) the value
//! `|v| * num / den` is evaluated as an exact 256-bit product divided by a
//! 128-bit divisor, yielding one quotient and one remainder. Every policy is a
//! decision on that single pair:
//!
//! | Policy | Remainder `r != 0` | Quotient out of range |
//! |--------|--------------------|-----------------------|
//! | [`Exact`](LossyPolicy::Exact) | [`PrecisionLoss`](ConversionError::PrecisionLoss) | [`Overflow`](ConversionError::Overflow) |
//! | [`Truncate`](LossyPolicy::Truncate) | discarded | [`Overflow`](ConversionError::Overflow) |
//! | [`Round`](LossyPolicy::Round) | half away from zero (`2r >= den`) | [`Overflow`](ConversionError::Overflow) |
//! | [`Saturate`](LossyPolicy::Saturate) | discarded | clamped to the scalar bounds |
//!
//! No intermediate overflow can change the outcome: the answer is a function of
//! the mathematical result only.

mod factor;
mod float;
mod integer;
#[cfg(feature = "scalar-rational")]
pub(crate) mod rational;
#[cfg(all(test, feature = "std"))]
pub(crate) mod test_support;
pub(crate) mod wide;

use crate::scalar::Scalar;
use crate::unit::Unit;
use core::fmt;
use core::marker::PhantomData;

pub use factor::ConversionFactor;
#[doc(hidden)]
pub use float::Op;
pub use float::{apply_unit_ratio_f64, try_apply_unit_ratio_f64};

pub(crate) use factor::{relative, RelFactor};
pub(crate) use float::{
    apply_scale_const, convert_real, scale_for, scale_real, scaled_real, try_cast_real_f64,
    try_convert_real, try_scaled_real, Scale,
};

/// Failure reason for a fallible numerical conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ConversionError {
    /// Result exceeds the destination scalar's finite range.
    Overflow,
    /// Nonzero finite value flushed to zero in the destination representation.
    Underflow,
    /// Exactness required but not established (remainder, approximate factor, …).
    PrecisionLoss,
    /// Non-finite value where the contract forbids it.
    NonFinite,
    /// A unit factor is zero, negative, non-finite, or otherwise unusable.
    InvalidFactor,
    /// Requested [`LossyPolicy`] does not apply to this scalar family.
    UnsupportedPolicy,
    /// The divisor of a checked quotient is zero.
    DivisionByZero,
}

impl fmt::Display for ConversionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow => f.write_str("conversion overflow"),
            Self::Underflow => f.write_str("conversion underflow"),
            Self::PrecisionLoss => f.write_str("conversion precision loss"),
            Self::NonFinite => f.write_str("non-finite conversion value"),
            Self::InvalidFactor => f.write_str("invalid conversion factor"),
            Self::UnsupportedPolicy => f.write_str("unsupported conversion policy for scalar"),
            Self::DivisionByZero => f.write_str("division by zero"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for ConversionError {}

/// Explicit authorisation of how an inexact integer result is produced.
///
/// The policy decides what happens to a nonzero remainder and to an
/// out-of-range result. It is independent of whether the unit factor is exact:
/// an [`Approximate`](ConversionFactor::Approximate) factor additionally
/// requires a policy other than [`Exact`](Self::Exact), because the result then
/// carries the factor's own uncertainty (see
/// [`Quantity::try_to_with`](crate::Quantity::try_to_with)).
///
/// Ordinary floating-point rounding is part of IEEE-754 arithmetic and does not
/// use these policies; applying one to a [`Real`](crate::Real) scalar yields
/// [`ConversionError::UnsupportedPolicy`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum LossyPolicy {
    /// Require a mathematically exact result in the destination representation.
    #[default]
    Exact,
    /// Truncate toward zero; fail on range overflow.
    Truncate,
    /// Round half away from zero; fail on range overflow.
    Round,
    /// Truncate toward zero and clamp the **final** result to the scalar bounds.
    Saturate,
}

/// Precomputed relationship between a source unit `U` and a destination unit `T`.
///
/// Every field is a compile-time constant of the unit pair.
pub(crate) struct Plan<U, T>(PhantomData<(U, T)>);

impl<U: Unit, T: Unit> Plan<U, T> {
    /// Exact relative factor `U / T`, when both factors are exact.
    pub(crate) const REL_FACTOR: RelFactor = relative(U::FACTOR, T::FACTOR);
    /// `f64` view of the source factor.
    pub(crate) const SRC_F: f64 = U::FACTOR.as_f64();
    /// `f64` view of the destination factor.
    pub(crate) const DST_F: f64 = T::FACTOR.as_f64();
    /// Floating-point scaling strategy.
    pub(crate) const SCALE: Scale = scale_for(Self::REL_FACTOR, Self::SRC_F, Self::DST_F);
}

/// Scaling of a unit `V` relative to the unit factor `1`.
pub(crate) struct UnitScale<V>(PhantomData<V>);

impl<V: Unit> UnitScale<V> {
    pub(crate) const SRC_F: f64 = V::FACTOR.as_f64();
    pub(crate) const SCALE: Scale = scale_for(
        relative(V::FACTOR, ConversionFactor::unity()),
        Self::SRC_F,
        1.0,
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Scalar family dispatch
// ─────────────────────────────────────────────────────────────────────────────

/// Dispatch trait for representation-aware unit conversion.
///
/// Not part of the consumer API; it is public only so that
/// [`Quantity::try_to`](crate::Quantity::try_to) can name it in bounds.
#[doc(hidden)]
pub trait ScalarUnitConvert: Scalar {
    /// Default checked conversion for this scalar family.
    fn convert_unit_default<U: Unit, T: Unit>(self) -> Result<Self, ConversionError>;

    /// Conversion under an explicit [`LossyPolicy`].
    fn convert_unit_with_policy<U: Unit, T: Unit>(
        self,
        policy: LossyPolicy,
    ) -> Result<Self, ConversionError>;

    /// Checked `a ∘ b` scaled by `F / T`: `policy` is `None` for the family's
    /// default contract.
    fn try_scaled<F: Unit, T: Unit>(
        op: Op,
        a: Self,
        b: Self,
        policy: Option<LossyPolicy>,
    ) -> Result<Self, ConversionError>;

    /// Infallible `a ∘ b` scaled by `F / T` (the operator contract of the
    /// family; see the module documentation).
    fn scaled<F: Unit, T: Unit>(op: Op, a: Self, b: Self) -> Self;
}

macro_rules! impl_scalar_unit_convert_real {
    ($($t:ty),*) => {$(
        impl ScalarUnitConvert for $t {
            #[inline]
            fn convert_unit_default<U: Unit, T: Unit>(self) -> Result<Self, ConversionError> {
                try_convert_real::<U, T, $t>(self)
            }
            #[inline]
            fn convert_unit_with_policy<U: Unit, T: Unit>(
                self,
                _policy: LossyPolicy,
            ) -> Result<Self, ConversionError> {
                if matches!(Plan::<U, T>::SCALE, Scale::Invalid) {
                    return Err(ConversionError::InvalidFactor);
                }
                Err(ConversionError::UnsupportedPolicy)
            }
            #[inline]
            fn try_scaled<F: Unit, T: Unit>(
                op: Op,
                a: Self,
                b: Self,
                policy: Option<LossyPolicy>,
            ) -> Result<Self, ConversionError> {
                if policy.is_some() {
                    if matches!(Plan::<F, T>::SCALE, Scale::Invalid) {
                        return Err(ConversionError::InvalidFactor);
                    }
                    return Err(ConversionError::UnsupportedPolicy);
                }
                try_scaled_real::<F, T, $t>(op, a, b)
            }
            #[inline]
            fn scaled<F: Unit, T: Unit>(op: Op, a: Self, b: Self) -> Self {
                scaled_real::<F, T, $t>(op, a, b)
            }
        }
    )*};
}

impl_scalar_unit_convert_real!(f64, f32);

macro_rules! impl_scalar_unit_convert_int {
    ($($t:ty),*) => {$(
        impl ScalarUnitConvert for $t {
            #[inline]
            fn convert_unit_default<U: Unit, T: Unit>(self) -> Result<Self, ConversionError> {
                integer::convert_integer::<U, T, $t>(self, LossyPolicy::Exact)
            }
            #[inline]
            fn convert_unit_with_policy<U: Unit, T: Unit>(
                self,
                policy: LossyPolicy,
            ) -> Result<Self, ConversionError> {
                integer::convert_integer::<U, T, $t>(self, policy)
            }
            #[inline]
            fn try_scaled<F: Unit, T: Unit>(
                op: Op,
                a: Self,
                b: Self,
                policy: Option<LossyPolicy>,
            ) -> Result<Self, ConversionError> {
                integer::scaled_integer::<F, T, $t>(op, a, b, policy.unwrap_or_default())
            }
            #[inline]
            fn scaled<F: Unit, T: Unit>(op: Op, a: Self, b: Self) -> Self {
                integer::scaled_integer_infallible::<F, T, $t>(op, a, b)
            }
        }
    )*};
}

impl_scalar_unit_convert_int!(i8, i16, i32, i64, i128, u32);

#[cfg(feature = "scalar-rational")]
macro_rules! impl_scalar_unit_convert_rational {
    ($($t:ty),*) => {$(
        impl ScalarUnitConvert for $t {
            #[inline]
            fn convert_unit_default<U: Unit, T: Unit>(self) -> Result<Self, ConversionError> {
                rational::convert_rational::<U, T, $t>(self, LossyPolicy::Exact)
            }
            #[inline]
            fn convert_unit_with_policy<U: Unit, T: Unit>(
                self,
                policy: LossyPolicy,
            ) -> Result<Self, ConversionError> {
                rational::convert_rational::<U, T, $t>(self, policy)
            }
            #[inline]
            fn try_scaled<F: Unit, T: Unit>(
                op: Op,
                a: Self,
                b: Self,
                policy: Option<LossyPolicy>,
            ) -> Result<Self, ConversionError> {
                rational::scaled_rational::<F, T, $t>(op, a, b, policy.unwrap_or_default())
            }
            #[inline]
            fn scaled<F: Unit, T: Unit>(op: Op, a: Self, b: Self) -> Self {
                match rational::scaled_rational::<F, T, $t>(op, a, b, LossyPolicy::Exact) {
                    Ok(v) => v,
                    Err(e) => panic!("rational arithmetic failed: {e}"),
                }
            }
        }
    )*};
}

#[cfg(feature = "scalar-rational")]
impl_scalar_unit_convert_rational!(num_rational::Rational32, num_rational::Rational64);
