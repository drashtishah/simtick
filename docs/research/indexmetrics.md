# How do Simtick’s formulas compare with MSCI IndexMetrics?

We checked all five [Simtick measures](../../src/analysis/mod.rs) against the June 2020 [MSCI IndexMetrics paper](https://www.msci.com/documents/10199/402635a5-fd5d-498e-985a-1bec8ff8d8b1). **A fee of 25 basis points on each purchase and sale corresponds to `cost_bps: 50` in Simtick.** One basis point (bp) is 0.01%. The conversion applies when both sides cost the same and the portfolio stays fully invested.

## Compare the definitions

| Simtick output | What Simtick measures | How to compare with IndexMetrics |
| --- | --- | --- |
| `turnover` | Sum of one-way turnover over the period. At each rebalance, add up the absolute changes in weights and divide by two. | [Page 44](https://www.msci.com/documents/10199/402635a5-fd5d-498e-985a-1bec8ff8d8b1#page=44) uses the same calculation at common prices. MSCI annualizes the average per review. For quarterly reviews multiply the average by four. |
| `fees` | Sum of amounts deducted from portfolio value. Each amount equals pre-trade value × one-way turnover × `cost_bps / 10,000`. | [Page 55](https://www.msci.com/documents/10199/402635a5-fd5d-498e-985a-1bec8ff8d8b1#page=55) estimates annual performance drag in bp as twice annual one-way turnover times the cost per side in bp. |
| `net_return` | Closing portfolio value divided by opening value, minus one. Includes modeled fees and excludes dividends. | [Page 11](https://www.msci.com/documents/10199/402635a5-fd5d-498e-985a-1bec8ff8d8b1#page=11) and [page 42](https://www.msci.com/documents/10199/402635a5-fd5d-498e-985a-1bec8ff8d8b1#page=42) use index levels and annualize periods longer than a year. Match dividend treatment, costs and dates before comparing. |
| `max_drawdown` | Largest decline from a previous peak, expressed as a positive loss. Uses monthly closing values after fees. Each phase starts a fresh peak. | Same magnitude on identical observations under the [page 51 formula](https://www.msci.com/documents/10199/402635a5-fd5d-498e-985a-1bec8ff8d8b1#page=51). The [page 30 table](https://www.msci.com/documents/10199/402635a5-fd5d-498e-985a-1bec8ff8d8b1#page=30) displays losses with a minus sign. Intramonth declines can escape a monthly calculation. |
| `mean_hhi` | At the start of each holding month, square each stock weight and add the squares. Average those scores. | [Page 52](https://www.msci.com/documents/10199/402635a5-fd5d-498e-985a-1bec8ff8d8b1#page=52) uses the reciprocal of each score for the effective number of stocks. For the [monthly average](https://www.msci.com/documents/10199/402635a5-fd5d-498e-985a-1bec8ff8d8b1#page=33), invert each observation first. Align observation dates. |

## Follow two quarterly reviews

Start with a portfolio worth 1, split equally between two stocks priced at 20 each. Each holding is 0.025 shares. The first price triples to 60 and the second stays at 20 in month one. Both stay there in month two. The portfolio is worth 2.

At the month-three review, prices move to 15 and 45. The portfolio is worth 1.5 and the weights have flipped from 75/25 to 25/75. To restore equal weights, sell 0.375 worth of the second stock and buy 0.375 worth of the first before costs. In month four both prices fall 20% to 12 and 36. Prices then stay flat. The month-six review needs no trades.

| Question | Calculation | Result |
| --- | --- | ---: |
| How much moved in six months? | 25% + 0% | 25% |
| How much on an annualized basis? | (25% + 0%) ÷ 2 reviews × 4 reviews per year | 50% |
| What is the estimated annual drag at 25 bp per side? | 2 × 0.50 × 25 bp | 25 bp |
| How much did the trade cost? | (0.375 sold + 0.375 bought) × 0.0025 | 0.001875 |
| What did the investor earn? | (1.5 − 0.001875) × 0.8 ÷ 1 − 1 | 19.85% |
| How far did the portfolio fall from its peak? | 1 − 1.1985 ÷ 2 | 40.075% |

The fee-free portfolio earned 20%. The difference came to −0.15 percentage points because the later fall also reduced the value of the money saved on fees. The amount paid, the return difference and the annual cost estimate answer three different questions.

For the turnover average, count completed reviews, including zero trades. Exclude initial funding. With no reviews there is no observed review average. The short description in [Exhibit 22](https://www.msci.com/documents/10199/402635a5-fd5d-498e-985a-1bec8ff8d8b1#page=37) omits the factor of two. Exhibit 23 and the appendix agree. At 30.6% annual one-way turnover and 25 bp per side, `2 × 0.306 × 25` gives the published 15.3 bp.

Four months opened at equal weights (HHI 0.5) and two opened at 75/25 (HHI 0.625). Mean HHI is 13/24. The average effective count is `(4 × 2 + 2 × 1.6) / 6 ≈ 1.867`. Inverting mean HHI gives about 1.846 and loses the monthly variation needed for this calculation.

Run the [six-month test](../../tests/portfolio.rs) to check Simtick’s five outputs and the fee-free comparison. The annualized figures and effective count above are hand calculations.

```sh
cargo test --locked --test portfolio quarterly_reviews_keep_period_totals_separate_from_annual_rates
```

## What about longer periods and risk?

Over 731 calendar days, growth from 100 to 121 gives a cumulative return of 21%. MSCI’s annualized calculation gives `1.21^(365.25 / 731) − 1 ≈ 9.993%`. Simtick has month numbers without calendar dates. To compare with [active return on page 43](https://www.msci.com/documents/10199/402635a5-fd5d-498e-985a-1bec8ff8d8b1#page=43), annualize each series where required before subtracting the benchmark. Simtick subtracts the control’s period result from the variant’s.

Two portfolios can both lose 20% from peak at different times. The difference between their maximum drawdowns is zero even if one temporarily trails the other. That difference cannot measure the worst decline relative to a benchmark. Likewise, [spread across simulated histories](controlled-experiments.md) and the uncertainty of the estimated mean answer different questions from time-series volatility and tracking error.

This comparison covers the public definitions. It uses fictional prices and does not reproduce MSCI’s indexes, data or software.
