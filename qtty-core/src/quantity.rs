// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Quantity type and its implementations.

use crate::convert::{
    convert_real, scale_real, try_cast_real_f64, ConversionError, LossyPolicy, Op,
    ScalarUnitConvert,
};
use crate::scalar::{Exact, Real, Scalar, Transcendental};
use crate::unit::{Unit, UnitRatio};
use crate::unit_arithmetic::{UnitDiv, UnitMul, UnitSqrt};
use core::cmp::Ordering;
use core::hash::{Hash, Hasher};
use core::iter::Sum;
use core::marker::PhantomData;
use core::ops::*;

/// A quantity with a specific unit and scalar type.
///
/// `Quantity<U, S>` wraps a scalar value of type `S` together with phantom type
/// information about its unit `U`. This enables compile-time dimensional analysis
/// while maintaining zero runtime cost beyond the scalar's size.
///
/// The default scalar type is `f64`, so `Quantity<Meter>` is equivalent to
/// `Quantity<Meter, f64>`.
///
/// # Examples
///
/// Basic usage with default `f64`:
///
/// ```rust
/// use qtty_core::length::{Meter, Meters};
/// use qtty_core::Quantity;
///
/// let x = Meters::new(5.0);
/// let y = Meters::new(3.0);
/// let sum = x + y;
/// assert_eq!(sum.value(), 8.0);
/// ```
///
/// Using `f32` for memory efficiency:
///
/// ```rust
/// use qtty_core::length::Meter;
/// use qtty_core::Quantity;
///
/// let x: Quantity<Meter, f32> = Quantity::new(5.0_f32);
/// assert_eq!(x.value(), 5.0_f32);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quantity<U: Unit, S: Scalar = f64>(S, PhantomData<U>);

// ─────────────────────────────────────────────────────────────────────────────
// Core implementation for all Scalar types
// ─────────────────────────────────────────────────────────────────────────────

impl<U: Unit, S: Scalar> Quantity<U, S> {
    /// Creates a new quantity with the given value.
    ///
    /// ```rust
    /// use qtty_core::length::Meters;
    /// let d = Meters::new(3.0);
    /// assert_eq!(d.value(), 3.0);
    /// ```
    #[inline]
    pub const fn new(value: S) -> Self {
        Self(value, PhantomData)
    }

    /// Returns the stored scalar, expressed in the quantity's own unit `U`
    /// (no conversion to a canonical unit is performed).
    ///
    /// This is the explicit boundary at which type information is discarded:
    /// use it for interoperability, serialization, formatting and external
    /// numerical routines. Prefer the typed operations ([`to`](Self::to),
    /// [`scale_by`](Self::scale_by),
    /// [`sqrt`](Self::sqrt), …) inside scientific code.
    ///
    /// ```rust
    /// use qtty_core::time::Seconds;
    /// let t = Seconds::new(2.5);
    /// assert_eq!(t.value(), 2.5);
    /// ```
    #[inline]
    pub const fn value(self) -> S {
        self.0
    }

    /// Returns a reference to the stored scalar.
    ///
    /// For adapters whose APIs require a borrow that outlives a temporary
    /// (for example database parameter binding); ordinary code uses
    /// [`value`](Self::value).
    #[inline]
    pub const fn value_ref(&self) -> &S {
        &self.0
    }

    /// Returns the absolute value.
    ///
    /// ```rust
    /// use qtty_core::angular::Degrees;
    /// let a = Degrees::new(-10.0);
    /// assert_eq!(a.abs().value(), 10.0);
    /// ```
    #[inline]
    pub fn abs(self) -> Self {
        Self::new(self.0.abs())
    }

    /// Returns the minimum of this quantity and another.
    ///
    /// ```rust
    /// use qtty_core::length::Meters;
    /// let a = Meters::new(3.0);
    /// let b = Meters::new(5.0);
    /// assert_eq!(a.min(b).value(), 3.0);
    /// ```
    #[inline]
    pub fn min(self, other: Self) -> Self {
        Self::new(self.0.min(other.0))
    }

    /// Returns the maximum of this quantity and another.
    #[inline]
    pub fn max(self, other: Self) -> Self {
        Self::new(self.0.max(other.0))
    }

    /// Clamps this quantity to `[min_val, max_val]`.
    #[inline]
    pub fn clamp(self, min_val: Self, max_val: Self) -> Self {
        debug_assert!(
            min_val.0 <= max_val.0,
            "Quantity::clamp requires min_val <= max_val"
        );
        self.max(min_val).min(max_val)
    }

    /// Returns the arithmetic mean (midpoint) of this quantity and another.
    ///
    /// For integer-backed quantities this uses integer division semantics
    /// (truncation toward zero). The computation is overflow-safe for all
    /// scalar types, including integers at their extremes.
    ///
    /// ```rust
    /// use qtty_core::length::Meters;
    /// let a = Meters::new(10.0);
    /// let b = Meters::new(14.0);
    /// assert_eq!(a.mean(b).value(), 12.0);
    /// ```
    #[inline]
    pub fn mean(self, other: Self) -> Self {
        let two = S::ONE + S::ONE;
        let a = self.0;
        let b = other.0;
        // Equal operands: the midpoint is the operand itself.
        // This also short-circuits same-sign infinities (e.g. +∞.mean(+∞)):
        // the split-half path below computes ∞ − ∞ = NaN for those cases,
        // which would violate the IEEE-754 expectation that the midpoint of
        // two identical infinities stays infinite.
        if a == b {
            return Self::new(a);
        }
        // When both values have the same sign, their sum may overflow.
        // Use a split-half formula that is safe for same-sign operands.
        // When signs differ, the direct sum never overflows (for integers
        // it stays within the type's range; for floats it is always fine).
        if (a >= S::ZERO) == (b >= S::ZERO) {
            let ha = a / two;
            let hb = b / two;
            // For ±∞: a / 2 == a (infinity halved is still infinity), so
            // `a - ha * two` would compute ∞ − ∞ = NaN.  Treat the
            // remainder as zero in that case; the half already carries the
            // full infinite magnitude.
            let ra = if ha == a { S::ZERO } else { a - ha * two };
            let rb = if hb == b { S::ZERO } else { b - hb * two };
            Self::new(ha + hb + (ra + rb) / two)
        } else {
            Self::new((a + b) / two)
        }
    }

