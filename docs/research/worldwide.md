# Which part of this market comes from data?

Simtick always generates fictional companies and paths. For calibrated or stress mode, pick one economy or published aggregate. For several economies in one account, use [international mode](international.md). In calibrated mode, ten historical GDP growth rates set two inputs to a new synthetic market. The input data include no stock prices, portfolio returns, firm accounts or trading decisions.

| Mode | Shared sales trend and shocks | What stays under your control |
| --- | --- | --- |
| `fictional` | Use the rates and shock scales in the scenario. This remains the default. | All inputs, including industry overrides. |
| `calibrated` | Replace the common monthly growth and market shock scale with values estimated for the chosen economy. | Firms, sector and company shocks, phase lengths, carbon costs, valuation and portfolio rules. |
| `stress` | Apply one cumulative sales loss to the selected phase. Supply an economy to start from its calibration. Omit it to stress the original fictional trend. | Size and timing of the hypothetical loss. Other inputs and random streams follow the baseline. |

## Run a matched comparison

From the repository root, in Bash, build the CLI and choose a code. These three modes feed the same generator, accounting and analysis.

```sh
cargo build --locked
export PATH="$PWD/target/debug:$PATH"
simtick economies
simtick economies BRA
simtick example cap --mode fictional | simtick validate -
simtick example cap --mode calibrated --economy BRA | simtick run -
simtick example cap --mode stress --economy BRA --phase 2 --loss-pct 25 | simtick run -
```

Each run compares the cap to the uncapped rule on shared markets. Use `simtick compare FIRST_ID SECOND_ID` to compare the two cap effects. Use `simtick attribution --run FIRST_ID` to inspect one run. Cross-run attribution requires identical markets, which this stress changes. Verify either run with `simtick verify --run ID --regenerate` and `simtick replay --run ID`.

Inspect one company without saving a study.

```sh
simtick generate --mode calibrated --economy IND --seed 7 --month 8
simtick generate --mode stress --economy IND --seed 7 --month 8
```

Kiln's month-eight annual sales in the first case are $8,789,364.50. In the second they are $6,592,023.38. The shock applies to the matched path. Its size cannot be read from the change since opening. The built-in example retains its fictional carbon charge from month seven. Hold it fixed when comparing the two runs.

## Source and coverage

