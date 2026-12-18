# Can last quarter’s US GDP growth predict wireless sales?

**Repeating the firm’s own growth was closer in all four comparisons.** Its mean absolute error was 0.456 percentage point. GDP missed by 1.759 points using the advance release and 1.709 using the third. Keep the sales control for this comparison. Two firms sharing two quarters and one price index give little evidence about other firms, periods or industries.

| Mean absolute error in percentage points | Prior real sales | Advance GDP | Third GDP |
| --- | ---: | ---: | ---: |
| AT&T Mobility service | 0.200 | 2.169 | 2.119 |
| Verizon wireless service | 0.711 | 1.348 | 1.298 |
| Equal weights | 0.456 | 1.759 | 1.709 |

## What was fixed before collecting the outcomes?

On 18 December 2026, after checking table availability, we fixed these two US service lines and the quarters ending 30 June and 30 September 2025. Start with the March quarter as the first lag. Use calendar quarters and unadjusted year-over-year percentage changes throughout. Use no fitted parameters. Leave the India pilot and 2021–24 holdouts closed. The 2024 US levels supply only the year-earlier denominators.

At each quarter end, estimate the unreported quarter by repeating either the firm’s preceding quarter of real sales growth or the preceding quarter of real US GDP growth. Compare the advance and third estimates of that same GDP quarter separately. Require every input by the end of the decision day in US Eastern time, with both the target earnings and final target price month released later. Score once both are available. Stop without scoring on a missing pair or failed cutoff. Keep all four observations with equal weights and stop. Both GDP vintages must reduce overall mean absolute error by at least 0.5 percentage point and each must strictly improve on the control at both issuers. This is a historical test with fixed rules, designed after the releases existed.

| 2025 target | Firm | Available to score | Prior sales % | Advance GDP % | Third GDP % | Real sales proxy % |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| Q2 | AT&T | 23 July | 4.457 | 1.9 | 1.9 | 4.082 |
| Q2 | Verizon | 21 July | 3.000 | 1.9 | 1.9 | 2.691 |
| Q3 | AT&T | 24 October | 4.082 | 1.9 | 2.0 | 4.057 |
| Q3 | Verizon | 29 October | 2.691 | 1.9 | 2.0 | 3.805 |

## Reproduce the calculation

Run `python3 verification/dated_sales.py` offline. The [script](../../verification/dated_sales.py) verifies the [19 data rows](../../verification/dated_sales.csv), recomputes each published annual change to one decimal and prints estimates, errors and release cutoffs. Use reported GDP percentages directly. Use the underlying sales and price levels to calculate the real proxy with exact ratios.

For example, AT&T reported $16,853 million in Q2 2025 against $16,277 million a year earlier. Divide this nominal sales ratio by the ratio of quarterly average wireless prices. The factors of three cancel. Real growth is 100 × [(16,853 / 16,277) × (141.199 / 140.462) − 1] = 4.082%. The 30 June estimate used the prior quarter’s 4.457%. The June price index arrived on 15 July and the sales release on 23 July. This outcome could then serve as the 30 September control.

**Try it by hand.** If sales rise from 100 to 121 and monthly prices rise from three 100s to 100, 110 and 120, average prices rise 10%. Real sales rise 10% too. Identical sales and price ratios imply zero real growth. The checks also move a required release to 1 July to test the June cutoff, change the target to check the estimates stay fixed and test a tie at one issuer.

## Could CPI rounding change the ranking?

**Additional check after scoring.** Reconstruct bounds from the dated releases alone. Table 2 gives the monthly price changes within each quarter. February and March were −0.1% each, May and June −0.2% and −0.4%, August and September −1.1% and 0.0%. Allow each of these changes and every published annual CPI change to vary by ±0.05 percentage point for rounding.

Set each quarter’s first current price to 1. Compound the two monthly changes to get the other prices. Divide each by its own year-over-year growth factor to recover the three year-earlier prices on the same scale. Bound the two quarterly sums separately by taking the smallest or largest possible inputs at each step. Use the smallest year-earlier sum and largest current sum for the low real sales estimate, then reverse those choices for the high estimate. This allows more variation than a consistent set of prices could produce.

Even the widest possible control error inside these bounds stays more than 0.04 point below the smallest GDP error for each comparison. The closest case is Verizon Q2, with the control at most 0.605 point away and GDP at least 0.648 point away. The ranking therefore survives using only the precision available on the release dates.

