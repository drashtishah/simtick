# Backtesting

## Check one trade by hand

Suppose two fictional stocks start at 1 each. The first rises to 2, then 3. The second stays at 1. Start with half the portfolio in each, reset every two months and charge an illustrative 100 basis points (1%) on one-way turnover.

| Month | Value before trading | First stock's share before trading | Action | Closing value |
| --- | ---: | ---: | --- | ---: |
| 0 | 1 | — | Receive an equal portfolio | 1 |
| 1 | 1.5 | 2/3 | Hold | 1.5 |
| 2 | 2 | 3/4 | Return to half in each | 1.995 |

At month two, sell 25 percentage points of the first and buy 25 points of the second. One-way turnover is half the sum of the absolute changes, or 0.25. Deduct 2 × 0.25 × 0.01 = 0.005 from the portfolio. Split the remaining 1.995 equally.

Run `cargo test --test portfolio drift_then_rebalance_at_the_last_close` to reproduce the calculation. That test also sets a 60% cap. Between decisions the first holding can drift above it.

## Write a rule

The empty strategy `{}` defaults to market capitalization weights, monthly decisions, no cap, all stocks and an illustrative 10 basis points per unit of turnover. Use `"weighting": "equal"` for equal weights. This example ranks stocks by annual earnings divided by market capitalization, keeps up to five and resets every three months.

```json
{
  "weighting": {"score": {"div": ["earnings", "market_cap"]}},
  "top_k": 5,
  "cap": 0.4,
  "rebalance_months": 3,
  "cost_bps": 10
}
```

- Use current `price`, `shares`, `market_cap` (price × shares), `earnings`, `revenue`, `carbon_cost`, or a number such as `{"constant": 2}`. Financial flows are annualized. Match the units yourself.
- Nest two operands under `add`, `sub`, `mul`, `div`, `min` or `max`. For example, `{"min":[{"constant":1},{"max":["earnings",{"constant":0}]}]}` gives weight score 1 for earnings of at least one unit. Expressions allow 16 levels and 255 nodes. Division by zero or a nonfinite result stops the run.
- Exclude nonpositive scores. Keep the largest positive scores up to the requested count, breaking ties by ascending stock ID. Weight by score. When the largest allocation exceeds the cap, fix it at the cap and divide the remainder proportionally among the rest. Repeat until every weight fits. A 40% cap needs at least three eligible stocks at each decision. If full investment becomes impossible the run fails.

### When two scores differ in the last digit

Since 0.2.1, scan descending positive scores in groups. The highest remaining score starts a group. Include following scores within `8 × f64::EPSILON` of that leader in relative terms. Never extend the group by comparing adjacent pairs. If a group straddles the last available slot, give its slots to the lowest IDs. Keep the raw scores for evidence and proportional allocation. This is an explicit ranking convention. It can merge genuine differences of about 1.8 parts in a quadrillion. It cannot restore precision already lost inside a formula. Subnormal intermediate scores and nonzero products or ratios that underflow to zero fail the run.

For example, two companies trading at 12 times earnings both yield 1/12. At seed 7 their calculated yields can differ at the last digit. The one-slot rule now keeps Forge over Kiln. Reproduce with `cargo test --test portfolio identical_earnings_yields`.

## Read the records

[The engine](mod.rs) checks the history for consecutive months from zero and stable stock IDs in the same order. [The rule evaluator](rules.rs) sees only a stock from the signal month. Join a record to its original market frame by month and stock ID to recover the inputs.

- Month zero starts fully invested at NAV 1, free of cost and turnover. There are no previous weights or trades.
- Each subsequent close multiplies each previous weight by its price relative (current price divided by previous price). The sum multiplies the previous NAV to give `pre_nav`. Dividing each product by the sum gives `pre_weights`.
- At multiples of the interval, including a scheduled final close, apply the targets from the signal month at the current price. By default the signal and trade share a close. This assumes immediate availability of the frame's financials. New weights earn returns starting in the following month. The final reset may incur costs even when no further return is observed.
- `trades` records signed target minus pre-trade weights. `cost` is pre-trade NAV × one-way turnover × cost in basis points / 10,000. Deduct it proportionally so closing weights still match the targets. A scheduled decision counts as `rebalanced` even if turnover is zero. On other dates scores, reasons, targets and trades are empty and the portfolio keeps its drifted weights.
- Holdings are fractional and long only. Returns use prices alone. There are no dividends, cash flows, taxes, slippage or liquidation at the end. Floating-point rounding can leave negligible turnover even when weights should match exactly.

## Delay a signal

Set `signal_lag_months` to 1 for a monthly delay. Both accounts start endowed using month 0. At a scheduled close `t > 0`, use prices and financials as observed at `t − lag` to compute target weights. Fill those weights at month t prices. Hold if the observation would predate month 0. A lag of 1 therefore allows a month 1 reset to the original weights. Each record labels the observation as `signal_month`, or null on holds. Inspect a delayed reset to see its `lagged_signal` next to the fill frame.

This is a fixed delay of the entire signal. A release calendar with mixed reporting delays and revised financials would need separate availability dates. A lagged market-cap strategy can trade even with fixed shares because it reverts to older targets. The [portfolio research note](../../docs/research/portfolio-methods.md) explains the timing test.

## Match fixed sector weights

```json
{
  "weighting": {
    "sector": {
      "budgets": {"metals": 0.6, "health": 0.4},
      "score": {"div": ["earnings", "market_cap"]},
      "top_per_sector": 1
    }
  },
  "rebalance_months": 2,
  "cost_bps": 10
}
```

Use one positive target for every sector. Targets must total one within 1e−12. The engine normalizes accepted rounding differences. It corrects any final summation residual on the largest holding so repeating a reset at flat prices cannot compound a rounding gain. Stock classifications must remain fixed. The rule uses the same score, tie policy and signal calendar as an unrestricted account. It ranks eligible stocks inside each sector and weights them proportionally within its budget. Omit `top_per_sector` for all positive scores. The limit is a maximum. Zero eligible names in a required sector stops the run. Leave global `top_k` and `cap` unset.

The ordinary account marks all holdings before trading and computes turnover and fees once across the book. The first allocation is free. The [worked example](../../research/projects/sector-neutral/) distinguishes deviation from a fixed target from the difference between two live portfolios. One example of the distinction is a 20% decline in metals that moves both portfolios to 54.55% metals. Active weight is zero while each is 5.45 percentage points below target.
