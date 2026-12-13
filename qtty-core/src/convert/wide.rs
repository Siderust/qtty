// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Bounded double-width unsigned arithmetic.
//!
//! The only primitive required by the exact conversion kernels is the
//! quotient and remainder of a 256-bit dividend by a 128-bit divisor. It is
//! implemented here with `u128` limbs and a restoring shift-subtract division.
//!
//! # Mathematical contract
//!
//! For `a, b, c: u128` with `c != 0`, [`mul_div_rem`] returns `Some((q, r))`
//! with
//!
//! ```text
//!     a * b = q * c + r,    0 <= r < c,    q < 2^128
//! ```
//!
//! exactly, and `None` iff the (mathematically exact) quotient is `>= 2^128`.
//! No intermediate value is ever truncated: the product is formed in 256 bits,
//! and the long division maintains the invariant `r < c` after every step, with
//! the one bit of overflow of `2r + bit` (possible only when `c > 2^127`) tracked
//! explicitly.
//!
//! Everything is `const fn` so that unit-factor algebra can be evaluated at
//! compile time.

/// Full 256-bit product `a * b` as `(high, low)` limbs.
#[inline]
pub(crate) const fn mul_wide(a: u128, b: u128) -> (u128, u128) {
    const MASK: u128 = (1u128 << 64) - 1;
    let (a0, a1) = (a & MASK, a >> 64);
    let (b0, b1) = (b & MASK, b >> 64);

    // Each partial product is < 2^128: no overflow.
    let p00 = a0 * b0;
    let p01 = a0 * b1;
    let p10 = a1 * b0;
    let p11 = a1 * b1;

    // Sum of three values < 2^64 each plus a carry < 2^64: < 2^66.
    let mid = (p00 >> 64) + (p01 & MASK) + (p10 & MASK);
    let lo = (p00 & MASK) | ((mid & MASK) << 64);
    let hi = p11 + (p01 >> 64) + (p10 >> 64) + (mid >> 64);
    (hi, lo)
}

/// Divide the 256-bit value `hi * 2^128 + lo` by `c`.
///
/// Returns `(quotient, remainder)` or `None` when `c == 0` or the quotient does
/// not fit in 128 bits (which is exactly the condition `hi >= c`).
#[inline]
pub(crate) const fn div_wide(hi: u128, lo: u128, c: u128) -> Option<(u128, u128)> {
    if c == 0 || hi >= c {
        return None;
    }
    if hi == 0 {
        return Some((lo / c, lo % c));
    }

    // Restoring division, one dividend bit per step. Invariant: r < c.
    let mut r = hi;
    let mut q = 0u128;
    let mut i = 128;
    while i > 0 {
        i -= 1;
        let carry = r >> 127;
        r = (r << 1) | ((lo >> i) & 1);
        // True remainder is `carry * 2^128 + r`; it is >= c whenever the carry
        // is set (c < 2^128) or `r >= c`.
        if carry == 1 || r >= c {
            r = r.wrapping_sub(c);
            q |= 1u128 << i;
        }
    }
    Some((q, r))
}

/// Exact quotient and remainder of `a * b / c`, without intermediate overflow.
#[inline]
pub(crate) const fn mul_div_rem(a: u128, b: u128, c: u128) -> Option<(u128, u128)> {
    if c == 0 {
        return None;
    }
    match a.checked_mul(b) {
        Some(p) => Some((p / c, p % c)),
        None => {
            let (hi, lo) = mul_wide(a, b);
            div_wide(hi, lo, c)
        }
    }
}

/// Greatest common divisor of two `u128` values (`gcd(0, x) = x`).
#[inline]
pub(crate) const fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// Number of significant bits of `x` (`0` for `x == 0`).
#[inline]
pub(crate) const fn bit_length(x: u128) -> u32 {
    128 - x.leading_zeros()
}

/// `n << k` as a 256-bit `(high, low)` pair (`k < 256`, no bit is lost when
/// `bit_length(n) + k <= 256`).
#[inline]
pub(crate) const fn shl_wide(n: u128, k: u32) -> (u128, u128) {
    if k == 0 {
        (0, n)
    } else if k < 128 {
        (n >> (128 - k), n << k)
    } else {
        (n << (k - 128), 0)
    }
}

