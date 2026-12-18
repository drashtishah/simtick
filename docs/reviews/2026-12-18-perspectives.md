# Can an apparently tiny change overturn a strategy result?

18 December 2026 · [Starting revision](https://github.com/drashtishah/simtick/tree/d53b32d0d8b2ea36fd5d815c6f96ff7defdbec90) · [Reviewed result](https://github.com/drashtishah/simtick/tree/aad49c9be3740632e2c518ad22540920b9a65285) · 0.4.1

**Yes.** In a two-company test a rounding residue admitted a break-even firm to an earnings screen. A 50% cap then forced the portfolio to invest half its money in that firm. In a separate example the entire apparent cost of an older signal arose on the final trade, after the last price change.

The checkout started clean. Independent Codex readers worked in sequence on the generator, analysis, code structure, system architecture, trading and final claims. Reviewers received a specific task. Follow-up readers challenged the proposed remedies. The lead reproduced the cases in an isolated copy and compared the final source tree with the checkout. Automatic approval review declined an additional Google CLI submission over source-sharing concerns. These changes received local reviews only. The earlier Google pass in the [scenario audit](2026-12-18-scenarios.md) covered the previous generator.

## How to run the reviews again

[Perspective-based reading](https://www.cs.umd.edu/~mvz/handouts/emp_pbr.pdf) gives readers different inspection tasks. The [model risk guidance, p. 7](https://www.federalreserve.gov/supervisionreg/srletters/SR2602.pdf#page=7) motivates having someone independent challenge assumptions. These are design references. We have no measured advantage for a persona label or regulatory certification.

[06693ce](https://github.com/drashtishah/simtick/commit/06693ce) adds eight ordered tasks to `simtick capabilities` under `review_sequence`. The CLI supplies instructions. The caller assigns reviewers. Start each part on the same revision and evidence, record an independent answer, then compare findings. The [agent guide](../../src/cli/README.md#review-one-perspective-at-a-time) explains how to keep an earlier finding out of the next reader's first view.

## 1. Synthetic markets

**Model validator.** Keep Kiln and Thread in the bundled example. Set all three shocks to zero, use seed 7, earnings weights, no fees and a 50% cap in the variant. Compound sales for 90 months at +2.4% and 90 at −2.34375%, then hold sales flat for two months at $2,500 per tonne. Before then the charge is zero. The two decimal factors multiply to one. At month 181 Kiln should earn $10 million × 20% less 800 × $2,500 per year, exactly zero. Both calculations report a $0.24 stock price because the floor binds.

The earlier build reported +$6.05 × 10⁻⁹ annual earnings and bought Kiln. The revised build reports zero and rejects a cap with only one eligible firm. At $2,499.99 the $8 profit qualifies. At $2,500.01 the $8 loss does not. [51a33d6](https://github.com/drashtishah/simtick/commit/51a33d6) also tests 900 months in each direction and a much smaller genuine profit.

**Numerical analyst.** One reviewer proposed a tolerance growing with the number of months. Another suggested one fused operation. A widening tolerance can erase small genuine profits. A single fused operation can still accumulate error. Instead, [the generator](../../src/generator/mod.rs) carries the low part of sales. It uses [Fast2Sum and a product residual](https://perso.ens-lyon.fr/jean-michel.muller/correct_fma_err.pdf#page=2). Independent high-precision calculations agreed on classification at 90 months. The decimal calculation and exact arithmetic on already rounded inputs need not agree in their last digits.

Further challenges changed the fix.

- At +28% and −21.875%, 90 months each, the stored input rates alone moved the profit to +$3.73 × 10⁻⁹. The generator now reports `growth_precision` when a nonzero sign outside its local tolerance is sensitive to rounding of the rates. A maintainer found the lower step next to −0.5 is twice the upper one. The first diagnostic missed that loss. The regression now checks the wider spacing.
- The final research reviewer set market noise to 1e−30. Every realized shock multiplier rounded to one, yet the first patch reverted to the old spurious gain. [aad49c9](https://github.com/drashtishah/simtick/commit/aad49c9) keeps the correction per firm across consecutive unit multipliers and resets it for that firm on a non-unit multiplier. A fresh reader checked this change and suggested the independent two-firm reset test.
- These checks are conservative. They can reject small real differences. They do not bound all errors on paths with realized shocks. See the [numerical conventions](../../src/generator/README.md#numerical-boundaries).

[5234d36](https://github.com/drashtishah/simtick/commit/5234d36) promotes the [fixed 2% market loss](2026-12-18-scenarios.md) to a regular portfolio test. The three cap effects are 0, +32 and −80 basis points. The two industry paths still use constructed equity values.

## 2. Analysis and trading

**Simulation statistician.** Following the [simulation study framework of Morris, White and Crowther](https://pmc.ncbi.nlm.nih.gov/articles/PMC6492164/), distinguish the rule being selected from the quantity being estimated. With seed 7, equal weighting and one deliberately extreme month at growth 1e20, set the control fee to zero. Prefer lower fees and try 102.00000000000001 then 102 basis points. Both discovery costs round to 5,308,737,882,553,091 starting portfolio units. Applying the difference of the stored rates to the traded amount gives about 0.74 units, well above the 1e−12 tie tolerance. The first candidate won by order. The revised search stops before choosing a winner. A 101 bp alternative remains distinguishable.

**Performance analyst.** The [CFA performance evaluation reading](https://www.cfainstitute.org/insights/professional-learning/refresher-readings/2026/portfolio-performance-evaluation) asks for reconciliation to the portfolio result. In the 64-history fee experiment, seed 1, a 40% cap returned 0.505777% at zero fees and 0.489642% at 25 bp. The analyst found 0.000162192 units paid and about 0.000161345 lost at the end. Subsequent returns act on the reduced balance.

A second, deliberately extreme case uses one month of growth 1e16, seed 7 and fees of zero versus 1e−10 bp. The added cost is about 0.293 units while terminal wealth is around 10¹⁶. The saved return difference rounds away. [0c31add](https://github.com/drashtishah/simtick/commit/0c31add) checks the scale of all four levels. A reviewed follow-up keeps the raw values and surfaces `precision_warning` in both `compare` and `reproduce` without changing the archived reproduction record. New experiments can stop on `analysis_precision`. Earlier extreme fee runs or searches may require the original build even to replay the earlier decision.

**Portfolio operations.** [a845149](https://github.com/drashtishah/simtick/commit/a845149) tests two equal opening positions. A rises to 1.50 while B falls to 0.50, then they reverse. At month two both accounts are worth 1. A delayed market signal restores A from 25% to 75%. The final reset costs 0.50 × 100/10,000 = 0.005. At zero fees both finish at 1. The timing matches the stated model. No later return tests this trade. To isolate the terminal fee on a path with earlier trades, add only that last fee back to closing wealth.

## 3. Code and system architecture

**Rust maintainer.** Keep the per-firm rounding state in the generator and a single comparison policy in [analysis](../../src/analysis/mod.rs). The CLI locates evidence and decides whether to warn or stop. For a sector growth override, validate sector names and rates in [scenario](../../src/scenario/mod.rs), resolve the factor in the generator and add a comparison field only for a declared treatment. Check the unaffected sector against identical draws. Keep the portfolio and stored-market reader independent of that choice. A plugin interface is premature.

**Systems architect.** We used a change scenario inspired by [SEI’s architecture tradeoff method](https://www.sei.cmu.edu/library/architecture-tradeoff-analysis-method-collection/) and an [end-to-end system test](https://sre.google/sre-book/testing-reliability/). With the 0.4.0 writer, run all four examples, make a zero-noise cap example on seed 7 and reproduce it. Also run the example search. With 0.4.1 verify and replay all six runs. Regenerate all six and verify the old search, including the holdout. Hash the entire project before and after.

All six replays passed. The four ordinary examples regenerated. The two deterministic studies returned `regeneration_mismatch` because the computed sales changed. All three search runs replayed. All 192 original files stayed identical. The 0.4.0 generator is annual-pe-v2, the new one annual-pe-v3. A compatibility test initially failed at the version gate. Pairing its simulated 0.2.1 writer with v2 restored the intended test of an invalid reproduction record.

**Open recovery question.** A project containing only `runs/.pending-09999999999999999999-1/manifest.json` reports empty status. This protects readers from partial results but hides an active or interrupted attempt. Consider a separate unverified list without treating the directory as completed, failed or safe to retry. Preserve the [current no-shadowing test](../../tests/evidence.rs).

## 4. Research director and repeatability

The evidence supports the specific hypothetical paths and numerical controls. It cannot establish that the cap reduces real investment losses or that the market generator captures recessions. The next research decision is how a specified industry contraction should affect company sales. Keep the common shock as a control.

Run from the engine root with Rust 1.100.1. The final source passed formatting, Clippy, 132 regular Rust tests and the separate release calibration on Intel macOS. The independent Python checks passed for accounting, signal delays and the 64-history fee comparison. No new hosted, Windows, Linux, Lean or Kani check was run.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --locked --release --test calibration -- --ignored --nocapture
cargo build --locked
python3 verification/oracle.py -v
python3 verification/delayed.py -v
python3 verification/cost_sensitivity.py
./target/debug/simtick capabilities
```

Start with [market](../../tests/market.rs), [portfolio](../../tests/portfolio.rs), [comparison](../../tests/compare.rs), [search](../../tests/search.rs) and [fee](../../tests/cli.rs) regressions. To undo a change independently, inspect the linked commits first. The per-firm reset depends on the compensated generator, so reverse that follow-up before reverting the generator.
