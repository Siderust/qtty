// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Manual micro-benchmark of `*` and `/` (not run in CI).
//!
//! ```text
//! cargo bench -p qtty-core --bench arithmetic
//! ```
//!
//! Each case is compared with the equivalent raw-number expression.

use qtty_core::length::{Kilometer, Meter};
use qtty_core::time::Second;
use qtty_core::units::dimensionless::Ratio;
use qtty_core::{Per, Quantity};
use std::hint::black_box;
use std::time::Instant;

const N: usize = 20_000_000;

fn bench<R>(name: &str, mut f: impl FnMut(usize) -> R, sink: impl Fn(R) -> f64) {
    let start = Instant::now();
    let mut acc = 0.0;
    for i in 0..N {
        acc += sink(f(black_box(i)));
    }
    let ns = start.elapsed().as_secs_f64() * 1e9 / N as f64;
    println!("{name:<34} {ns:6.2} ns/op   (checksum {acc:.3e})");
}

fn main() {
    // Cargo sets this argument for cargo bench. Test builds skip the timing loop.
    if !std::env::args().any(|arg| arg == "--bench") {
        return;
    }
    let x = |i: usize| 1.0 + (i % 1000) as f64;
    bench("raw a/b", |i| x(i) / 3.0, |v| v);
    bench(
        "m / m -> Ratio",
        |i| Quantity::<Meter>::new(x(i)) / Quantity::<Meter>::new(3.0),
        |q: Quantity<Ratio>| q.value(),
    );
    bench("raw a/b*1000", |i| x(i) / 3.0 * 1000.0, |v| v);
    bench(
        "km / m -> Ratio",
        |i| Quantity::<Kilometer>::new(x(i)) / Quantity::<Meter>::new(3.0),
        |q: Quantity<Ratio>| q.value(),
    );
    bench("raw v*t", |i| x(i) * 3.0, |v| v);
    bench(
        "(m/s) * s -> m (cancellation)",
        |i| Quantity::<Per<Meter, Second>>::new(x(i)) * Quantity::<Second>::new(3.0),
        |q: Quantity<Meter>| q.value(),
    );
    bench(
        "m * Ratio -> m",
        |i| Quantity::<Meter>::new(x(i)) * Quantity::<Ratio>::new(3.0),
        |q: Quantity<Meter>| q.value(),
    );
    bench("raw i64 a/b", |i| (i as i64 + 7) / 3, |v| v as f64);
    bench(
        "i64 m / m (checked by operator)",
        |i| Quantity::<Meter, i64>::new(i as i64 + 7) / Quantity::<Meter, i64>::new(3),
        |q: Quantity<Ratio, i64>| q.value() as f64,
    );
    bench(
        "i64 km / m (wide scaling)",
        |i| Quantity::<Kilometer, i64>::new(i as i64 + 7) / Quantity::<Meter, i64>::new(3),
        |q: Quantity<Ratio, i64>| q.value() as f64,
    );
}
