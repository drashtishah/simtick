# How does Rust know what 0.30 means?

Suppose one company makes up 30% of a portfolio. Did the portfolio trade 30% of its value this month? It could have held that stock all month without trading anything. The two numbers can look alike and still answer different questions.

In Simtick 0.4.0 a holding uses `PortfolioWeight`. The fraction traded uses `Turnover`. Each wraps a single `f64`, Rust's ordinary double-precision number. Rust calls this pattern a **newtype**. The wrapper gives the compiler enough information to catch a mix-up when it checks the program.

## Follow one rebalance

Start with one unit of wealth, split equally between two fictional stocks. Stock A falls from 4 to 2 to 1. Stock B stays at 4. Reset to equal weights only at the second close.

| Close | Value of A before trading | Value of B before trading | Portfolio value before fees |
| --- | ---: | ---: | ---: |
| Opening allocation | 0.5 | 0.5 | 1.0 |
| Month 1 | 0.25 | 0.5 | 0.75 |
| Month 2 | 0.125 | 0.5 | 0.625 |

At month 2, A accounts for 0.125 / 0.625 = 20% of the portfolio. Returning to equal weights shifts 30 percentage points of portfolio weight from B to A. One-way turnover counts one side of that trade. A rate of 25 basis points means 25 / 10,000 of the amount traded.

```rust
use simtick::units::{BasisPoints, Nav, Turnover};

let pre_nav = Nav::new(0.625);
let traded = Turnover::new(0.30);
let fee = BasisPoints::new(25.0).cost_on(pre_nav, traded);
let closing_nav = pre_nav.after_cost(fee);
let monthly_return = closing_nav.return_since(Nav::new(0.75));
```

The fee is 0.625 × 0.30 × 25 / 10,000 = **0.00046875** units of net asset value (NAV). Closing NAV is **0.62453125**. The monthly return is 0.62453125 / 0.75 − 1, about **−16.73%**. At zero cost, closing NAV would be 0.625. The price loss would remain.

The [six types](../../src/units.rs) describe a rate, a weight, turnover, NAV, a fee amount and a fractional return. Replacing `traded` with `simtick::units::PortfolioWeight::new(0.30)` in the fee calculation gives a type mismatch during compilation. The number itself is perfectly ordinary. The mistake is what we used it for.

## Try the checks

```sh
cargo test --locked --test portfolio falling_prices_charge_the_fee_on_current_wealth
cargo test --locked --doc
cargo test --locked --test experiment rule_schema_covers_every_resolved_setting
cargo test --locked --test compatibility
```

The first test follows both stocks. The documentation tests include three deliberately wrong programs. Each test passes when Rust refuses to compile its example. The last two commands check the settings and read evidence saved by earlier versions. None requires a personal experiment folder.

## Where else this helps

* A **struct** groups related fields. The [search code](../../src/cli/search.rs) reads `reconstructed_row.variant_mean` from a checked record. A misspelling becomes a compiler error. A lookup by a misspelled JSON key could instead yield a missing value at runtime.
* An **enum** lists the allowed choices. To change a cap in a Rust plan, write `StrategyField::Cap`. A seventh strategy field would need an explicit choice and a test matching the list to the [resolved settings](../../tests/experiment.rs).
* A [run ID and a search ID](../../src/cli/ids.rs) use different types. The compiler catches code passing a run ID to search verification. A person pasting a string must still select the correct project and command.

## What still needs checking

The CLI reads JSON after compilation. It still accepts `"cost_bps": 25` and `"cap": 0.40`. A misspelled setting is rejected while reading the plan. A cap of 40% can be perfectly reasonable for four stocks and impossible for two. Validation checks how many stocks can be held, and each decision checks how many are eligible that month.

For Rust callers, replace raw fee and cap arguments with `BasisPoints::new(25.0)` and `Some(PortfolioWeight::new(0.40))`. The constructor labels a number without converting or validating it. Calling `.value()` extracts the original number. A programmer can still give a number the wrong label, reverse two NAVs or use the wrong month. This is why we keep the arithmetic tests.

Scores, signed weight changes and differences that can represent several measures still use plain numbers. Read a reported difference together with its primary measure. A difference of zero in fees and zero in turnover can produce identical pair files even though the experiments ask different questions.
