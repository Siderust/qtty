# qtty examples

Run these examples from the root of the qtty workspace. Start with **01–04**
for construction, conversion and arithmetic. Continue through **05–08** for
quantity kinds and scalar behavior, then pick an application or integration.
The commands use Cargo’s default features plus the flags shown.
Use the stable toolchain for in-workspace example builds. The lockfile’s
development dependencies can require a newer compiler than the library.

## Foundations · Beginner

| Example | What you will learn | Required features | Command |
| --- | --- | --- | --- |
| [01_quickstart](01_quickstart.rs) | Calculate trip speed. Construction, addition and output-unit conversion. | None | `cargo run -p qtty --example 01_quickstart` |
| [02_unit_conversions](02_unit_conversions.rs) | Combine measurements. Compatible-unit conversion and comparison. | None | `cargo run -p qtty --example 02_unit_conversions` |
| [03_dimensional_arithmetic](03_dimensional_arithmetic.rs) | Calculate tank capacity and recover trip inputs. Area, volume, composite conversion and cancellation. | None | `cargo run -p qtty --example 03_dimensional_arithmetic` |
| [04_ratios](04_ratios.rs) | Compare lengths. Canonical dimensionless ratios, mixed-unit scaling and integer truncation. | None | `cargo run -p qtty --example 04_ratios` |
| [05_dimensionless_kinds](05_dimensionless_kinds.rs) | Model light transmission. Ratio scaling, kind preservation and explicit interpretation. | None | `cargo run -p qtty --example 05_dimensionless_kinds` |
| [06_angles_and_trigonometry](06_angles_and_trigonometry.rs) | Measure a slope. Wrapping, shortest separation and typed trigonometry. | None | `cargo run -p qtty --example 06_angles_and_trigonometry` |

## Numerical representation · Intermediate

| Example | What you will learn | Required features | Command |
| --- | --- | --- | --- |
| [07_scalar_types](07_scalar_types.rs) | Choose a representation. f32, f64, signed offsets and unsigned counters. | None | `cargo run -p qtty --example 07_scalar_types` |
| [08_checked_arithmetic](08_checked_arithmetic.rs) | Handle arithmetic failures. Exactness, rounding, saturation and zero divisors. | None | `cargo run -p qtty --example 08_checked_arithmetic` |
| [09_rational_quantities](09_rational_quantities.rs) | Keep fractional lengths and ratios exact. Rational64 and exact factors. | `scalar-rational` | `cargo run -p qtty --example 09_rational_quantities --features scalar-rational` |

## Reuse and integration · Advanced

| Example | What you will learn | Required features | Command |
| --- | --- | --- | --- |
| [10_generic_algorithms](10_generic_algorithms.rs) | Reuse a midpoint algorithm over compatible units and scalar types. | None | `cargo run -p qtty --example 10_generic_algorithms` |
| [11_serialization](11_serialization.rs) | Round-trip a typed trip in JSON. Bare scalar values and fixed schema units. | `serde` | `cargo run -p qtty --example 11_serialization --features serde` |
| [12_serialization_with_units](12_serialization_with_units.rs) | Label a sensor range in JSON. Unit-symbol checks and per-field adapters. | `serde` + default `std` | `cargo run -p qtty --example 12_serialization_with_units --features serde` |
| [13_custom_units](13_custom_units.rs) | Model a survey grid. Derived units, exact factors, mixed arithmetic and dimension composition. | None | `cargo run -p qtty --example 13_custom_units` |
| [14_quantity_collections](14_quantity_collections.rs) | Store and total survey samples. Const arrays, allocated vectors and typed sums. | default `alloc` via `std` | `cargo run -p qtty --example 14_quantity_collections` |

## Applications and adapters · Intermediate to advanced

| Example | What you will learn | Required features | Command |
| --- | --- | --- | --- |
| [15_astronomy](15_astronomy.rs) | Express a stellar distance in AU and kilometers. | `astro` | `cargo run -p qtty --example 15_astronomy --features astro` |
| [16_physical_calculations](16_physical_calculations.rs) | Compute a cart’s classical kinetic energy from typed inputs. | None | `cargo run -p qtty --example 16_physical_calculations` |
| [17_unit_catalog](17_unit_catalog.rs) | Explore optional unit families in navigation, astronomy and engineering. | `all-units` | `cargo run -p qtty --example 17_unit_catalog --features all-units` |
| [18_python_integration](18_python_integration.rs) | Expose a Rust angle interval to Python. Typed fields, numeric marshaling and a rejected assignment. | `pyo3`, Rust ≥1.83 and linkable Python | `cargo run -p qtty --example 18_python_integration --features pyo3` |
| [19_diesel_integration](19_diesel_integration.rs) | Build a Diesel filter with a typed length parameter. | `diesel` | `cargo run -p qtty --example 19_diesel_integration --features diesel` |
| [20_tiberius_integration](20_tiberius_integration.rs) | Round-trip a degree measurement through an in-memory SQL Server column. | `tiberius` | `cargo run -p qtty --example 20_tiberius_integration --features tiberius` |

Both database adapters store a numeric scalar. Use the same column unit at
every read and write boundary. A live query requires a configured database.

## Reduced features

Run the quickstart with `cargo run -p qtty --example 01_quickstart --no-default-features`
to exercise the `no_std` library from a host executable. Generic multiplication
and division remain available. The `cross-unit-ops` feature controls direct
cross-unit comparisons between built-in units.

See the [public API reference](../../docs/public-api.md) for feature switches.
Keep existing numbers stable when adding an example.
