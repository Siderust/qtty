// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Deterministic test utilities (no external randomness).

/// Deterministic SplitMix64 stream.
pub(crate) struct Rng(pub u64);
impl Rng {
    pub(crate) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// A `u128` biased towards extreme bit patterns.
    pub(crate) fn u128(&mut self) -> u128 {
        let wide = (u128::from(self.next()) << 64) | u128::from(self.next());
        match self.next() % 5 {
            0 => wide,
            1 => wide >> (self.next() % 128),
            2 => (1u128 << (self.next() % 128))
                .wrapping_add(self.next() as u128 % 3)
                .wrapping_sub(1),
            3 => u128::MAX - (self.next() as u128 % 4),
            _ => u128::from(self.next() % 1000),
        }
    }
}