    /// A constant representing the zero value for this quantity type.
    #[inline]
    pub const fn zero() -> Self {
        Self::new(S::ZERO)
    }

    /// A constant representing the unit value (one) for this quantity type.
    #[inline]
    pub const fn one() -> Self {
        Self::new(S::ONE)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Real-specific implementations (f32, f64, etc.)
// ─────────────────────────────────────────────────────────────────────────────

impl<U: Unit, S: Real> Quantity<U, S> {
    /// A constant representing NaN for this quantity type.
    ///
    /// Note: For scalar types without a NaN representation, this may be an
    /// approximation rather than a true IEEE-754 NaN.
    ///
    /// ```rust
    /// use qtty_core::length::Meters;
    /// assert!(Meters::NAN.value().is_nan());
    /// ```
    pub const NAN: Self = Self(S::NAN, PhantomData);

    /// A constant representing positive infinity.
    pub const INFINITY: Self = Self(S::INFINITY, PhantomData);

    /// A constant representing negative infinity.
    pub const NEG_INFINITY: Self = Self(S::NEG_INFINITY, PhantomData);

    /// Returns true if the value is NaN.
    #[inline]
    pub fn is_nan(self) -> bool {
        self.0.is_nan()
    }

    /// Returns true if the value is infinite.
    #[inline]
    pub fn is_infinite(self) -> bool {
        self.0.is_infinite()
    }

    /// Returns true if the value is finite.
    #[inline]
    pub fn is_finite(self) -> bool {
        self.0.is_finite()
    }

    /// Converts this quantity to another unit of the same dimension **and**
    /// scientific quantity kind under the ordinary IEEE-754 contract.
    ///
    /// Applies the relative scale `U::FACTOR / T::FACTOR`, evaluated from the two
    /// factors without an intermediate that can overflow or underflow when the
    /// final result is representable. Identical scales copy the scalar
    /// unchanged. NaN and infinities propagate; an invalid factor yields `NaN`.
    /// Extreme ratios may yield non-finite results; use [`try_to`](Self::try_to)
    /// when a finite result is required.
    ///
    /// Scientifically distinct kinds that share a dimension (for example
    /// optical depth and albedo) are rejected at compile time. Use
    /// [`interpret_as`](Self::interpret_as) only when explicitly asserting a
    /// modeling interpretation of a generic [`Ratio`](crate::units::dimensionless::Ratio).
    ///
    /// See [`crate::convert`] for the full numerical contract matrix.
    ///
    /// # Example
    ///
    /// ```rust
    /// use qtty_core::length::{Meter, Kilometer, Kilometers};
    /// use qtty_core::Quantity;
    ///
    /// let km = Kilometers::new(1.0);
    /// let m: Quantity<Meter> = km.to();
    /// assert_eq!(m.value(), 1000.0);
    /// ```
    #[inline]
    pub fn to<T: Unit<Dim = U::Dim, Kind = U::Kind>>(self) -> Quantity<T, S> {
        Quantity::<T, S>::new(convert_real::<U, T, S>(self.0))
    }

    /// Convert the scalar type while preserving the unit (ordinary IEEE contract).
    ///
    /// Narrowing `f64` → `f32` may produce infinity or flush tiny values to zero.
    /// Use [`try_cast`](Self::try_cast) when those outcomes must be rejected.
    ///
    /// # Example
    ///
    /// ```rust
    /// use qtty_core::length::{Meter, Meters};
    /// use qtty_core::Quantity;
    ///
    /// let meters_f64 = Meters::new(100.0);
    /// let meters_f32: Quantity<Meter, f32> = meters_f64.cast();
    /// assert_eq!(meters_f32.value(), 100.0_f32);
    /// ```
    #[inline]
    pub fn cast<T: Real>(self) -> Quantity<U, T> {
        Quantity::new(T::from_f64(self.0.to_f64()))
    }

    /// Convert the scalar type under the finite-result contract.
    ///
    /// Rejects finite inputs that become non-finite in `T`
    /// ([`ConversionError::Overflow`]) or flush a nonzero finite value to zero
    /// ([`ConversionError::Underflow`]).
    ///
    /// # Example
    ///
    /// ```rust
    /// use qtty_core::convert::ConversionError;
    /// use qtty_core::length::Meters;
    ///
    /// let ok = Meters::new(1.0).try_cast::<f32>().unwrap();
    /// assert_eq!(ok.value(), 1.0_f32);
    ///
    /// let err = Meters::new(1e40).try_cast::<f32>().unwrap_err();
    /// assert_eq!(err, ConversionError::Overflow);
    /// ```
    #[inline]
    pub fn try_cast<T: Real>(self) -> Result<Quantity<U, T>, ConversionError> {
        try_cast_real_f64(self.0.to_f64()).map(Quantity::new)
    }

    /// Sign of the value.
    #[inline]
    pub fn signum(self) -> S {
        self.0.signum()
    }

    /// Returns the largest integer quantity less than or equal to this value.
    #[inline]
    pub fn floor(self) -> Self {
        Self::new(self.0.floor())
    }

    /// Returns the smallest integer quantity greater than or equal to this value.
    #[inline]
    pub fn ceil(self) -> Self {
        Self::new(self.0.ceil())
    }

    /// Returns the nearest integer quantity to this value.
    #[inline]
    pub fn round(self) -> Self {
        Self::new(self.0.round())
    }

    /// Returns the integer part of this quantity.
    #[inline]
    pub fn trunc(self) -> Self {
        Self::new(self.0.trunc())
    }

    /// Returns the fractional part of this quantity.
    #[inline]
    pub fn fract(self) -> Self {
        Self::new(self.0.fract())
    }

    /// Scales this quantity by a dimensionless factor, preserving the receiver's
    /// unit marker and scalar type.
    ///
    /// The factor may be any unit whose dimension is [`Dimensionless`](crate::Dimensionless),
    /// including built-in markers such as [`Ratio`](crate::units::dimensionless::Ratio),
    /// [`OpticalDepth`](crate::units::dimensionless::OpticalDepth),
    /// [`Airmass`](crate::units::dimensionless::Airmass), and
    /// [`Transmittance`](crate::units::dimensionless::Transmittance), as well as
    /// downstream-defined dimensionless units. Structural receivers such as
    /// [`Per`](crate::Per) are supported without pairwise registrations.
    ///
    /// The factor's unit scale ([`Unit::FACTOR`]) is applied so that a non-unity
    /// dimensionless unit (for example percent, with factor `1/100`) contributes
    /// its canonical multiplier rather than the raw stored scalar alone.
    ///
    /// The result is `self * factor.value() * V::FACTOR` evaluated without
    /// intermediate overflow or underflow: `1e200 * 1e200 * 1e-200` is `1e200`,
    /// and a zero factor yields a (signed) zero, never `NaN`. Non-finite inputs
    /// propagate under IEEE-754 rules.
    ///
    /// This is a multiplicative scaling operation, not a scientific conversion
    /// between quantity kinds. Dimensionful factors are rejected at compile time.
    ///
    /// # Scalar contract
    ///
    /// This method is available for [`Real`] scalars (`f64`, `f32`). The ratio is
    /// applied via [`Real::from_f64`]; for `f64` that cast is exact for ordinary
    /// finite ratios, and for `f32` it follows IEEE-754 rounding of the ratio.
    ///
    /// Exact scalar families (`i*`, optional rationals) are not covered by this
    /// method: applying an arbitrary factor would require a lossy cast. When the
    /// factor is the unity unit, multiply by `factor.value()` directly;
    /// otherwise cast to a [`Real`] scalar first.
    ///
    /// # Example
    ///
    /// ```rust
    /// use qtty_core::length::Meters;
    /// use qtty_core::units::dimensionless::{Airmasses, OpticalDepths, Ratios, Transmittances};
    /// use qtty_core::{Per, Quantity};
    /// use qtty_core::length::Meter;
    /// use qtty_core::units::solid_angle::Steradian;
    ///
    /// let irradiance = Meters::new(10.0);
    /// let scaled = irradiance.scale_by(Ratios::new(0.5));
    /// assert!((scaled.value() - 5.0).abs() < 1e-12);
    ///
    /// let phase: Quantity<Per<Meter, Steradian>> = Quantity::new(2.0);
    /// let weighted = phase
    ///     .scale_by(OpticalDepths::new(0.3))
    ///     .scale_by(Airmasses::new(1.2))
    ///     .scale_by(Transmittances::new(0.8));
    /// assert!((weighted.value() - 2.0 * 0.3 * 1.2 * 0.8).abs() < 1e-12);
    /// ```
    #[inline]
    pub fn scale_by<V>(self, factor: Quantity<V, S>) -> Self
    where
        V: Unit<Dim = crate::dimension::Dimensionless>,
    {
        Self::new(scale_real::<V, S>(self.0, factor.0))
    }

    /// Checks equality with a quantity of a different unit in the same dimension.
    ///
    /// Both operands are converted to the reference (SI) unit before comparison,
    /// ensuring that `a.eq_unit(&b)` and `b.eq_unit(&a)` always agree.
    ///
    /// Note that floating-point conversion may introduce rounding; for exact
    /// equality checks consider using an epsilon tolerance.
    ///
    /// # Example
    ///
    /// ```rust
    /// use qtty_core::length::{Kilometers, Meters};
    ///
    /// let km = Kilometers::new(1.0);
    /// let m = Meters::new(1000.0);
    /// assert!(km.eq_unit(&m));
    /// ```
    #[inline]
    pub fn eq_unit<V: Unit<Dim = U::Dim, Kind = U::Kind>>(self, other: &Quantity<V, S>) -> bool {
        // Always multiply the value in the smaller-scale unit by the ratio
        // (smaller/larger) ≤ 1, preventing overflow for near-MAX values while
        // keeping both `a.eq_unit(&b)` and `b.eq_unit(&a)` numerically
        // identical (preserving symmetry).
        if <U as UnitRatio>::RATIO >= <V as UnitRatio>::RATIO {
            self.0 == convert_real::<V, U, S>(other.value())
        } else {
            convert_real::<U, V, S>(self.0) == other.value()
        }
    }

    /// Compares with a quantity of a different unit in the same dimension and
    /// scientific quantity kind.
    ///
    /// Both operands are converted to the reference (SI) unit before comparison,
    /// ensuring order-consistency regardless of operand direction.
    ///
    /// # Example
    ///
    /// ```rust
    /// use qtty_core::length::{Kilometers, Meters};
    /// use core::cmp::Ordering;
    ///
    /// let km = Kilometers::new(2.0);
    /// let m = Meters::new(500.0);
    /// assert_eq!(km.cmp_unit(&m), Some(Ordering::Greater));
    /// ```
    #[inline]
    pub fn cmp_unit<V: Unit<Dim = U::Dim, Kind = U::Kind>>(
        self,
        other: &Quantity<V, S>,
    ) -> Option<Ordering> {
        if <U as UnitRatio>::RATIO >= <V as UnitRatio>::RATIO {
            self.0.partial_cmp(&convert_real::<V, U, S>(other.value()))
        } else {
            convert_real::<U, V, S>(self.0).partial_cmp(&other.value())
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Fallible unit conversion (all ScalarUnitConvert families)
// ─────────────────────────────────────────────────────────────────────────────

impl<U: Unit, S: ScalarUnitConvert> Quantity<U, S> {
    /// Fallible conversion to another unit of the same dimension and kind.
    ///
    /// Default contracts (SYS-007):
    /// - **Real (`f64`, `f32`):** finite IEEE scaling (ordinary rounding allowed).
    /// - **Integers / rationals:** exact representable result, or
    ///   [`ConversionError::PrecisionLoss`] / [`Overflow`](ConversionError::Overflow).
    ///
    /// Significant information loss (truncate / round / saturate) requires
    /// [`try_to_with`](Self::try_to_with).
    ///
    /// # Example
    ///
    /// ```rust
    /// use qtty_core::convert::ConversionError;
    /// use qtty_core::length::{Kilometer, Meter};
    /// use qtty_core::Quantity;
    ///
    /// let km = Quantity::<Kilometer, f64>::new(1.0);
    /// assert_eq!(km.try_to::<Meter>().unwrap().value(), 1000.0);
    ///
    /// let m = Quantity::<Meter, i32>::new(1500);
    /// assert_eq!(
    ///     m.try_to::<Kilometer>().unwrap_err(),
    ///     ConversionError::PrecisionLoss
    /// );
    /// ```
    #[inline]
    pub fn try_to<T: Unit<Dim = U::Dim, Kind = U::Kind>>(
        self,
    ) -> Result<Quantity<T, S>, ConversionError> {
        S::convert_unit_default::<U, T>(self.0).map(Quantity::<T, S>::new)
    }

    /// Fallible conversion under an explicit [`LossyPolicy`].
    ///
    /// Not applicable to floating-point scalars
    /// ([`ConversionError::UnsupportedPolicy`]). Saturation applies only to the
    /// final mathematical result when [`LossyPolicy::Saturate`] is selected.
    ///
    /// # Example
    ///
    /// ```rust
    /// use qtty_core::convert::LossyPolicy;
    /// use qtty_core::length::{Kilometer, Meter};
    /// use qtty_core::Quantity;
    ///
    /// let m = Quantity::<Meter, i32>::new(1500);
    /// let km = m.try_to_with::<Kilometer>(LossyPolicy::Truncate).unwrap();
    /// assert_eq!(km.value(), 1);
    /// ```
    #[inline]
    pub fn try_to_with<T: Unit<Dim = U::Dim, Kind = U::Kind>>(
        self,
        policy: LossyPolicy,
    ) -> Result<Quantity<T, S>, ConversionError> {
        S::convert_unit_with_policy::<U, T>(self.0, policy).map(Quantity::<T, S>::new)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Const arithmetic
// ─────────────────────────────────────────────────────────────────────────────
//
// Stable Rust (MSRV 1.82) cannot call trait methods in `const fn`, so
// compile-time arithmetic is provided per concrete scalar by one shared macro.
// These are the *only* const entry points; everything else goes through the
// ordinary operators. Operations are the primitive scalar operations: integer
// overflow follows the standard `const` evaluation rules (a compile error).

macro_rules! impl_const_arithmetic {
    ($($t:ty),* $(,)?) => { $(
        impl<U: Unit + Copy> Quantity<U, $t> {
            /// Const addition of two quantities.
            ///
            /// ```rust
            /// use qtty_core::length::Meters;
            /// const SUM: Meters = Meters::new(1.0).const_add(Meters::new(2.0));
            /// assert_eq!(SUM.value(), 3.0);
            /// ```
            #[inline]
            pub const fn const_add(self, other: Self) -> Self {
                Self(self.0 + other.0, PhantomData)
            }

            /// Const subtraction of two quantities.
            #[inline]
            pub const fn const_sub(self, other: Self) -> Self {
                Self(self.0 - other.0, PhantomData)
            }

            /// Const multiplication by a scalar.
            #[inline]
            pub const fn const_mul(self, rhs: $t) -> Self {
                Self(self.0 * rhs, PhantomData)
            }

            /// Const division by a scalar.
            #[inline]
            pub const fn const_div(self, rhs: $t) -> Self {
                Self(self.0 / rhs, PhantomData)
            }

            /// Const minimum of two quantities.
            ///
            /// For floating-point scalars a NaN `self` selects `other`
            /// (`self < other` is false); the runtime [`Quantity::min`] instead
            /// ignores NaN operands.
            #[inline]
            pub const fn min_const(self, other: Self) -> Self {
                if self.0 < other.0 {
                    self
                } else {
                    other
                }
            }

            /// Const maximum of two quantities.
            ///
            /// For floating-point scalars a NaN `self` selects `other`
            /// (`self > other` is false); the runtime [`Quantity::max`] instead
            /// ignores NaN operands.
            #[inline]
            pub const fn max_const(self, other: Self) -> Self {
                if self.0 > other.0 {
                    self
                } else {
                    other
                }
            }
        }
    )* };
}

impl_const_arithmetic!(f64, f32, i8, i16, i32, i64, i128, u32);

impl<U: Unit + Copy> Quantity<U, f64> {
    /// Const conversion to another unit of the same dimension and kind.
    ///
    /// Same numerical scaling as [`Quantity::to`], with one difference in
    /// supported domain: stable `const fn` has no mantissa/exponent
    /// decomposition, so a relative factor outside the normal `f64` range is
    /// applied as a single product and may overflow or underflow where the
    /// runtime path would not. Use [`try_to`](Self::try_to) at runtime when a
    /// finite-result check is required.
    #[inline]
    pub const fn to_const<T: Unit<Dim = U::Dim, Kind = U::Kind> + Copy>(self) -> Quantity<T, f64> {
        Quantity::<T, f64>(
            crate::convert::apply_scale_const(
                self.0,
                crate::convert::Plan::<U, T>::SCALE,
                crate::convert::Plan::<U, T>::SRC_F,
                crate::convert::Plan::<U, T>::DST_F,
            ),
            PhantomData,
        )
    }
}

impl<U: Unit + Copy> Quantity<U, f32> {
    /// Const conversion to another unit of the same dimension and kind.
    ///
    /// The `f64` relative scale is applied to the widened value and the result
    /// rounded to `f32`. See [`Quantity::<_, f64>::to_const`] for the supported
    /// domain.
    #[inline]
    pub const fn to_const<T: Unit<Dim = U::Dim, Kind = U::Kind> + Copy>(self) -> Quantity<T, f32> {
        Quantity::<T, f32>(
            crate::convert::apply_scale_const(
                self.0 as f64,
                crate::convert::Plan::<U, T>::SCALE,
                crate::convert::Plan::<U, T>::SRC_F,
                crate::convert::Plan::<U, T>::DST_F,
            ) as f32,
            PhantomData,
        )
    }
}

impl<U: Unit, S: Scalar> Quantity<U, S> {
    /// Returns the least non-negative remainder of `self.value() % rhs`.
    ///
    /// Equivalent to [`Scalar::rem_euclid`]: always returns a value in `[0, rhs)` for
    /// `rhs > 0`. Useful for canonicalising angular quantities without extracting the
    /// inner value.
    #[inline]
    pub fn rem_euclid(self, rhs: S) -> Self {
        Self::new(self.0.rem_euclid(rhs))
    }
}

impl<U: Unit, S: Exact> Quantity<U, S> {
    /// Checked sum of two same-unit Exact quantities.
    ///
    /// Returns the same value as `self + rhs` when the scalar addition is
    /// representable; otherwise [`ConversionError::Overflow`], matching the
    /// overflow mapping used by [`try_mul`](Self::try_mul) / [`try_to`](Self::try_to).
    ///
    /// For rational scalars, overflow is decided on the **reduced** mathematical
    /// result (wide intermediates), not on intermediate unreduced products.
    ///
    /// ```rust
    /// use qtty_core::length::Meter;
    /// use qtty_core::{ConversionError, Quantity};
    ///
    /// let a = Quantity::<Meter, i32>::new(10);
    /// let b = Quantity::<Meter, i32>::new(3);
    /// assert_eq!(a.try_add(b).unwrap().value(), 13);
    /// assert_eq!(
    ///     Quantity::<Meter, i32>::new(i32::MAX)
    ///         .try_add(Quantity::<Meter, i32>::new(1))
    ///         .unwrap_err(),
    ///     ConversionError::Overflow
    /// );
    /// ```
    #[inline]
    pub fn try_add(self, rhs: Self) -> Result<Self, ConversionError> {
        self.0
            .checked_add(rhs.0)
            .map(Self::new)
            .ok_or(ConversionError::Overflow)
    }

    /// Checked difference of two same-unit Exact quantities.
    ///
    /// Returns the same value as `self - rhs` when the scalar subtraction is
    /// representable; otherwise [`ConversionError::Overflow`].
    ///
    /// ```rust
    /// use qtty_core::length::Meter;
    /// use qtty_core::{ConversionError, Quantity};
    ///
    /// let a = Quantity::<Meter, i32>::new(10);
    /// let b = Quantity::<Meter, i32>::new(3);
    /// assert_eq!(a.try_sub(b).unwrap().value(), 7);
    /// assert_eq!(
    ///     Quantity::<Meter, i32>::new(i32::MIN)
    ///         .try_sub(Quantity::<Meter, i32>::new(1))
    ///         .unwrap_err(),
    ///     ConversionError::Overflow
    /// );
    /// ```
    #[inline]
    pub fn try_sub(self, rhs: Self) -> Result<Self, ConversionError> {
        self.0
            .checked_sub(rhs.0)
            .map(Self::new)
            .ok_or(ConversionError::Overflow)
    }
}

impl<U: Unit, S: Exact + Neg<Output = S>> Quantity<U, S> {
    /// Checked negation of an Exact signed quantity.
    ///
    /// Returns the same value as `-self` when representable; otherwise
    /// [`ConversionError::Overflow`] (notably `iN::MIN` and rational numerators
    /// at the component minimum). Unsigned Exact scalars do not implement `Neg`,
    /// so this method is unavailable for them.
    ///
    /// ```rust
    /// use qtty_core::length::Meter;
    /// use qtty_core::{ConversionError, Quantity};
    ///
    /// assert_eq!(Quantity::<Meter, i32>::new(5).try_neg().unwrap().value(), -5);
    /// assert_eq!(
    ///     Quantity::<Meter, i32>::new(i32::MIN).try_neg().unwrap_err(),
    ///     ConversionError::Overflow
    /// );
    /// ```
    #[inline]
    pub fn try_neg(self) -> Result<Self, ConversionError> {
        self.0
            .checked_neg()
            .map(Self::new)
            .ok_or(ConversionError::Overflow)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Operator implementations
// ─────────────────────────────────────────────────────────────────────────────

impl<U: Unit, S: Scalar> Add for Quantity<U, S> {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::new(self.0 + rhs.0)
    }
}

impl<U: Unit, S: Scalar> AddAssign for Quantity<U, S> {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}

impl<U: Unit, S: Scalar> Sub for Quantity<U, S> {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.0 - rhs.0)
    }
}

impl<U: Unit, S: Scalar> SubAssign for Quantity<U, S> {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.0 -= rhs.0;
    }
}

impl<U: Unit, S: Scalar> Mul<S> for Quantity<U, S> {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: S) -> Self {
        Self::new(self.0 * rhs)
    }
}

impl<U: Unit, S: Scalar> MulAssign<S> for Quantity<U, S> {
    /// In-place scalar multiplication.
    ///
    /// ```rust
    /// use qtty_core::length::Meters;
    ///
    /// let mut d = Meters::new(3.0);
    /// d *= 4.0;
    /// assert_eq!(d.value(), 12.0);
    /// ```
    ///
    /// ```compile_fail
    /// use qtty_core::length::Meters;
    ///
    /// let mut d = Meters::new(3.0);
    /// d *= Meters::new(4.0);
    /// ```
    #[inline]
    fn mul_assign(&mut self, rhs: S) {
        self.0 *= rhs;
    }
}

impl<U: Unit, S: Scalar> Div<S> for Quantity<U, S> {
    type Output = Self;
    #[inline]
    fn div(self, rhs: S) -> Self {
        Self::new(self.0 / rhs)
    }
}

impl<U: Unit, S: Scalar> DivAssign<S> for Quantity<U, S> {
    /// In-place scalar division.
    ///
    /// ```rust
    /// use qtty_core::length::Meters;
    ///
    /// let mut d = Meters::new(120.0);
    /// d /= 60.0;
    /// assert_eq!(d.value(), 2.0);
    /// ```
    ///
    /// ```compile_fail
    /// use qtty_core::length::Meters;
    ///
    /// let mut d = Meters::new(120.0);
    /// d /= Meters::new(60.0);
    /// ```
    #[inline]
    fn div_assign(&mut self, rhs: S) {
        self.0 /= rhs;
    }
}

impl<U: Unit, S: Scalar + Neg<Output = S>> Neg for Quantity<U, S> {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.0)
    }
}

// Multiplication of f64 * Quantity<U, f64>
impl<U: Unit> Mul<Quantity<U, f64>> for f64 {
    type Output = Quantity<U, f64>;
    #[inline]
    fn mul(self, rhs: Quantity<U, f64>) -> Self::Output {
        rhs * self
    }
}

// Multiplication of f32 * Quantity<U, f32>
impl<U: Unit> Mul<Quantity<U, f32>> for f32 {
    type Output = Quantity<U, f32>;
    #[inline]
    fn mul(self, rhs: Quantity<U, f32>) -> Self::Output {
        rhs * self
    }
}

// Multiplication for Rational64 (feature-gated)
#[cfg(feature = "scalar-rational")]
impl<U: Unit> Mul<Quantity<U, num_rational::Rational64>> for num_rational::Rational64 {
    type Output = Quantity<U, num_rational::Rational64>;
    #[inline]
    fn mul(self, rhs: Quantity<U, num_rational::Rational64>) -> Self::Output {
        rhs * self
    }
}

// Multiplication for Rational32 (feature-gated)
#[cfg(feature = "scalar-rational")]
impl<U: Unit> Mul<Quantity<U, num_rational::Rational32>> for num_rational::Rational32 {
    type Output = Quantity<U, num_rational::Rational32>;
    #[inline]
    fn mul(self, rhs: Quantity<U, num_rational::Rational32>) -> Self::Output {
        rhs * self
    }
}

// Commutative multiplication for signed integer scalars
macro_rules! impl_int_commutative_mul {
    ($($t:ty),*) => { $(
        impl<U: Unit> Mul<Quantity<U, $t>> for $t {
            type Output = Quantity<U, $t>;
            #[inline]
            fn mul(self, rhs: Quantity<U, $t>) -> Self::Output {
                rhs * self
            }
        }
    )* };
}

impl_int_commutative_mul!(i8, i16, i32, i64, i128, u32);

// Rem for types that implement Rem (floats and integers)
impl<U: Unit, S: Scalar + Rem<Output = S>> Rem<S> for Quantity<U, S> {
    type Output = Self;
    #[inline]
    fn rem(self, rhs: S) -> Self {
        Self::new(self.0 % rhs)
    }
}

// Same-unit remainder: `5 m % 3 m == 2 m`.
impl<U: Unit, S: Scalar + Rem<Output = S>> Rem for Quantity<U, S> {
    type Output = Self;
    #[inline]
    fn rem(self, rhs: Self) -> Self {
        Self::new(self.0 % rhs.0)
    }
}

// PartialOrd between quantities of the same unit/scalar.
impl<U: Unit, S: Scalar> PartialOrd for Quantity<U, S> {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

// Eq for scalar types that support total equality (integers, rationals, decimals)
impl<U: Unit, S: Scalar + Eq> Eq for Quantity<U, S> {}

// Hash for scalar types that support hashing, enabling Quantity in HashMap/HashSet.
impl<U: Unit, S: Scalar + Hash> Hash for Quantity<U, S> {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

// Ord for scalar types that support total ordering (integers, rationals, decimals)
impl<U: Unit, S: Scalar + Ord> Ord for Quantity<U, S> {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

// From scalar
impl<U: Unit, S: Scalar> From<S> for Quantity<U, S> {
    #[inline]
    fn from(value: S) -> Self {
        Self::new(value)
    }
}

// Sum quantities into a quantity of the same unit/scalar.
impl<U: Unit, S: Scalar> Sum for Quantity<U, S> {
    #[inline]
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::zero(), |acc, q| acc + q)
    }
}

impl<'a, U: Unit, S: Scalar> Sum<&'a Quantity<U, S>> for Quantity<U, S> {
    #[inline]
    fn sum<I: Iterator<Item = &'a Quantity<U, S>>>(iter: I) -> Self {
        iter.fold(Self::zero(), |acc, q| acc + *q)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Multiplication and division
// ─────────────────────────────────────────────────────────────────────────────
//
// The result unit is selected by `UnitMul` / `UnitDiv` (see `unit_arithmetic`
// for the policy). The stored number is the exact value `a ∘ b` expressed in
// that unit: the scalar family's kernel evaluates the operation and the unit
// scaling `F(ScaleFrom) / F(ScaleTo)` as one expression, so no information is
// lost between the operation and the scaling.

impl<N: Unit, D: Unit, S: ScalarUnitConvert> Div<Quantity<D, S>> for Quantity<N, S>
where
    N: UnitDiv<D>,
{
    type Output = Quantity<<N as UnitDiv<D>>::Output, S>;
    #[inline]
    fn div(self, rhs: Quantity<D, S>) -> Self::Output {
        Quantity::new(S::scaled::<
            <N as UnitDiv<D>>::ScaleFrom,
            <N as UnitDiv<D>>::ScaleTo,
        >(Op::Div, self.0, rhs.0))
    }
}

impl<A: Unit, B: Unit, S: ScalarUnitConvert> Mul<Quantity<B, S>> for Quantity<A, S>
where
    A: UnitMul<B>,
{
    type Output = Quantity<<A as UnitMul<B>>::Output, S>;

    #[inline]
    fn mul(self, rhs: Quantity<B, S>) -> Self::Output {
        Quantity::new(S::scaled::<
            <A as UnitMul<B>>::ScaleFrom,
            <A as UnitMul<B>>::ScaleTo,
        >(Op::Mul, self.0, rhs.0))
    }
}

impl<A: Unit, S: ScalarUnitConvert> Quantity<A, S> {
    /// Checked product with the family's default numerical contract.
    ///
    /// Returns the same quantity as `self * rhs` when that operator is
    /// defined, but reports a failure as a [`ConversionError`] instead of
    /// panicking (integer and rational scalars) or returning a non-finite value
    /// (floating-point scalars). The result is exact for integer and rational
    /// scalars (an inexact integer result is
    /// [`PrecisionLoss`](ConversionError::PrecisionLoss); use
    /// [`try_mul_with`](Self::try_mul_with) to choose a rounding policy) and
    /// finite for floating-point scalars.
    ///
    /// ```rust
    /// use qtty_core::length::Meter;
    /// use qtty_core::units::dimensionless::Ratio;
    /// use qtty_core::Quantity;
    ///
    /// let a = Quantity::<Meter, i32>::new(250);
    /// let k = Quantity::<Ratio, i32>::new(3);
    /// assert_eq!(a.try_mul(k).unwrap().value(), 750);
    /// assert!(Quantity::<Meter, i32>::new(i32::MAX).try_mul(k).is_err());
    /// ```
    #[inline]
    pub fn try_mul<B: Unit>(
        self,
        rhs: Quantity<B, S>,
    ) -> Result<Quantity<<A as UnitMul<B>>::Output, S>, ConversionError>
    where
        A: UnitMul<B>,
    {
        S::try_scaled::<<A as UnitMul<B>>::ScaleFrom, <A as UnitMul<B>>::ScaleTo>(
            Op::Mul,
            self.0,
            rhs.0,
            None,
        )
        .map(Quantity::new)
    }

    /// Checked product under an explicit [`LossyPolicy`] (integer scalars).
    ///
    /// Floating-point scalars have no policies: they return
    /// [`ConversionError::UnsupportedPolicy`]; rationals accept only
    /// [`LossyPolicy::Exact`].
    #[inline]
    pub fn try_mul_with<B: Unit>(
        self,
        rhs: Quantity<B, S>,
        policy: LossyPolicy,
    ) -> Result<Quantity<<A as UnitMul<B>>::Output, S>, ConversionError>
    where
        A: UnitMul<B>,
    {
        S::try_scaled::<<A as UnitMul<B>>::ScaleFrom, <A as UnitMul<B>>::ScaleTo>(
            Op::Mul,
            self.0,
            rhs.0,
            Some(policy),
        )
        .map(Quantity::new)
    }

    /// Checked quotient with the family's default numerical contract.
    ///
    /// Same result as `self / rhs`, with failures reported as a
    /// [`ConversionError`]: division by zero is
    /// [`DivisionByZero`](ConversionError::DivisionByZero) for every family, an
    /// inexact integer quotient is
    /// [`PrecisionLoss`](ConversionError::PrecisionLoss), and a floating-point
    /// result that overflows or underflows is an error rather than `inf`/`0`.
    ///
    /// ```rust
    /// use qtty_core::length::{Kilometer, Meter};
    /// use qtty_core::{ConversionError, Quantity};
    ///
    /// let km = Quantity::<Kilometer, i32>::new(1);
    /// let m = Quantity::<Meter, i32>::new(500);
    /// assert_eq!(km.try_div(m).unwrap().value(), 2); // exactly 1000 m / 500 m
    /// let r = Quantity::<Meter, i32>::new(1).try_div(Quantity::<Meter, i32>::new(3));
    /// assert_eq!(r.unwrap_err(), ConversionError::PrecisionLoss);
    /// ```
    #[inline]
    pub fn try_div<D: Unit>(
        self,
        rhs: Quantity<D, S>,
    ) -> Result<Quantity<<A as UnitDiv<D>>::Output, S>, ConversionError>
    where
        A: UnitDiv<D>,
    {
        S::try_scaled::<<A as UnitDiv<D>>::ScaleFrom, <A as UnitDiv<D>>::ScaleTo>(
            Op::Div,
            self.0,
            rhs.0,
            None,
        )
        .map(Quantity::new)
    }

    /// Checked quotient under an explicit [`LossyPolicy`] (integer scalars).
    ///
    /// ```rust
    /// use qtty_core::length::Meter;
    /// use qtty_core::{LossyPolicy, Quantity};
    ///
    /// let (a, b) = (Quantity::<Meter, i32>::new(1), Quantity::<Meter, i32>::new(3));
    /// assert_eq!(a.try_div_with(b, LossyPolicy::Truncate).unwrap().value(), 0);
    /// assert_eq!(
    ///     Quantity::<Meter, i32>::new(2).try_div_with(b, LossyPolicy::Round).unwrap().value(),
    ///     1
    /// );
    /// ```
    #[inline]
    pub fn try_div_with<D: Unit>(
        self,
        rhs: Quantity<D, S>,
        policy: LossyPolicy,
    ) -> Result<Quantity<<A as UnitDiv<D>>::Output, S>, ConversionError>
    where
        A: UnitDiv<D>,
    {
        S::try_scaled::<<A as UnitDiv<D>>::ScaleFrom, <A as UnitDiv<D>>::ScaleTo>(
            Op::Div,
            self.0,
            rhs.0,
            Some(policy),
        )
        .map(Quantity::new)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Dimensionally-typed square root
// ─────────────────────────────────────────────────────────────────────────────

impl<U, S> Quantity<U, S>
where
    U: UnitSqrt,
    S: Real,
{
    /// Dimensionally-typed square root.
    ///
    /// For any squared unit `U = Prod<R, R>` (e.g. `Prod<Meter, Meter>`) this
    /// returns a `Quantity<R, S>` whose value is the scalar square root.
    ///
    /// This is the inverse of the `Quantity<R> * Quantity<R> -> Quantity<Prod<R, R>>`
    /// multiplication produced by [`UnitMul`]. It is the typed replacement for
    /// extracting the stored number and taking its root: the unit `R` is
    /// preserved.
    ///
    /// Only nonnegative values make dimensional sense; for negative scalars the
    /// returned quantity carries `S::sqrt(neg)` (typically NaN for real
    /// scalars).
    ///
    /// # Example
    ///
    /// ```rust
    /// use qtty_core::length::{Meter, Meters};
    /// use qtty_core::Quantity;
    ///
    /// let (x, y) = (Meters::new(3.0), Meters::new(4.0));
    /// let norm: Quantity<Meter> = (x * x + y * y).sqrt();
    /// assert!((norm.value() - 5.0).abs() < 1e-12);
    /// ```
    #[inline]
    pub fn sqrt(self) -> Quantity<U::Root, S> {
        Quantity::new(self.0.sqrt())
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Dimensionless quantities: transcendental functions
// ─────────────────────────────────────────────────────────────────────────────
//
// A dimensionless quantity in a non-unity unit (a structural quotient such as
// `Per<Meter, Kilometer>`, or a downstream percent unit) denotes the number
// `stored * U::FACTOR`. Every function below evaluates on that canonical number,
// so `exp`, `ln`, `powi`, `powf` and the inverse trigonometric functions are
// independent of which dimensionless unit carries the value.

impl<U, S> Quantity<U, S>
where
    U: Unit<Dim = crate::dimension::Dimensionless>,
    S: Real,
{
    /// The canonical dimensionless number `stored * U::FACTOR`.
    #[inline]
    fn canonical_number(self) -> S {
        convert_real::<U, crate::units::dimensionless::Ratio, S>(self.0)
    }

    /// Returns e^self as a typed dimensionless [`Ratio`](crate::units::dimensionless::Ratio).
    ///
    /// Useful for density-scale-height models, population factors, and any
    /// expression of the form `exp(-h / H)` where the argument is dimensionless.
    ///
    /// The result is intentionally a generic [`Ratio`](crate::units::dimensionless::Ratio).
    /// Labeling it as transmittance or another named kind requires
    /// [`interpret_as`](Quantity::interpret_as).
    #[inline]
    pub fn exp(self) -> Quantity<crate::units::dimensionless::Ratio, S> {
        Quantity::new(self.canonical_number().exp())
    }

    /// Returns the natural logarithm ln(self) as a typed dimensionless [`Ratio`](crate::units::dimensionless::Ratio).
    ///
    /// The result is dimensionless regardless of which dimensionless unit `U` is used.
    #[inline]
    pub fn ln(self) -> Quantity<crate::units::dimensionless::Ratio, S> {
        Quantity::new(self.canonical_number().ln())
    }

    /// Returns self raised to the integer power `n` as a typed dimensionless [`Ratio`](crate::units::dimensionless::Ratio).
    ///
    /// Dimensionless^n is still dimensionless for any integer `n`.
    #[inline]
    pub fn powi(self, n: i32) -> Quantity<crate::units::dimensionless::Ratio, S> {
        Quantity::new(self.canonical_number().powi(n))
    }

    /// Returns self raised to the dimensionless power `exp` as a typed dimensionless [`Ratio`](crate::units::dimensionless::Ratio).
    ///
    /// The exponent is any dimensionless quantity; its unit factor is applied.
    #[inline]
    pub fn powf<V: Unit<Dim = crate::dimension::Dimensionless>>(
        self,
        exp: Quantity<V, S>,
    ) -> Quantity<crate::units::dimensionless::Ratio, S> {
        Quantity::new(self.canonical_number().powf(exp.canonical_number()))
    }
}

impl<U, S> Quantity<U, S>
where
    U: Unit<Dim = crate::dimension::Dimensionless>,
    S: Transcendental,
{
    /// Arc sine returning a typed angle in radians.
    ///
    /// Applicable to any dimensionless quantity, including the structural
    /// quotient of two lengths. The unit factor is applied, so
    /// `Quantity<Per<Kilometer, Meter>>` holding `0.0005` evaluates
    /// `asin(0.5)`.
    ///
    /// ```rust
    /// use qtty_core::angular::{Degree, Radian};
    /// use qtty_core::length::{Kilometers, Meters};
    /// use qtty_core::Quantity;
    ///
    /// let ratio = Kilometers::new(1.0) / Meters::new(2000.0); // Per<km, m>, stored 5e-4
    /// let angle: Quantity<Radian> = ratio.asin_angle();
    /// assert!((angle.value() - 0.5_f64.asin()).abs() < 1e-12);
    ///
    /// let deg: Quantity<Degree> = angle.to();
    /// assert!((deg.value() - 30.0).abs() < 1e-10);
    /// ```
    #[inline]
    pub fn asin_angle(&self) -> Quantity<crate::units::angular::Radian, S> {
        Quantity::new(self.canonical_number().asin())
    }

    /// Arc cosine returning a typed angle in radians (unit factor applied).
    #[inline]
    pub fn acos_angle(&self) -> Quantity<crate::units::angular::Radian, S> {
        Quantity::new(self.canonical_number().acos())
    }

    /// Arc tangent returning a typed angle in radians (unit factor applied).
    #[inline]
    pub fn atan_angle(&self) -> Quantity<crate::units::angular::Radian, S> {
        Quantity::new(self.canonical_number().atan())
    }
}

impl<S: Scalar> Quantity<crate::units::dimensionless::Ratio, S> {
    /// Explicitly interpret this generic [`Ratio`](crate::units::dimensionless::Ratio)
    /// as a named dimensionless quantity kind.
    ///
    /// This is **not** a unit conversion and does not apply [`Unit::FACTOR`]
    /// (the factor of `Ratio` is `1`). It records a scientific modeling
    /// assertion that the stored dimensionless number already represents the
    /// target kind (for example labeling `(-τ).exp()` as transmittance under
    /// Beer–Lambert attenuation).
    ///
    /// Prefer ordinary [`to`](Self::to) between units that share both dimension
    /// and kind (metre ↔ kilometre, or a structural quotient ↔ `Ratio`). Prefer
    /// [`scale_by`](Self::scale_by) when multiplying by a dimensionless factor.
    ///
    /// # Example
    ///
    /// ```rust
    /// use qtty_core::units::dimensionless::{OpticalDepths, Transmittance, Transmittances};
    ///
    /// let tau = OpticalDepths::new(0.5);
    /// let transmission: Transmittances = (-tau).exp().interpret_as::<Transmittance>();
    /// assert!((transmission.value() - (-0.5_f64).exp()).abs() < 1e-12);
    /// ```
    #[inline]
    pub fn interpret_as<T: Unit<Dim = crate::dimension::Dimensionless>>(self) -> Quantity<T, S> {
        Quantity::new(self.0)
    }
}
