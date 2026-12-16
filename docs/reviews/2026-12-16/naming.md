# Can a beginner tell what the names mean?

16 December 2026, [48d91b7](https://github.com/drashtishah/simtick/tree/48d91b71adbc168f084ee531cf633ddf99f5f9ab). The Rust spelling conventions are consistent. Public types and settings generally explain themselves. Local names sometimes hide the quantity being calculated or which side of a comparison it belongs to.

These examples show the earlier source. See the [implemented changes and replay checks](naming-refactor.md) for the follow-up.

## How one name changes the reading

In [market generation](https://github.com/drashtishah/simtick/blob/48d91b71adbc168f084ee531cf633ddf99f5f9ab/src/generator/mod.rs#L126-L133), `c` stands for the company, such as Kiln. The variable named `company` holds a random change in log sales for that company. The current expression reads as follows.

```rust
(market_shock + sector + company).exp()
```

With more specific names the same calculation would read

```rust
(market_shock + sector_shock + company_shock).exp()
```

The second version uses the same terms as the saved market records. All three inputs are shocks. Neither the company itself nor its sales in dollars belong inside that sum.

## Names worth distinguishing

| Where | Current name | Meaning and possible clearer name |
| --- | --- | --- |
| [Generator](https://github.com/drashtishah/simtick/blob/48d91b71adbc168f084ee531cf633ddf99f5f9ab/src/generator/mod.rs#L43-L49) | `value(c, …)` | Computes earnings, equity value and share price. Try `value_company(company, …)`. |
| [Portfolio](https://github.com/drashtishah/simtick/blob/48d91b71adbc168f084ee531cf633ddf99f5f9ab/src/backtest/mod.rs#L92-L114) | `growth` | A 10% gain gives 1.10 here. `portfolio_growth_factor` makes the multiplier explicit. |
| [Comparison](https://github.com/drashtishah/simtick/blob/48d91b71adbc168f084ee531cf633ddf99f5f9ab/src/analysis/mod.rs#L136-L162) | `a`, `b` | `control_backtest`, `variant_backtest`. The reported effect is variant minus control. |
| [Fee comparison](https://github.com/drashtishah/simtick/blob/48d91b71adbc168f084ee531cf633ddf99f5f9ab/src/cli/sensitivity.rs#L96-L119) | `a`, `b` | `baseline_pair`, `changed_fee_pair`. Each already contains both portfolios. |
| [Search](https://github.com/drashtishah/simtick/blob/48d91b71adbc168f084ee531cf633ddf99f5f9ab/src/cli/search.rs#L141-L170) | `mean`, `checked` | `read_variant_mean` reads a stored score. `verify_run_and_read_variant_mean` also checks, regenerates and replays the run. |

The word `trial` describes [one seed pair](https://github.com/drashtishah/simtick/blob/48d91b71adbc168f084ee531cf633ddf99f5f9ab/src/cli/run.rs#L32-L37), [a holdout run's summary](https://github.com/drashtishah/simtick/blob/48d91b71adbc168f084ee531cf633ddf99f5f9ab/src/cli/search.rs#L61-L62) and [a complete search response](https://github.com/drashtishah/simtick/blob/48d91b71adbc168f084ee531cf633ddf99f5f9ab/tests/search.rs#L278-L289). Those three levels would be easier to distinguish as `run_seed_pair`, `holdout_summary` and `search_response`.

Keep concise names where context does the work. In `backtest::run`, the module says what runs. In `|w| w * w`, one weight is squared immediately. Names such as `signal_lag_months`, `one_way_turnover` and `transaction_cost` already tell the reader the unit, direction or action.

## Checks and scope

Rust 1.93.0 passed the following checks in a clean checkout. The extra Clippy checks found no naming warnings either.

```sh
cargo clippy --locked --all-targets -- -D warnings -D nonstandard_style
cargo clippy --locked --all-targets -- -W clippy::many_single_char_names -W clippy::similar_names
```

A separate local scan parsed the 24 Rust files in `src/` with `syn` 2.0.119. Excluding inline test modules, all 108 function and method declarations and 176 named fields followed `snake_case`. The 38 struct and enum declarations followed `UpperCamelCase`. All four constants used `SCREAMING_SNAKE_CASE`. The scan counted 192 single-letter names among 856 variable and parameter bindings. This counts each occurrence at declaration, including loop and closure parameters. It excludes `self`, the `None` pattern and code inside macros. Name length alone says little about clarity.

Two independent GPT-6.3 Astra reviews covered the library and the CLI with tests. An isolated `gemini-4-neon-medium` review reported reading all 24 source files in full. It saw the same public Rust sources as the [architecture review](architecture.md), with no tests or private studies supplied. I checked the cited definitions and callers. Neon suggested `verify_candidate_mean` for `checked`. The same function also verifies the holdout, so `run` describes both callers. A simulated `path` is clear in the analysis module but can be ambiguous next to a filesystem path in the CLI.

These are review findings only. No identifiers changed. Renaming a local variable changes the source fingerprint used for fee comparisons. Changes to public Rust names or saved JSON fields need separate checks for callers, schemas and replay.
