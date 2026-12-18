# Does a benchmark have to trade?

Two firms each have one share. Prices move from (1, 1) to (3, 1) and back. **Holding the original shares ends at 1 NAV. Resetting to equal weights at the middle close ends at 4/3.** Both start with half a share of each firm. At the middle close the account has 2 units. Selling 0.5 units of the winner and buying the same value of its partner leaves 1/3 and 1 shares. Delaying the reset to the end loses the entire benefit. The path was chosen to reward selling before a reversal. It supplies no estimate of average performance.

Run the [deterministic cases](../../tests/execution.rs) from the repository root with `cargo test --locked --test execution`. No seeds or external data are involved. [execution::run](../../src/execution.rs) takes a Simtick Market and a separate research Plan. The tests use hand-set closes to isolate each change. Compare ending NAV minus one on identical paths, including any initial charge. The default endows the full market and holds. The first test checks this control against the regular backtester with fixed outstanding shares. The research options leave CLI plans and saved studies unchanged.

## Which information was available?

The opening uses month zero. At later review closes, subtract the whole-signal lag or skip the review if history is too short. The prior holdings earn the current move before orders fill. Zero lag assumes the close can be observed and traded immediately. Explicit review months allow irregular calendars. Holdings drift between reviews.

- **Reports.** [MSCI, April 2014, §VI, p. 34](https://www.msci.com/downloads/web/msci-com/research-and-insights/blog-post/factors-in-focus-impact-of-inflation-on-style-factors/Index_Performance_in_Changing_Economic_Environment.pdf#page=34) discusses release delays in economic indicators. We apply that timing concern to annualized firm sales. For each member, `targets` uses its newest observation published by the signal close. An absent release stays unavailable. A missing initial report or publication before observation fails. Revisions are outside the model. Starting from sales (1, 1), month-one sales of (9, 3) become public at closes (2, 1). The first weight at close 1 is 1/4, rising to 3/4 at close 2. A one-month lag moves those decisions to closes 2 and 3. Changing 9 to 27 and the last price cannot change any earlier lagged row through close 2.
- **Membership.** Each dated basket replaces its predecessor. Use the latest basket effective by the fill and announced by the signal. All names remain priced, including nonmembers. In the test S1 replaces S0 at close 2, then doubles. With one month of lag, announcing at 1 catches the doubling and ending NAV is 2. Announcing at 2 delays the purchase and NAV stays at 1. [MSCI Capped Indexes, May 2024, §3.1, p. 5](https://www.msci.com/documents/10199/30bb31c3-b3b0-c363-b9b4-c9a312dabc58#page=5) generally schedules reviews on the last business day of February, May, August and November with nine business days of notice. Our dates are fictional monthly offsets. There is no business-day calendar.

## What gets capped?

[MSCI §§1–2, pp. 3–4](https://www.msci.com/documents/10199/30bb31c3-b3b0-c363-b9b4-c9a312dabc58#page=4) describe grouping parent constituents, capping totals and redistributing proportionally. In `targets`, each group enters the existing [cap allocator](../../src/backtest/rules.rs) as one aggregate. Scores within a group determine the split. The free-float score is price × shares outstanding × tradable fraction.

[Appendix II, p. 11](https://www.msci.com/documents/10199/30bb31c3-b3b0-c363-b9b4-c9a312dabc58#page=11) records a **historical** 24% constituent ceiling for the MSCI Israel Capped Index, whose parent is the MSCI Israel IMI. It changed to the 25/50 methodology effective January 28, 2016. Applying just the older ceiling to five fictional fully tradable firms worth 60, 10, 10, 10 and 10 gives 24% and four times 19%.

For a separate group experiment exclude the fifth firm, give S0 a float of 0.5 and group S0 and S1 together. Leave S2 and S3 separate at full float.

| Rule | S0 | S1 | S2 | S3 |
| --- | ---: | ---: | ---: | ---: |
| Full market | 2/3 | 1/9 | 1/9 | 1/9 |
| Equal | 25% | 25% | 25% | 25% |
| Float | 50% | 1/6 | 1/6 | 1/6 |
| Float, illustrative 40% group cap | 30% | 10% | 30% | 30% |

The first group's 30 and 10 split the 40% budget three to one. A 24% ceiling on three groups can invest at most 72%, so the probe rejects it. We use no proprietary membership, historical inclusion factors, buffers, exceptional maintenance or 25/50 optimization. These are arithmetic checks only.

## What costs money?

[Boyd et al., §2.3, equation 2.2](https://web.stanford.edu/~boyd/papers/pdf/cvx_portfolio.pdf#page=12) motivates half-spread and square-root participation costs. [§4.5, p. 37](https://web.stanford.edu/~boyd/papers/pdf/cvx_portfolio.pdf#page=40) bounds orders relative to volume. In `charge`, order magnitude x and assumed volume V per stock per window both use opening NAV units. Rates are basis points per side except for the quoted **full** spread. Divide by 10,000 to convert to fractions.

| Isolated change on the two 0.5 orders above | Cost in NAV units |
| --- | ---: |
| Full spread 20 bp, half paid on each side | 0.001 |
| Additional adverse slippage 5 bp on both sides | 0.0005 |
| Impact 20 bp at full volume, V = 2 each, scaled by √(x/V) = 0.5 | 0.001 |

Together they leave 1.9975. The volume limit admits 25% participation and rejects even a slightly lower ceiling. Volume is fixed in advance. Excess demand fails the run without partial fills. Impact uses one assumed coefficient combining volatility and price response. Slippage is a separate symmetric penalty. Avoid counting spread or impact again in that input. Costs reduce all post-trade assets proportionally using pre-cost orders. This approximation omits any extra trades to fund charges.

To check the limit, move prices from (1, 1) to (1, 4). The holdings are worth 0.5 and 2. Equal targets of 1.25 require orders of +0.75 and −0.75. Each uses exactly 25% of volume 3. Subtracting rounded weights first gives (0.5 − 0.8) × 2.5 = −0.7500000000000001 in binary floating point. This would incorrectly reject the sale. The engine subtracts marked holdings directly from target values.

Now move (3, 3) to (2, 5). The marked amounts are 1/3 and 5/6. Each target is 7/12. Rounding separately makes the purchase 0.25000000000000006 on volume 1. We retain division and multiplication remainders and the rounding residual of total NAV until subtraction. Both orders now have magnitude 0.25. The tests reject the next lower limit and the next higher sale price. Equal target and holding values at the account’s reported precision create no order, including three unchanged one-third weights. The account still uses floating-point prices, weights and balances across closes. These checks give no guarantee of exact rational arithmetic for arbitrary histories.

End the original path at (3, 1) with only the 20 bp spread. Holding leaves 2. A scheduled reset leaves 1.999. Selling everything instead leaves 1.998 in cash. Charging the initial purchases too gives 2 × 0.999² = 1.996002. Costs exhausting the account fail.

## What if a quote halves?

[Investor.gov's two-for-one example](https://www.investor.gov/introduction-investing/investing-basics/glossary/stock-split) preserves value. [MSCI Index Calculation, February 2026, §2, p. 19](https://www.msci.com/indexes/documents/methodology/0_MSCI_Index_Calculation_Methodology_20260210.pdf#page=19) reinvests cash distributions on the ex-date. In `drift`, each old share earns (split factor × new price + cash per old share) / previous price as a growth factor. We reinvest gross cash in the same stock at that close, with no taxes or fees. Use raw ex-prices and actual post-event share counts. The caller must avoid double-counting adjusted data.

A quote of 10 falls to 5 on a two-for-one split, then 4 with a dividend of 1 per share, then rises to 8. The price-only calculation gives 0.8 NAV. Accounting for the split gives 1.6. Reinvesting the dividend too gives 2. A nonfinite split is rejected.
