# Simtick

**How does a portfolio strategy hold up when market conditions change?**

Simtick is a Rust tool for testing portfolio strategies and exploring economic scenarios with synthetic stock market data. Use it to refine an idea before you backtest it on historical data.

## Two ways to run an experiment

**Test a strategy.** Imagine a portfolio of four stocks. One company accounts for 57% of its value. What happens if you limit each stock to 40% at each monthly rebalance? Simtick runs both portfolios through the same rally, selloff and recovery.

**Explore a scenario.** Suppose sales fall in July and companies start paying $50 per tonne of carbon emissions. How much of the portfolio’s loss comes from the new charge? Keep the strategy and sales shocks the same, then run the year with and without the charge.

<a name="run-your-first-experiment"></a>

## Try the 40% cap

Install [Rust with rustup](https://rustup.rs/). From the project folder, run these commands in a terminal with Bash.

```sh
cargo build --locked --release
./target/release/simtick example cap | ./target/release/simtick run -
```

The example generates three possible years for the same four fictional companies. **The cap reduced concentration in all three years, but improved returns after fees in only one.**

Look for `variant_minus_control.mean` in the output. It’s about `-0.105`. That’s the average change in a concentration score called HHI. A negative value means the portfolio was less concentrated. It says nothing by itself about returns.

Simtick saves each run locally in `.simtick/`. [Inspect a month’s trades](src/cli/README.md), [change the scenario](scenarios/README.md) or [try higher trading fees](docs/lessons/cost-sensitivity.md).

## What the results mean

Simtick generates fictional companies and prices. It models trading fees and skips dividends and market impact. Results depend on those [assumptions](docs/research/README.md). Testing on historical data is a separate step.

[Setup and commands](docs/guide.md) · [Rust code map](docs/guide.md#where-to-change-an-assumption)
