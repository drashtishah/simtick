# Can clothing inflation help estimate UNIQLO Japan sales?

**Adding clothing inflation to the previous month’s customer growth made the average miss 0.785 percentage point larger.** Inflation helped compared with assuming the previous year’s average change in spending per customer. It still missed the required gain over each of three controls. Keep this as a historical comparison for one brand. Leave the simulator unchanged.

| Mean absolute error in percentage points | Jan–Jun 2025 | Jul–Dec 2025 | All 12 months |
| --- | ---: | ---: | ---: |
| Prior customers compounded with prior clothing CPI | 8.784 | 11.335 | 10.060 |
| Prior nominal sales | 7.483 | 11.833 | 9.658 |
| Prior customers alone | 8.617 | 9.933 | 9.275 |
| Prior customers compounded with average 2024 spend growth | 9.647 | 13.217 | 11.432 |
| Average 2024 sales growth, diagnostic | 3.850 | 9.778 | 6.814 |

The best estimate in this set simply repeated 10.317% every month. October illustrates the difficulty of following last month’s activity. September customer numbers fell 3.3% year on year. With 2.5% inflation that implied a sales decline of 0.8825%. [October sales rose 25.1%](https://www.marketscreener.com/news/fast-retailing-uniqlo-monthly-sales-information-of-japan-october-2025-ce7d5cdcd98ff423). Omitting October from the score lowered the CPI error to 8.612 points, still above the 7.536 for customers alone. That ordering held for each of the 12 single omissions. Each omission drops one error and keeps the following month’s information intact.

## What was fixed before retrieval?

On 18 December 2026, before retrieving either series, we chose Fast Retailing’s UNIQLO Japan same stores plus online, in yen, with all changes against the same month a year earlier. We froze the arithmetic means of the twelve monthly growth rates from January to December 2024, skipping fiscal half and full year columns. Sales growth averaged 10.3167% and growth in spending per customer averaged 5.2167%.

At the end of each calendar month in 2025 in Japan, estimate that month’s unreported nominal sales growth. Use the preceding calendar month’s reported customer growth compounded with national clothing and footwear CPI growth. The planned fallback to all-items CPI proved unnecessary. Prior observations advance each month, including within 2025. Require all 12 pairs with dated inputs by the decision and outcomes disclosed later. Keep unusual weather, holidays and sales campaigns. We fitted no slopes and made no adjustments after scoring.

The proposed rule had to lower mean absolute error by at least 0.50 percentage point against **each** of repeating prior sales growth, repeating prior customer growth, and compounding prior customer growth with 2024 average spend growth. This local threshold, the average sales diagnostic, both halves and the deletion checks were fixed in advance. These historical results already existed when we chose the question. Retire this holdout after the comparison.

## Try it by hand

With 10% more customers and a 5% rise in the price of an unchanged purchase, 110 purchases at ¥105 total ¥11,550 against ¥10,000 before. That is 15.5% growth. Zero inflation leaves customer growth unchanged.

For 31 January 2025, the December customer index of 111.0 was public by [9 January](https://www.marketscreener.com/quote/stock/FAST-RETAILING-CO-LTD-6491478/news/Fast-Retailing-UNIQLO-Monthly-Sales-Information-of-Japan-December-2024-48711644/). The [24 January CPI, table 3](https://www.e-stat.go.jp/stat-search/file-download?fileKind=2&statInfId=000040241769#page=2) showed 2.9% clothing inflation. The estimate was 100 × (1.110 × 1.029 − 1) = 14.219%. [January sales](https://in.marketscreener.com/quote/stock/FAST-RETAILING-CO-LTD-6491478/news/Fast-Retailing-UNIQLO-Monthly-Sales-Information-of-Japan-January-2025-48945426/) grew 8.6%, disclosed on 4 February. The absolute miss was 5.619 points.

Run `python3 verification/asia_activity.py` offline. The [script](../../verification/asia_activity.py) checks dates, missing observations, the half-point boundary, late inputs, target leakage and the [snapshot](../../verification/asia_activity.csv). It prints every estimate, error and omission. The three issuer indices use 100 for the same month a year earlier. Subtract 100 from each. CPI is already a percentage change. For each month the script allows ±0.05 point on each reported issuer value and checks whether multiplying customers by average purchase could give reported sales.

The dated copies establish when a prior input was available. A later copy of the target only gives an upper bound on its first publication date. The date guard catches conflicting dates but cannot prove the absence of earlier disclosures. Treat this as a historical reconstruction.

## Which releases support the numbers?

Accessed 18 December 2026. The CSV links the evidence by observation month. Blank CPI fields fall outside December 2024 through November 2025, the twelve required lags.

- **Fast Retailing**. Cross-check the first three rows of [year to August 2024, p. 1](https://www.fastretailing.com/eng/ir/monthly/pdf/MonthlySales_2024_en.pdf), [Fast Retailing Japan, year to August 2025, p. 1](https://www.fastretailing.com/eng/ir/monthly/pdf/MonthlySales_2025_en.pdf) and [year to August 2026, p. 1](https://www.fastretailing.com/eng/ir/monthly/pdf/MonthlySales_2026_en.pdf). Directly operated stores qualifying for the comparison and online sales are included. Franchises, other brands and foreign operations are excluded. Store membership can change. All 72 figures match dated evidence. The [issuer archive](https://www.fastretailing.com/eng/ir/monthly/) retains fiscal summaries. The CSV uses dated copies of the issuer’s releases on MarketScreener and contemporaneous FASHIONSNAP tables for January, March, June and November 2024 and March 2025. Dates record when the values were demonstrably available. A press date can be later than first disclosure. We extracted numerical facts, with no redistribution of original reports.
- **Statistics Bureau, Ministry of Internal Affairs and Communications, Japan**. Use [2020-base national monthly releases](https://www.e-stat.go.jp/stat-search/files?cycle=1&layout=datalist&page=1&tclass1=000001150149&toukei=00200573&tstat=000001150147), page 2, table 3, 被服及び履物, unadjusted change from the same month a year earlier. Skip the parenthesised prior value. All twelve match the later [December 2025 national report, table 1](https://www.e-stat.go.jp/stat-search/file-download?fileKind=2&statInfId=000040395504#page=7). Avoid the [retroactive 2025 base](https://www.stat.go.jp/english/data/cpi/2025plan.html). The [Bureau’s terms](https://www.stat.go.jp/english/info/riyou.html) cover numerical data. Calculations here are our own.

The [December 2025 press copy](https://www.fashionsnap.com/article/2026-01-08/monthly-achievement-25-december/) also reports indices of 93.4 for sales, 89.8 for customers and 104.0 for spend.

Two conflicts matter for reproduction. The [December 2024 English commentary](https://www.fastretailing.com/eng/ir/monthly/pdf/comment2025_08_en.pdf#page=1) gives 11.5%. The original table and fiscal summary both give 15.3%. Customer growth of 11.0% and spend growth of 3.9% imply 15.329%, so we used the table.

On 2 April 2025 the issuer [displayed the prior year’s March figures](https://www.fastretailing.com/eng/ir/news/2504021800.html) from 15:30 to about 16:40 Japan time. The [stale copy](https://www.marketscreener.com/quote/stock/FAST-RETAILING-CO-LTD-6491478/news/Fast-Retailing-UNIQLO-Monthly-Sales-Information-of-Japan-March-2025-49505395/) shows sales down 1.5%. Use the corrected 11.5% increase confirmed by [4 April](https://www.fashionsnap.com/article/2025-04-04/monthly-achievement-2025-march/), before the next decision. In an extra check after scoring, substituting the stale figures changes the March target and April inputs. The CPI error rises to 10.218 points and the rule still fails. The stale numbers also reconcile internally, so arithmetic alone would miss the error.

Archived copies cannot rule out every correction. A date alone cannot tell us what an investor saw in the first minutes after publication. The national price survey has a separate publisher and could include prices at these stores. Customer counts include online business. Spending also moves with discounts, items per purchase and product mix. Twelve adjacent observations for one brand cannot establish a general pricing response or validate an Asian sales model.
