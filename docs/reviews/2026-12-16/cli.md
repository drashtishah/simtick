# Can an agent recover each monthly return?

**16 December 2026 · Independent Codex review · [ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf](https://github.com/drashtishah/simtick/tree/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf)**

I read all of [examples](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/cli/examples.rs), [guidance](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/cli/guidance.rs), [inspection](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/cli/inspect.rs), [dispatch](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/cli/mod.rs), [review](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/cli/review.rs), [library exports](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/lib.rs), [main](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/main.rs), [errors](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/error.rs) and [CLI tests](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/tests/cli.rs) on the clean revision. All four unit and ten integration tests passed. No source changes.

## Low severity · Extreme fees can break reconciliation

[Inspection lines 105–137](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/cli/inspect.rs#L105-L137) compute a stock's return before multiplying by its previous weight. In the one-month test below A wins the opening tie, then its carbon charge excludes it. The portfolio switches entirely to B. With opening NAV 1, the reported stock contribution is 10¹⁶ and cost return is −9,999,999,999,999,998. Their sum is **2**. Closing NAV 2 implies a net return of **1**. In binary64, subtracting one from 10¹⁶ loses that unit. Cancellation exposes the loss, as in [Goldberg, Cancellation](https://docs.oracle.com/cd/E19957-01/806-3568/ncg_goldberg.html). Add a regression and warn when attribution materially disagrees with NAV. Both growth and fees here are extreme.

```sh
cargo test --locked --bin simtick --test cli
cargo build --locked --release
export PATH="$PWD/target/release:$PATH"
d=$(mktemp -d)
id=$(simtick example cap | jq '
 .seeds=[7] | .primary="net_return" |
 .question="Does the fee reduce returns?" | .hypothesis="Yes" |
 .scenario.noise |= map_values(0) |
 .scenario.companies=[.scenario.companies[0]+
   {id:"A",margin:1,pe:1,shares:1,revenue:1,tonnes:1,pass_through:0},
   .scenario.companies[1]+{id:"B",margin:1,pe:1,shares:1,revenue:1,tonnes:0,pass_through:0}] |
 .scenario.phases=[{name:"p",months:1,monthly_growth:1e16,carbon_price:1}] |
 .control={top_k:1,weighting:{score:{sub:[{constant:1},"carbon_cost"]}},cost_bps:0} |
 .comparison={kind:"rule",field:"cost_bps",variant:(.control+{cost_bps:9999.999999999998})}' |
 simtick --project "$d" run - | jq -r .run_id)
simtick --project "$d" inspect --run "$id" --seed 7 --month 1 | jq .variant
```

## The four examples reconcile

[Boyd et al. §2.6, equation 2.10](https://web.stanford.edu/~boyd/papers/pdf/cvx_portfolio.pdf#page=18) derive returns from invested weights, trades and costs. Simtick earns the prior allocation's price move and pays for the reset at the close. No opening cost, same-close signals, a final scheduled charge and the illustrative noise levels are modeling decisions.

For cap, carbon, custom and lag, repeat `simtick example cap | simtick --project "$d" run -` with each name. Replay each ID and inspect months 0–12 on seeds 7, 19 and 42. I converted parsed prices, weights and NAV to exact Python fractions. For each stock I calculated opening shares as previous NAV × weight / previous price, then multiplied by the price change and divided by previous NAV. I deducted recorded fees divided by previous NAV once per portfolio. The table reports absolute differences in fractional returns.

| Check | Count | Maximum |
|---|---:|---:|
| Stock contribution | 1,152 | 6.35 × 10⁻¹⁷ |
| Monthly net return | 288 | 3.72 × 10⁻¹⁶ |
| Monthly variant minus control | 144 | 4.45 × 10⁻¹⁶ |

All 312 events matched signal dates and floor flags. I checked the five metric instructions, units, timing, selection, tie tolerance and pairing against implementation. The means describe variant minus control on these fictional paths.

| Example | Average difference over twelve months |
|---|---:|
| Cap | −0.104635 mean HHI |
| Carbon | −1.60714 percentage points of return |
| Custom | +8.09727 percentage points of cumulative one-way turnover |
| Lag | +0.60747 basis points of return |

Python sample means, SDs and SD/√3 matched within 1.4 × 10⁻¹⁷. Three seeds provide little information about rare outcomes.

## Agent safeguards

**Low severity.** The unchanged `answer_format` template satisfies [review lines 18–87](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/cli/review.rs#L18-L87) and removes integrity from unanswered questions. Use blank placeholders. Blind review kept all six questions open. Reproduce in a disposable cap run using its own ID.

```sh
id=$(simtick example cap | simtick --project "$d" run - | jq -r .run_id)
simtick --project "$d" review --run "$id" | jq .answer_format |
  simtick --project "$d" answer --run "$id" -
simtick --project "$d" review --run "$id" | jq .unanswered
simtick --project "$d" review --run "$id" --blind | jq .unanswered
```

After saving a finding citing `7/pair.json` and replacing that temporary file with `{}`, review displayed the finding. It checks citation names. Verify, inspect and new answers correctly failed with `evidence_mismatch`. Run verify before relying on earlier answers.

**Interface limits.** Both schemas fit the examples using shared Draft 7 keywords. Local jsonschema 3.2 lacked full 2020-12 support. Empty or repeated seeds and version 2 passed structural checks. Validate rejected them with exit 1. Conversely `{"market":null}` resolves to `"market"` despite the schema. Document canonical forms and add [array constraints under §6.4](https://json-schema.org/draft/2020-12/json-schema-validation#section-6.4). Conflicting generate flags returned JSON usage errors with exit 2. Broken pipes intentionally exit successfully.

Preserve integer seeds per [RFC 8259 §6](https://www.rfc-editor.org/rfc/rfc8259#section-6). The CLI retained 9007199254740993. Node's `JSON.parse("9007199254740993")` gave 9007199254740992. Using each alone changed the cap HHI difference from −0.10246748 to −0.11877678.