/// Correctly rounded (round-to-nearest, ties-to-even) value of the positive
/// rational `n / d` as `f64`.
///
/// The quotient is formed with at least 65 significant bits from exact 256-bit
/// arithmetic and a sticky bit, then rounded once by the hardware
/// `u128 -> f64` conversion and scaled by an exact power of two. The result is
/// therefore the correctly rounded value whenever it is a normal `f64`; all
/// `n, d` that can arise from 128-bit unit factors satisfy this.
///
/// Returns `NaN` if `n == 0 || d == 0`.
pub(crate) const fn ratio_to_f64(n: u128, d: u128) -> f64 {
    if n == 0 || d == 0 {
        return f64::NAN;
    }
    let bn = bit_length(n);
    let bd = bit_length(d);
    // Choose k so that the integer quotient has about 66 significant bits.
    let k: u32 = (bd + 66).saturating_sub(bn);
    let (hi, lo) = shl_wide(n, k);
    let (mut q, r) = match div_wide(hi, lo, d) {
        Some(x) => x,
        // Unreachable by the choice of `k`; fall back to the (rounded) f64 quotient.
        None => return (n as f64) / (d as f64),
    };
    if r != 0 {
        q |= 1; // sticky bit, far below the 53-bit rounding position
    }
    let mut f = q as f64;
    let mut i = 0;
    while i < k {
        f *= 0.5; // exact: the result stays within the normal range
        i += 1;
    }
    f
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use num_bigint::BigUint;

    use crate::convert::test_support::Rng;

    fn big(x: u128) -> BigUint {
        BigUint::from(x)
    }

    /// Independent reference: arbitrary-precision quotient and remainder.
    fn reference(a: u128, b: u128, c: u128) -> Option<(u128, u128)> {
        let p = big(a) * big(b);
        let q = &p / big(c);
        let r = &p % big(c);
        let q: u128 = u128::try_from(q).ok()?;
        Some((q, u128::try_from(r).unwrap()))
    }

    fn adversarial() -> Vec<u128> {
        let mut v = vec![
            0u128,
            1,
            2,
            3,
            10,
            u128::MAX,
            u128::MAX - 1,
            1 << 127,
            (1 << 127) - 1,
        ];
        for k in 1..128 {
            v.push(1u128 << k);
            v.push((1u128 << k) - 1);
            v.push((1u128 << k) + 1);
        }
        v
    }

    #[test]
    fn mul_wide_matches_reference() {
        let mut rng = Rng(1);
        for _ in 0..20_000 {
            let (a, b) = (rng.u128(), rng.u128());
            let (hi, lo) = mul_wide(a, b);
            let expected = big(a) * big(b);
            let got = (big(hi) << 128) + big(lo);
            assert_eq!(got, expected, "a={a} b={b}");
        }
    }

    #[test]
    fn mul_div_rem_counterexample_from_review() {
        let a = (1u128 << 100) + 1;
        let b = (1u128 << 100) + 1;
        let c = (1u128 << 110) + 1;
        assert_eq!(mul_div_rem(a, b, c), reference(a, b, c));
        assert!(mul_div_rem(a, b, c).is_some());
    }

    #[test]
    fn mul_div_rem_exhaustive_adversarial() {
        let vals = adversarial();
        for &a in &vals {
            for &b in vals.iter().step_by(3) {
                for &c in vals.iter().filter(|&&c| c != 0).step_by(5) {
                    assert_eq!(
                        mul_div_rem(a, b, c),
                        reference(a, b, c),
                        "a={a} b={b} c={c}"
                    );
                }
            }
        }
    }

    #[test]
    fn mul_div_rem_randomized() {
        let mut rng = Rng(0xC0FFEE);
        for _ in 0..200_000 {
            let (a, b, mut c) = (rng.u128(), rng.u128(), rng.u128());
            if c == 0 {
                c = 1;
            }
            assert_eq!(
                mul_div_rem(a, b, c),
                reference(a, b, c),
                "a={a} b={b} c={c}"
            );
        }
    }

    #[test]
    fn mul_div_rem_zero_divisor_is_none() {
        assert_eq!(mul_div_rem(1, 1, 0), None);
    }

    #[test]
    fn ratio_to_f64_is_correctly_rounded_for_small_operands() {
        let mut rng = Rng(7);
        for _ in 0..50_000 {
            let n = u128::from(rng.next() >> 11) + 1;
            let d = u128::from(rng.next() >> 11) + 1;
            // Both operands are exact in f64, so IEEE division is correctly rounded.
            assert_eq!(ratio_to_f64(n, d), (n as f64) / (d as f64), "n={n} d={d}");
        }
    }

    #[test]
    fn ratio_to_f64_large_operands_are_within_one_ulp_of_scaled_division() {
        let mut rng = Rng(9);
        for _ in 0..50_000 {
            let n = rng.u128().max(1);
            let d = rng.u128().max(1);
            let got = ratio_to_f64(n, d);
            let approx = (n as f64) / (d as f64);
            let rel = ((got - approx) / approx).abs();
            assert!(
                rel <= 3.0 * f64::EPSILON,
                "n={n} d={d} got={got} approx={approx}"
            );
        }
    }

    #[test]
    fn ratio_to_f64_exact_powers_and_decimal_values() {
        assert_eq!(ratio_to_f64(1, 1), 1.0);
        assert_eq!(ratio_to_f64(1_000, 1), 1000.0);
        assert_eq!(ratio_to_f64(1, 1_000), 1e-3);
        assert_eq!(
            ratio_to_f64(1_602_176_634, 10u128.pow(28)),
            1.602_176_634e-19
        );
        assert_eq!(ratio_to_f64(10u128.pow(38), 1), 1e38);
        assert_eq!(ratio_to_f64(1, 10u128.pow(38)), 1e-38);
        assert!(ratio_to_f64(0, 1).is_nan() && ratio_to_f64(1, 0).is_nan());
    }

    #[test]
    fn gcd_and_bit_length() {
        assert_eq!(gcd(0, 5), 5);
        assert_eq!(gcd(12, 18), 6);
        assert_eq!(gcd(u128::MAX, u128::MAX - 1), 1);
        assert_eq!(bit_length(0), 0);
        assert_eq!(bit_length(u128::MAX), 128);
    }
}
