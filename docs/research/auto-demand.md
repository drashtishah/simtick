# Does growth in the rest of the car market track an individual make?

**The fitted response missed the 1 percentage point improvement required for adoption.** Across four makes in the UK and Ireland in 2025 it beat the one-for-one rule by 0.615 point and repeating the previous quarter’s growth by 8.612 points. Assuming zero growth came closest overall. Keep the fitted response out of the simulator’s calibration.

| Mean absolute error in percentage points | Previous quarter | One for one | Fitted | Zero growth |
| --- | ---: | ---: | ---: | ---: |
| All 32 comparisons | 18.309 | 10.312 | 9.697 | 9.632 |
| UK | 9.357 | 8.201 | 7.648 | 7.483 |
| Ireland | 27.261 | 12.424 | 11.746 | 11.780 |
| Q1 | 30.501 | 7.584 | 7.090 | 7.021 |
| Q2 | 11.164 | 9.641 | 9.844 | 9.770 |
| Q3 | 15.064 | 11.310 | 10.100 | 9.633 |
| Q4 | 16.505 | 12.715 | 11.755 | 12.103 |

Fitting actually increased the error in Q2. Low seasonal counts can also make the previous quarter a poor guide. In Ireland Toyota went from 564 cars in Q4 2023 to 915 in Q4 2024, up 62.23%. Applying that growth to Q1 2025 missed by 65.67 points. Toyota’s count fell from 8,169 to 7,888 compared with Q1 2024.

## What we fixed before collecting the counts

On 18 December 2026 we chose Toyota, Ford, BMW and Hyundai in the UK and Ireland. We asked for national new passenger car registrations or licences across all fuels, preferring UK DfT and Irish CSO. **Coverage deviation.** The chosen UK first-registration measure includes used imports. We retain both complete series for the first-registration question and withhold the two-country factory-new verdict. We did not replace a panel after scoring. We would have tried the UK trade association, then Finland, Germany and New Zealand for gaps, accepted one complete country and used annual data only if quarterly data were unavailable. A missing or nonpositive make would drop for the entire country with at least two required. No earlier Simtick holdout supplied scoring observations here.

For each calendar quarter take growth in percent from the same quarter a year earlier. Subtract the make from the national count **before** calculating growth in the rest of the market, in both years. Call the make’s growth y and the remainder’s growth x. Use 2023 levels as denominators and fit one slope through zero over the 32 observations in 2024. Least squares gives β = Σ(xy) / Σ(x²) = −0.569386. This is an unconstrained slope between growth rates. A negative estimate does not establish a negative causal demand response.

Hold this coefficient fixed for all four quarters of 2025. Compare βx with x and with the make’s observed growth in the preceding quarter, starting with Q4 2024 and rolling forward each quarter. Use zero growth as a diagnostic. Give every country, make and quarter combination equal weight in the mean absolute error. Require at least 1 point less error than **each** of the two controls. Stop after this comparison.

### How much does the UK definition matter?

A separate check requested in review fits 2024 Ireland alone. Its coefficient is −0.8098. In 2025 its error is 11.848 points against 12.424 for the one-for-one rule, a gain of 0.575. The Ireland row above uses the original pooled coefficient. Both miss the hurdle. A factory-new comparison across countries needs another period and consistent coverage.

## What do the counts measure?

| 2025 | National count | Toyota | Ford | BMW | Hyundai | Combined share |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| UK first registrations | 2,071,394 | 106,175 | 119,996 | 125,849 | 93,166 | 21.49% |
| Ireland new private car licences | 120,797 | 16,172 | 4,190 | 5,032 | 11,168 | 30.27% |

The national counts have different coverage. UK first registrations include cars imported into the UK even if used abroad. Ireland excludes used imports here and licensing can follow registration. We compare within each country. The four makes represent a selected share of each market. Sister brands stay in the remainder. No revenue, margin, currency, inflation or consolidated company figures enter these calculations.

Both series arrive after the quarter and the make and its market are observed together. Subtracting the make removes direct self-inclusion. The remaining makes can still compete for the same customers and share policy changes, supply constraints and seasonal effects. Just eight country quarters underlie the 32 errors. This is a retrospective comparison of physical volumes. It cannot establish real-time predictive power, a price elasticity or a general parameter for firms.

## Check the arithmetic

Run `python3 verification/auto_demand.py` offline. The [script](../../verification/auto_demand.py) checks the [snapshot](../../verification/auto_demand.csv), converts Irish cumulative figures into quarterly counts, uses exact fractions and prints every estimate and error. Only the displayed numbers use floating point.

For Toyota in Ireland in Q4 2025, take 16,172 − 15,558 = 614 licences. In Q4 2024 there were 16,486 − 15,571 = 915. Growth was −32.90%. The national quarter totals were 6,835 and 7,062 respectively. Other makes rose from 6,147 to 6,221, up 1.20%. The fitted estimate of −0.69% missed by 32.21 points.

