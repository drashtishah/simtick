# Naming changes and replay checks

16 December 2026. Could we make the calculations easier to follow and still reproduce earlier results? The starting point was the [naming review](naming.md) at [0f829ec](https://github.com/drashtishah/simtick/tree/0f829ecbbbefedd7347e1abc65eeeea638a6482b). The three changes below keep the public Rust functions, types, command flags and saved JSON fields compatible.

## Read one calculation

Suppose a portfolio starts with $100, split evenly between two stocks. One price rises by 20% and the other stays flat. Before the next trade the holdings are worth $60 and $50. In [the monthly calculation](../../../src/backtest/mod.rs#L86-L114) each starting weight is multiplied by its price ratio.

```rust
let unnormalized_weight = previous_weight * price_ratio;
```

The results are 0.60 and 0.50. Each is a fraction of the opening $100. Their sum, `portfolio_growth_factor`, is 1.10. The portfolio gained 10%. Dividing by 1.10 gives the actual weights at the new prices, 6/11 and 5/11. This example stops before trading and fees.

| Checkpoint | What the reader can now tell |
| --- | --- |
| [da4d9f3](https://github.com/drashtishah/simtick/commit/da4d9f374425c16ff62fd6694a12fcb5ffdf14d7) | `value_company` values a business. `company_shock` describes a change to its log sales. Concentration uses the opening record and trading costs use the closing record. |
| [9f54da6](https://github.com/drashtishah/simtick/commit/9f54da64ba1b0767772542f764fc30baa53c852a) | `run_seed_pair` compares control and variant for one simulated history. Each of `baseline_pair` and `changed_fee_pair` already contains both portfolios. |
| [2a90785](https://github.com/drashtishah/simtick/commit/2a90785ea9d285f6a08aad421a2c713e237f181f) | Discovery ranks each variant by its own mean. `read_variant_mean` reads it. `verify_run_and_read_variant_mean` also checks the run. The holdout summary covers only the selected rule and control. |

## Review and corrections

Three independent GPT-6.3 Astra reviews inspected the library, the run and fee comparisons, and search with its tests. A separate check traced references in guides and tooling. An isolated `gemini-4-neon-medium` review read the three proposed diffs against the base above plus `tests/interactions.rs` and `tests/search.rs`. It received no private studies. This pass focused on the edits, with the earlier [architecture review](architecture.md) covering the wider design.

The reviewers found no change to arithmetic order, comparison direction or ranking. For example, in the [public fee check](../../../verification/cost_sensitivity.py) on seed 1, subtracting the original cap effect from the new effect gives 0.86016693 − 0.87630144 = −0.01613451 percentage points. Reversing the fee order reverses that sign.

Two local names changed after the first review. Neon observed that a mutable weight stops being unnormalized during the loop. It is now simply `weight` there. The first strict Clippy run flagged `changes_in_effect` beside `change_in_effect`. The collection became `effect_changes_by_seed`. A follow-up Astra check confirmed both edits. Short names such as `w` in `|w| w * w` remain where the operation is immediate.

The [same source scan](naming.md#checks-and-scope) found 145 single-letter bindings among 857, down from 192 among 856. The extra binding names the opening record. All 108 functions and methods and 176 named fields followed `snake_case`. All 38 structs and enums and four constants retained their respective Rust conventions. The counts describe spelling. They cannot measure comprehension.

## Verification

- Rust 1.93.0 on Intel macOS passed formatting, the [extra naming checks](naming.md#checks-and-scope) with warnings treated as errors, 82 default tests, separate release calibration and the [independent Python checks](../../../tests/README.md). [GitHub Actions](https://github.com/drashtishah/simtick/actions/runs/49754844094) passed on Linux and macOS. Kani also verified the signal calendar helper.
- The [mutation command](../../../tests/README.md#mutation-testing) used the old function name. With the matching command at each revision, `cargo mutants --list` selected the same 72 possible edits after accounting for line positions and the rename. Of these, 36 target valuation. A narrower run with cargo-mutants 27.1.0 applied five edits separately in a disposable checkout. The market tests caught all four switches from subtraction to addition in `value_company` and deletion of the opening phase label. The separate 0.2.0 timing command is now marked historical.
- The reference executable was [48d91b7](https://github.com/drashtishah/simtick/tree/48d91b71adbc168f084ee531cf633ddf99f5f9ab). Only review documents changed between that build and the base. It generated four public example runs, a 25 basis point follow-up to the cap run and a separate two-candidate search. The earlier and revised programs returned identical bytes for 255 responses, including schemas, an invalid comparison, regeneration, replay, monthly inspection and search verification. All 191 reference files remained unchanged.
- Five fresh runs with the new executable reproduced every market, portfolio and paired result byte for byte. Events, reviews and summaries matched after accounting for new run IDs and paths. New manifests record the new build. These examples cannot guarantee exact replay on other platforms or future versions.

## Repeat a small compatibility check

Set `before` and `after` to the paths of the two release executables on the same machine. This creates a temporary project with the built-in cap example. Expect three regenerated markets, three replayed pairs and no output from `cmp`.

```sh
set -eu
work=$(mktemp -d)
"$before" --project "$work" example cap > "$work/plan.json"
"$before" --project "$work" run "$work/plan.json" > "$work/result.json"
run_id=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["run_id"])' "$work/result.json")
"$after" --project "$work" verify --run "$run_id" --regenerate
"$after" --project "$work" replay --run "$run_id"
"$before" --project "$work" inspect --run "$run_id" --seed 7 --month 7 > "$work/before.json"
"$after"  --project "$work" inspect --run "$run_id" --seed 7 --month 7 > "$work/after.json"
cmp "$work/before.json" "$work/after.json"
```

The [build script](../../../build.rs) fingerprints the source text, so even a private rename changes the digest. Reusing the earlier cap baseline with the new executable for `cost-sensitivity` returned `different_build` as designed. Keep the original executable for that baseline or run the same plan again before starting a new fee comparison. Changes to saved fields and archive versioning remain separate decisions.
