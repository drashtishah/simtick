# How did three consumer groups raise prices and still report lower sales?

All three reported higher prices and positive volume or mix in 2025. Their reported sales fell by 0.3% to 3.8%. Restoring each company's entire currency line brings the arithmetic within 0.015 percentage point of each reported change. **We cannot score the planned test of exchange rates alone.** Nestlé and Danone include other effects in that line.

## What we fixed before looking up the figures

On 18 December 2026, starting at `3a222d2`, we chose Nestlé, Danone and Unilever. Compare the year ended 31 December 2025 with 2024 on each group's comparable basis. Score the first full-year results releases only, with equal weight per group. Exclude segments, national figures, interim periods and earlier holdouts. Take all three once, without fitting, inferred balancing items or replacements.

Reconstruct reported sales growth from pricing, volume including mix, changes in the businesses consolidated, other disclosed effects and foreign exchange (FX). Add contributions expressed in percentage points. Compound sequential percentage changes. The control omits FX alone. Require every absolute gap to be at most 0.30 percentage point and mean absolute error to fall by at least 0.50 point versus the control. These are local tolerances. Withhold the verdict for a missing input or unclear convention. Check the next annual report or filing, then a comparable later table if needed, through 18 December 2026. Never fill a gap or rescore with later data.

## What the published lines do explain

This additional comparison removes and restores the **whole currency line**. Mean absolute error falls from 5.582 to 0.005 percentage point. The figures below are percentages, with signed gaps in percentage points. The first two rows use additive contributions. Unilever compounds the factors shown below.

| Group | Price | Volume or mix | Scope | Other | Currency line | Without line | With line | Reported | Gap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Nestlé | 2.8 | 0.8 | 0.1 | — | −5.7 | 3.700 | −2.000 | −2.0 | 0.000 |
| Danone | 1.8 | 2.7 | −0.4 | 0.6 | −5.0 | 4.700 | −0.300 | −0.3 | 0.000 |
| Unilever | 2.0 | 1.5 | +0.6 and −1.8 | — | −5.9 | 2.247 | −3.786 | −3.8 | +0.014 |

- **Nestlé.** Price plus real internal growth gives 3.6%. Adding 0.1 and subtracting 5.7 gives −2.0%. Substituting the separately rounded organic subtotal of 3.5% gives −2.1%. Real internal growth values volumes at prior prices and includes product mix. The exchange line can also contain pricing above roughly 2% per month in high inflation economies and adjustments for excluded markets.
- **Danone.** Price plus volume and mix gives 4.5%. Add a separate 0.6 point for hyperinflation. The −5.0 line combines exchange rates and other adjustments including IAS 29, the accounting rule for hyperinflation. Like-for-like figures use the same projected exchange rate for both years.
- **Unilever.** The two printed components give the published 3.5% underlying growth. Use that rate once. The full calculation is 100 × (1.035 × 1.006 × 0.982 × 0.941 − 1) = −3.785740498%. Adding all those rates would give −3.6%. Treating price and volume themselves as sequential factors instead gives −3.758% overall. The −5.9% currency line includes extreme price increases. As a sensitivity check, replace that whole factor with the two printed factors, 1.005 for extreme prices and 0.937 for exchange rates. Retaining just the former gives +2.758%, retaining both gives −3.716%. Rounded parts need not reproduce their subtotal.

**Try it by hand.** Sales of 100 rise 10% to 110. A subsequent 10% translation loss leaves 99, a 1% decline. Two contributions of +10 and −10 points measured on the original 100 cancel. A zero currency change leaves the control unchanged.

## Did later disclosures change the figures?

The March documents repeat all six price and volume figures to one decimal. Of 28 numeric fields in the three original rows, 24 could be compared and all 24 agreed at printed precision. Nestlé's March tables repeat 2025 sales, price, real internal growth and organic growth. They leave 2024 sales, scope, currency and reported growth unchecked. Repeated disclosures share an issuer and can conceal smaller revisions.

1. **Nestlé, Switzerland.** [19 February results, p. 1](https://www.nestle.com/sites/default/files/2026-02/full-year-results-press-release-2025-en.pdf#page=1), group summary, CHF 91,354m to 89,490m. See [February definitions, pp. 1–3](https://www.nestle.com/sites/default/files/2026-02/nestle-group-alternative-performance-measures-february-2026-en.pdf#page=3). The [Annual Review, PDF p. 38](https://www.nestle.com/sites/default/files/2026-02/annual-review-2025-en.pdf#page=38) also quotes the −5.7% effect. The [annual report calendar](https://www.nestle.com/media/mediaeventscalendar/allevents/2025-annual-report) dates it to the same 19 February release. Use the dated [23 March reorganisation](https://www.nestle.com/media/news/2025-operating-segments-information-products-restated) and its [restatement, appendices 4 and 5](https://www.nestle.com/sites/default/files/2026-03/nestle-group-restatements-2025.pdf), §3.1 restated sales total and full-year operating segment table, Total Group.
2. **Danone, France.** [20 February results, pp. 2 and 7](https://www.danone.com/content/dam/corp/global/danonecom/investors/en-all-publications/2026/pressreleases/danonepr200226.pdf#page=7), annual sales text and FY reconciliation row, EUR 27,376m to 27,283m. Compare the [4 March filing, §2.2](https://www.danone.com/content/dam/corp/global/danonecom/investors/en-all-publications/2026/registrationdocuments/danoneurdaccessible.pdf#page=49), consolidated sales and the reconciliation on p. 49.
3. **Unilever, UK.** [Unilever 2025 results, p. 12](https://www.unilever.com/files/ir-q4-2025-full-announcement.pdf#page=12), 12 February, full-year total and compounding rule. See also pp. 2 and 13 for price and volume. Continuing operations exclude Ice Cream in both years, EUR 52,479m to 50,503m. Compare the [12 March publication notice](https://www.sec.gov/Archives/edgar/data/217410/000021741026000009/a2026-03x12xara2025annou.htm) and [Annual Report, PDF pp. 15 and 44](https://www.unilever.com/files/unilever-annual-report-and-accounts-2025.pdf#page=44), Group column for 2025 vs 2024.

All document dates above are in 2026. Accessed 18 December 2026. The [six rows](../../verification/price_bridge.csv) transcribe selected numeric facts. Blank cells mean no separate entry in the comparison. The linked reports remain with their publishers. No redistribution rights to the reports are assumed.

Run `python3 verification/price_bridge.py` offline. The [check](../../verification/price_bridge.py) uses exact fractions until display, checks each reported growth rate against the ratio of sales levels, tests the limits and changes a later price to verify that original results stay fixed.

Issuer pricing differs from a household inflation index. Mix can change even at constant unit sales. These global groups earn revenue in many countries. This one-year accounting comparison cannot identify demand, forecast growth or calibrate currency paths.