**Try it by hand.** A fictional make goes from 20 to 24 cars as the market rises from 120 to 134. Its growth is 20%. Other makes go from 100 to 110, up 10%, so the one-for-one error is 10 points. Add a second observation with 0% make growth and 20% growth elsewhere. The fitted slope is 200 / 500 = 0.4. If the make alone doubles to 40 and the total reaches 140, growth elsewhere is zero. An all-zero market regressor cannot identify the slope. The checks reject that case and an empty remainder. Adding one Toyota to both counts in UK Q1 2025 must leave its own benchmarks and the 2024 fit unchanged.

## Dated sources and reuse

Retrieved 18 December 2026. The CSV records the date of each publication used. These are the tables accessible at collection. We did not recover an untouched first vintage and a later revision of each observation.

**UK Department for Transport and Driver and Vehicle Licensing Agency.** Use [df_VEH0160_UK](https://www.gov.uk/government/statistical-data-sets/vehicle-licensing-statistics-data-files#make-and-model-by-quarter) from the 23 September 2026 update through Q2 2026. In the [source CSV](https://assets.publishing.service.gov.uk/media/6aad4b1ef1f8d2a39605fa1b/df_VEH0160_UK.csv) take only `BodyType` equal to `Cars`. Sum all 33,908 car rows for each column from `2023 Q1` through `2025 Q4`. For each make sum the rows matching its exact uppercase name. The 2024 and 2025 totals round to 2,000 and 2,071 thousand as in [DfT 2025, Table 1](https://www.gov.uk/government/statistics/vehicle-licensing-statistics-2025/vehicle-licensing-statistics-united-kingdom-2025). See [DfT definitions, Table 1](https://www.gov.uk/government/publications/vehicles-statistics-information/vehicle-licensing-statistics-notes-and-definitions#definitions) for coverage. Contains public sector information licensed under the [Open Government Licence v3.0](https://www.nationalarchives.gov.uk/doc/open-government-licence/version/3/).

**Central Statistics Office, Ireland.** For each linked release use the January-through-report-month `New` column under Car Makes. Take the Total row and each named make. Keep Q1 unchanged and difference consecutive year-to-date values within each year. The [CSO methodology, §19.2](https://www.cso.ie/en/media/csoie/methods/vehicleslicensedforthefirsttime/Vehicle_Licensing_SIMS_2023-2024.pdf#page=14) places revisions in the annual publication. A correction there could enter the Q4 difference. Adapted from [CSO statistics](https://www.cso.ie/en/aboutus/whoweare/copyrightpolicy/), © Government of Ireland, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

| Year | Q1 | Q2 | Q3 | Q4 |
| --- | --- | --- | --- | --- |
| 2023 | [March, Table 4](https://www.cso.ie/en/releasesandpublications/ep/p-vlftm/vehicleslicensedforthefirsttimemarch2023/) | [June, Table 4](https://www.cso.ie/en/releasesandpublications/ep/p-vlftm/vehicleslicensedforthefirsttimejune2023/) | [September, Table 4](https://www.cso.ie/en/releasesandpublications/ep/p-vlftm/vehicleslicensedforthefirsttimeseptember2023/) | [December, Table 4](https://www.cso.ie/en/releasesandpublications/ep/p-vlftm/vehicleslicensedforthefirsttimedecemberandyear2023/) |
| 2024 | [March, Table 4](https://www.cso.ie/en/releasesandpublications/ep/p-vlftm/vehicleslicensedforthefirsttimemarch2024/) | [June, Table 4](https://www.cso.ie/en/releasesandpublications/ep/p-vlftm/vehicleslicensedforthefirsttimejune2024/) | [September, Table 4](https://www.cso.ie/en/releasesandpublications/ep/p-vlftm/vehicleslicensedforthefirsttimeseptember2024/) | [December, Table 4](https://www.cso.ie/en/releasesandpublications/ep/p-vlftm/vehicleslicensedforthefirsttimedecemberandyear2024/) |
| 2025 | [March, Table 5](https://www.cso.ie/en/releasesandpublications/ep/p-vlftm/vehicleslicensedforthefirsttimemarch2025/) | [June, Table 4](https://www.cso.ie/en/releasesandpublications/ep/p-vlftm/vehicleslicensedforthefirsttimejune2025/) | [September, Table 4](https://www.cso.ie/en/releasesandpublications/ep/p-vlftm/vehicleslicensedforthefirsttimeseptember2025/) | [CSO December 2025, Table 4](https://www.cso.ie/en/releasesandpublications/ep/p-vlftm/vehicleslicensedforthefirsttimedecemberandyear2025/) |
