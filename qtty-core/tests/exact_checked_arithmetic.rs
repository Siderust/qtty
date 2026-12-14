// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Checked Exact `try_add` / `try_sub` / `try_neg` contracts.

use qtty_core::length::Meter;
use qtty_core::{ConversionError, Quantity};

macro_rules! int_family {
    ($name:ident, $t:ty) => {
        #[test]
        fn $name() {
            type Q = Quantity<Meter, $t>;
            assert_eq!(Q::new(10).try_add(Q::new(3)).unwrap().value(), 13);
            assert_eq!(Q::new(10).try_sub(Q::new(3)).unwrap().value(), 7);
            assert_eq!(Q::new(0).try_add(Q::new(0)).unwrap().value(), 0);
            assert_eq!(
                Q::new(<$t>::MAX).try_add(Q::new(1)).unwrap_err(),
                ConversionError::Overflow
            );
            assert_eq!(
                Q::new(<$t>::MIN).try_sub(Q::new(1)).unwrap_err(),
                ConversionError::Overflow
            );
            assert_eq!(Q::new(5).try_neg().unwrap().value(), -5);
            assert_eq!(
                Q::new(<$t>::MIN).try_neg().unwrap_err(),
                ConversionError::Overflow
            );
            assert_eq!(Q::new(0).try_neg().unwrap().value(), 0);
        }
    };
}

int_family!(try_ops_i8, i8);
int_family!(try_ops_i16, i16);
int_family!(try_ops_i32, i32);
int_family!(try_ops_i64, i64);
int_family!(try_ops_i128, i128);

#[test]
fn try_add_sub_u32_no_try_neg() {
    type Q = Quantity<Meter, u32>;
    assert_eq!(Q::new(10).try_add(Q::new(3)).unwrap().value(), 13);
    assert_eq!(Q::new(10).try_sub(Q::new(3)).unwrap().value(), 7);
    assert_eq!(
        Q::new(u32::MAX).try_add(Q::new(1)).unwrap_err(),
        ConversionError::Overflow
    );
    assert_eq!(
        Q::new(0).try_sub(Q::new(1)).unwrap_err(),
        ConversionError::Overflow
    );
    // `try_neg` must not exist for unsigned Exact scalars (compile-fail fixture).
}

#[cfg(feature = "scalar-rational")]
mod rational {
    use super::*;
    use num_bigint::BigInt;
    use num_rational::{Rational32, Rational64};
    use proptest::prelude::*;

    #[test]
    fn try_add_max_halves_rational64() {
        let a = Quantity::<Meter, Rational64>::new(Rational64::new(i64::MAX, 2));
        assert_eq!(
            a.try_add(a).unwrap().value(),
            Rational64::from_integer(i64::MAX)
        );
    }

    #[test]
    fn try_add_max_halves_rational32() {
        let a = Quantity::<Meter, Rational32>::new(Rational32::new(i32::MAX, 2));
        assert_eq!(
            a.try_add(a).unwrap().value(),
            Rational32::from_integer(i32::MAX)
        );
    }

    #[test]
    fn try_neg_min_over_two() {
        let a = Quantity::<Meter, Rational64>::new(Rational64::new_raw(i64::MIN, 2));
        assert_eq!(a.try_neg().unwrap().value(), Rational64::new(1i64 << 62, 1));
        assert_eq!(
            Quantity::<Meter, Rational64>::new(Rational64::from_integer(i64::MIN))
                .try_neg()
                .unwrap_err(),
            ConversionError::Overflow
        );
    }

    #[test]
    fn different_denominators_and_cancellation() {
        let a = Quantity::<Meter, Rational64>::new(Rational64::new(1, 6));
        let b = Quantity::<Meter, Rational64>::new(Rational64::new(1, 3));
        assert_eq!(a.try_add(b).unwrap().value(), Rational64::new(1, 2));
        assert_eq!(b.try_sub(a).unwrap().value(), Rational64::new(1, 6));
    }

    fn bigint_gcd(mut a: BigInt, mut b: BigInt) -> BigInt {
        if a < BigInt::from(0) {
            a = -a;
        }
        if b < BigInt::from(0) {
            b = -b;
        }
        while b != BigInt::from(0) {
            let t = &a % &b;
            a = b;
            b = t;
        }
        a
    }

    fn big_add(a: Rational64, b: Rational64) -> Option<Rational64> {
        let num = BigInt::from(*a.numer()) * BigInt::from(*b.denom())
            + BigInt::from(*b.numer()) * BigInt::from(*a.denom());
        let den = BigInt::from(*a.denom()) * BigInt::from(*b.denom());
        let g = bigint_gcd(num.clone(), den.clone());
        let (n, d) = (num / &g, den / &g);
        // Narrow via decimal string to avoid a direct num-traits dev-dep.
        let n: i64 = n.to_string().parse().ok()?;
        let d: i64 = d.to_string().parse().ok()?;
        if d <= 0 {
            return None;
        }
        Some(Rational64::new(n, d))
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(2_000))]
        #[test]
        fn try_add_matches_bigint_reference(
            an in any::<i64>(),
            ad in 1i64..=i64::MAX,
            bn in any::<i64>(),
            bd in 1i64..=i64::MAX,
        ) {
            let a = Quantity::<Meter, Rational64>::new(Rational64::new(an, ad));
            let b = Quantity::<Meter, Rational64>::new(Rational64::new(bn, bd));
            let got = a.try_add(b).ok().map(|q| q.value());
            let expected = big_add(a.value(), b.value());
            prop_assert_eq!(got, expected);
        }
    }
}
