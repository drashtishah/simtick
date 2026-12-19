# Simtick

Simtick is a backtesting engine built in Rust for AI agents. It helps you and your agent test an investment idea and ask better questions before trying it on historical data.

Change one rule at a time. Run the original strategy and the new one through the same fictional markets. Compare returns after fees and trace the difference back to individual trades.

## Designed for AI agents

- **Plan a test.** `simtick capabilities` lists available commands. `simtick schema` shows which inputs the engine accepts.
- **Catch mistakes.** `simtick validate plan.json` flags a strategy comparison that changes more than one rule. Errors include a hint for fixing the problem.
- **Follow the evidence.** Results come back as JSON with suggested next commands. An agent can inspect a trade, replay a saved run or pick up where another agent left off.
- **Test a proposed driver.** Use [`simtick exposure`](docs/research/exposure.md) to see whether fitting a company’s response beats three simple alternatives on later observations.
- **Explain returns.** `simtick attribution --run ID` shows which positions and fees contributed to a saved result in each phase.

## Run your first experiment

Install [Rust](https://rustup.rs/) and run these commands from the project folder in Bash.

```sh
cargo build --locked --release
./target/release/simtick example cap | ./target/release/simtick run -
```

This example tests whether limiting each stock to 40% spreads the money more evenly across four companies.

## Try a hedge fund research question

The [project library](research/README.md) has ten worked studies. Start with a [60/40 sector benchmark](research/projects/sector-neutral/) to see how two portfolios can match at a reset and diverge later. Other examples include a [synthetic earnings correction](research/projects/report-vintages/) that arrives one second after the cutoff, a value screen that concentrates in one industry or a rebalance that exceeds available volume. Every portfolio is fictional. One uses historical GDP for calibration. The separate airport study compares observed traffic with GDP releases. See [how to turn a question into a regression test](research/README.md#add-a-research-question).

```sh
cargo build --locked --release --bin simtick --example capacity --example vintages
python3 research/library.py run all --out .simtick/desk-01
python3 research/library.py verify .simtick/desk-01
```

Open `.simtick/desk-01/report.md`. Use another output directory for a new run. The [feature list](research/features.md) records where these exercises need more realistic data or portfolio rules.

## Choose how to generate a market

Keep the fictional default or choose one of [199 economy profiles and 48 aggregates](docs/research/worldwide.md), including the world. The calibrated mode uses annual GDP growth for the common sales trend and shared shock scale. The stock paths stay synthetic.

```sh
./target/release/simtick economies
./target/release/simtick economies USA
./target/release/simtick example cap --mode calibrated --economy USA | ./target/release/simtick run -
./target/release/simtick example cap --mode stress --economy USA --phase 2 --loss-pct 25 | ./target/release/simtick run -
```

For a [multi-country portfolio](docs/research/international.md), try four fictional companies with US, German and Japanese demand. Inspect local prices, currency moves and the combined USD result. The FX paths, correlations and sales exposures are hypothetical.

```sh
./target/release/simtick example international | ./target/release/simtick run -
```

Use [regional shocks and other account currencies](docs/research/regional.md) to give related markets a common shock and see the result in EUR or another declared currency. Use the [partial-fill research account](docs/research/execution.md#what-if-only-part-of-the-order-fits) to test volume constraints in Rust.

```sh
./target/release/simtick example regional | ./target/release/simtick run -
```

[Getting started](docs/guide.md) · [Agent workflow](src/cli/README.md) · [Model assumptions](docs/research/README.md)

Before changing an economic or statistical rule, follow the [method review](docs/research/method-review.md). See [current priorities and results](docs/roadmap.md) for the experiments and their limits.

[Why am I building Simtick?](https://youtu.be/xSt7gUmi-CI) · [YouTube playlist](https://www.youtube.com/playlist?list=PLNFjZcL79bDY)
