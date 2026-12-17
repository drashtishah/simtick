# What does a capped portfolio experiment measure?

A lower concentration score tells us how the money was divided. To learn whether the cap reduced losses, compare both portfolios on the same path and inspect the holdings before the shock. These comparisons use published methods as checks. Simtick simulates fictional portfolios and does not replicate an MSCI index.

## Construction and timing

[The rules](../../src/backtest/rules.rs) use full market value (price times shares), equal weights or a score. A score determines eligibility, rank and relative weight. Changing its formula can change all three. With equal weights and a selection limit, every score ties and stock ID determines membership. Keep the universe fixed for an equal-weight comparison. [DeMiguel, Garlappi and Uppal (2009)](https://academic.oup.com/rfs/article-abstract/22/5/1915/1592901) found no consistent winner over equal weighting among the models and datasets they tested. That makes equal weighting a useful control without implying it wins here.

For positive selected scores `s_i` and cap `c`, targets satisfy `w_i = min(c, λ s_i)` with `Σ w_i = 1`. Feasibility requires at least `1/c` eligible names after selection. Fixing the largest overweight name and recomputing the residual allocation can expose another breach. With scores 70, 25 and 5 and a 40% cap, the first redistribution gives 40%, 50%, 10%. The final weights are 40%, 40%, 20%.

[MSCI Capped Indexes, May 2024, §§2–3](https://www.msci.com/documents/10199/30bb31c3-b3b0-c363-b9b4-c9a312dabc58#page=4) describes proportional redistribution, grouping, free-float adjustments and pro forma indexes generally announced nine business days before the effective date. Simtick caps individual stocks only at scheduled decisions. A holding can exceed its cap through price drift. By default [the engine](../../src/backtest/mod.rs) observes financials and prices and fills at that same close. New positions earn the following month's return. This assumes immediate publication and execution, which could overstate the usefulness of a signal. [MSCI’s discussion of data delays, §VI](https://www.msci.com/downloads/web/msci-com/research-and-insights/blog-post/factors-in-focus-impact-of-inflation-on-style-factors/Index_Performance_in_Changing_Economic_Environment.pdf#page=34) motivated an optional whole-signal lag. Run `simtick example lag` to compare zero and one month. This models a delay at monthly resolution. It does not reproduce reporting calendars or the MSCI review process.

## Turnover and fees

See [the IndexMetrics comparison](indexmetrics.md) for all five measures. A 25 bp charge on both purchases and sales corresponds to `cost_bps` of 50 on Simtick’s one-way turnover. The worked example separates fees paid from annualized performance drag.

For a fully invested portfolio, sales and purchases balance before costs. One-way turnover equals either side, `T = Σ |target_i − drifted_i| / 2`. Both sets of weights use the same close. [MSCI IndexMetrics, June 2020, Turnover](https://www.msci.com/documents/10199/402635a5-fd5d-498e-985a-1bec8ff8d8b1) annualizes the result. Simtick sums it over the interval. Compare equal horizons.

At pre-trade NAV 2, moving from 75/25 to 50/50 gives T = 0.25. At 100 basis points per unit of T the fee is 0.005 and NAV closes at 1.995. The initial endowment is free. A scheduled final reset costs money even if the experiment ends there. There is no liquidation. Report that last fee separately when it could change the ranking.

A quote per dollar bought **and** sold would charge twice as much on those pre-fee changes. Simtick's trades are weight changes, with fees deducted proportionally from assets. [Boyd et al., §2, equation 2.2](https://web.stanford.edu/~boyd/papers/pdf/cvx_portfolio.pdf#page=12) model costs on individual trades, including spread and nonlinear impact. Simtick's flat rate is illustrative. [Novy-Marx and Velikov (2016)](https://doi.org/10.1093/rfs/hhv063) found that looser retention criteria than purchase criteria reduced trading costs in their study. Test that separately from changing the cap.

## Reading the results

- [Analysis](../../src/analysis/mod.rs) reports closing NAV divided by opening NAV minus one. It includes modeled fees and price movements. [MSCI Index Calculation Methodology, February 2026, §2](https://www.msci.com/indexes/documents/methodology/0_MSCI_Index_Calculation_Methodology_20260210.pdf#page=19) includes reinvested distributions in total return. Simtick omits dividends. Compound successive phase returns by multiplying their growth factors. Sum fees in original NAV units. Earlier fees also change subsequent invested capital.
- Maximum drawdown is the largest `1 − NAV / running peak` at monthly closes, following the peak-to-trough convention in [IndexMetrics, Maximum Drawdown](https://www.msci.com/documents/10199/402635a5-fd5d-498e-985a-1bec8ff8d8b1). Intramonth losses can go unseen. Each phase starts a fresh peak. Across closes 1, 0.8 and 0.6, the two one-month drawdowns are 20% and 25% while the full drawdown is 40%.
- Mean HHI averages `Σ w_i²` over the portfolios entering each monthly return. [IndexMetrics, p. 52](https://www.msci.com/documents/10199/402635a5-fd5d-498e-985a-1bec8ff8d8b1#page=52) defines effective count as the reciprocal of HHI at a given time. Invert each observation before averaging counts. Four equal stocks give HHI 0.25 even if they move identically. [Gupta and Katiyar (2026)](https://www.msci.com/research-and-insights/blog-post/managing-benchmark-concentration-a-framework-for-asset-allocators) distinguish weight concentration from risk contributions, which depend on co-movement too.

## Checks and proposed experiments

Run `cargo test --locked --test portfolio --test experiment` from the repository root for the fee example, cascading caps, static concentration and a one-period shock. The first two checks below are included. The third is a proposed sensitivity test.

1. With zero fees, hold B while A doubles and overtakes B in score at month one. B stays flat. Switch fully to A at that close. If A then rises 10%, expect NAV 1, 1, 1.1. Changing month two must leave earlier records unchanged. The test also executes targets one month late with the same initial holdings to measure timing sensitivity.
2. Extend the one-month market portfolio test across multiple decisions. With fixed shares, all names and uncapped market weights, the drifted allocation already matches the next target. Check for zero turnover within rounding error and NAV equal to total market value divided by its initial value.
3. Repeat each paired comparison at zero, 10 and 50 basis points, changing both arms together. Record any reversal and the terminal fee. These are sensitivity settings, with no claim about actual trading costs.
