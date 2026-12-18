# Does the 40% cap help when the market falls 2%?

Review of [069c9fadcbcfcff3357772aaab11d4b192e7d51a](https://github.com/drashtishah/simtick/tree/069c9fadcbcfcff3357772aaab11d4b192e7d51a) · 18 December 2026 · Simtick 0.4.0 · clean working tree

**It depends on which companies fall.** In a one-month fictional example the cap improved the return by 32 basis points when materials fell and reduced it by 80 when apparel fell. The uncapped portfolio lost 2% either way. This is a reason to test how a shock reaches companies before adding more random histories.

**Proposed next change.** Let a scenario author specify a sales shock for one industry in one phase. Start with the three cases below as independent tests. The current CLI can generate the first case directly. For the other two, we supplied constructed prices to the Rust backtester. This review leaves the engine unchanged. Which macroeconomic model to adopt remains open.

## Hold the market loss fixed

Use the four companies in [carbon.json](../../scenarios/carbon.json) in their original order. Compare market weights against a 40% cap. Set all three noise scales, trading fees and carbon charges to zero. Use seed 7, one month and net return as the primary measure. With fixed margins, share counts and earnings multiples and no binding floor, the percentage change in sales passes through to the share price.

| Sales change in month one | Market return | Capped return | Capped minus market |
| --- | ---: | ---: | ---: |
| All four firms lose 2% | −2.00% | −2.00% | 0 bp |
| Only Kiln and Forge lose 2.8% | −2.00% | −1.68% | +32 bp |
| Only Loom and Thread lose 7% | −2.00% | −2.80% | −80 bp |

Kiln and Forge account for $30 million of the $42 million opening market. The cap cuts their combined weight from 5/7 to 60%. Multiply 60% by −2.8% to get −1.68%. Apparel starts at 2/7 and rises to 40% under the cap. Multiply 40% by −7% to get −2.80%. Both industry shocks remove $840,000 of equity. Opening concentration falls from 19/49 to 7/25 in **every** case. A drop in weight concentration alone cannot tell us who loses less.

**Why inspect more than price?** In a separate check, Kiln closes at $23.52 under either of two assumptions. A 2% decline takes annualized sales from $10 million to $9.8 million. At a 20% margin this leaves $1.96 million in earnings. With flat sales and a $50 charge per tonne the firm instead absorbs 1,000 × $50 × 80% = $40,000 per year, leaving the same earnings. At 12 times earnings and a million shares, both give $23.52. Inspect sales and absorbed cost. Thread, which emits nothing, closes at $9.80 in the common decline and $10 under the charge.

To repeat that check, take the scenario from `simtick example cap`, set noise to zero and keep one phase of one month. Run `simtick generate scenario.json --seed 7 --full` with (monthly growth, carbon price) equal to (−0.02, 0) and (0, 50). Read `frames[1].stocks`. To run the first table row, use the former scenario in the cap plan with both fees zero, `seeds` set to `[7]` and `primary` set to `net_return`. For the other rows we independently took each industry's closing equity values from separate common-growth runs at its specified rate with zero tax and checked the results against the opening weights. The Rust test below uses hand-set values.

## How broad is the evidence?

The [earlier audit](2026-12-16/README.md) and [IndexMetrics comparison](2026-12-17-indexmetrics.md) give strong, repeatable checks of portfolio accounting, measurement, pairing and replay. The seven research notes at the reviewed revision link to 30 distinct external addresses after removing page fragments. These include guides, software studies and two links to the same van Beek paper. The [MSCI macro example](https://www.msci.com/research-and-insights/blog-post/macro-scenarios-in-focus-assessing-portfolio-resilience-to-ai-and-geopolitical-risks) already considers how growth and inflation paths can affect industries differently. Simtick can test a common sales contraction today. It has no channel from inflation, interest rates or GDP to specific firms. More seeds leave that gap unchanged.

| Question and source | Evidence at this revision | A test that would distinguish methods |
| --- | --- | --- |
| Do the portfolio measures mean the same thing? [MSCI IndexMetrics, p. 55](https://www.msci.com/documents/10199/402635a5-fd5d-498e-985a-1bec8ff8d8b1#page=55) | [The quarterly test](../../tests/portfolio.rs) checks five measures. A 25 bp fee on each side translates to 50 bp on one-way turnover. | Keep the worked trade as a regression. Compare equal dates, fee units and dividend conventions before extending the claim. |
| How does an industry downturn reach sales? [Górnicka, Ogawa and Xu, pp. 10, 15](https://www.imf.org/-/media/files/publications/wp/2021/english/wpiea2021278-print-pdf.pdf#page=10) assume firm sales fall with sector gross value added in an Indian stress test and check alternatives. | [The generator](../../src/generator/mod.rs) applies one common growth rate. Random sector shocks cannot prescribe an industry decline. | Use the table as a one-period sales stress. Check the unaffected industry against a no-shock run, including with matching nonzero noise. |
| Could firms react differently to the same macro input? [Caceres et al., p. 16, Fig. 7](https://www.imf.org/-/media/files/publications/wp/2020/english/wpiea2020238-print-pdf.pdf#page=16) estimate sector sensitivities of revenue divided by assets with firm effects. | The [scenario](../../src/scenario/mod.rs) has neither total assets nor estimated macro sensitivities. | Compare zero, partial and full exposure using fictional inputs. Replicating the regression would require the correct denominator, horizon and data. |
| What if the shock changes expected returns directly? [Van Beek, eqs. 4 and 10](https://arxiv.org/pdf/2004.09042#page=6) links macro states, financial factors and assets. | [Sampling checks](2026-12-16/sampling.md) verify covariance for shocks to log sales. The asset return model in the paper has a different target. | With a −10% factor return and zero other terms, exposures of 0 and 1 should give 0% and −10%. Compare this alternative to the sales route separately to avoid double counting. |
| Is an economic path prescribed or conditional? [Federal Reserve scenarios, tables 3 and 4](https://www.federalreserve.gov/publications/2025-stress-test-scenarios.htm) and [Waggoner and Zha, introduction](https://danielwaggoner.net/images/data/wp9822.pdf#page=3) | A [phase](../../scenarios/README.md) sets a monthly trend. Other macro variables do not respond to a constraint. | Contrast a fixed path with draws conditional on a target or range. Verify the target and the response of a linked variable. Never enter annualized quarterly GDP growth directly as monthly sales growth. |
| What kind of climate shock? [NGFS, p. 1](https://www.ngfs.net/system/files/2025-05/NGFS%20Short-term%20scenarios%20-%20Main%20takeaways.pdf#page=1), [MSCI Climate VaR, p. 5](https://www.msci.com/downloads/web/msci-com/legal/policies/local-requirements/Updated_PUBLIC_CVaR_Meth%20doc_EEC.pdf#page=5) | [Market tests](../../tests/market.rs) cover a direct charge on all covered tonnes and pass-through. MSCI prices required Scope 1 reductions. | Split physical output loss from transition cost. Run neither, each alone and both. A 100-tonne reduction at $50 costs $5,000 against a $50,000 gross bill on 1,000 tonnes. |
| How do shocks travel and when are they priced? [Bank of England, §4](https://www.bankofengland.co.uk/quarterly-bulletin/2024/2024/measuring-climate-related-financial-risks-using-scenario-analysis) and [Weth et al., pp. 11–12](https://www.bundesbank.de/resource/blob/925490/bfbb0d0cb57f01b97f90388ccd72c6a2/472B63F073F071307366337C94F8C870/2024-08-06-dkp-30-data.pdf#page=11) | Costs affect each firm directly. Current earnings are capitalized immediately. | Start with a disconnected supplier. Add one link. Separately compare a surprise bill to an announced temporary one with no second surprise at implementation. |
| Are extremes and persistence plausible? [Cont, §2](https://finance.martinsewell.com/stylized-facts/volatility/Cont2001.pdf#page=2) | [Calibration](../../verification/calibration.md) builds clustered quarters only to check sampling error. The production generator uses constant shock scales. | On long constant-policy paths compare extreme-return counts and correlation of absolute returns across months. Isolate floor hits and rebounds. Match unconditional variance before comparing generators. |
| Which stress is most damaging? [Breuer et al.](https://www.ijcb.org/journal/v5n3/how-find-plausible-severe-and-useful-stress-scenarios) | [Search](../../src/cli/search.rs) selects a rule and tests it on fresh seeds. | Fix the portfolio instead. Bound possible shocks, enumerate a tiny example and verify the worst loss before considering an optimizer. |

The two IMF papers give different ways to reason about exposure. Neither estimates the three monthly shocks above. Those numbers were chosen to keep the market loss fixed. A 2% decline applied every month for a year would take sales down about 21.53%.

## A small next step in Rust

1. **Test the example first.** Add the test below to the portfolio suite in its own change. Freeze a tiny 0.4.0 run and search for replay before altering formats or review prompts. [Existing fixtures](../../tests/fixtures/README.md) cover 0.2.1 and 0.3.0.
2. **Keep the economic choice visible.** The proposed design specifies a monthly sales rate for the named sector in place of the common rate. A missing override uses the original rate. Test that 0% means flat sales in the absence of noise even if other sectors shrink. For a one-time loss, use one month at the shock rate and then resume the baseline growth rate from the lower level. Decide that meaning before adopting a public field.
3. **Keep each rule in one place.** Put names, time units and validation in [scenario](../../src/scenario/mod.rs), sales growth in [generate](../../src/generator/mod.rs) and the single allowed change in [experiment](../../src/experiment.rs). Preserve the existing draw streams, valuation, accounting and analysis. Check that an unknown sector fails, the original histories replay and no future phase affects earlier decisions. Update schema, examples and CLI guidance together. Separate code movement from changes in economics.
4. **Require an independent check for each paper.** Capture the page or equation, input and output units, local departures, named Rust function, hand answer, case that would fail under the wrong assumption, reproduction command and narrowest supported claim. Have one reviewer try to break it and another assess the claim. Keep the checks next to the [research notes](../research/README.md) and record the revision and differences in review history.

## Other work in priority order

- **Interpret comparisons safely.** [Compare](../../src/cli/compare.rs) reports differences of saved numbers. [Cost sensitivity](../../src/cli/sensitivity.rs) additionally checks numerical precision across four returns. I reproduced the extreme case in [`a_lost_fee_effect_cannot_be_called_a_tie`](../../tests/cli.rs). Use `example cap`, net return, seed 7, ordinary noise, both fees zero and one tax-free month with growth `1e16`. Run `cost-sensitivity --run ID --cost-bps 1e-10`, then `compare LEFT RIGHT` on the two IDs in its error hint. The fee check reports `analysis_precision`. Compare returns a zero difference on identical markets with differing portfolio records. The capped fee is about 0.293 NAV units at wealth near 10¹⁶. Label unresolved precision before using that zero as economic evidence. Preserve saved-file comparison for reproduction. This diagnostic uses deliberately extreme inputs.
- **Close verification gaps.** Exercise [both fee rejection paths](2026-12-16-engine.md) for different markets and mismatched seeds without failing an earlier integrity check. Extend generated cap tests to check relative weights among uncapped names and the exact feasibility boundary. Run the [0, 10 and 50 bp comparison](../research/portfolio-methods.md) recording reversals and the final fee. The 0 versus 25 bp example already exists.
- **Make differences easier to analyze.** Repeat a complete capped and uncapped pair in each scenario. Summarize how the cap effect changes by matched seed and phase. Trace a reversal to the starting holdings, company returns and fees. Extract [attribution](../../src/cli/inspect.rs) and [shock alignment](../../src/cli/run.rs) into library functions when that provides a second caller. Profile [repeated generation and reads](2026-12-16/redundancy.md) before caching.
- **Challenge the next assumptions separately.** Test phase-specific volatility and co-movement, the 1% price floor against explicit exit and recovery, reporting dates against the whole-signal lag, and dividends and trading impact against today's price-only, proportional-fee account. Each needs its own comparison.
- **Check the agent handoff.** Give fresh readers a saved project and known errors. Compare plain review with the same checklist with and without a skeptic label. Count misses and false alarms, test a malformed plan and have another reader replay the evidence. Keep a full search folder together since [archive](../../src/cli/README.md) copies a run.

## Review trail

Three independent Codex reviewers split the work. The research reviewer proposed the equal-loss control and rechecked this example. The skeptic tested sales and tax attribution on two firms. The engineering reviewer compared earlier proposals with the current implementation and flagged the precision case. Some initial probes used the existing 70ce013 executable. Its production inputs match the reviewed revision. The lead rebuilt 069c9fa, checked the schema, examples and review prompts, verified and replayed the common-decline run and checked the sector arithmetic independently. Validation rejected an invented `sector_growth` phase field. The existing [growth comparison](../../tests/experiment.rs) tests aligned paths through a continuing fall. That is a different question from imposing a sector path.

A Google CLI file read was denied. A fresh text-only review by `gemini-4-neon-medium` used public excerpts from the scenario, generator and experiment modules, the carbon input, market and experiment tests and the valuation note. It independently found the price ambiguity and recommended checking the unaffected sector. That pass excluded draw generation internals, accounting and analysis. The price ambiguity is a limitation of inference from prices alone. We kept the proposal for a control and found no reason to change the current formula. A direct request for the older MSCI Climate VaR address returned a challenge page. The linked MSCI copy above contains the June 2024 methodology.

Local checks on Intel macOS with Rust 1.100.1 passed. Run `cargo test --locked` for 119 regular tests and `cargo test --locked --release --test calibration -- --ignored --nocapture` for the separate calibration. After `cargo build --locked`, run `python3 verification/oracle.py -v`, `python3 verification/delayed.py -v` and `python3 verification/cost_sensitivity.py`. The arithmetic and delayed-account checks and the 64-history fee check passed. An initial standalone documentation test could not locate dependencies. Running the test through Cargo in a disposable copy worked. Reversing the expected +32 bp sign there failed as intended. The example below is outside the regular suite. This was a targeted review with fictional data. No external portfolio data, empirical calibration or exhaustive literature search was involved.

## Recheck the portfolio arithmetic

This check reuses [the portfolio test helper](../../tests/portfolio.rs). Each company has one synthetic share priced at its equity value in millions of dollars. That keeps the weights and returns unchanged because the original share counts stay fixed. The commands below copy the test into a disposable checkout. It exercises the Rust backtester separately from the generator.

```rust
#[test]
fn same_market_loss_different_industries() {
    for (end, expected_bp) in [
        ([23.52, 5.88, 5.88, 5.88], 0.),
        ([23.328, 5.832, 6., 6.], 32.),
        ([24., 6., 5.58, 5.58], -80.),
    ] {
        let market = history(&[&[24., 6., 6., 6.], &end]);
        let net = |cap| {
            let strategy = Strategy { cap, cost_bps: BasisPoints::new(0.), ..Strategy::default() };
            run(&market, &strategy).unwrap().records[1].nav.value() - 1.
        };
        let control = net(None);
        let capped = net(Some(PortfolioWeight::new(0.4)));
        close(control, -0.02);
        close(capped - control, expected_bp / 10_000.);
    }
}
```

From the project root in Bash or Zsh, confirm that the named test runs and passes.

```sh
work=$(mktemp -d)
git archive 069c9fa | tar -x -C "$work"
awk '/^```rust$/ {copy=1; next} /^```$/ {copy=0} copy' \
  docs/reviews/2026-12-18-scenarios.md >> "$work/tests/portfolio.rs"
(cd "$work" && cargo test --locked --test portfolio same_market_loss_different_industries)
```