The data come from the World Bank, *World Development Indicators*, [GDP growth (annual %), NY.GDP.MKTP.KD.ZG](https://data.worldbank.org/indicator/NY.GDP.MKTP.KD.ZG). Contributors include national statistical agencies and central banks, the OECD and World Bank staff. [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Simtick selected years, joined region metadata, rounded growth rates to six decimal places and converted the data into [JSON](../../scenarios/wdi-growth.json). These modelling choices are ours.

Use the 16 December 2026 vintage of the [World Bank CSV archive](https://api.worldbank.org/v2/en/indicator/NY.GDP.MKTP.KD.ZG?downloadformat=csv). The download URL changes contents over time. The original ZIP's SHA-256 is `bb44debf30be3006cd9850e2c5068f16e5ae37cc9ef7344606cfcb7fead0d52f`. The data CSV header is row 5. Columns 2015 through 2024 contain changes in inflation-adjusted annual output, in percent. Keep the year labels as published. Reporting calendars and revisions differ. These figures cannot reconstruct information available to a trader in those years.

- Of 217 rows with a geographic region, 199 have all ten rates. Of the remaining rows, 48 aggregates have complete data, including world (`WLD`), East Asia and Pacific (`EAS`) and the euro area (`EMU`). INX is unclassified.
- The [importer](../../verification/wdi_growth.py) retains 95 missing cells as null. `simtick economies` reports missing years. Missing data and unknown codes never trigger a substitute country or a zero rate.
- An aggregate uses its own published series. It does not model a portfolio of countries, exchange rates, trade links or cross-border correlations.

## Derive the monthly inputs

Let p be one annual percentage and x = log(1 + p/100). Compute the mean m of the ten x values and sample standard deviation s with divisor 9, following [NIST, §1.3.5.6, item 2](https://www.itl.nist.gov/div898/handbook/eda/section3/eda356.htm). Assume twelve independent, identically distributed monthly log increments per model year. Their means and variances add. Set common monthly growth to exp(m/12) − 1 and common monthly log shock SD to s/√12.

| Code | Monthly trend, percent | Monthly market log SD, fraction |
| --- | ---: | ---: |
| BRA | 0.068357 | 0.00896445 |
| DEU | 0.081647 | 0.00652137 |
| IND | 0.477187 | 0.01250482 |
| JPN | 0.046208 | 0.00591097 |
| USA | 0.205337 | 0.00563325 |
| ZAF | 0.044787 | 0.00845845 |
| WLD | 0.231195 | 0.00652094 |

For the USA the 120th root of the product of ten annual gross growth factors is 1.0020533669501116. The sample log SD is 0.01951414606115377 per year. Its monthly counterpart is 0.0056332487407064. These are the drift factor and common log dispersion. Independent industry and firm shocks add variance. With lognormal shocks, the arithmetic mean of realised sales growth can exceed the drift.

[Górnicka, Ogawa and Xu, p. 10](https://www.imf.org/-/media/files/publications/wp/2021/english/wpiea2021278-print-pdf.pdf#page=10) use sectoral output changes as a sales proxy. Our broader extension assumes every firm shares economy-wide real growth at fixed selling prices. The monthly split, Gaussian innovations, equal loading and constant variance are local assumptions. The sample includes the pandemic and supplies just ten annual observations. This exercise cannot identify monthly dynamics, firm sensitivity or equity volatility. The [Indian sales study](india-sales.md) uses different sector data and nominal growth. Its fitted coefficients play no part here.

## Apply one loss

[Górnicka, Ogawa and Xu, p. 21](https://www.imf.org/-/media/files/publications/wp/2021/english/wpiea2021278-print-pdf.pdf#page=21) carry shocks through successive periods. We choose a hypothetical sales loss L in percent and spread it evenly in log terms over n months. Multiply each baseline monthly growth factor by (1 − L/100)^(1/n). In phase 2 of the default example, n = 2. For L = 25 the first month has √0.75 of matched sales, the second has 0.75 and subsequent sales retain the lower level. The shock implies no occurrence probability. It says nothing about a 25% fall in stock prices.

A positive loss below 100% and a one-based phase are required. Defaults are 25 and 2. Validation rejects changes below monthly floating-point resolution and checks that compounding reproduces the smaller of the lost and surviving shares within √machine-epsilon relative tolerance. A 100% write-off needs a separate [exit assumption](stress.md).

## Change and verify

`simtick example` emits resolved monthly rates. The plan preserves the selected observations, vintage and source under `scenario.generation` when calibrated. Missing mode metadata means fictional inputs. Direct generation with `--full` gives only the same market bytes stored in a run. Retain the plan for provenance.

Start from a fictional scenario to apply a mode. In Rust use [Scenario::with_generation or Scenario::with_stress](../../src/scenario/generation.rs). For a custom plan, start from the selected example and edit the firms, rules and other uncalibrated inputs. Growth overrides, including the sector example, would mask a common path and are rejected under either new mode. A carbon-price comparison remains available. Use a separate fictional plan to prescribe industry-specific growth.

```sh
python3 verification/wdi_growth.py
cargo test --locked --test modes
```

The offline verifier checks the pinned snapshot and three independent reference calculations. With the original archive, run `python3 verification/wdi_growth.py FILE.zip` to compare all rows. A future data update requires a new reviewed vintage while preserving the old one for replay. The [tests](../../tests/modes.rs) exercise every usable code. Before claiming predictive value, compare sales against dated outcomes withheld from fitting and test alternatives to equal output exposure across firms.
