# Simtick improvement queue

Ordered from the [scenario evidence review](reviews/2026-12-18-scenarios.md) and the [eight perspectives](reviews/2026-12-18-perspectives.md). This is an engineering and research queue. Each proposed economic assumption needs its own comparison before adoption. Check off only demonstrated outcomes.

## Worldwide generation in 0.7.0

- [x] Provide [fictional, GDP-calibrated and stress modes](research/worldwide.md) with one economy or aggregate per scenario. Preserve the input vintage, rates and shared shocks for reproduction. [Checks and independent review](reviews/2026-12-18-worldwide.md) cover all available profiles.

## Industry checks and multi-country portfolios in 0.8.0

- [x] Compare [industry production with sales](research/euro-sales.md) in eight European economies and [GDP with real sector value added](research/sector-output.md) in 173 complete economies. Same-quarter production passed the retrospective threshold. Lagging it changed the result. Fitted GDP slopes missed both criteria.
- [x] Generate [joint country and currency paths](research/international.md) with explicit sales exposures, one USD account and an inspectable return split. See the [protocol and independent review](reviews/2026-12-18-international.md). Correlations and FX parameters remain hypothetical.

## Independent validation and market mechanics in 0.9.0

- [x] Compare advance and third GDP estimates with lagged [US wireless sales](research/dated-sales.md) at dated cutoffs. Prior firm growth was closer in all four cases. The later CPI extract and two-quarter sample limit the finding.
- [x] Measure [annual country and monthly FX correlations](research/dependence.md) separately and check stress windows. Offer [regional innovations and other account currencies](research/regional.md) as optional scenarios. The second factor passed the euro–pound screen and failed the German–French screen.
- [x] Run [3,600 fresh pairs](research/persistence.md) at matched cumulative log variance and expected sales. The cap advantage fell 5.715 bp, short of the 10 bp decline threshold. Later monthly risks also changed.
- [x] Support [partial rebalances](research/execution.md#what-if-only-part-of-the-order-fits) in the research account. Check amounts across holds, cancellation, fees, SEC spread observations and a dated split and dividend. See [independent checks](reviews/2026-12-18-validation.md).

## Company activity and economic exposures in 0.10.0

- [x] Add a reusable [conditional exposure check](research/exposure.md) and compare [two Mexican airport groups](research/airport-exposure.md) with initial and revised GDP. Prior passenger growth was closer overall.
- [x] Separate [group pricing, volume and translation](research/price-bridge.md). Withhold the FX-only verdict where companies combine effects. Check dated [Japanese retail activity](research/asia-activity.md) and [UK and Irish make registrations](research/auto-demand.md). The proposed adjustments missed their thresholds.
- [x] Record the [independent source, arithmetic and engine reviews](reviews/2026-12-18-exposure.md). Retain the existing defaults. These four panels are closed to tuning.

## Hedge fund research projects

The [sample library](../research/README.md) connects nine worked examples to [numbered feature requests](../research/features.md). The [newest case](../research/projects/report-vintages/) tests publication times, delivery delays and corrections on synthetic reports. Apply the [question and regression workflow](../research/README.md#add-a-research-question) next to matching a 60/40 sector benchmark, checking drift and rejecting an empty eligible sector. See the [library review](reviews/2026-12-19-research-library.md) and [timing review](reviews/2026-12-19-report-vintages.md).

## Open research and engineering priorities

1. **Separate sales volume from currency translation.** Find firms with separately disclosed FX, scope, volume and price contributions and consistent regional coverage. Freeze a new panel, reporting dates and a later comparison before scoring. Require comparable registration definitions before a factory-new comparison.
2. **Separate common currency and timing effects.** Compare the factor settings on a fresh window using a second quote currency to check shared dollar exposure. For persistence, add a timing control with identical quarterly endpoints. State which monthly risks and correlations are allowed to change.
3. **Estimate the assumptions that matter.** Validate factor exposures, recovery, emissions, damage, supplier and demand parameters against independent observations before using them beyond sensitivity checks. A single conditional path gives no probability. Include more than one direction and check plausibility before interpreting reverse stress.
4. **Check operational realism.** Compare dated exchange calendars, membership and notice dates with official examples. Test trade-size impact and fills against independent transaction records across liquidity levels. The SEC quote example alone cannot calibrate execution costs.
5. **Protect the evidence.** Extend reuse checks across projects and standalone runs. Preserve a trusted digest and compare performance and memory for larger attribution reports. See the maintenance queue below.

## Completed priority 1 · Assumptions most likely to reverse a finding

The [review record](reviews/2026-12-18-methods.md) gives revisions and independent challenges. These checks establish how the alternatives behave under their stated inputs. The Rust research modules are opt-in. The regular generator and saved-plan defaults remain the controls.

- [x] Compare [one-for-one and fitted sales growth](research/india-sales.md) on withheld observations. Check transformations, reporting lags and errors. On a [common fictional price path](research/macro-paths.md), compare the two sales routes with a direct asset-factor model. The empirical sales panel alone cannot rank asset returns.
- [x] Compare [surprise, anticipated, temporary and permanent charges](research/stress.md), discounted bills versus fixed multiples, the equity floor, permanent exit, cash recovery and reinvestment.
- [x] Extend [stock, fee and phase attribution](research/attribution.md) to saved studies. Check seeds, phase boundaries, units, replay and regeneration. Test both defensive fee checks on real files.
- [x] [Declare an effect, precision and budget](research/selection.md), retain all candidates and holdout histories, check reuse and challenge the frozen winner under alternative shocks. Preserve the negative result and the missed precision target.

## Completed priority 2 · Economic and trading mechanisms

- [x] Compare [prescribed and conditional macro paths](research/macro-paths.md) with demand, supply, feedback and a predeclared reverse stress threshold.
- [x] Separate [physical damage, transition costs and their interaction](research/stress.md). Vary location, one supplier link, emissions intensity and price-sensitive demand.
- [x] Compare a [trading benchmark and fixed shares](research/execution.md), lags, dated reports, review dates, opening and closing rules, liquidity limits, spread, impact, slippage, dividends and splits.
- [x] Check [weights, free float, dated parent membership and group caps](research/execution.md) against published rule examples. Use fictional members. The exercises reproduce selected arithmetic only.
- [x] Standardise [review of every new or changed method](research/method-review.md). Link the claim to a numbered source, assumptions, units, an expected number, a counterexample, a check and a review decision. Verify the [register](research/methods.json) in CI.

## Priority 3 · Improve maintenance, handoff and release

- [ ] Archive and restore a whole search with its failures and holdout. Demonstrate what checksums establish and what still needs a trusted external digest. Test interruption and compatibility on the supported platforms.
- [ ] Keep each rule in one module. Extract shared alignment or attribution code when two callers need it. Profile repeated market generation, file reads and concentration sorting before adding a cache.
- [ ] Compare a plain handoff, a checklist and an independent skeptic on seeded defects and malformed plans. Record misses, false alarms, time and human corrections. Evaluate targeted review triggers.
- [ ] Add a contributor walkthrough and release checklist. Decide licensing and distribution with the owner before packaging. Obtain direction before practitioner outreach.

## Completed in the 0.5.0 working tree

[Review, checks and exact revisions](reviews/2026-12-18-improvements.md). The legacy compatibility check uses a 0.4.1 executable. The two rejection checks exercise the production helpers directly.

- [x] Preserve older evidence across a schema change. Run an older writer, verify a search, replay ordinary and reproduced trials, check regenerated bytes separately and prove the old files did not change.
- [x] Make the equal-loss industry experiment runnable. Hold the uncapped market at −2% and compare broad, materials and apparel declines. Match innovations, check unaffected firms and carry the new level into recovery.
- [x] Let monthly market, sector and company noise change by phase. Prove that zero-noise blocks consume the same draws and that search recognises the effective schedule.
- [x] Check cap allocation exactly at feasibility and just outside it, including the ratios among uncapped firms. Exercise mismatched seeds and unequal markets on the fee comparison path.
- [x] Explain returns with starting weights and stock contributions. Contrast 0, 10 and 50 basis points on identical paths. Count sign reversals and isolate the last scheduled fee from compounded wealth impact.
- [x] Expose pending run folders separately, including when no run finished. Never promote an incomplete write to a result.
- [x] Report fee effects by phase and seed for the bundled cap example with holdings, trades and fees. Reconcile phase returns by compounding. Distinguish a benefit relative to a falling market from a positive return. See the [Python study](../verification/README.md#why-did-the-cap-result-change).
- [x] Measure tail frequencies, autocorrelation of absolute returns, floor hits and rebounds on long fixed-policy paths. Compare constant and clustered scales at matched variance. Check shared versus firm-specific risk at equal total log variance. See the [measurements](research/return-diagnostics.md).
- [x] Test hypothetical industry sensitivities against a one-for-one control at matched shocks and with a separate equal-loss check.

## Already covered at the starting revision

At `17d22c9` the engine already had signal lag, fee sensitivity, selection with fresh seeds, verified evidence and replay, a hand-set portfolio counterexample, precision checks for growth, returns and fees, final-reset controls and an ordered review checklist. The two linked reviews distinguish working checks from open research questions.
