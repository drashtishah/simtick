# Simtick

Simtick is a Rust backtesting engine for fictional markets. Run `cargo test --locked --test market` to check the [synthetic market generator](src/generator/README.md).

**What happens to a portfolio when the world changes?**

Imagine a new carbon charge. Two companies sell the same product. One runs on coal and the other uses wind power. How much does each pay? Can either raise prices? What would investors have to believe for the shares to fall?

We want to make those assumptions visible, generate many possible market histories, and see how different portfolio rules behave in each one.

## Where things go

| Folder | Purpose |
| --- | --- |
| [scenarios/](scenarios/) | Stories about possible futures and the assumptions behind them |
| [src/scenario/](src/scenario/) | How a story becomes a set of timed changes |
| [src/generator/](src/generator/) | How to generate the companies and their market histories |
| [src/backtest/](src/backtest/) | How a portfolio makes decisions as time passes |
| [src/analysis/](src/analysis/) | How to compare outcomes and explain differences |
| [src/cli/](src/cli/) | How people and AI agents will run and inspect experiments |
| [tests/fixtures/](tests/fixtures/) | Tiny examples with answers we can check by hand |
| [docs/research/](docs/research/) | Papers, methods and unanswered questions |
| [docs/decisions/](docs/decisions/) | Design choices and why we made them |
| [docs/lessons/](docs/lessons/) | Walkthroughs for the build series |

## First question

[Which parts of a synthetic market should we specify, and which should vary by chance?](docs/research/synthetic-markets.md)

When comparing portfolio rules, give each portfolio the same history. When comparing scenarios, keep the portfolio rule fixed and reuse the same background surprises. That way a lucky draw is less likely to be mistaken for the effect of a new policy.
