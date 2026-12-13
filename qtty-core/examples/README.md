# Core adapter examples and benchmark

Start with the [public learning path](../../qtty/examples/README.md) for
quantity use. These targets exercise core adapters or measure core arithmetic.
Run them from the workspace root.

| Target | Purpose | Command |
| --- | --- | --- |
| [Diesel filter](diesel_integration.rs) | Build a query filter with a typed length. Live queries require a configured backend and database. | `cargo run -p qtty-core --example diesel_integration --features diesel` |
| [JSON and Tiberius](quantity_db_serde.rs) | Round-trip a degree measurement in JSON and through the SQL Server column adapter. | `cargo run -p qtty-core --example quantity_db_serde --features serde` or `cargo run -p qtty-core --example quantity_db_serde --features serde,tiberius` |
| [Arithmetic microbenchmark](arithmetic_bench.rs) | Manual performance investigation in a release build. | `cargo run --release -p qtty-core --example arithmetic_bench` |

Both database adapters store a numeric scalar. Use the same column unit at
every read and write boundary. The public facade forwards the `diesel` and
`tiberius` features to these adapters.
