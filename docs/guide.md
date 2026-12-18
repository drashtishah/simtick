# Simtick guide

[Back to Simtick](../README.md)

See the [prioritised improvement queue](roadmap.md) for current checks and research questions.

## Run your first experiment

Install [rustup](https://rustup.rs/) and run these commands from the project root. [The toolchain file](../rust-toolchain.toml) selects the same Rust version here and on GitHub. Setup downloads the compiler and dependencies as needed. Simulations and reviews run locally.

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

For a Rust beginner, [the stack and code guide](../docs/decisions/0002-rust-and-agents.md) explains the types and where each decision lives. [Follow one trade](../docs/lessons/type-safety.md) to see why Rust distinguishes portfolio weights from turnover.

The first result shows how a 40% stock cap changed concentration. Each pair shares one market history. Read `variant_minus_control.mean` as the average difference in the primary measure across seeds. A negative change in mean HHI means holdings became less concentrated by weight. Risk also depends on how stocks move together.

Use the returned `run_id` in the [CLI walkthrough](../src/cli/README.md). A fresh agent can start with `simtick capabilities` and `simtick --project .simtick status`. Each run saves its plan, inputs, numerical evidence and questions. A follow-up run gets its own folder.

## Choose a generation mode

The [worldwide walkthrough](research/worldwide.md) includes a matched example and the source calculations. Use `simtick economies` to list available economies and aggregates, then `simtick economies WLD` to inspect the world series. Use one code in calibrated or stress mode. Choose the [international example](research/international.md) to combine several economies in one account.

| Example | Assumptions |
| --- | --- |
| `simtick example cap --mode fictional` | The original rally, contraction and recovery |
| `simtick example cap --mode calibrated --economy JPN` | Japan's GDP growth sets two common inputs. Firm data and individual paths remain fictional. |
| `simtick example cap --mode stress --economy JPN --phase 2 --loss-pct 25` | The same calibration plus a 25% sales shortfall relative to the matched unstressed path by the end of phase 2 |
| `simtick example international` | Four fictional companies, three economies and one unhedged USD portfolio with shared country and currency shocks |
| `simtick example regional` | Five economies, a shared European innovation and a EUR account. [Change one input at a time](research/regional.md). |

The commands print plans. Pipe one to `simtick validate -` or `simtick run -`. Omit the economy in stress mode to keep the original fictional trends as the baseline. The [sector example](research/sector-sensitivity.md) requires fictional mode because it prescribes industry growth directly.

## Find and repeat earlier work

Run `simtick history --details` to find an experiment by its question, version and number of market histories. Use the IDs it returns with the [experiment commands](../src/cli/README.md#manage-saved-experiments).

| Command | What happens |
| --- | --- |
| `simtick reproduce ID` | Run the saved plan again with the same seeds. The new ID links back to its source. |
| `simtick compare LEFT RIGHT` | See which inputs, market files and results changed. The difference between effects uses right minus left in the primary measure's units. |
| `simtick attribution --run ID` | Explain net returns by seed, holding, fee and phase. Add `--against SECOND_ID` for the change in effect from the first saved study to the second. See [attribution](research/attribution.md). |
| `simtick archive ID` | Verify a separate copy of the evidence and findings outside the default working folder. The original stays in place. |

## Try a different question

| Command | What it gives you |
| --- | --- |
| `simtick generate --seed 7 --month 7` | Sales, annual carbon cost, earnings, valuation and share price for each fictional firm in July |
| `simtick example carbon` | A plan comparing no charge with a $50 per tonne charge on the same market shocks |
| `simtick example custom` | An editable JSON strategy that scores companies by profit margin |
| `simtick example lag` | A test of what happens when the same signal is a month old at execution |
| `simtick search --example` | A [declared rule search](../src/cli/README.md#compare-candidates-and-check-the-selection) with all discovery results and a fresh holdout |
| `simtick cost-sensitivity` | The 64-seed test of a cap at two fee levels, with results and uncertainty in JSON |
| `simtick schema` | Input types and supported rules for an agent writing a new plan |

Read the [64-history experiment](../docs/lessons/cost-sensitivity.md) to see how to test two interacting assumptions. The [research index](../docs/research/README.md) connects the models, decisions and limits to publications.

## Check an alternative assumption

The [method review](research/method-review.md) gives the procedure and a worked decision. The [macro](research/macro-paths.md), [valuation and climate](research/stress.md) and [execution](research/execution.md) experiments use separate Rust APIs. Their integration tests are runnable examples. The extra inputs stay outside the ordinary CLI plan schema. A saved study can use the attribution command above.

```sh
cargo test --locked --test macro_paths --test stress --test execution --test attribution
cargo build --locked
python3 verification/india_sales.py
python3 verification/selection.py --check
python3 verification/methods.py
```

The [Indian sales comparison](research/india-sales.md) runs offline. The [selection check](research/selection.md) exercises the design without sampling. With an existing search project, use `python3 verification/selection.py --project PATH --audit` to verify retained searches and scan for holdout reuse. Omitting both `--check` and `--audit` starts a new study with a fresh holdout. Specify the budget and stopping rule first.

## Test a company exposure before using it

Run the [ferry example](research/exposure.md) with a fictional driver, then use the same command on [Mexican airport traffic](research/airport-exposure.md).

```sh
cargo build --locked
target/debug/simtick exposure --example | target/debug/simtick exposure -
python3 verification/airport_exposure.py --input OMA | target/debug/simtick exposure -
```

Read `tests` to see which quarters drive the result. Compare `mae_pp.fitted` with `unit`, `previous` and `train_mean`. Smaller values mean less error in percentage points. Check how much `log_elasticity` moves when a training quarter is removed. A large coefficient can still lose to simply repeating recent growth. The command works offline and changes no simulation inputs.

## What the first model assumes

Company identities, shares, margins, emissions and valuation multiples start from explicit inputs. Sales evolve monthly with market, sector and company shocks. A carbon bill reduces earnings after pass-through to customers. Equity value equals earnings times a fixed multiple, subject to a flagged floor. The model cannot simulate bankruptcy or anticipate future policy changes.

Portfolios hold long-only, fractional equity positions in a fixed universe. The initial allocation is free. A scheduled final rebalance can incur fees. The model omits dividends, slippage and market impact. The default signal uses the closing observation at which it trades. A configurable delay tests sensitivity to that assumption.

The included inputs are illustrative. Simulated frequencies describe this model. They do not estimate real-world policy probabilities or predict investment performance.

## Where to change an assumption

| Change | Starting point |
| --- | --- |
| Company exposures or the economic story | [Scenario inputs and units](../scenarios/README.md) |
| Country exposures, shared shocks and USD translation | [Inputs](../src/scenario/international.rs) and [monthly paths](../src/generator/international.rs) |
| Country profiles, calibrated drift and stress | [Generation choices](../src/scenario/generation.rs) |
| Shock process or valuation | [Market generation](../src/generator/README.md) |
| Scoring formulas, selection, caps or trading | [Portfolio decisions](../src/backtest/README.md) |
| Fee rates, weights, portfolio value and returns | [Units](../src/units.rs) |
| Which comparisons are valid | [Experiment validation](../src/experiment.rs) |
| Macroeconomic paths and transmission | [Quarterly paths](../src/macro_paths.rs) |
| Policy timing, distress and operating exposures | [Stress diagnostics](../src/stress.rs) |
| Trading conventions and index membership | [Dated execution](../src/execution.rs) |
| Contributions across saved studies | [Attribution](../src/cli/attribution.rs) |
| Metric definitions and sampling uncertainty | [Analysis](../src/analysis/README.md) |
| CLI, evidence and review prompts | [Agent workflow](../src/cli/README.md) |

Run `cargo test --locked` for the [Rust checks](../tests/README.md). For independent arithmetic, mutation testing and formal proofs, see [verification](../verification/README.md). See [design decisions](../docs/decisions/) and the [build lessons](../docs/lessons/README.md) for the reasoning behind each part.

[Review history](../docs/reviews/) records what was inspected, what the reviewers found, which changes followed and what remains open. Start with [the research audit and fixes](../docs/reviews/2026-12-16/README.md) or [the initial generator and backtester review](../docs/reviews/2026-12-16-engine.md). Use `git log --format=full -- docs/reviews tests` to trace the decisions and evidence.
