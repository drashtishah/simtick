# Check the saved numbers independently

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
