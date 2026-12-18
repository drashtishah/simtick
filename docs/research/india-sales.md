# Does fitting sector sensitivity improve Indian sales estimates?

**Keep the simpler benchmark for now.** In this small retrospective check, the fitted response had a higher four-quarter mean absolute error than the one-for-one rule in each group. It beat the one-for-one rule in both groups in April–June 2025. This is too little evidence for an investment signal or a permanent estimate of industry exposure.

## What can be compared?

The [India stress study by Górnicka, Ogawa and Xu, p. 10](https://www.imf.org/-/media/files/publications/wp/2021/english/wpiea2021278-print-pdf.pdf#page=10) motivates the one-for-one benchmark. The [regression in Caceres et al., p. 16](https://www.imf.org/-/media/files/publications/wp/2020/english/wpiea2020238-print-pdf.pdf#page=16) models revenues relative to assets using sector responses to multiple variables. Here the dependent variable is growth of **aggregate sales** of listed non-government non-financial firms. The fitted case uses one predictor, no firm effects, no assets and no intercept. It is an illustrative alternative.

- [RBI Handbook, Table 154, rows 3 and 6](https://www.rbi.org.in/scripts/PublicationsView.aspx?id=23328) gives quarterly current-price gross value added in ₹ crore on the 2011–12 series. [MoSPI, Statement 3, lines 2.1 and 3.1](https://www.mospi.gov.in/sites/default/files/press_release/GDP_PR_Q1_2025-26_29082025.pdf#page=8) supplies the last quarter. Both were published on August 29, 2025. The overlapping Q1 levels match. Use nominal figures throughout.
- Manufacturing GVA and listed manufacturing sales have different coverage. For non-IT services use the trade, hotels, transport, communication and broadcasting GVA category as an explicitly imperfect proxy. GVA is value added, while sales include purchased inputs. Company membership varies and listed-company results can enter [national accounts estimates](https://www.pib.gov.in/PressReleasePage.aspx?PRID=2161834&lang=1&reg=3). The two sides may share source data.
- The [input table](../../verification/india_sales.csv) identifies the publication date and RBI release number for every sales growth figure. A quarter is labelled by the fiscal **start** year. Thus 2023Q1 means April–June 2023. Sales and GVA growth compare the same quarter a year earlier. The timing experiment uses GVA growth one quarter earlier, with the fitted slope frozen.

## What was withheld?

Fit on the four quarters of FY2023–24. [RBI August 2023](https://rbi.org.in/scripts/BS_PressReleaseDisplay.aspx?prid=56288) gives Q1 services, [November 2023](https://rbi.org.in/scripts/BS_PressReleaseDisplay.aspx?prid=56823) gives Q1 manufacturing and Q2, and [June 2024](https://rbi.org.in/scripts/BS_PressReleaseDisplay.aspx?prid=58093) gives Q3 manufacturing and Q4. The [February 2025](https://rbi.org.in/scripts/BS_PressReleaseDisplay.aspx?prid=59838) comparison gives Q3 services. That source came out after the first test quarter's sales release. The [August 2024 summary](https://rbi.org.in/scripts/BS_PressReleaseDisplay.aspx?prid=58604) gives sector shares without corresponding sector growth rates. Leave its sales blank and keep the output level needed for later comparisons.

Withhold the next four observations, July 2024 through June 2025. Check the sales highlights referring to Table 2A in [November 2024](https://rbi.org.in/scripts/BS_PressReleaseDisplay.aspx?prid=59212), [February 2025](https://rbi.org.in/scripts/BS_PressReleaseDisplay.aspx?prid=59838), [June 2025](https://rbi.org.in/scripts/BS_PressReleaseDisplay.aspx?prid=60680) and [August 2025](https://rbi.org.in/scripts/BS_PressReleaseDisplay.aspx?prid=61085). **The data vintage follows the test outcomes.** Only the outcomes were held out of the fit. This cannot reproduce a decision at the time, even with a lag. A prospective evaluation needs contemporaneous releases and a fresh period.

## Reproduce the calculation

Run `python3 verification/india_sales.py` offline. The [calculation](../../verification/india_sales.py) uses exact ratios for the fit. Let x be 100 × (current GVA / year-earlier GVA − 1) and y the reported percentage sales growth. Compare x, the fitted b × x with b = Σxy / Σx², and the training mean of y. For July–September 2024, manufacturing gives 100 × (1,010,480 / 977,712 − 1) = 3.3515% against 3.3% sales growth. The fitted estimate is 1.0937%.

| Four-quarter test | Slope | One-for-one MAE | Fitted MAE | Training mean MAE | Lagged input MAE |
| --- | ---: | ---: | ---: | ---: | ---: |
| Manufacturing | 0.3263 | 2.051 | 3.526 | 2.313 | 3.670 |
| Non-IT services proxy | 0.8090 | 2.297 | 3.166 | 3.175 | 3.460 |

Mean absolute errors are in percentage points. The script checks that replacing every test outcome leaves the fitted slope unchanged, rejects all-zero training inputs and reports quarterly predictions and RMSE. The empirical reviewer found that removing October–December 2024 reverses the ranking of the manufacturing benchmark and the training mean. Their errors become 2.042 and 1.692 points respectively. Keep the complete test set. Never feed a year-on-year percentage directly into a Simtick monthly phase.
