# Industry evidence and international markets

18 December 2026 · Base `ac534388ac417e51b948bca6bef12bcb04084264`

## Industry transfer protocol

18 December 2026. Fixed before calculating errors. This is retrospective validation on published series. Later releases can revise earlier numbers. It cannot simulate an investment decision at the time.

**Quarterly sales question.** Does sector production improve on the one-for-one GDP rule for sales in the same quarter? Use unadjusted Eurostat quarterly indices for manufacturing (C), food products (C10) and motor vehicles (C29) in Germany, France, Italy, Spain, Poland, Czechia, Sweden and Portugal. Require common coverage and flag missing data. Use turnover at current prices divided by the matching producer price index as a proxy for sales volume. Compare its year-on-year percent change with chain-linked GDP growth, production growth for the same industry and the mean target growth in training. Use the same raw adjustment, interval and units for inputs and outcomes. If coverage prevents the comparison, record a change before scoring and retain the exclusions.

Collect 2014Q1–2024Q4 levels. Train on 2015Q1–2020Q4, reserve 2021Q1–2024Q4. Score absolute error in percentage points with equal weights across test periods and complete economy-industry pairs. Also report each industry separately, lag the two variable inputs one quarter as a timing check and compare the simple rules against a fitted training-only slope through zero. Require the sector rule to cut average error by at least 0.5 percentage point against both the one-for-one GDP and the constant control, and win against both for a majority of complete pairs, before recommending more work on that rule. Reject any suggestion of a proven forecast.

**Global output question.** Independently use all WDI economies with complete 2015–24 annual GDP and real value-added growth in agriculture, manufacturing and services. Compare GDP, the training mean and a through-zero fitted GDP slope on the same split, units and weighting. Apply the same 0.5 point and majority hurdle to the fitted slope. Report exclusions. This checks output relationships. It leaves the link to company revenue open.

## Research decision

The two new claims are [euro_sales](../research/euro-sales.md) and [sector_output](../research/sector-output.md). The first uses 2026 Eurostat releases. The second uses the 16 November 2026 WDI bulk release for all four series. The individual indicator downloads were unreliable, so the analysis uses the consistent bulk vintage. Keep the separate December GDP vintage for the existing simulator. Both checks run offline. Regenerating each extract from its public source files reproduced the tracked CSV exactly. The sample, split and thresholds were specified before scoring. The protocol is recorded alongside the results, without a prior public registration.

- **Economic measurement.** An independent Decimal calculation from the source files matched the reported errors, 44 confidential Swedish food quarters and 44 incomplete WDI economies. Training used only the first six years. The three European industry rows overlap. Deflated turnover is an approximation, production can share inputs with it, and value added contributes to GDP.
- **Numerical challenge.** The same-quarter production rule passed in Europe, winning 22 of 23 pairs. Lagged production lost overall. Subsequent checks excluding Sweden and Czechia and scoring only 2022–24 are exploratory. In the global comparison the fitted rule won 193 of 519 pairs. Removing Guyana changes the sign of the small advantage over GDP. Uzbekistan's extreme training growth is retained. Both sensitivity checks are available with `--details`.
- **Research director.** A fresh reader found no mismatch with the protocol. An exploratory check omitting the separate vehicles row left 14 of 15 wins, though vehicles remain in broad manufacturing. Retain the same-quarter result as a reason to test independent sales observations. Reject the fitted output slopes as automatic company parameters. Neither comparison estimates investor forecasts.
- **Open question.** Obtain earlier releases and independently measured firm sales, including economies outside Europe. Freeze a new time period and keep release timing, prices and currency definitions consistent. Do not tune against the 2021–24 observations.

Reviews were local. Automatic approval review had rejected sharing unpublished code through the external Google CLI. No raw review sessions or private run artifacts are included.
