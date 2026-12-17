# Simtick

**How does a portfolio strategy hold up when market conditions change?**

Simtick is a Rust backtesting engine for people and AI agents. Compare strategies in the same fictional markets and trace differences in returns back to individual trades.

[Watch “Why am I building Simtick?”](https://youtu.be/xSt7gUmi-CI) · [How to build a backtesting engine (playlist)](https://www.youtube.com/playlist?list=PLNFjZcL79bDY)

## Designed for AI agents

In the video, a portfolio with a 40% limit on each stock beat an uncapped portfolio after fees in 53% of 5,000 simulations. The agent asked a better question. **How big were the wins and losses?**

The agent wrote code to check the saved results. For every $100 invested, the capped portfolio averaged $1.41 more when it won and $1.58 less when it lost. Overall, it averaged about two cents more, too little to draw a firm conclusion.

Agents can [validate plans](src/cli/README.md), read results in JSON and follow suggested commands to inspect trades or replay a run. You can check their work and decide what to test next.

## Why simulate first?

Try enough rules on the same historical data and [a winner can emerge by chance](https://doi.org/10.1111/0022-1082.00163). [Simulate different markets](https://arxiv.org/pdf/2007.04838#page=40) to challenge an idea before testing it on historical data you’ve kept aside.

## Two ways to run an experiment

**Test a strategy.** One stock makes up 57% of a four-stock portfolio. Compare a monthly 40% cap with an uncapped control using identical prices and fee rates.

**Explore a scenario.** When sales fall in July, what does a $50 charge per tonne of carbon emissions cost the portfolio? Run the same strategy with and without the charge, holding sales fixed.

<a name="run-your-first-experiment"></a>

## Try the 40% cap

Install [Rust with rustup](https://rustup.rs/). Run in Bash from the project folder.

```sh
cargo build --locked --release
./target/release/simtick example cap | ./target/release/simtick run -
```

This example simulates three versions of one year. Compared with the video, it adds a carbon charge and assumes slower sales growth during recovery. **The cap reduced concentration in all three years and improved returns after fees in only one.**

`variant_minus_control.mean` (about `-0.105`) measures the average change in concentration (HHI). Returns are separate.

Simtick saves runs in `.simtick/`. [Inspect trades](src/cli/README.md) · [Change the scenario](scenarios/README.md) · [Try higher fees](docs/lessons/cost-sensitivity.md)

## What the results mean

Simtick models [trading fees](docs/research/controlled-experiments.md#monthly-or-quarterly) and skips dividends and market impact. Results depend on these [assumptions](docs/research/README.md).

[Setup and commands](docs/guide.md) · [Rust code map](docs/guide.md#where-to-change-an-assumption)
