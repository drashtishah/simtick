# What can a paired experiment tell us?

Suppose a 40% cap raises net return by one percentage point on average. How much did that result vary across fictional histories? How precisely did we estimate the mean? Would the conclusion survive another model of trading costs? Each question needs different evidence.

## What Simtick holds fixed

The [plan](../../src/experiment.rs) names the question, hypothesis, primary measure and seeds. For a rule comparison, [the runner](../../src/cli/run.rs) uses one market history twice. For a scenario comparison it holds the rule fixed and checks market, sector and company shocks against each other month by month. A single changed field can replace an entire scoring formula or a sequence of carbon prices. The result measures the combined change in that field.

Each seed contributes one full-period difference, variant minus control. Months and phases within that history share earlier events and holdings. Counting them again as independent trials would exaggerate the sample size. A positive difference means a larger value, which for maximum drawdown means a deeper loss.

Pairing preserves a useful comparison even when it fails to improve precision. The variance of a difference is the sum of the two variances minus twice their covariance. Shared shocks help precision when the outcomes move together and hurt when they move oppositely. A ranking cutoff can abruptly change holdings. [Glasserman and Yao (1992)](https://business.columbia.edu/sites/default/files-efs/pubfiles/4261/glasserman_yao_guidelines.pdf) examine the conditions under which common random numbers help.

## How to read uncertainty

For independent draws from the same fixed model with finite variance, let `d[i]` be the paired difference and `m` its average across `n` seeds. Distinct seed IDs alone cannot establish that a researcher picked histories without looking at results.

| Question | Calculation |
| --- | --- |
| How widely did the differences vary? | Sample standard deviation `s = sqrt(sum((d[i] - m)^2) / (n - 1))` |
| How much would the estimated mean vary across fresh batches of the same size? | Estimated Monte Carlo standard error `s / sqrt(n)` |

With one seed both estimates are undefined. With several identical differences both are zero. Check whether all shock scales were zero, the cap never bound, or the sampled histories simply produced the same difference. The sign-count tolerance in [analysis](../../src/analysis/README.md) leaves the raw differences intact.

For example, differences of −1, 1 and 3 percentage points give a mean of 1, a sample standard deviation of 2 and a standard error of about 1.15 percentage points. Three paths give little information about rare losses. See [Morris, White and Crowther (2019), Table 6](https://discovery.ucl.ac.uk/id/eprint/10066118/1/2019%20-%20Morris%20-%20simulation%20studies%20tutorial%20-%20stat%20med.pdf#page=13) for the corresponding calculation for a mean.

## Proposed checks for a study

1. **Plan the precision.** Choose an acceptable standard error in the primary measure's units. Use a separate pilot to estimate `s`, then plan at least `max(2, ceil((s / target)^2))` fresh pairs. Revisit any pilot with zero observed dispersion to see whether the method could miss an infrequent event. Fix the batch before viewing its results. Report the achieved error even if it misses the target.
2. **Look for interactions.** Repeat the cap comparison at both 0 and 25 basis points of trading cost, using the same seeds throughout. These are illustrative choices. For each seed subtract the cap effect at zero cost from its effect at 25 basis points. Summarize those differences across seeds. A single comparison isolates a local effect but can miss a reversal elsewhere, as explained by [Saltelli and Annoni (2010)](https://www.andreasaltelli.eu/file/repository/PublishedPageNumbers.pdf).
3. **Keep the search visible.** Log every cap, phase, metric and scenario examined. Label a winner selected from that search exploratory. Freeze its specification and evaluate it once on unused seeds. [Harvey, Liu and Zhu (2016), working paper version](https://www.nber.org/system/files/working_papers/w20592/w20592.pdf) study multiple testing across financial factors. Their empirical cutoffs cannot be transferred directly to these simulations. [MSCI's FactorLab example, slide 80](https://www.msci.com/documents/1296102/41604730/MSCI%2BShenzhen%2BAnalytics%2BSeminar_November%2B29%2C%2B2023.pdf#page=80) illustrates the selection problem with a grid of weights for short- and long-term alpha signals.
4. **Challenge the model separately.** Fresh seeds still assume the same valuation and execution rules. Check whether the conclusion relies on immediate fills at observed closing prices. Compare a delayed signal using `simtick example lag`. [MSCI's Physical Risk Guide, page 36](https://www.msci.com/downloads/web/msci-com/research-and-insights/paper/physical-risk-guide-for-asset-owners-and-asset-managers/MSCI%20Physical%20Risk%20Guide%20for%20AO%20and%20AM.pdf#page=36) illustrates the broader practice of challenging assumptions with complementary scenarios. A small standard error says nothing about the probability of a policy change or the accuracy of a fictional price model.

## What a holdout answers

The [search command](../../src/cli/README.md#compare-candidates-and-check-the-selection) estimates the selected rule's effect against its control using a single new sample. This interpretation assumes independent histories, a fixed generator and a rule frozen before looking at the holdout. The standard error describes sampling uncertainty conditional on that choice. It omits variation from rerunning the whole selection process. See [the null experiment](../reviews/2026-12-16/search-and-units.md) for a repeated search.

[White (2000)](https://doi.org/10.1111/1468-0262.00152) studies selection among many competing models. [Dwork and colleagues (2015)](https://pubmed.ncbi.nlm.nih.gov/26250683/) study adaptive reuse of holdout data. Simtick implements neither White's test of predictive superiority nor a reusable holdout mechanism. A claim that the chosen cap beats all the other caps requires a separate design. Keep unsuccessful searches in the record.
