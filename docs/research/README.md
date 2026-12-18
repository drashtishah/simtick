# Research behind Simtick

The [initial market question](synthetic-markets.md) distinguishes the scenario, random surprises and calculated quantities. These follow-up notes identify which published ideas the implementation uses, which assumptions are illustrative, and which questions remain open.

| Question | What to check in Simtick |
| --- | --- |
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

The notes link to source documents and articles. No proprietary index constituents, return series or research datasets are bundled.
