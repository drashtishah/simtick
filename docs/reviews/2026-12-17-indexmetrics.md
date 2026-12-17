# IndexMetrics and the case for simulation · 17 December 2026

We started from [ee3c02e](https://github.com/drashtishah/simtick/tree/ee3c02e3def2c4232fc1a238bf4e5f90964a75e8). The [test and worked comparison](https://github.com/drashtishah/simtick/commit/08ee1c3be97da94b622a4456136bbba99ef72a10) and the [README experiment](https://github.com/drashtishah/simtick/commit/8019dd1f7b6ed737c218f612ef03ed8cecb0cc2b) leave the engine, file formats and existing examples unchanged.

## Did the five formulas agree?

Independent GPT-6.3 Astra reviewers checked the June 2020 [MSCI IndexMetrics appendix](https://www.msci.com/documents/10199/402635a5-fd5d-498e-985a-1bec8ff8d8b1#page=42) against the portfolio account, units and analysis code. They split the review between returns and drawdowns, and turnover, costs and concentration. We checked the source pages and examples separately. The [formula comparison](../research/indexmetrics.md) records the equations, reporting differences, assumptions and exact test command. We used the public paper. We had no proprietary software output or constituent histories to compare.

- The turnover calculation at one review and drawdown magnitude on the same prices and dates agree. Annualization, observation times, the printed drawdown sign, dividends and fees must be aligned for a comparison.
- The cost description in Exhibit 22 leaves out a factor of two. The example in Exhibit 23 and the explicit formula on page 55 resolve the discrepancy. Simtick quotes a rate per unit of one-way turnover. We kept that convention and documented how to translate a quote per side.
- Averaging monthly effective counts requires each month’s weights. A single mean concentration score loses information. We found no reason to change how the engine calculates that score.

## What could the tests miss?

Google Neon read the first proposed quarterly test, the portfolio suite and the three source files for accounting, analysis and units. It independently reproduced the first results, then pointed out that flat prices at the first review could hide a timing error. The fee in portfolio units also happened to have the same numerical value as the annual drag fraction. A separate Astra review identified a tiny rounding residual at the second review.

We changed the prices, reversed the stock ranking at the first review and asserted the signed purchase. The second review now has exactly zero turnover. A fresh calculation with rational share counts and fees on both sides gave a fee of 0.001875, final value of 1.1985, maximum drawdown of 40.075% and mean HHI of 13/24. The reviewer rechecked the revised example. In a disposable copy, replacing 50 bp with 25 bp failed the fee assertion at 0.0009375. The committed test uses 50 bp.

The six-month example has only one review with trades. We also checked the [monthly and quarterly comparison](../research/controlled-experiments.md#monthly-or-quarterly) with multiple trades. Using only the saved price histories, [the independent Python model](../../verification/oracle.py) reproduced all 12 months and the opening allocations for both rules on seeds 7, 19 and 42. We compared portfolio values, turnover and fees at each date and all five full-year measures within 1e−12.

## Which claims belong in the README?

Two independent reviewers examined the research and the strongest counterargument. Historical prices already support comparisons between rules. Simulation also lets us vary market conditions while keeping the strategy fixed. The [two papers and their limits](../research/controlled-experiments.md#why-leave-historical-data-aside) support testing sensitivity and guarding against selection by chance. Neither validates this market model.

We executed both published examples in a temporary checkout. A separate reviewer recalculated the rebalancing table and checked the month-two holdings on seed 19. We clarified rounding and checked the live GitHub README and links. The three paths illustrate a reversal. They cannot establish which schedule will earn more in real markets.

## Verification

Local formatting, Clippy with warnings denied, 119 regular Rust tests and the three Python checks passed. The [GitHub run](https://github.com/drashtishah/simtick/actions/runs/49943858633) includes the new test by name on [Linux](https://github.com/drashtishah/simtick/actions/runs/49943858633/job/153938484474), [macOS](https://github.com/drashtishah/simtick/actions/runs/49943858633/job/153938484286) and [Windows](https://github.com/drashtishah/simtick/actions/runs/49943858633/job/153938483856). Linux and macOS passed 119 regular Rust tests each. Windows passed 118 with the Unix file-link test excluded. The independent Python checks passed on all three. Linux also passed the release calibration and [both timing checks](https://github.com/drashtishah/simtick/actions/runs/49943858633/job/153938484151). Subsequent changes were documentation only.
