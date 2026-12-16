# 2026-12-16 · Keep one Rust engine for people and agents

## What runs an experiment?

The deliverable is a local executable called `simtick`. Cargo builds one package with a library and a CLI binary. No separate service, Python runtime, notebook, web browser or database is required. Plans and results are JSON. The event files are JSON Lines so a reader can process one event at a time. The repository has no charting dependency. A future visual client can consume results such as `inspect --run ID --seed S --month M`.

| Tool or library | Job |
| --- | --- |
| Rust 2024 edition and Cargo | Compile the engine and binary, pin dependency versions in Cargo.lock and run tests |
| clap | Parse CLI arguments and generate command help |
| serde, serde_json, serde_path_to_error, schemars | Convert between JSON and typed records, identify invalid fields and publish input schemas |
| rand, rand_chacha and rand_distr | Generate repeatable streams and normal draws |
| sha2 | Derive stream seeds and check file contents with SHA-256 |
| proptest and tempfile | Test generated inputs and isolated projects during development |

Separate checks use [Python](../../verification/README.md) for exact fractions, alternative accounting and sample statistics, [Lean](../../verification/lean/README.md) for four mathematical statements, and [cargo-mutants](../../tests/README.md) to exercise the tests. The Rust [fee sensitivity command](../../src/cli/sensitivity.rs) runs without these tools. The [Python check](../../verification/cost_sensitivity.py) independently calculates the interaction on records from two other runs.

## Read one type at a time

A struct names the data that travel together. `Scenario` groups companies, noise and ordered phases. `Strategy` describes how the portfolio chooses holdings. An enum makes the allowed choices visible. `Comparison::Rule` changes a strategy on one history. `Comparison::Scenario` changes economic inputs for the same strategy. The compiler asks us to handle each case in an exhaustive match.

`Option<f64>` distinguishes an absent cap from a number. `Result<T>` makes a possible failure part of a function's return type. An ampersand in `&Market` means a function borrows the history. That lets two backtests read the same inputs.

Most numeric fields use `f64`. This is convenient for simulated prices and ratios and means the compiler cannot tell a weight from a basis-point rate. `Strategy::transaction_cost` owns the fee conversion. A cost of 25 basis points means a rate of 0.0025 per unit of turnover. The Rust tests check that relationship at known values. Introduce a distinct unit type when repeated conversions or similar-looking arguments make a mistake likely. A new type can preserve plain JSON numbers with transparent serialization and checked conversion. See [Rust API guidance on type safety](https://rust-lang.github.io/api-guidelines/type-safety.html).

## When a decision changes

A different fee for one study belongs in the plan. A different fee formula belongs in the cost calculation and its tests. A genuinely new model such as volume-dependent costs also needs trading volume as input, schema changes and a note about units. Keep that dependency explicit. A change to one line of financial reasoning can require more than one file.

Keep computation separate from how the CLI locates runs and presents evidence. Use plain functions and small modules until a second implementation shows exactly what needs to be interchangeable. Avoid making all financial quantities generic or requiring a plugin API for a simple change. Add known-answer cases first and check the relevant paths after a refactor.

When a public JSON field changes, check the schema, examples, errors and saved evidence together. `schema_version` applies to the plan. An external client consuming result files should pin a matching engine version. Engine version checks and byte-exact replay currently favor detecting changes over automatic migration.
