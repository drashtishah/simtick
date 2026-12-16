# How easy is Simtick to refactor?

16 December 2026 at [c53b3d6](https://github.com/drashtishah/simtick/tree/c53b3d66240f7fec670ec5f818bac5e3da8ffed3). Small changes inside the calculation code are straightforward. The main difficulty is keeping existing experiments readable and exactly reproducible. Keep the current package. Start by testing the old files a change must preserve.

## Follow one company through the code

Cargo builds a **library** of reusable calculations and an **executable** that handles commands and files. Rust compiles each as a separate crate within one package. A module groups related code inside a crate. The command-line interface (CLI) is the part you use from a terminal.

| Step | What happens in the four-company example | Where to look |
| --- | --- | --- |
| Specify a company | Kiln has $10 million in annual sales, a 20% margin, a valuation multiple of 12 and one million shares. | [Scenario](../../../scenarios/carbon.json) |
| Set its opening price | With no opening charge, earnings are $2 million. Equity is worth $24 million, or $24 per share. | [Generator](../../../src/generator/mod.rs) |
| Choose holdings | Kiln represents $24 million of $42 million, about 57.14%. A 30% cap leaves 70% to divide equally among the other three firms. | [Rules](../../../src/backtest/rules.rs) |
| Account for trades | The opening allocation is free. After that, the previous weights earn the price change before any scheduled reset and fee. | [Backtester](../../../src/backtest/mod.rs) |
| Measure concentration | The Herfindahl–Hirschman index (HHI) is the sum of the squared weights. The opening HHI falls from 0.387755 to 0.253333. The full experiment averages this calculation across the holding months. | [Analysis](../../../src/analysis/mod.rs) |
| Save evidence | The command runs both portfolios and records inputs, calculations, questions and a list of checksums. | [Run](../../../src/cli/run.rs) and [archive](../../../src/cli/archive.rs) |

The [plan](../../../src/experiment.rs) checks which input changed. The library can work without files. The command layer also makes some research decisions, including checking that two histories share shocks, ranking search candidates and calculating fee interactions.

## Two edits in a disposable copy

The baseline used Rust 1.93.0 on Intel macOS, the public cap plan on seeds 7, 19 and 42, and a separate default search. Each trial started with the same unedited source and reused the baseline files only for compatibility checks. Neither edit shipped.

| Edit | Regenerate the three markets | Replay the cap study | Verify the previous search |
| --- | --- | --- | --- |
| Baseline | Passed | All three pairs passed | All three runs passed |
| Extract the HHI calculation into one private function | Passed | All three pairs passed | All three runs passed |
| Change one word in a planning prompt | Passed | Stopped at `planning.json` | Stopped at `candidate[0].planning.json` |

The first edit replaced the expression inside `hhi.add(...)` in `analysis::measure` with `holding_hhi(&pair[0])`. The ampersand lets a function read a record without taking ownership of it.

```rust
fn holding_hhi(record: &crate::backtest::Record) -> f64 {
    sum(record.weights.values().map(|weight| weight * weight))
}
```

The helper kept the same order of operations and the same summation routine. The source fingerprint changed. As designed, `cost-sensitivity` refused to reuse the old baseline with `different_build`. The [build script](../../../build.rs) includes source paths and contents, so even moving a file can require a fresh baseline.

For the second edit I changed “Work a sample close by hand” to “Work one sample close by hand” in [the checklist](../../../src/cli/guidance.rs). I ran the original plan again and compared `market.json`, `control.json`, `variant.json` and `pair.json` for all three seeds. All twelve files matched byte for byte. The replay failure was accurate. Simtick promises to reproduce the saved questions as well as the numbers.

## What I would change first

These are proposals. The [verification fixes](search-verification.md) are already implemented.

1. **Keep a small compatibility example.** Before changing saved data, use the previous executable to make a tiny public run and search. Check inspection, replay and search verification on the new build. Tests that both write and read with the new code can miss a broken historical reader. Keep the cross-build fee guard.
2. **Give one shared record a Rust type.** Start with the run summary passed from [execution](../../../src/cli/run.rs) to [search](../../../src/cli/search.rs) and [fee analysis](../../../src/cli/sensitivity.rs). Today a misspelt JSON key can yield a missing value at runtime. A struct with named fields lets the compiler catch mistakes like `summary.run_idd`. Preserve field order, number formatting and optional values in the saved JSON. Compare the actual bytes before converting another record.
3. **Move calculation code when it needs a second caller.** The [inspection command](../../../src/cli/inspect.rs) calculates each stock's contribution to return. Extract the arithmetic into analysis if another client needs it. Keep file lookup and presentation in the CLI. Retain tests for empty holdings, prior weights, fees and the [precision warning](../../../tests/evidence.rs). A similar boundary exists around `run::aligned`, which checks the shocks before two histories are compared.

An enum gives Rust a fixed list of choices. Using one for the allowed strategy fields could also catch spelling errors. [PhaseField](../../../src/experiment.rs) already shows the pattern. First specify how unknown field names, the generated schema and the single-change check should behave. A manually maintained list of differences could miss a newly added strategy field. I would defer this change until those cases have tests.

**A harder change would be a new primary measure.** For example, peak HHI needs a timing convention. Add a choice to the `Metric` enum, a field to the `Measures` struct, a calculation, CLI guidance and tests with independently known answers. A required new field in `pair.json` could break reading a historical pair even if its checksum passes. An absent historical value cannot safely default to zero. Search ranking already uses the selected measure through `Measures::get`. Review the special net-return precision rules before deciding whether a new measure needs its own check.

## Who reviewed it

Google's `gemini-4-neon-medium` reported reading all 24 Rust files under `src/`, Cargo.toml, build.rs, the project README, the Rust design decision and test guide in full. The isolated task omitted test bodies, scenarios, verification tools, CI and private studies. Neon did a static review. It recommended typed CLI records, an enum for strategy fields and moving return attribution into the library. It saw no need for a general plugin system.

Two independent GPT-6.3 Astra readers examined the source and affected tests during the manifest fix on [7e880f4](https://github.com/drashtishah/simtick/commit/7e880f44b550a76d96f9df209f3c795fac1673c7). One traced the command and library boundaries, the other traced a hypothetical peak HHI measure through saved files. Both emphasized historical replay. I checked the recommendations against c53b3d6 and ran the two edits above. No reviewer established that every possible change is safe.

Two qualifications to Neon's advice matter. A new metric does not automatically change the existing search algorithm or summary bytes. A change to the serialized measures does affect every saved pair the writer emits. Moving the inspection calculation would improve reuse, but the current location alone establishes no arithmetic error. A broad rewrite would add migration work without resolving the compatibility question.

## Repeat the compatibility check

Use a disposable checkout at c53b3d6. Keep the same temporary project across builds. The example search creates new random holdout seeds. Compare each build to the same saved search.

```sh
cargo build --locked
sim=target/debug/simtick
d=$(mktemp -d)
"$sim" example cap > "$d/plan.json"
"$sim" --project "$d" run "$d/plan.json" > "$d/run.json"
"$sim" search --example > "$d/design.json"
"$sim" --project "$d" search "$d/design.json" > "$d/search.json"
run=$(python3 -c 'import json,sys;print(json.load(open(sys.argv[1]))["run_id"])' "$d/run.json")
search=$(python3 -c 'import json,sys;print(json.load(open(sys.argv[1]))["search_id"])' "$d/search.json")
```

Run the next commands at baseline and again after each isolated edit. Rebuild before each check. For the helper trial also try `"$sim" --project "$d" cost-sensitivity --run "$run" --cost-bps 25` to see the build check.

```sh
cargo build --locked
"$sim" --project "$d" verify --run "$run" --regenerate
"$sim" --project "$d" replay --run "$run"
"$sim" --project "$d" search --verify "$search"
```
