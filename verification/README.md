# Check the saved numbers independently

## Check company activity

```sh
cargo build --locked
cargo test --locked --test exposure
python3 verification/airport_exposure.py --binary target/debug/simtick
python3 verification/auto_demand.py
python3 verification/asia_activity.py
python3 verification/price_bridge.py
```

All four checks use local snapshots and run without credentials. The [airports](../docs/research/airport-exposure.md) check compares the CLI with independent decimal calculations under two GDP vintages. The [registrations](../docs/research/auto-demand.md), [retail](../docs/research/asia-activity.md) and [group sales](../docs/research/price-bridge.md) checks use exact fractions. Each note lists source dates, scope and a worked example.

## Check the dated observations and paired experiment

```sh
python3 verification/dated_sales.py
python3 verification/dependence.py
cargo test --locked --test regional --test execution --test persistence
cargo run --locked --release --example persistence
```

The [sales](../docs/research/dated-sales.md) and [dependence](../docs/research/dependence.md) checks read local observations. The [persistence experiment](../docs/research/persistence.md) uses exactly 3,600 Rust integer seeds and prints a summary without changing any saved studies. Repeating it adds no observations.

## Which month may supply the signal?

The [Kani harness](schedule.rs) imports the production [calendar helper](../src/backtest/schedule.rs). After [installing Kani](https://model-checking.github.io/kani/install-guide.html), run `kani verification/schedule.rs`. The CI job uses version 0.68.0.

The first obligation checks all 32-bit unsigned dates and delays with either value of the scheduled flag. The opening endowment uses month zero. Thereafter a fill requires both a scheduled close and enough history. A signal must satisfy observation month plus delay equals fill month in widened arithmetic. The second obligation checks the integrated interval logic for months 0–255, intervals 1–255 and every 32-bit delay. A one-month delay at close 7 with a monthly schedule must use close 6. An interval of two skips close 7. The bounded interval check does not prove arbitrary calendars. These obligations leave prices, order execution, strategy validation and floating-point logic to other checks.

## Rebuild the accounts

From the repository root, run the following with Python 3.8 or later.

```sh
cargo build
python3 verification/oracle.py -v
python3 verification/delayed.py -v
python3 verification/cost_sensitivity.py
```

The tests run the CLI in temporary directories. With all shocks turned off, Kiln opens at $24 million in a $42 million market. A 40% cap gives Kiln 40% and each smaller company 20%. Over twelve months the example should return about 8.8688% uncapped and 9.0258% capped, after fees. The uncapped portfolio can hold its initial shares the entire time with zero turnover.

The [delayed-signal checker](delayed.md) queues observations before valuing holdings at the fill price. The separate [Rust calibration](calibration.md) compares standard errors to known values and repeated experiments under two volatility models. Run both when changing timing or sampling.

[The Python model](oracle.py) uses exact fractions, tries every possible set of capped companies, tracks fractional shares, and counts purchases for one-way turnover. It checks monthly financials, trades, weights and portfolio values, then compares each phase and the full period. Returns and turnover are fractions. Fees are in units of starting portfolio value. Comparisons allow relative error of 1e-12 or absolute error of 1e-14 for floating-point rounding.

A second run charges $5,000 per tonne during the selloff, forcing the valuation floor. It resets every two months with a 30% cap and charges 125 basis points per unit of turnover. A third test expects rejection at 24% because four positions could cover only 96%.

A fourth test removes the $50 charge while leaving both portfolios uncapped. With fixed shares, the difference in final market value is $675,000, or about 1.6071 percentage points of return on the opening $42 million. All three seeds should give that same gain because noise is off. The test checks both markets, phase and overall return differences, and the summary across seeds.

This small model covers deterministic market weighting. Exhaustive allocation and checking all peak-to-trough pairs are practical here because the example has only four companies and twelve months. It does not test random draws or custom scores.

A fifth check uses 16 noisy paths. It recomputes concentration from the saved holdings by month, then uses Python’s standard statistics library to verify the mean, sample standard deviation and Monte Carlo standard error of the paired differences. The generator’s shock distribution has a [separate test](../tests/market.rs).

Run `python3 verification/cost_sensitivity.py` to cross-check `simtick cost-sensitivity`. The checker runs the two fee settings separately, compares saved market bytes and uses exact fractions to reconstruct each portfolio from prices and equity values. It checks 3,328 monthly and opening values, then recalculates the interaction using Python statistics. This covers the default monthly, immediate market and cap rules. It checks the mean, sample standard deviation and standard error against the Rust command.

## Why did the cap result change?

After a debug build, run `python3 verification/fee_grid.py`. Add `--details` to include both portfolios for every seed and phase. This verification script uses the bundled four-firm market, monthly rebalancing, a 40% cap and seeds 1–64. It writes only temporary studies. Keep the JSON output separately if you want to revisit a row.

- The summary reports basis points of return or of starting wealth. One basis point is 0.0001. `effect_bp` means capped minus uncapped return. `wealth_drag_bp` subtracts the current effect from the zero-fee effect within each path. Each SE uses the variation across 64 paired observations. The separately listed fee gap sums direct charges. Paying a fee earlier changes the amount invested afterward.
- In the details, weights, returns, costs and stock contributions are fractions. Each phase divides contributions and fees by its own starting wealth. Contributions less fees give the phase return. Compound the phase returns for each portfolio before subtracting. `absolute_trades` sums absolute weight changes per stock. Halve the sum across stocks for one-way turnover. `last` and `paid` use the original starting wealth of one.
- A reversal requires opposite signs outside the 1e−12 tie band. For the final reset test add back only each arm’s last fee. The programmed positive control uses a separate two-month path. Kiln falls 10% and then gains 13% while the other firms stand still. Its 40% target gives fee-free capped wealth of 0.96 × 1.052. At 50 bp the first fee is 0.00012. Immediately before the last reset, capped wealth is 0.95988 × 1.052 against 1 + (4/7) × 0.017 for the market. The last fee of 0.95988 × 0.24 × 0.13 × 0.005 reverses the lead.

These checks use the engine's generated prices. The separate rational sales check in `oracle.py` covers deterministic generation. The grid cannot test real trading costs, forecast a return or establish that a cap helps in a different market.
