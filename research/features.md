# What the sample projects exposed

Updated 19 December 2026. These are proposed changes, ordered by how easily the gap can invalidate a research conclusion and how many exercises it affects. The public examples establish use cases. They are not a survey or endorsements of Simtick. The [engine roadmap](../docs/roadmap.md) covers the wider research program.

## High priority

| Order | Change | Evidence and current boundary | Acceptance check |
| --- | --- | --- | --- |
| 2 | Add benchmark-relative sector constraints and exposure reporting | The [earnings screen](projects/earnings-yield/) picked only metals. A [sector shock](projects/sector-shock/) moved some capped weight into peers. [Industry-neutral research](https://www.aqr.com/-/media/AQR/Documents/Insights/Journal-Article/FAJ-LowRisk-Investing-Without-Industry-Bets.pdf#page=1) motivates a within-industry control. A maximum weight cannot guarantee a sector target. | Match a 60/40 sector benchmark at resets, rank inside sectors, report drift separately and reject a sector with no eligible names. An equal industry-wide shock on identical sector weights gives zero active gross return for that interval. |
| 3 | Connect dated membership, corporate actions and execution windows to saved CLI plans | The [capacity](projects/capacity/) example needs separate Rust code. The [rebalance](projects/rebalance-cost/) strategy pays a flat rate. [Two Sigma’s event sample](https://www.twosigma.com/articles/share-buybacks-a-brief-investigation/) needs historical constituents and announcements. [Point72’s trading role](https://job-boards.greenhouse.io/point72/jobs/8470606002) includes execution cost analysis. | Make one saved run reproduce announcement vs effective dates, splits, dividends, intended orders, participation, rejected or cancelled shares and spread, slippage and impact costs. The 50 million example must leave 3.75 million unfilled on each leg. |
| 4 | Add a separate signed-position account with short borrow, financing, cash and margin | [AQR’s long/short design question](https://www.aqr.com/Insights/Research/Alternative-Thinking/Key-Design-Choices-in-Long-Short-Equity) compares individual shorts and an index hedge. Two long-only backtests do not finance one another. | A 100 long / 100 short book with NAV 100 reports 200% gross and 0% net. Flat prices leave borrow and financing costs. Reject unavailable locates and exercise a margin breach. Preserve the existing long-only control. |

## Medium priority

| Order | Change | Evidence and current boundary | Acceptance check |
| --- | --- | --- | --- |
| 5 | Add changing valuation multiples and dated eligibility | Fixed positive P/E in [earnings yield](projects/earnings-yield/) makes the score static. | Move price with unchanged trailing earnings and verify the next eligible rank change. A split alone leaves the yield unchanged. Document negative earnings and missing reports. |
| 6 | Add a cross-project trial history and time-ordered validation | [Rule selection](projects/rule-selection/) verifies one declaration. The same winning rule cleared the hurdle in one draw and missed in another. | Preserve prior candidates, misses and failed jobs. Flag reused seeds or observation windows across projects. Store a cutoff and verify that revised or overlapping data cannot leak across it. |
| 7 | Separate currency hedging, active return and factor risk | [FX attribution](projects/fx-attribution/) explains local returns and currency translation. [Venn’s return](https://help.venn.twosigma.com/en/articles/1075638-what-is-factor-contribution-to-return-and-how-is-it-computed) and [risk](https://help.venn.twosigma.com/en/articles/1075637-what-is-factor-contribution-to-risk-and-how-is-it-computed) questions need distinct outputs. | Reconcile a priced hedge including carry and costs, compare two account currencies, and reconcile factor covariance plus residual risk to total variance on a known panel. A flat exchange rate is only a diagnostic. |
| 8 | Expand the company evidence to point-in-time sales and price feeds | [Passenger activity](projects/passenger-proxy/) was available before most GDP releases. Passenger growth cannot stand in for revenue. | Compare a frozen panel with information known at each cutoff, company revisions, separate price, volume and FX lines, and a rolling prior forecast. Reject releases that arrive too late. |
| 9 | Extend the project launcher to compare books and retain interrupted batches | The current launcher verifies completed batches and preserves partial files. Comparing two scenario copies still requires reading both reports. | Resume completed cases without repeating selection, match by seed and build, distinguish paired from unmatched changes, and block a cross-run estimate when the calendars differ. |

## Implemented in the library

| Feature | What now works | Remaining limits |
| --- | --- | --- |
| 1 | [Report vintages](projects/report-vintages/) separates publication, delivery, revisions and next-close fills. Compare [signal delay](projects/signal-delay/) for the original whole-month lag. | Two fields, one fictional calendar and one profitability rule in a Rust example. General plans still need field-level timing, exchange calendars and explicit missing-data policies. |

## Already added in this library

- [x] Provide nine reproducible research briefs, including a dated company comparison and a separate order-size example.
- [x] Validate inputs and check dependencies before launching selection. Preserve snapshots, run IDs, unsuccessful candidates, attribution and blind prompts. Verify a saved search without drawing another holdout.
- [x] Compare account sizes at constant currency volume, with an adverse final-price path and a no-trading check. Only the sample wrapper is new. The [existing fill model](../docs/research/execution.md) still owns all trade calculations.

Use a stable feature number in each [project declaration](README.md#add-a-research-question). Link every affected brief in its numbered row here. For each future project, keep a link to the question, a minimal input that reveals the gap, the missing or misleading output and a numerical acceptance test. Move a change to the completed list only when that test passes and a second reader has checked the claim.
