# Do the international example’s correlations match the data?

**The euro and yen had a positive correlation of 0.504 in monthly log changes against the dollar over 2015–24.** The [international example](international.md) implies −0.120. Removing 2020–21 leaves 0.510. The GDP comparison is less stable. For the US and Germany, the same exclusion moves the annual growth correlation from 0.804 to −0.561.

Keep the example’s coefficients hypothetical. A second European factor brings the euro–pound correlation closer to the data in both halves of this sample. It makes the German–French growth comparison worse in the first half. Neither result identifies a regional cause or a coefficient to adopt.

## Rules fixed before calculation

At `a483bc1`, compare each [example loading product](../../src/cli/modes.rs) with the [Pearson correlation](https://www.itl.nist.gov/div898/software/dataplot/refman2/auxillar/correlat.htm) of two aligned series. Expect stronger co-movement than implied by the negative products. Count a discrepancy as worth investigating when **observed minus model** has the same sign and magnitude at least 0.20 in both 2015–24 and those years excluding 2020–21. These two samples overlap. The thresholds here are research choices in correlation units. We make no significance claim.

- Measure annual real GDP growth as ln(1 + percentage/100). The [generator](../../src/generator/international.rs) multiplies independent monthly innovations across time by constant positive scales and adds fixed drifts. Summing twelve months of model log growth multiplies covariance and both variances by twelve. This preserves the correlation. Check 2005–14 separately, outside the years that set the model’s GDP means and dispersions.
- Measure monthly FX moves as ln(current quote / preceding quote), in nominal USD per currency unit. Use the final shared ECB reference date in each month, starting with December 2014. Form changes before selecting years by the ending date. Report 2020–21 as a fixed stress window. Two annual points would force a perfect correlation in magnitude for nonconstant series, so report stress alone only for FX.
- Extend the example with France at Germany’s global loading of 0.5 and GBP at EUR’s 0.3. For DEU–FRA and EUR–GBP separately, compare a second, independent European factor with direct loading 0.6 for both members. For a global loading a, use aG + 0.6R + √(1 − a² − 0.36)E with independent standardized G, R and individual residuals E. The shared term raises each within-pair correlation by 0.36 at unchanged variance. Require a reduction of at least 0.10 in absolute error in **each** of 2015–19 and 2020–24. Nothing is fitted. We make no comparison between GDP and FX.
- Require all dates, positive quotes and nonconstant series. No interpolation or pooling. The exercise uses revised historical observations, with no simulation, release-time decisions or securities.

## Annual real GDP log growth

Model products use USA 0.6, DEU 0.5, JPN −0.2 and the hypothetical FRA 0.5. Outside means 2015–24 excluding 2020–21.

| Pair | Model | 2015–24 (10) | Outside (8) | 2015–19 (5) | 2020–24 (5) | 2005–14 (10) | Flag |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| USA–DEU | 0.30 | 0.804 | −0.561 | −0.516 | 0.920 | 0.791 | No |
| USA–JPN | −0.12 | 0.923 | 0.029 | 0.229 | 0.974 | 0.932 | No |
| USA–FRA | 0.30 | 0.971 | 0.143 | 0.311 | 0.985 | 0.829 | No |
| DEU–JPN | −0.10 | 0.911 | 0.543 | 0.623 | 0.950 | 0.812 | Yes |
| DEU–FRA | 0.25 | 0.869 | 0.075 | −0.080 | 0.948 | 0.946 | No |
| JPN–FRA | −0.10 | 0.935 | 0.044 | −0.267 | 0.990 | 0.795 | No |

For Germany and Japan, the discrepancies were +1.011 and +0.643. For the US and Japan the second discrepancy shrank to +0.149. Missing the screen cannot establish accuracy. Five observations per half give individual years considerable influence. Even the earlier decade shares the revised World Bank vintage and includes the financial crisis.

The regional alternative raises DEU–FRA from 0.25 to 0.61. Absolute error grows from 0.330 to 0.690 in the first half and falls from 0.698 to 0.338 in the second. The two-window test fails.

## Monthly log changes in USD quotes

Model products use EUR 0.3, JPY −0.4 and the hypothetical GBP 0.3.

| Pair | Model | 2015–24 (120) | Outside (96) | 2015–19 (60) | 2020–24 (60) | 2020–21 (24) | Flag |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| EUR–JPY | −0.12 | 0.504 | 0.510 | 0.340 | 0.657 | 0.550 | Yes |
| EUR–GBP | 0.09 | 0.684 | 0.670 | 0.564 | 0.820 | 0.745 | Yes |
| JPY–GBP | −0.12 | 0.213 | 0.209 | −0.119 | 0.532 | 0.293 | Yes |

The regional alternative raises EUR–GBP from 0.09 to 0.45. Absolute error falls from 0.474 to 0.114 and from 0.730 to 0.370. Both reductions clear 0.10. Each quote uses the same dollar numeraire. Broad dollar moves alone can induce co-movement. A change to global loadings could also improve a single pair. The regional comparison leaves EUR–JPY unchanged. JPY–GBP nearly matches its benchmark in the first half despite the overall flag.

## Check direction and arithmetic

Suppose one euro buys 1.20 dollars, 150 yen or 0.80 pounds. One yen buys 1.20/150 = 0.008 dollars. One pound buys 1.20/0.80 = 1.50 dollars. With the actual ECB quotes, the January 2015 yen move is ln[(1.1305/133.08)/(1.2141/145.23)] = +0.016025. Quoting yen per dollar instead negates each log change, giving a misleading EUR–JPY correlation of −0.504.

For centered changes (−1, 0, 1) and (0, −1, 1), the cross-product sum is 1 and both sums of squares are 2. The correlation is 1/√4 = 0.5. Substituting (1, −2, 1) for the second series gives zero. The [offline check](../../verification/dependence.py) also rejects a zero quote, a missing month, unequal lengths and constant observations. An independent calculation on the original ZIPs used raw sums and differences of log levels, giving EUR–JPY 0.5037677747 and USA–DEU 0.8037029016.

## Sources and reproduction

1. [ECB eurofxref-hist.csv, row 1](https://www.ecb.europa.eu/stats/eurofxref/eurofxref-hist.zip) names the Date, USD, JPY and GBP columns. In the 17 December 2026 copy, rows 3065 and 3044 give the opening and January 2015 quotes and row 504 ends the sample. The [European Central Bank](https://www.ecb.europa.eu/stats/policy_and_exchange_rates/euro_reference_exchange_rates/html/index.en.html) quotes units per euro. Its reference rates are informational. They are available free of charge under the [ECB copyright terms](https://www.ecb.europa.eu/services/using-our-site/disclaimer/html/index.en.html). We selected 121 dates, calculated cross rates, log changes and correlations. Original observations © European Central Bank.
2. [World Bank WDI, row 5](https://api.worldbank.org/v2/en/indicator/NY.GDP.MKTP.KD.ZG?downloadformat=csv) identifies the year columns. Rows 61, 83, 125 and 257 give Germany, France, Japan and the US in the 16 December 2026 release of [GDP growth (annual %)](https://data.worldbank.org/indicator/NY.GDP.MKTP.KD.ZG), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). We selected 2005–14, rounded to six decimals and used the [existing extract](worldwide.md) for 2015–24. Annual labels can span different fiscal calendars. The earlier years are separate observations from the same provider.
3. [Local extract](../../verification/dependence.csv) contains the earlier annual rates and the dated ECB quotes. Empty cells separate series with different frequencies. Download URLs change over time. The script checks SHA-256 before comparing inputs.

| File | SHA-256 |
| --- | --- |
| ECB ZIP | `99dded810d7bd34480b8bdef89dd15d4a3df3060b277e33053b67cd921eaa553` |
| WDI ZIP | `bb44debf30be3006cd9850e2c5068f16e5ae37cc9ef7344606cfcb7fead0d52f` |
| scenarios/wdi-growth.json | `89eb1ee13ad24f94b50b3c624546c273263357d63767b5735cf11be1de254724` |
| verification/dependence.csv | `d4697e070109e305c6cd0786a4f9c9cf2979b3a692a0e48ec974f1ca08e8306a` |

Run the first command offline. With the original archives, the second also checks every extracted cell and the overlapping country profiles.

```sh
python3 verification/dependence.py
python3 verification/dependence.py --archives eurofxref-hist.zip wdi.zip
```
