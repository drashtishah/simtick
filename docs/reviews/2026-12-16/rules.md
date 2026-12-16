# Can rounding change who gets the money?

**16 December 2026 · Independent Codex review · [ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf](https://github.com/drashtishah/simtick/tree/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf)**

I checked all of [rules.rs](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/backtest/rules.rs), its [caller](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/backtest/mod.rs), the JSON schema, examples and [portfolio tests](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/tests/portfolio.rs) against unmodified sources. These findings describe the original implementation.

## High impact for selection at a cutoff

Forge and Kiln both trade at 12 times annual earnings. Neither hits its [valuation floor](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/generator/mod.rs#L50-L55) in this experiment. Both earnings yields therefore equal 1/12. With one slot, the documented ID tie break should keep Forge every month. Instead the portfolio switches completely at months 4, 5, 8, 9, 11 and 12. Cumulative one-way turnover rises from zero to 6, without warnings.

At month 4, recomputing capitalization from rounded price and share count gives yields of 0.08333333333333333 for Forge and 0.08333333333333334 for Kiln. [Exact sorting](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/backtest/rules.rs#L208-L216) honors the computed difference of one floating-point step. This is a numerical risk in the rule's economic interpretation. The comparator itself orders the recorded numbers correctly.

I multiplied each prior holding's price relatives and deducted 10 basis points on each switch, including the final close. Fees totaled 0.005914 per unit of starting capital. Terminal NAV was 0.960442 against Forge's 0.930835. The return difference of **+2.961 percentage points** reflects different holdings and fees. One seed demonstrates sensitivity. It cannot establish an advantage.

### Reproduce from the repository root

```sh
cargo test --locked --test portfolio
cargo build --locked --release
export PATH="$PWD/target/release:$PATH"
d=$(mktemp -d)
simtick example custom | jq '
  .scenario.companies |= .[:2] | .seeds=[7] |
  .question="Does the yield tie persist for 12 months?" |
  .hypothesis="Fixed equal P/E, expect zero turnover difference." |
  .control={weighting:"equal",top_k:1} |
  .comparison.variant={weighting:{score:{div:["earnings","market_cap"]}},top_k:1}
' > "$d/plan.json"
id=$(simtick --project "$d" run "$d/plan.json" | jq -r .run_id)
jq -c '.records[] | [.month,.scores,.weights,.turnover,.nav]' \
  "$d/runs/$id/7/variant.json"
simtick --project "$d" replay --run "$id"
```

All nine portfolio tests passed. Verification matched nine files and replay reproduced the pair.

**Proposed policy.** Flag near ties straddling the cutoff and retain raw scores in evidence. Offer an explicit, versioned ranking precision. Rounding positive scores to 14 significant decimal digits before sorting by score then ID retained Forge throughout my independent calculation. Use rounding only to select members. Re-sort selected stocks by descending raw score before redistribution. Otherwise a larger score could breach the cap after smaller weights were already assigned. Test genuine close differences, rounding boundaries and rescaling. A pairwise tolerance comparator can violate transitivity. [Near-zero eligibility](economy.md) needs a separate check where cancellation occurs.

## Medium impact for extreme custom formulas

In `example custom`, seed 7, keep all companies. Compare control score `price` with this variant score.

```json
{"mul":[{"mul":["price",{"constant":1e-300}]},{"constant":1.2e-25}]}
```

A common positive factor should preserve targets. Opening weights in ID order should be (12,24,30,10)/76. I observed (0,0.5,0.5,0). [Evaluation](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/backtest/rules.rs#L148-L205) accepts finite underflow, labeling Forge and Thread nonpositive. Reject zero products or quotients of nonzero operands and flag subnormal results. The built-in market rule already detects capitalization underflow.

## Allocation checks and conventions

[Validation](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/backtest/rules.rs#L71-L146) accepted 16 levels and 255 nodes separately and rejected 17 and 257. Division by zero, expression overflow, score-sum overflow and two eligible firms under a 40% cap passed structural checks and failed at execution as expected. The default monthly strategy charges pre-trade NAV × one-way turnover × 10/10,000. A quarter traded at NAV 2 costs 0.0005.

After excluding nonpositive scores and selecting up to k, full investment needs selected count × cap ≥ 1. [Redistribution](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/backtest/rules.rs#L218-L265) fixes each excessive weight at the cap. That raises the remaining proportional scale. Once the largest remaining weight fits, every smaller weight fits. Scores 80,16,3,1 at 40% yield 40%,40%,15%,5%.

I independently solved `Σ min(cap, λ × score) = 1` by 128 bisections in 55-digit decimal arithmetic. For `example custom`, seed 7, use an equal-weight control. In both arms cross k in 2, 3, 4 with caps 1/k, 0.5, 0.8, 1. Use variant scores price, shares, capitalization, earnings, revenue and `min(30,max(1,((earnings+carbon_cost)−carbon_cost)/(shares×1)))`. Across 936 decisions the maximum absolute weight error was 1.12 × 10⁻¹⁶ or less. This small grid leaves large universes untested.

[MSCI Capped Indexes, May 2024 §§1–3](https://www.msci.com/documents/10199/30bb31c3-b3b0-c363-b9b4-c9a312dabc58#page=4) redistributes proportionally and allows group caps on float-adjusted portfolios. Simtick uses full shares and individual caps at resets. [MSCI Enhanced Value, June 2017 §§2.3–2.4 and 3.1](https://www.msci.com/indexes/documents/methodology/2_MSCI_Enhanced_Value_Indexes_Methodology_20170622.pdf#page=5) breaks ties by parent weight, adjusts capitalization by score and buffers turnover. Simtick uses score alone for proportional weighting. Equal weighting with a selection limit makes membership depend entirely on IDs.
