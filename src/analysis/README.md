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
