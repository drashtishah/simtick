# Are big moves frequent, and do they come together?

[Cont (2001), §2, items 2, 6 and 8, p. 224](https://finance.martinsewell.com/stylized-facts/volatility/Cont2001.pdf#page=2) distinguishes extremes, clustering and persistence in the magnitude of returns. We ask which features the generator can create by construction. The paper supplies the questions. The monthly clock, horizon, cutoff, standard deviations and schedules below are local choices. There is no fitted market series.

## Repeat the check

Run `cargo build --locked` and `python3 verification/market_diagnostics.py`. The [script](../../verification/market_diagnostics.py) calls [generate](../../src/generator/mod.rs) for the four example firms over 1,200 months with zero sales trend and carbon price. Prices reflect the opening valuation floor. With constant margins and multiples, log sales changes are the exact unfloored log price changes. In this comparison no portfolio trades.

For each seed 801–812, compare a constant monthly log shock scale of √0.0052 with two schedules using 2% and 10% company scales equally often. The first shuffles individual months. The second shuffles three-month blocks. Both use a shared schedule across firms and independent company shocks. The script checks the recovered standard normal innovations across all three paths. The mean input log variance is 0.0052 in each. The arithmetic mean simple return can differ. The [separate paired calibration](../../verification/calibration.md) matches simple return variance and adjusts growth.

## Results for these seeds

Count months with absolute log price change above 3√0.0052, about 0.21633. Compute Pearson correlations of absolute log changes within a single firm over time, trimming the two series at the chosen lag. Average the resulting statistics over four firms and 12 seeds. Treat the seed as the replication unit. Reusing innovations couples the comparisons.

| Schedule | Price exceedances | Price lag 1 | Price lag 3 | Price lag 12 | Unfloored lag 1 | Mean months at floor | Mean exits |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Steady | 0.269% | 0.027 | 0.030 | 0.028 | −0.004 | 35.44 | 0.35 |
| Monthly shuffle | 1.535% | 0.010 | 0.004 | 0.012 | −0.004 | 28.29 | 0.29 |
| Quarterly shuffle | 1.554% | 0.235 | 0.004 | 0.008 | 0.231 | 13.08 | 0.81 |

An independent check for the unfloored case uses `erfc(cutoff / (σ × √2))` for a centred normal. With one steady scale the predicted exceedance rate is 0.2700%. Averaging the two other scales gives 1.5258% in both schedules. Observed unfloored rates were 0.2795%, 1.5764% and 1.5764%.

Changing scale can increase the number of extremes without making them persistent. In the quarterly example, nearby months share a scale and lag-one dependence rises. By month three it is close to zero. These finite normal mixtures and short blocks provide no evidence for a power law or long memory. A floor spell creates consecutive zero returns. An exit counts a transition out of a binding floor, with no bankruptcy event. Under steady noise some apparent persistence disappears when we use sales. The long horizon deliberately stresses that boundary. These averages over 12 histories cannot rank real-world model quality.

## Check which shocks travel together

A separate experiment keeps monthly log shock variance at 0.0025. With only 5% company noise, the observed mean correlations for Kiln with Forge and Kiln with Loom are 0.0004 and 0.0023. With 3% market, 4% sector and no company noise, the same-sector correlation is 1 and the cross-sector correlation is 0.3638. The targets are 1 and 0.03² / 0.0025 = 0.36. These correlations use scaled shocks directly. Price correlations can differ due to the floor and charges.

The next comparison should hold innovations and sales fixed and change the treatment of a distressed firm. Define the exit date, recovery amount and reinvestment convention before discussing performance.
