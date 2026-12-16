# Does trading cost change the effect of a 40% stock cap?

Suppose a portfolio worth 100 shifts 10% of its value from one stock to another. At 25 basis points per unit of one-way turnover, the trade costs `100 × 0.10 × 0.0025 = 0.025`. If a cap forces the portfolio to trade more often, we expect the cap to look less attractive after costs.

## Try one history

Take the four fictional companies in `simtick example cap` through six months of rally, two of selloff and four of recovery. Each month, compare a portfolio weighted by market capitalization with one that limits each stock to 40% at the rebalance. Run both rules twice on the same prices. Here are the full-year net returns for seed 1.

| Cost per unit of turnover | Uncapped | Capped | Capped minus uncapped, percentage points |
| --- | ---: | ---: | ---: |
| 0 basis points | −0.37052460% | 0.50577684% | +0.87630144 |
| 25 basis points | −0.37052460% | 0.48964233% | +0.86016693 |

Subtract the first cap effect from the second. Using the displayed figures, `0.86016693 − 0.87630144 = −0.01613451` percentage points. The cap helped in this history, and the fee reduced that gain by about 1.61 basis points of return.

Why did the uncapped return stay the same? With fixed shares outstanding, changing prices move the portfolio weights along with the companies' market values. Maintaining those weights requires virtually no trading. Restoring a cap can require selling a stock that has just risen.

## Repeat on 64 histories

Use all seeds from 1 through 64. Each contributes one full-year change in the cap effect. Keep the differences within each seed together when calculating uncertainty. The two cap effects share the same shocks.

| Result in percentage points | Mean | Sample standard deviation | Standard error of mean |
| --- | ---: | ---: | ---: |
| Cap effect at 0 basis points | −0.220870 | 1.496595 | 0.187074 |
| Cap effect at 25 basis points | −0.237008 | 1.497478 | 0.187185 |
| Change in cap effect | −0.016138 | 0.004109 | 0.000514 |

The average change was about **−1.61 basis points of return**. Its estimated standard error was `0.004109 / √64 ≈ 0.000514` percentage points, assuming independent histories. The extra cost had a fairly consistent effect even though the benefit of the cap varied widely. At zero cost the mean cap effect was only about 1.2 standard errors below zero. This batch leaves substantial uncertainty about whether the cap itself hurts average returns.

These estimates apply to one fictional market and two illustrative fees. The [trading assumptions](../../src/backtest/README.md) include free initial holdings, same-close execution and a paid final rebalance if trades occur. A small standard error cannot validate those assumptions. See the [research note and its sources](../research/controlled-experiments.md) for paired sampling, Monte Carlo uncertainty and interactions.

## Reproduce the calculation

From the project root, run the [Rust command](../../src/cli/sensitivity.rs).

```sh
cargo run --locked -- cost-sensitivity
```

This creates two stored experiments. Each reports a run ID and the distribution of the cap effect. The command verifies both runs and matches every seed's market hash before calculating the change within that seed. Read `change_in_effect.mean` as a fraction. Multiply by 100 to reproduce the percentage points in the table.

To try a different fee, pass the first run ID as `--run ID` and set `--cost-bps 50`. That holds the first experiment fixed and writes one new run. This command also works with other saved rule comparisons where cost is constant within each pair. It retains the original primary measure. For example, a study of weight concentration may show no cost sensitivity because fees are deducted proportionally.

The [independent Python check](../../verification/cost_sensitivity.py) verifies the Rust figures separately.

## Change the control

Why did every fee interaction in the original experiment have the same sign? With fixed shares, immediate market weights already equal drifted holdings. The uncapped control has essentially zero turnover. A nonnegative fee can only reduce the capped portfolio’s ending wealth relative to that control, up to rounding. This tells us little about a comparison where both strategies trade.

Repeat the 64 histories with `signal_lag_months` set to 1 in both arms. Both now trade. The change in the cap effect was positive in 33 histories and negative in 31. The mean was +0.058 basis points with Monte Carlo standard error 0.048 basis points. These histories are exploratory. See the [paired calculation and commands](../reviews/2026-12-16/experiments.md).
