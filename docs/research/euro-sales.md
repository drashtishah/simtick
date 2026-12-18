# Does industry production track sales better than GDP?

**Yes, for the same quarter in this sample.** Production growth missed the sales volume proxy by 2.415 percentage points on average, compared with 8.123 for GDP and 8.132 for the training mean. It beat both in 22 of 23 economy–industry pairs. In Portuguese food manufacturing, the mean did better at 4.319 points against production's 4.970 and GDP's 5.775.

This supports further study of a same-quarter mapping. Some countries build production indices from the very turnover and prices we use to measure sales. See [Sweden §15.3](https://ec.europa.eu/eurostat/cache/metadata/en/sts_ind_prod_esms_se.htm) and [Czechia §18.6](https://ec.europa.eu/eurostat/cache/metadata/en/sts_ind_prod_esms_cz.htm). A close match can therefore be mechanical. It establishes neither a forecast nor a response of individual firms to a shock.

## What was held out?

Use unadjusted quarterly indices from 2014 Q1 through 2024 Q4. Divide current-price net turnover by the matching producer price index to approximate sales volume. For that ratio, real GDP and industry production, calculate 100 × (level / level four quarters earlier − 1). Different base years cancel within each series. Product weights can differ between turnover and prices. Working days, inventories and changes in product mix can also drive differences.

For each complete pair, train on 2015 Q1 through 2020 Q4. Freeze the mean sales growth and two separate slopes through zero, each Σxy / Σx² with sales growth y and either GDP or production growth x. Compare the mean, each x and each fitted slope times x. For timing, also use each unscaled x from the preceding quarter, starting with 2020 Q4 for the 2021 Q1 target.

Score 2021 Q1 through 2024 Q4. Average absolute errors in percentage points over the 16 quarters, then equally over pairs. The preselected rule requires same-quarter production to beat **each** of GDP and the mean by at least 0.5 point overall and strictly beat both within a majority of pairs. All 368 comparisons use the same observations. Manufacturing includes the two narrower industries, so the rows overlap.

| Industry | Wins / pairs | Mean | GDP | Production | Fitted GDP | Fitted production | Prior GDP | Prior production |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| All | 22/23 | 8.132 | 8.123 | 2.415 | 8.149 | 2.326 | 9.471 | 9.727 |
| Manufacturing C | 8/8 | 4.597 | 4.057 | 1.486 | 4.180 | 1.480 | 5.805 | 5.573 |
| Food products C10 | 6/7 | 3.079 | 3.511 | 2.071 | 2.729 | 1.794 | 4.422 | 3.160 |
| Vehicles and trailers C29 | 8/8 | 16.089 | 16.225 | 3.645 | 16.861 | 3.637 | 17.555 | 19.628 |

One quarter earlier, production lost to GDP overall. **Exploratory check after scoring** — keeping training fixed but dropping 2021 from scoring reverses that ranking. In 2022–24 lagged production scored 5.103, lagged GDP 6.152 and the mean 5.803. Keep the full period for the decision. Both comparisons use later releases subject to revisions. A real-time test would need dated releases, an independent sales measure and a fresh holdout.

A second **exploratory check** removes Sweden and Czechia because their source notes flag possible shared inputs. Production still wins 17 of 18 pairs at 2.842 points against GDP at 7.701 and the mean at 7.764. The remaining inputs may also overlap. Even within the sample, timing matters. In Portuguese food in 2021 Q1 the proxy fell 4.255% year on year. GDP fell 5.594% and production fell 7.128%, making GDP closer that quarter.

## Data and reproduction

Eurostat, accessed 18 December 2026. The following links reproduce the queries. Eurostat updated the three industry tables on 17 December and GDP on 16 December 2026. [Eurostat short-term business statistics, §§3.4 and 18.6](https://ec.europa.eu/eurostat/cache/metadata/en/sts_esms.htm) describe the measures and use of deflators.

- [sts_intv_q.json](https://ec.europa.eu/eurostat/api/dissemination/statistics/1.0/data/sts_intv_q?lang=en&sinceTimePeriod=2014-Q1&untilTimePeriod=2024-Q4&s_adj=NSA&unit=I21&nace_r2=C&nace_r2=C10&nace_r2=C29&geo=DE&geo=FR&geo=IT&geo=ES&geo=PL&geo=CZ&geo=SE&geo=PT) gives net turnover, 2021 = 100.
- [sts_inpr_q.json](https://ec.europa.eu/eurostat/api/dissemination/statistics/1.0/data/sts_inpr_q?lang=en&sinceTimePeriod=2014-Q1&untilTimePeriod=2024-Q4&s_adj=NSA&unit=I21&nace_r2=C&nace_r2=C10&nace_r2=C29&geo=DE&geo=FR&geo=IT&geo=ES&geo=PL&geo=CZ&geo=SE&geo=PT) gives production volume, 2021 = 100.
- [sts_inpp_q.json](https://ec.europa.eu/eurostat/api/dissemination/statistics/1.0/data/sts_inpp_q?lang=en&sinceTimePeriod=2014-Q1&untilTimePeriod=2024-Q4&s_adj=NSA&unit=I21&nace_r2=C&nace_r2=C10&nace_r2=C29&geo=DE&geo=FR&geo=IT&geo=ES&geo=PL&geo=CZ&geo=SE&geo=PT) gives total producer prices, 2021 = 100.
- [namq_10_gdp.json](https://ec.europa.eu/eurostat/api/dissemination/statistics/1.0/data/namq_10_gdp?lang=en&sinceTimePeriod=2014-Q1&untilTimePeriod=2024-Q4&s_adj=NSA&unit=CLV_I20&na_item=B1GQ&geo=DE&geo=FR&geo=IT&geo=ES&geo=PL&geo=CZ&geo=SE&geo=PT) gives GDP at market prices in chain-linked volumes, 2020 = 100.

The [CSV](../../verification/euro_sales.csv) joins Czechia, Germany, Spain, France, Italy, Poland, Portugal and Sweden by economy, NACE Rev. 2 industry and quarter. Keep provisional values (`p`). All 44 Swedish food rows have confidential (`|C`) turnover and production cells. Keep them blank and exclude that pair. GDP repeats across industries. We reshaped the data and calculated the proxy, growth and errors. Eurostat bears no responsibility for these changes or conclusions. See [Eurostat’s reuse terms](https://ec.europa.eu/eurostat/help/copyright-notice).

Run [the offline check](../../verification/euro_sales.py) with Python 3.8 or newer. Add `--details` for individual pairs and both exploratory checks. For an optional byte comparison save the four JSON responses under the linked filenames in one folder. Later vintages will fail the check.

```sh
python3 verification/euro_sales.py --details
python3 verification/euro_sales.py /path/to/folder
python3 verification/euro_sales.py /path/to/folder --emit | cmp - verification/euro_sales.csv
```

**Try it by hand.** Start every index at 100. A year later turnover is 121 and prices are 110, giving 10% sales volume growth. GDP at 103 misses by 7 points and production at 105 misses by 5. Repeat the fictional training triples (sales, GDP, production) of (6, 3, 1) and (−2, −1, −1) twelve times. The mean is 2%, the GDP slope is 2 and the production slope is 4. The check replaces the entire holdout to verify that those estimates stay fixed. It also rejects a slope fitted to all-zero growth.
