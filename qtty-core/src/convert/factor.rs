// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Scientific conversion factors.
//!
//! A [`ConversionFactor`] is the *authoritative* definition of how a unit
//! relates to the canonical scaling unit of its dimension. It records two
//! independent facts:
//!
//! 1. the numerical value of the scale, and
//! 2. whether that value is a **mathematically exact rational** by definition
//!    ([`Exact`](ConversionFactor::Exact)) or only a numerical approximation of
//!    the scientific quantity ([`Approximate`](ConversionFactor::Approximate)).
//!
//! The classification is an explicit scientific declaration. It is never
//! inferred from how a number happens to be written.

use super::wide::{gcd, ratio_to_f64};

/// Scientific scale of a unit relative to the canonical unit of its dimension.
///
/// | Variant | Meaning | Examples |
/// |---------|---------|----------|
/// | [`Exact`](Self::Exact) | The definition **is** the rational `numerator / denominator` | `km`, `mm`, `in`, `lb`, `au`, `ly`, `eV` (SI 2019), `d` |
/// | [`Approximate`](Self::Approximate) | The definition is not representable as a bounded exact rational: irrational (`pc`, `rad`), empirical (`a0`, `u`, `M☉`), or a conventional mean (`sidereal day`) | `pc`, `rad`, `a0` |
///
/// Exact factors enable exact integer and rational arithmetic. Approximate
/// factors can only be used with floating-point scalars, or with an explicit
/// [`LossyPolicy`](super::LossyPolicy).
///
/// A *valid* factor is finite and strictly positive: `numerator > 0`,
/// `denominator > 0` for [`Exact`](Self::Exact), and a finite `x > 0` for
/// [`Approximate`](Self::Approximate). Conversions involving an invalid factor
/// fail with [`ConversionError::InvalidFactor`](super::ConversionError::InvalidFactor)
/// (or yield `NaN` for the infallible floating-point `to`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ConversionFactor {
    /// Exact rational scale `numerator / denominator`.
    Exact {
        /// Positive numerator.
        numerator: i128,
        /// Positive denominator.
        denominator: i128,
    },
    /// Approximate floating-point scale.
    Approximate(f64),
}

#[allow(clippy::eq_op)]
const fn is_finite_f64(x: f64) -> bool {
    // `f64::is_finite` is not `const` at the MSRV. `x - x` is exactly 0 for every
    // finite `x` and NaN for ±inf and NaN.
    x - x == 0.0
}

impl ConversionFactor {
    /// The exact unit factor `1`.
    #[inline]
    pub const fn unity() -> Self {
        Self::Exact {
            numerator: 1,
            denominator: 1,
        }
    }

    /// Exact rational factor `numerator / denominator`, in lowest terms.
    ///
    /// Non-positive arguments produce an *invalid* factor (see the type-level
    /// documentation); the `#[derive(Unit)]` expansion rejects such a
    /// declaration at compile time.
    #[inline]
    pub const fn exact(numerator: i128, denominator: i128) -> Self {
        if numerator > 0 && denominator > 0 {
            let g = gcd(numerator as u128, denominator as u128) as i128;
            Self::Exact {
                numerator: numerator / g,
                denominator: denominator / g,
            }
        } else {
            Self::Exact {
                numerator,
                denominator,
            }
        }
    }

    /// Exact decimal power `10^exp` (for `-38 <= exp <= 38`); invalid otherwise.
    #[inline]
    pub const fn pow10(exp: i32) -> Self {
        if exp > 38 || exp < -38 {
            return Self::Exact {
                numerator: 0,
                denominator: 1,
            };
        }
        let mut p: i128 = 1;
        let mut i = 0;
        let n = if exp < 0 { -exp } else { exp };
        while i < n {
            p *= 10;
            i += 1;
        }
        if exp >= 0 {
            Self::Exact {
                numerator: p,
                denominator: 1,
            }
        } else {
            Self::Exact {
                numerator: 1,
                denominator: p,
            }
        }
    }

    /// Approximate factor with the given floating-point scale.
    #[inline]
    pub const fn approximate(scale: f64) -> Self {
        Self::Approximate(scale)
    }

    /// True for [`Exact`](Self::Exact) factors.
    #[inline]
    pub const fn is_exact(self) -> bool {
        matches!(self, Self::Exact { .. })
    }

    /// True when the factor is finite and strictly positive.
    #[inline]
    pub const fn is_valid(self) -> bool {
        match self {
            Self::Exact {
                numerator,
                denominator,
            } => numerator > 0 && denominator > 0,
            Self::Approximate(x) => is_finite_f64(x) && x > 0.0,
        }
    }

    /// Floating-point view of the factor.
    ///
    /// For [`Exact`](Self::Exact) factors this is the correctly rounded
    /// (round-to-nearest-even) value of `numerator / denominator`; for
    /// [`Approximate`](Self::Approximate) factors it is the stored value.
    /// Invalid exact factors map to `NaN`.
    #[inline]
    pub const fn as_f64(self) -> f64 {
        match self {
            Self::Exact {
                numerator,
                denominator,
            } => {
                if numerator > 0 && denominator > 0 {
                    ratio_to_f64(numerator as u128, denominator as u128)
                } else {
                    f64::NAN
                }
            }
            Self::Approximate(x) => x,
        }
    }

