# Research behind Simtick

The [initial market question](synthetic-markets.md) distinguishes the scenario, random surprises and calculated quantities. These follow-up notes identify which published ideas the implementation uses, which assumptions are illustrative, and which questions remain open.

Start a new assumption with the [method review procedure](method-review.md). The [register](methods.json) links the reasoning to tests and the [company review](../reviews/2026-12-18-exposure.md) records challenges and results.

| Question | What to check in Simtick |
| --- | --- |
| [How can I test a company response?](exposure.md) | Fit one slope in log units and compare later periods with three controls. |
| [Can GDP explain airport traffic?](airport-exposure.md) | Check Mexican passengers at two operators, with initial and revised GDP. |
| [Does the rest of the car market track a make?](auto-demand.md) | Remove each make from the national totals before testing UK and Irish registrations. |
| [Does clothing inflation improve a sales estimate?](asia-activity.md) | Pair Japanese prices with customer growth at dated monthly cutoffs. |
| [Can sales fall when prices and volumes rise?](price-bridge.md) | Reconcile three consumer groups and check what their currency disclosures include. |
| [Can last quarter’s GDP predict wireless sales?](dated-sales.md) | Check earnings dates, price levels and GDP releases for two US issuers. |
| [How much do the example correlations miss?](dependence.md) | Compare GDP and FX separately and challenge the regional model in two windows. |
| [What changes in another account currency?](regional.md) | Check the quote direction, shared groups, carbon costs and portfolio returns. |
| [Does persistence hurt a frozen cap?](persistence.md) | Match expected sales and cumulative variance in 3,600 fresh pairs. |
| [What happens when only half a trade fits?](execution.md#what-if-only-part-of-the-order-fits) | Reconcile orders, unfilled amounts, fees, holdings and later sales. |
| [Which part of a worldwide scenario comes from data?](worldwide.md) | Check WDI coverage, mean log growth, shared shocks, provenance and cumulative stress. |
| [How do several economies reach one portfolio?](international.md) | Check demand exposures, common innovations, home currencies and USD returns. |
| [Does industry production track sales?](euro-sales.md) | Test same-quarter and lagged inputs for eight European economies. |
| [Does a fitted GDP response improve on GDP itself?](sector-output.md) | Compare three sectors in 173 complete economies. |
| [Which method estimates Indian sales more accurately?](india-sales.md) | Compare output growth with fitted sensitivities, test lagged inputs and check release dates. |
| [Can the same GDP shock cause different losses?](macro-paths.md) | Compare prescribed and conditional paths, sales and asset-factor routes, regimes and reverse stress. |
| [What if investors know the policy in advance?](stress.md) | Vary timing, exit and recovery. Separate a flood, supplier exposure, emissions and pass-through. |
| [When does a benchmark trade?](execution.md) | Check dated membership, reports, caps, liquidity, costs and corporate actions. |
| [What drove this saved return?](attribution.md) | Reconcile holdings, compounding and fee differences by phase and seed. |
| [Does the chosen cap clear a meaningful hurdle?](selection.md) | Fix the seed budget, challenge the decision in a second model and check holdout reuse. |
| [How does a carbon charge reach the share price?](scenarios-and-valuation.md) | Exposure, pass-through, growth, common shocks, fixed valuation multiples and the floor. Compare the cost base with the one used in MSCI Climate VaR. |
| [What if the same market loss hits different industries?](../reviews/2026-12-18-scenarios.md) | Compare common and industry sales shocks, the 40% cap and alternative ways of connecting macroeconomic scenarios to companies. |
| [Which firms bear a common contraction?](sector-sensitivity.md) | Compare one-for-one sales growth with hypothetical industry sensitivities, including matched market losses. |
| [How do extremes and persistence differ?](return-diagnostics.md) | Compare a monthly shuffle to a quarterly shuffle at equal log variance and check the effect of the price floor. |
| [What does the portfolio comparison measure?](portfolio-methods.md) | Cascading caps, announcement and trade timing, one-way turnover, costs, drawdown and concentration. |
| [How much evidence does a simulation provide?](controlled-experiments.md) | Pairing, Monte Carlo uncertainty, sensitivity to assumptions, search bias and what fresh seeds can establish. |
| [How can another agent check the analysis?](reproducibility.md) | Evidence preservation, independent review, failure handling and tests of the tests. |

## Decisions that change interpretation

1. A shock in this model applies to specified economic inputs. Scenarios have no assigned real-world probability. MSCI's [physical risk guide, chapter 6](https://www.msci.com/downloads/web/msci-com/research-and-insights/paper/physical-risk-guide-for-asset-owners-and-asset-managers/MSCI%20Physical%20Risk%20Guide%20for%20AO%20and%20AM.pdf#page=30) discusses why multiple possible futures matter.
2. The [MSCI stress example](https://www.msci.com/research-and-insights/blog-post/macro-scenarios-in-focus-assessing-portfolio-resilience-to-ai-and-geopolitical-risks) combines macro assumptions with views about transmission across industries. Simtick's starting model has a common sales trend, industry shocks and distinct firm exposures. It lacks an estimated macro model. Calling a phase a recession does not calibrate that model.
3. A single control comparison isolates the declared change at fixed assumptions. A second comparison can show whether that effect depends on a different assumption. The [cost interaction lesson](../lessons/cost-sensitivity.md) uses the same histories for both pairs.

The notes link to source documents and articles. The [public WDI extract](worldwide.md#source-and-coverage), [Indian sector observations](india-sales.md), [Eurostat panel](euro-sales.md), [sector output panel](sector-output.md), [wireless releases](dated-sales.md) and [ECB quotes](dependence.md) contain economic inputs. The project includes no proprietary index constituents or historical stock return series.
