# Does Mexican GDP explain passenger growth at two airport groups?

**Repeating the previous quarter’s growth was closer overall.** Fitting separate responses reduced the error of the one-for-one rule by only 0.334 percentage point and increased error by 2.365 points against the previous quarter. Keep both estimates out of the sales model.

| 2025 mean absolute error in percentage points | Fitted | One for one | Previous | Training mean |
| --- | ---: | ---: | ---: | ---: |
| OMA | 6.569 | 7.917 | 3.001 | 1.678 |
| ASUR Mexico | 3.189 | 2.509 | 2.027 | 4.694 |
| Equal weight | 4.879 | 5.213 | 2.514 | 3.186 |
| Equal weight using May 2026 GDP for 2025 | 4.886 | 5.213 | 2.514 | 3.186 |

### Why the fitted response missed

The first regular GDP release put 2025 Q2 growth at 0.0%. Any response through zero then predicts no change. OMA went from 6,469,818 passengers to 7,201,450, **up 11.308%**, its largest miss. In 2025 Q1 ASUR Mexico went from 11,496,410 to 10,945,137 passengers, **down 4.795%**, while its fit gave +1.664%, a 6.459 point miss. Country output leaves out route changes, airline capacity, foreign demand and differences among destinations.

| Training diagnostic | Fitted log elasticity | Minimum after one deletion | Maximum | Sign reversal |
| --- | ---: | ---: | ---: | --- |
| OMA | 3.681 | 2.486 | 4.122 | No |
| ASUR Mexico | 2.071 | 0.854 | 2.519 | No |

### Protocol fixed on 18 December 2026

At `3a222d2` we selected OMA and ASUR Mexican operations before scoring. Fit [one log elasticity per firm](exposure.md) through zero on 2023 Q1 to 2024 Q4. Use year-on-year growth in quarterly terminal passengers and matching unadjusted real GDP. If incomplete, restrict training to the common full year 2024. Keep a sole complete company for illustration only. Both groups had all observations.

Reserve 2025 Q1 to Q4 and never refit. Average absolute errors equally over each firm's four quarters, then equally over firms. Require at least 0.50 point improvement against each of the three alternatives overall and lower error at each firm against each alternative. Within 10⁻⁹ point treat a firm comparison as a tie. The alternatives are same-quarter GDP, the previous observed quarterly year-on-year passenger change and the fixed 2023–24 mean of those changes. Passing would warrant further study only. No series from prior tests was used to choose a coefficient.

A common official vintage covering all 12 quarters could not be verified. We used the planned fallback of each quarter's first regular INEGI release. Take the original series, total GDP at market prices, quarterly year-on-year real change. Avoid the flash estimate, seasonal adjustment, quarter-on-quarter change and year-to-date column. The 2023 Q1 release uses 2013 prices. The [2018 base change, p. 31](https://www.inegi.org.mx/contenidos/saladeprensa/boletines/2023/SCNM/Act_SCNM_2018.pdf#page=31) supplies Q2 2023 at the new base. Each percentage uses the comparator in that release. The second pass substitutes only the four 2025 changes from [INEGI May 2026, p. 4](https://www.inegi.org.mx/contenidos/saladeprensa/boletines/2026/pibt/pib_Pconst2026_05.pdf#page=4), published 22 May. The original test rates were 0.8, 0.0, −0.1, 1.8. Later rates were 0.6, −0.1, −0.2, 1.7.

Use each group's quarterly operating results. Prefer comparable unrounded counts from the same report. ASUR Table 1 gives the Mexico row for each quarter. Exclude its Puerto Rico and Colombia operations. For OMA use the total passenger traffic row in the Spanish-language reports, including the airport breakdown total in Q3 2025. After encountering image tables in the English filings we located exact pairs in the original [quarterly reports](https://ir.oma.aero/reportes-financieros/). Replacing all 12 OMA growth rates with the printed one-decimal rates gives a pooled fitted error of 4.881 points, leaving the decision unchanged. OMA includes general aviation and ASUR excludes it. Both exclude transit. Compare growth within each group and avoid pooling levels.

