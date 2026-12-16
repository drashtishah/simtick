# Simtick

**What happens to a portfolio when the world changes?**

Simtick is a local Rust CLI for running controlled experiments in fictional equity markets. Specify a story, generate many possible histories, then compare a control with one change. Inspect any result all the way back to the company financials and trades that produced it.

Imagine a carbon charge arrives in July, just as sales contract. How much of a company's price decline came from the bill? Run the world twice, once with the charge and once without it. The same fictional companies experience the same sales shocks in both worlds.

## Run your first experiment

Install [rustup](https://rustup.rs/) and run these commands from the project root. [The toolchain file](rust-toolchain.toml) selects the same Rust version here and on GitHub. Setup downloads the compiler and dependencies as needed. Simulations and reviews run locally.

```sh
rustup show active-toolchain || rustup toolchain install --no-self-update
rustc --version
cargo build --locked --release
export PATH="$PWD/target/release:$PATH"
simtick example cap > plan.json
simtick validate plan.json
simtick review --plan plan.json
simtick run plan.json
simtick status
```

If the compiler version differs from the toolchain file, run `rustup show active-toolchain` to see which setting selected it.

For a Rust beginner, [the stack and code guide](docs/decisions/0002-rust-and-agents.md) explains the types and where each decision lives. [Follow one trade](docs/lessons/type-safety.md) to see why Rust distinguishes portfolio weights from turnover.

The first result shows how a 40% stock cap changed concentration. Each pair shares one market history. Read `variant_minus_control.mean` as the average difference in the primary measure across seeds. A negative change in mean HHI means holdings became less concentrated by weight. Risk also depends on how stocks move together.

Use the returned `run_id` in the [CLI walkthrough](src/cli/README.md). A fresh agent can start with `simtick capabilities` and `simtick --project .simtick status`. Each run saves its plan, inputs, numerical evidence and questions. A follow-up run gets its own folder.

## Find and repeat earlier work

Run `simtick history --details` to find an experiment by its question, version and number of market histories. Use the IDs it returns with the [experiment commands](src/cli/README.md#manage-saved-experiments).

| Command | What happens |
| --- | --- |
| `simtick reproduce ID` | Run the saved plan again with the same seeds. The new ID links back to its source. |
| `simtick compare LEFT RIGHT` | See which inputs, market files and results changed. The difference between effects uses right minus left in the primary measure's units. |
| `simtick archive ID` | Verify a separate copy of the evidence and findings outside the default working folder. The original stays in place. |

## Try a different question

| Command | What it gives you |
| --- | --- |
| `simtick generate --seed 7 --month 7` | Sales, annual carbon cost, earnings, valuation and share price for each fictional firm in July |
| `simtick example carbon` | A plan comparing no charge with a $50 per tonne charge on the same market shocks |
| `simtick example custom` | An editable JSON strategy that scores companies by profit margin |
| `simtick example lag` | A test of what happens when the same signal is a month old at execution |
| `simtick search --example` | A [declared rule search](src/cli/README.md#compare-candidates-and-check-the-selection) with all discovery results and a fresh holdout |
| `simtick cost-sensitivity` | The 64-seed test of a cap at two fee levels, with results and uncertainty in JSON |
| `simtick schema` | Input types and supported rules for an agent writing a new plan |

Read the [64-history experiment](docs/lessons/cost-sensitivity.md) to see how to test two interacting assumptions. The [research index](docs/research/README.md) connects the models, decisions and limits to publications.

## What the first model assumes

Company identities, shares, margins, emissions and valuation multiples start from explicit inputs. Sales evolve monthly with market, sector and company shocks. A carbon bill reduces earnings after pass-through to customers. Equity value equals earnings times a fixed multiple, subject to a flagged floor. The model cannot simulate bankruptcy or anticipate future policy changes.

Portfolios hold long-only, fractional equity positions in a fixed universe. The initial allocation is free. A scheduled final rebalance can incur fees. The model omits dividends, slippage and market impact. The default signal uses the closing observation at which it trades. A configurable delay tests sensitivity to that assumption.

The included inputs are illustrative. Simulated frequencies describe this model. They do not estimate real-world policy probabilities or predict investment performance.

## Where to change an assumption

| Change | Starting point |
| --- | --- |
| Company exposures or the economic story | [Scenario inputs and units](scenarios/README.md) |
| Shock process or valuation | [Market generation](src/generator/README.md) |
| Scoring formulas, selection, caps or trading | [Portfolio decisions](src/backtest/README.md) |
| Fee rates, weights, portfolio value and returns | [Units](src/units.rs) |
| Which comparisons are valid | [Experiment validation](src/experiment.rs) |
| Metric definitions and sampling uncertainty | [Analysis](src/analysis/README.md) |
| CLI, evidence and review prompts | [Agent workflow](src/cli/README.md) |

Run `cargo test --locked` for the [Rust checks](tests/README.md). For independent arithmetic, mutation testing and formal proofs, see [verification](verification/README.md). See [design decisions](docs/decisions/) and the [build lessons](docs/lessons/README.md) for the reasoning behind each part.

[Review history](docs/reviews/) records what was inspected, what the reviewers found, which changes followed and what remains open. Start with [the research audit and fixes](docs/reviews/2026-12-16/README.md) or [the initial generator and backtester review](docs/reviews/2026-12-16-engine.md). Use `git log --format=full -- docs/reviews tests` to trace the decisions and evidence.