    /// Factor of the product unit `A·B` (structural composition).
    ///
    /// Exact factors compose exactly while the reduced result fits 128-bit
    /// numerator and denominator. Otherwise (or if either operand is
    /// approximate) the result is [`Approximate`](Self::Approximate): the
    /// classification only ever degrades to the conservative side, so an
    /// approximate factor is never presented as exact.
    #[inline]
    pub const fn mul(self, other: Self) -> Self {
        match (self, other) {
            (
                Self::Exact {
                    numerator: n1,
                    denominator: d1,
                },
                Self::Exact {
                    numerator: n2,
                    denominator: d2,
                },
            ) if n1 > 0 && d1 > 0 && n2 > 0 && d2 > 0 => {
                match exact_product(n1 as u128, d1 as u128, n2 as u128, d2 as u128) {
                    Some((n, d)) => Self::Exact {
                        numerator: n,
                        denominator: d,
                    },
                    None => Self::Approximate(self.as_f64() * other.as_f64()),
                }
            }
            _ => Self::Approximate(self.as_f64() * other.as_f64()),
        }
    }

    /// Factor of the quotient unit `A/B` (structural composition).
    ///
    /// See [`mul`](Self::mul) for the classification rules.
    #[inline]
    pub const fn div(self, other: Self) -> Self {
        match (self, other) {
            (
                Self::Exact {
                    numerator: n1,
                    denominator: d1,
                },
                Self::Exact {
                    numerator: n2,
                    denominator: d2,
                },
            ) if n1 > 0 && d1 > 0 && n2 > 0 && d2 > 0 => {
                match exact_product(n1 as u128, d1 as u128, d2 as u128, n2 as u128) {
                    Some((n, d)) => Self::Exact {
                        numerator: n,
                        denominator: d,
                    },
                    None => Self::Approximate(self.as_f64() / other.as_f64()),
                }
            }
            _ => Self::Approximate(self.as_f64() / other.as_f64()),
        }
    }
}

/// `(n1/d1) * (n2/d2)` in lowest terms, if numerator and denominator fit `i128`.
const fn exact_product(n1: u128, d1: u128, n2: u128, d2: u128) -> Option<(i128, i128)> {
    let g1 = gcd(n1, d2);
    let g2 = gcd(n2, d1);
    let (n1, d2) = (n1 / g1, d2 / g1);
    let (n2, d1) = (n2 / g2, d1 / g2);
    let n = match n1.checked_mul(n2) {
        Some(v) if v <= i128::MAX as u128 => v,
        _ => return None,
    };
    let d = match d1.checked_mul(d2) {
        Some(v) if v <= i128::MAX as u128 => v,
        _ => return None,
    };
    Some((n as i128, d as i128))
}

/// Relative scale `src / dst` between two unit factors, prepared for the
/// representation-aware conversion kernels.
///
/// Source and destination are kept separate until the destination scalar
/// family decides how to combine them: floating-point conversions use the `f64`
/// views, exact scalars use the exact rational when it exists.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum RelFactor {
    /// At least one of the factors is invalid.
    Invalid,
    /// Both factors are exact: the relative scale is `num / den` in lowest terms.
    Exact { num: u128, den: u128 },
    /// Both factors are exact but the reduced relative numerator or denominator
    /// exceeds 128 bits. The relative scale is kept as the product of two
    /// numerator factors over the product of two denominator factors
    /// (`num.0 * num.1 / (den.0 * den.1)`), already cancelled across, so the
    /// consumer can apply it without materialising a wider ratio.
    TooWide {
        num: (u128, u128),
        den: (u128, u128),
    },
    /// At least one factor is approximate.
    Approximate,
}

/// Compute the relative factor `src / dst`.
pub(crate) const fn relative(src: ConversionFactor, dst: ConversionFactor) -> RelFactor {
    if !src.is_valid() || !dst.is_valid() {
        return RelFactor::Invalid;
    }
    match (src, dst) {
        (
            ConversionFactor::Exact {
                numerator: sn,
                denominator: sd,
            },
            ConversionFactor::Exact {
                numerator: dn,
                denominator: dd,
            },
        ) => {
            // (sn/sd) / (dn/dd) = (sn*dd) / (sd*dn); cancel across first.
            let (sn, sd, dn, dd) = (sn as u128, sd as u128, dn as u128, dd as u128);
            let g1 = gcd(sn, dn);
            let (sn, dn) = (sn / g1, dn / g1);
            let g2 = gcd(dd, sd);
            let (dd, sd) = (dd / g2, sd / g2);
            match (sn.checked_mul(dd), sd.checked_mul(dn)) {
                (Some(num), Some(den)) => RelFactor::Exact { num, den },
                _ => RelFactor::TooWide {
                    num: (sn, dd),
                    den: (sd, dn),
                },
            }
        }
        _ => RelFactor::Approximate,
    }
}

#[cfg(test)]
mod relative_tests {
    use super::*;

    #[test]
    fn wide_relative_factors_keep_their_cancelled_operands() {
        let yotta = ConversionFactor::exact(10i128.pow(24), 1);
        let yocto = ConversionFactor::exact(1, 10i128.pow(24));
        assert_eq!(
            relative(yotta, yocto),
            RelFactor::TooWide {
                num: (10u128.pow(24), 10u128.pow(24)),
                den: (1, 1)
            }
        );
        assert_eq!(
            relative(yocto, yotta),
            RelFactor::TooWide {
                num: (1, 1),
                den: (10u128.pow(24), 10u128.pow(24))
            }
        );
        let a = ConversionFactor::exact(7i128.pow(40), 11i128.pow(30));
        let b = ConversionFactor::exact(17i128.pow(30), 13i128.pow(30));
        assert!(matches!(relative(a, b), RelFactor::TooWide { .. }));
        assert!(matches!(
            relative(a, a),
            RelFactor::Exact { num: 1, den: 1 }
        ));
    }
}
