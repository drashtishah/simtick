# How to read a comparison

[Experiment validation](../experiment.rs) compares resolved strategies. A rule test allows one top-level field such as weighting or cap to differ. A score expression is one rule and can embody several economic assumptions. A scenario test replaces one path of carbon charges or sales growth rates, leaving company identities, calendar, random draws and portfolio rule fixed.

[Measures](mod.rs) use fractions. A difference of 0.01 in return means one percentage point. The reported delta is variant minus control. A positive change in drawdown means a deeper loss.

- Net return divides closing NAV by opening NAV and subtracts one.
- Maximum drawdown is the largest fractional loss from the running peak of closing NAV. Reset the peak to the opening NAV for each phase.
- Mean HHI averages the sum of squared stock weights at the beginning of each holding month. An equal portfolio of four names scores 0.25.
- Turnover adds one-way turnover fractions. Fees add costs in original portfolio units, starting at NAV 1.

A phase from month 6 to 8 earns the two monthly returns ending at 7 and 8 and pays the associated fees. Compound phase returns to recover the full return. The aggregate gives each seed one vote. Deltas within 1e-12 of zero count as ties. Neither the sign count nor the mean is a forecast.

For a static four-stock history with starting values 24, 6, 6 and 6, HHI is 19/49. A 40% cap produces 40%, 20%, 20%, 20% and HHI of 7/25. The difference is negative. Both portfolios earn zero. Run `cargo test --test experiment` to check this example.

## How variable was the result?

Each seed contributes a single full-horizon difference. `sample_sd` describes variation across those differences. `monte_carlo_se` divides that estimate by the square root of the number of seeds. Both are null for one pair. If `all_noise_zero` is true, repeating the calculation cannot reveal any new information. A constant effect can also arise when the cap never binds. See [experimental design and its sources](../../docs/research/controlled-experiments.md).

## Precision limits

Version 0.2.1 adds compensated totals, sums before dividing by sample count and rescales extreme samples by a power of two. A rounded loss of 100% despite positive NAV stops the calculation. For a primary net return comparison the engine screens the difference against `8 × f64::EPSILON × months × larger absolute arm return` for each interval. When that scale contains the difference, the run stops with `analysis_precision` if the difference exceeds the 1e-12 tie tolerance or a single step of the screen already exceeds that tolerance. A genuine tie at a large scale can trigger this conservative screen. It cannot certify all other results. Keep full precision in the inputs and inspect terminal NAVs.

In the carbon example the market holds fixed share quantities. Without a binding floor the closing charge reduces annual earnings, capitalized at fixed multiples, by $675,000 of equity on a $42 million opening basket. The resulting −1.607143 percentage point difference is constant across seeds. A tiny nonzero standard error here can come entirely from rounding. [Stress tests](../../docs/reviews/2026-12-16/experiments.md) explain why even the sign can fail at extreme growth rates.

Starting in 0.4.1 the same screen applies to accumulated fees, measured in portfolio value units. It also checks close candidate means in a search. For example, if two fees both round to 5,308,737,882,553,091, the spacing is already one whole unit. Picking the first candidate as if the difference were below 1e−12 could reverse the ranking. Run `cargo test --locked --test search a_fee_search`. These deliberately extreme cases test precision, not plausible growth.

For a difference between two paired effects use all four levels in the primary measure and the longer horizon. The fee experiment stops on unresolved differences. The saved-run comparison preserves the observed differences and can include a separate warning. At ordinary scales the existing tie convention still applies.