The links below use release datelines. These dates need not be the earliest traffic announcement or the filing timestamp. GDP arrived after both companies' results in the first three test quarters. In Q4 it appeared on the same date as OMA and the day before ASUR. This is a retrospective comparison conditional on observed activity. The eight test cells share macro inputs and overlapping annual windows. They cannot establish causality, dependable forecasting, a link to revenue or a global parameter.

### Sources and checks

| Quarter | INEGI original series | OMA operating results | ASUR Table 1 |
| --- | --- | --- | --- |
| 2023-Q1 | [2023-05-26, p. 6](https://www.inegi.org.mx/contenidos/saladeprensa/boletines/2023/pib_pconst/pib_pconst2023_05.pdf#page=6) | [2023-04-26, p. 3](https://ir.oma.aero/wp-content/uploads/2026/11/Resultados_1T23_vf.pdf#page=3) | [2023-04-24](https://licitaciones.asur.com.mx/media/Informes%20Financieros/2023/1/ASUR-Airport-Cancun-Mexico-Earnings-Release-1Q23.pdf) |
| 2023-Q2 | [2023-08-29, p. 31](https://www.inegi.org.mx/contenidos/saladeprensa/boletines/2023/SCNM/Act_SCNM_2018.pdf#page=31) | [2023-07-28, p. 3](https://ir.oma.aero/wp-content/uploads/2026/11/2Resultados_2T23_vf.pdf#page=3) | [2023-07-24](https://licitaciones.asur.com.mx/media/Informes%20Financieros/2023/2/ASUR-Airport-Cancun-Mexico-Earnings-Release-2Q23.pdf) |
| 2023-Q3 | [2023-11-24, p. 7](https://inegi.org.mx/contenidos/saladeprensa/boletines/2023/pib_pconst/pib_pconst2023_11.pdf#page=7) | [2023-10-27, p. 3](https://ir.oma.aero/wp-content/uploads/2026/11/Resultados_3T23_vf.pdf#page=3) | [2023-10-23](https://licitaciones.asur.com.mx/media/Informes%20Financieros/2023/3/ASUR-Airport-Cancun-Mexico-Earnings-Release-3Q23.pdf) |
| 2023-Q4 | [2024-02-22, p. 6](https://www.inegi.org.mx/contenidos/saladeprensa/boletines/2024/pib_pconst/pib_pconst2024_02.pdf#page=6) | [2024-02-22, p. 4](https://ir.oma.aero/wp-content/uploads/2026/11/Resultados_4T23_vf1.pdf#page=4) | [2024-02-26](https://licitaciones.asur.com.mx/media/Informes%20Financieros/2023/4/ASUR-Airport-Cancun-Mexico-Earnings-Release-4Q23.pdf) |
| 2024-Q1 | [2024-05-23, p. 6](https://www.inegi.org.mx/contenidos/saladeprensa/boletines/2024/pib_pconst/pib_pconst2024_05.pdf#page=6) | [2024-04-24, p. 3](https://ir.oma.aero/wp-content/uploads/2026/11/Resultados_1T24_vf1.pdf#page=3) | [2024-04-22](https://licitaciones.asur.com.mx/media/Informes%20Financieros/2024/1/ASUR-Airport-Cancun-Mexico-Earnings-Release-1Q24.pdf) |
| 2024-Q2 | [2024-08-22, p. 6](https://en.www.inegi.org.mx/contenidos/saladeprensa/boletines/2024/pib_pconst/pib_pconst2024_08.pdf#page=6) | [2024-07-25, p. 3](https://ir.oma.aero/wp-content/uploads/2026/11/Resultados_2T24_vf.pdf#page=3) | [2024-07-23](https://licitaciones.asur.com.mx/media/Informes%20Financieros/2024/2/ASUR-Airport-Cancun-Mexico-Earnings-Release-2Q24.pdf) |
| 2024-Q3 | [2024-11-22, p. 6](https://www.inegi.org.mx/contenidos/saladeprensa/boletines/2024/pib_pconst/pib_pconst2024_11.pdf#page=6) | [2024-10-24, p. 3](https://ir.oma.aero/wp-content/uploads/2026/11/Resultados_3T24_vf.pdf#page=3) | [2024-10-22](https://licitaciones.asur.com.mx/media/Informes%20Financieros/2024/3/ASUR-Airport-Cancun-Mexico-Earnings-Release-3Q24.pdf) |
| 2024-Q4 | [2025-02-21, p. 4](https://www.inegi.org.mx/contenidos/saladeprensa/boletines/2025/pibt/pib_Pconst2025_02.pdf#page=4) | [2025-02-24, p. 4](https://ir.oma.aero/wp-content/uploads/2026/11/Resultados_4T24_vf.pdf#page=4) | [2025-02-24](https://licitaciones.asur.com.mx/media/Informes%20Financieros/2024/4/ASUR-Airport-Cancun-Mexico-Earnings-Release-4Q24.pdf) |
| 2025-Q1 | [2025-05-22, p. 4](https://en.www.inegi.org.mx/contenidos/saladeprensa/boletines/2025/pibt/pib_Pconst2025_05.pdf#page=4) | [2025-04-28, p. 3](https://ir.oma.aero/wp-content/uploads/2026/11/Resultados_1T25_vf.pdf#page=3) | [2025-04-22](https://licitaciones.asur.com.mx/media/Informes%20Financieros/2025/1/ASUR-Airport-Cancun-Mexico-Earnings-Release-1Q25.pdf) |
| 2025-Q2 | [2025-08-22, p. 4](https://www.inegi.org.mx/contenidos/saladeprensa/boletines/2025/pibt/pib_Pconst2025_08.pdf#page=4) | [2025-07-28, p. 2](https://ir.oma.aero/wp-content/uploads/2026/11/Resultados_2T25_vf-1-1.pdf#page=2) | [2025-07-22](https://licitaciones.asur.com.mx/media/Informes%20Financieros/2025/2/ASUR-Airport-Cancun-Mexico-Earnings-Release-2Q25.pdf) |
| 2025-Q3 | [2025-11-21, p. 4](https://en.www.inegi.org.mx/contenidos/saladeprensa/boletines/2025/pibt/pib_Pconst2025_11.pdf#page=4) | [2025-10-23, p. 10](https://ir.oma.aero/wp-content/uploads/2026/11/Resultados_3T25_vf.pdf#page=10) | [2025-10-22](https://www.sec.gov/Archives/edgar/data/1123452/000110465925101550/tm2529294d1_ex99-1.htm) |
| 2025-Q4 | [2026-02-23, p. 4](https://www.inegi.org.mx/contenidos/saladeprensa/boletines/2026/pibt/pib_Pconst2026_02.pdf#page=4) | [2026-02-23, p. 4](https://ir.oma.aero/wp-content/uploads/2026/11/Resultados_4T25_vf-1.pdf#page=4) | [2026-02-24](https://www.sec.gov/Archives/edgar/data/1123452/000110465926019172/tm267188d1_ex99-1.htm) |

The [snapshot](../../verification/airport_exposure.csv) holds the rates and counts used, with blank cells for out-of-scope revisions. The [independent calculation](../../verification/airport_exposure.py) uses 40-digit decimal arithmetic and checks both the pooled and firm hurdles. Supply the executable to compare the slopes, deletion ranges, predictions, errors and both test vintages to 10⁻⁹. Run offline from the project root.

```sh
cargo build --locked
python3 verification/airport_exposure.py --binary target/debug/simtick
python3 verification/airport_exposure.py --input OMA | target/debug/simtick exposure -
```