## Source ledger

Accessed 18 December 2026. The CSV records 2025 release dates, levels and year-earlier comparisons. Each sales pair comes from the same release. Use three-month columns only. These are company disclosures independent of the European production indices. The observations can still share inputs with national statistics.

- **AT&T** — Mobility, Service, USD millions, from the earnings releases of [23 April, p. 4](https://investors.att.com/~/media/Files/A/ATT-IR-V2/financial-reports/quarterly-earnings/2025/1Q-2025/1Q25_ATT_News_Release.pdf#page=4), [23 July, p. 4](https://investors.att.com/~/media/Files/A/ATT-IR-V2/financial-reports/quarterly-earnings/2025/2Q-2025/2Q25_ATT_Earnings_News_Release.pdf#page=4) and [22 October, p. 5](https://investors.att.com/~/media/Files/A/ATT-IR-V2/financial-reports/quarterly-earnings/2025/3Q-2025/3Q25_ATT_News_Release.pdf#page=5). Exclude equipment.
- **Verizon** — consolidated Wireless service, USD millions, p. 10 of the [Q1](https://www.verizon.com/about/sites/default/files/2025-04/1q25_vz_fs_042225.pdf#page=10), [Q2](https://www.verizon.com/about/sites/default/files/2025-07/vz2q25_fs_072125.pdf#page=10) and [Q3](https://www.verizon.com/about/sites/default/files/2025-10/vz_3q25_fs_102925.pdf#page=10) financial statements issued with the [22 April](https://www.verizon.com/about/investors/feed/quarterly-reports/1q-2025-earnings-conference-call-webcast), [21 July](https://www.verizon.com/about/investors/feed/quarterly-reports/2q-2025-earnings-conference-call-webcast) and [29 October](https://www.verizon.com/about/investors/feed/quarterly-reports/3q-2025-earnings-conference-call-webcast) results. Footnote 6 explains the inclusion of device protection and insurance revenue and recast comparatives.
- **US Bureau of Economic Analysis** — use the final year-over-year column of [BEA Q1 advance, Appendix Table B, row 1](https://www.bea.gov/sites/default/files/2025-04/gdp1q25-adv.pdf#page=17) on 30 April. Use the same row in the [Q1 third estimate](https://www.bea.gov/sites/default/files/2025-06/gdp1q25-3rd.pdf#page=27) on 26 June, [Q2 advance](https://www.bea.gov/sites/default/files/2025-07/gdp2q25-adv.pdf#page=16) on 30 July and [Q2 third estimate](https://www.bea.gov/sites/default/files/2025-09/gdp2q25-3rd.pdf#page=28) on 25 September. The levels are quarterly billions of chained 2017 dollars. Avoid the annualised quarterly headline. The September annual update changed the Q2 2024 denominator as well as Q2 2025. Keep each vintage intact.
- **US Bureau of Labor Statistics** — [CUUR0000SEED03](https://api.bls.gov/publicAPI/v2/timeseries/data/CUUR0000SEED03?startyear=2024&endyear=2025), CPI-U wireless telephone services, US city average, December 1997 = 100. Take January through September levels for both years. Check their year-over-year changes against Table 2 of the 2025 releases for [January](https://www.bls.gov/news.release/archives/cpi_02122025.htm), [February](https://www.bls.gov/news.release/archives/cpi_03122025.htm), [March](https://www.bls.gov/news.release/archives/cpi_04102025.htm), [April](https://www.bls.gov/news.release/archives/cpi_05132025.htm), [May](https://www.bls.gov/news.release/archives/cpi_06112025.htm), [June](https://www.bls.gov/news.release/archives/cpi_07152025.htm), [July](https://www.bls.gov/news.release/archives/cpi_08122025.htm), [August](https://www.bls.gov/news.release/archives/cpi_09112025.htm) and [September](https://www.bls.gov/news.release/archives/cpi_10242025.htm). The January technical note considers CPI-U final on publication. All nine published rates match. The levels come from the later API extract, so corrections smaller than the precision of those archived rates cannot be ruled out.

These calculations estimate purchasing power in units of a household wireless basket. The [BLS price method](https://www.bls.gov/cpi/factsheets/wireless-telephone-service.htm) excludes business and data-only plans and changed in July 2025. The companies’ subscriber mix and covered services can differ. The result cannot identify physical volumes, validate an industry production forecast or justify changing the simulator’s GDP calibration.
