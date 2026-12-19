# Reproduce a result from the command line

Use `simtick economies` to discover the [worldwide profiles](../../docs/research/worldwide.md). Both `example cap` and `generate --seed 7` accept `--mode calibrated --economy DEU` or `--mode stress --economy DEU --phase 2 --loss-pct 25`. An omitted mode keeps the input scenario. Pass the resulting example plan directly to `run`. Inspect `generation` in its response. For saved plans, absence of `scenario.generation` denotes the original fictional mode.

Use `simtick example international` for [one account with several economies](../../docs/research/international.md). For a saved international run, inspect a month and read `world`, each stock's `local` fields and each contribution's `currency_breakdown`. A `currency_warning` indicates that the price return in the account currency could not be reliably split.

Use `simtick example sector-neutral` for [two accounts with matching sector targets](../../research/projects/sector-neutral/). When either strategy uses sector weighting, `inspect --run ID --seed S --month M` includes `sector_exposure`. The same history appears once under `attribution` at `overall.seeds[].first.sector_exposure` and, when applicable, on the second run. A plain account has no declared budget or drift. Active weight and monthly active returns are variant minus control in fractions. Gross excludes fees. A numerically unresolved return difference is null. Phase returns compound across closes.

Use `simtick example regional` for a [regional factor and EUR account](../../docs/research/regional.md). It is a complete international plan. Change `scenario.generation.world.base_currency` to a declared quote or USD. Inspect `world.regional_z` for shared draws and `world.currencies` for USD per unit. The partial-fill function is a separate Rust research tool.

Use `simtick exposure --example | simtick exposure -` for an independent [conditional activity study](../../docs/research/exposure.md). Inspect the input with `simtick exposure --schema`. The command accepts one file or standard input and writes a report to standard output. Keep your data, vintage and report together. No saved run is created.

All data commands return JSON. Use `--help` for human help. `--json` is accepted and optional. A failed command has a nonzero exit code and a JSON error on standard error with a code, field, message, hint and retry flag. Files named `-` come from standard input.

For a saved study, use `simtick attribution --run ID` for stock contributions, trades, fees and net returns by phase and seed. Add `--against SECOND_ID` for matched comparisons. See the [worked example](../../docs/research/attribution.md) and [method review procedure](../../docs/research/method-review.md).

## Start with one question

```sh
simtick capabilities
simtick example cap > plan.json
simtick validate plan.json
simtick review --plan plan.json
simtick run plan.json > result.json
run_id=$(python3 -c 'import json; print(json.load(open("result.json"))["run_id"])')
simtick inspect --run "$run_id" --seed 7
simtick inspect --run "$run_id" --seed 7 --month 7
simtick logs --run "$run_id" --seed 7 --event rebalance --limit 5
simtick verify --run "$run_id" --regenerate
simtick replay --run "$run_id"
```

Use `--project DIR` consistently to replace the default `.simtick`. The returned `next_argv` contains argument arrays with the project path. Use `history` to locate earlier attempts and `status --run ID` to resume a particular one. A search ID belongs to the parent project. Each run ID inside that search belongs to the nested project. The IDs look alike in JSON. Internally Rust checks which kind each function accepts.

Plan format 1 still uses numbers for fees and weights. Write `"cost_bps": 25` for a rate of 0.25% per unit traded and `"cap": 0.4` for a 40% maximum weight at a decision. Use the exact field name as a string. Both schemas list the six allowed strategy settings. A typo like `"caps"` or an object in place of a field name fails with `invalid_json` during parsing. A valid name that disagrees with the changed setting fails the separate comparison check.

- `validate` resolves defaults and compares the two strategies field by field. To test a different cap, copy the control and edit only the cap. Keeping a second change in costs produces `uncontrolled_comparison`. Dynamic checks such as positive scores run at each decision.
- `inspect` reports phase results by seed. Add a month to recover the stocks, signals, previous holdings, return contributions, decisions and fees. Sum stock contributions and add the negative cost return to recover that month's net return. Earlier holdings earn the price move. Check for an arm’s `attribution_warning` when contributions and fees fail to reconcile at the precision of the net return.
- `logs` retrieves the decision events. Filter by seed, month, severity or event. Pass `next_offset` as `--offset` to continue. A warning marks a valuation floor. Per-seed event files list the control history first, then the variant.
- `verify` checks the expected file list and hashes against the local manifest. Add `--regenerate` to rebuild each market from the plan and seed, including both sides when the scenario changes. Separately, `replay` recomputes portfolios, metrics, logs and review prompts on the saved markets. Byte comparisons can fail across builds or platforms. Keep the original folder intact.

Starting with 0.2.1, each manifest records the target platform and the Git revision when available for a clean build. Its SHA-256 digest covers the Rust sources, build script, bundled scenario, Cargo manifest and lockfile. Since the Rust 1.100.1 upgrade it also covers the [project toolchain file](../../rust-toolchain.toml). The digest reflects the requested version. It cannot detect a local compiler override or different compiler flags.

Simtick 0.11.0 can verify 0.2.0, 0.2.1, 0.3.0, 0.4.0, 0.4.1, 0.5.0, 0.6.0, 0.7.0, 0.8.0, 0.9.0 and 0.10.0 archives. Sector weighting requires at least 0.11.0. International plans require at least 0.8.0. Regional factors and non-USD accounts require at least 0.9.0. Generator `annual-pe-v4` supports [sector sales paths](../../scenarios/README.md#three-ways-to-lose-2). Run `python3 verification/compatibility.py PATH_TO_0.4.1 PATH_TO_NEW_BINARY` to check examples and a search on your platform. Generator `annual-pe-v3` carries [rounding residuals](../generator/README.md#numerical-boundaries) in deterministic sales. To regenerate an older zero-noise run or verify a search that relies on its exact generated bytes, keep the original executable. Replay reads the saved markets. A reproduction record can come from 0.3.0 onward. Early summaries may omit uncertainty estimates. Missing estimates stay unavailable. Use the original executable for exact historical replay. For a new fee comparison the engine checks the source digest and target and replays a reused baseline. Run the original plan again with the new build if the digest or target differs, or if the old source is unknown. Each run receives a new ID.

The schema describes the canonical JSON representation. Always run `validate` for additional constraints. Preserve unsigned integer seeds exactly. For clients that read numbers into binary64, choose seeds no larger than 9007199254740991 or use a lossless parser.

## Manage saved experiments

Start with `simtick history` for a quick list. Use `simtick history --details` to check every indexed run and see the question, engine build, number of histories, changed rule or scenario, and result. One seed gives one paired history, even when it produces two market files. A run has a `status` such as `completed` and a separate `integrity` field. If one row says `error`, inspect its error before relying on that row. Other rows remain available.

Detailed history checks file hashes and summary identity for standalone runs. For a completed search it also regenerates markets, replays the candidates and checks the selection. This can take time. Discovery and the chosen rule's holdout appear separately. Failed attempts and incomplete searches are unverified. The index uses a manifest or failure record as the marker for a run. A folder missing that marker stays outside `attempts`. Findings live separately and can be checked with `review`.

### Repeat a plan in this build

The example uses the run ID from the first section. The commands below keep its evidence intact.

```sh
simtick reproduce "$run_id" > repeated.json
new_id=$(python3 -c 'import json; print(json.load(open("repeated.json"))["run_id"])')
simtick compare "$run_id" "$new_id"
simtick status --run "$new_id"
simtick history --details
```

`replay` recalculates on the saved markets without creating a run. `reproduce` checks the original, generates markets again with the same plan and seeds, and writes a new run under `--project`. It adds `reproduction.json` to that run's manifest. The record includes the source ID, version, build when known, fingerprints of the source plan and manifest, and comparison results. Review findings stay with their original run. The child can be verified or replayed with the source offline. To recheck the comparison itself, keep both runs. Reusing an observed holdout provides no fresh evidence.

On the same build, the cap example should give `same_plan`, `same_markets` and `same_results` all true with `max_absolute` zero. A successful reproduction can still report differences on another build. Inspect each flag.

- `changed_fields` compares resolved plans, so default values count the same as their explicit equivalents. An array such as the seed list appears under one field. Reordering seeds changes the plan, while comparisons still match histories by seed.
- `same_pairs` checks whether the saved pair files match. For example, a cap of 100% can leave every holding unchanged. The difference is zero for turnover and for fees, so two different primary measures can produce identical pair files. Check `same_primary` before interpreting those numbers. Across different measures, `same_aggregate` and `same_results` are false and `primary_delta_difference` is null.
- `same_markets` compares the exact saved market files on both sides. `same_results` requires the same primary measure, matched seed set, identical portfolio and pair files, and an equal distribution of the primary effect. Run IDs, event logs, prompts and findings are outside that comparison. Reformatting a file can change its hash even when its numbers agree.
- Each effect is variant minus control. Suppose a 40% cap changes HHI by −0.10 and a 30% cap changes it by −0.13 on the same seed. With the 30% run on the right, the difference is −0.03 HHI units. `primary_delta_difference` reports the mean right minus left and largest absolute difference across seeds. It is null for different measures or seed sets. A difference alone cannot isolate a cause when other inputs changed.
- If `precision_warning` appears, the stored difference for at least one seed may have lost its sign or rounded to zero. The warning identifies the first such seed. Inspect its four returns or fees before interpreting the mean. A stored zero can be exact as a file comparison and inconclusive as an estimate. The `reproduce` response also surfaces this warning, even when stored values agree. The saved reproduction format stays unchanged. If an older fee search or run now stops on `analysis_precision`, use the original build to check what it recorded. Reconsider the economic claim separately. See [precision limits](../analysis/README.md#precision-limits).

### Keep a separate copy

```sh
simtick archive "$run_id" --to ../kept-runs
simtick --project ../kept-runs verify --run "$run_id"
simtick compare "$run_id" "$new_id" --from ../kept-runs
```

`archive` copies a completed run, including its findings, and compares the source and copy before making the copy visible. It leaves the original in place and refuses to overwrite an existing ID. Wait for any new findings to finish saving first. Keep the archive private. A second directory on the same disk cannot protect against losing the disk.

Without `--to`, a project at `work/.simtick` uses `simtick-archives` beside `work`. A custom project such as `studies` defaults to a sibling named `studies-archives`. Use the returned `project` directory for `--project` or `--from`. The returned `path` points to just one run. Archive a complete search separately by preserving its whole folder with the design, selection, result and nested runs.

To bring a new run into the active project from an archive, use `simtick reproduce "$run_id" --from ../kept-runs`. The same option on `compare` locates the left run only. A nested search project can also serve as the source. Neither command repeats the selection or draws new seeds. The hashes detect accidental change relative to the local manifest. The files are unsigned.

## Create a market or a rule

```sh
simtick schema --scenario
simtick generate scenarios/carbon.json --seed 7 --month 7
simtick generate scenarios/carbon.json --seed 7 --full > market.json
simtick example custom | simtick run -
simtick example carbon | simtick run -
```

`generate` takes the economic scenario object alone. With no file it uses the charged market from the bundled example. A summary includes the SHA-256 of the exact full output. `run` takes a complete version 1 plan, including the control and the change. The [formula vocabulary](../backtest/README.md) accepts nested JSON expressions. The rules have no access to future frames or external code.

## Compare candidates and check the selection

If you try several rules on the same paths, the winner can look good by chance. See the [16-rule null experiment](../../docs/reviews/2026-12-16/search-and-units.md) and [research limits](../../docs/research/controlled-experiments.md). Declare the control, candidate family, preferred direction, primary metric and holdout size together.

```sh
simtick schema --search
simtick search --example > caps.json
simtick search caps.json --validate
simtick search caps.json
simtick history
simtick search --verify "$search_id"
```

Set `search_id` from the search response before the last command. Its `verify` array includes the original project path. Use the **returned project** under `searches/ID` for `status`, `logs`, `inspect`, `review` and `replay` on an individual run. Keep these directories together. A saved result in history is a file marker. Run verification before relying on it.

1. **Declare.** Candidate zero is the rule variant in `plan`. Each entry in `additional_variants` is another complete strategy, using the same defaults as a standalone strategy. Change only the field in `plan.comparison.field` relative to the shared control. The resolved declaration goes into `design.json` before any discovery run. The CLI rejects identical resolved variants and zero noise. Different rules can still produce identical holdings. Validation cannot guarantee enough eligible stocks at every close.
2. **Select.** All candidates use the same discovery seeds. The example compares 40% and 30% caps to uncapped market weights on seeds 7, 19 and 42. Their respective mean HHI changes are about −0.10464 and −0.13126. With `prefer: lower`, index 1 wins. To avoid losing small differences against a huge control, rank the mean of the primary measure itself (`variant_mean`). The first candidate within 1e−12 of the best wins. Keep the paired differences and all the losing scores.
3. **Freeze and test.** The engine draws `holdout_count` distinct integers in 0 through 2⁵³−1 from the operating system, excluding this declaration’s discovery seeds. It writes the chosen plan and new seeds to `selection.json` before running that plan. The example uses eight fresh paths to estimate **30% cap versus uncapped**. It cannot tell us which cap wins on those paths. The result varies with each new search. Use `result.holdout.variant_minus_control` for that comparison. Report its units, sample size and standard error, or explain why the error is unavailable.
4. **Check.** `search --verify` rechecks the declaration, exact selection and result files, referenced manifests, all candidates, seed separation and the chosen comparison. It regenerates markets and replays each standard run. The records are unsigned. Verification cannot detect reuse outside the declared runs or prove what someone saw before the search. Preserve prior attempts and avoid shopping for a successful holdout.

Each candidate writes a full paired experiment. Plan storage for the total number of runs and histories. A dynamic failure stops the search. Earlier runs and the original design stay in the nested project. Use `simtick history` from the parent to find an interrupted search and follow its `next_argv`. An incomplete search supports no holdout claim.

## Challenge a finding

Start a second agent with the project directory and run ID. It can form its own opinion without opening the earlier findings.

```sh
simtick review --run "$run_id" --blind
simtick review --run "$run_id"
```

Copy `answer_format` from the response and fill in the question ID, reviewer, finding and evidence. Cite paths relative to the run directory. For example, an arithmetic check can cite `7/control.json`, `7/variant.json` and `7/pair.json`. Save the finding with `simtick answer --run "$run_id" finding.json`. Further answers append to the history. An answered question can still have conflicting findings. Reading a finding verifies the files it cites. Blind mode hides earlier answers and treats all questions as open.

## What stays on disk

Each completed run has a folder under `runs/ID`. Copy that entire folder into another project's `runs/` directory to share it. The manifest hashes the resolved plan, planning and review questions, summary, per-seed markets and results, and event logs. A rule comparison has one market file per seed. A scenario comparison adds `variant_market.json`. Review findings in `answers/` remain separate from the immutable numerical evidence.

The manifest checks for accidental edits. It is unsigned and cannot authenticate a replacement of both the evidence and its hashes. Replaying the arithmetic cannot establish the realism of the model. Read the [research limits](../../docs/research/README.md).

A rejected static plan writes nothing. If the simulation fails after validation, its folder goes under `failures/ID` with a failure record. `history` lists markers. `status` checks that the failure names this run and contains a structured error. Failed attempts have no completed manifest, so these checks cannot detect every edit. An interrupted process can leave a staging directory in the separate pending list. A retry creates a new attempt.

The plan input limit is 8 MiB. Up to 10,000 distinct seeds are handled one at a time, each with at most one million company observations including opening. Each pair lives in memory, and detailed output grows with every path. Try a few seeds and inspect storage before starting a large batch.

## Review one perspective at a time

Read `review_sequence` from `simtick capabilities` in order. These are tasks for independent reviewers. The CLI lists them and does not contact a model. For a run, give each reviewer the question, project, run ID and `review --run ID --blind`. For code, pin the revision, files and tests. Use the same baseline before showing anyone the other findings.

Ask for a number with units, a file or equation, a way to check it and a result that would disprove the claim. Verify disagreements independently. After a change, record the new revision and repeat the affected checks. For `answer`, use the saved question ID and put the role in `reviewer`. The sequence leaves the stored question set and its version unchanged.

### Where to look after an interrupted run

Both history modes return an optional `pending` list. A path such as `runs/.pending-09999999999999999999-1` has `integrity` set to `unverified`. A writer may still be active. Check for it before attempting recovery. The CLI never promotes this directory by reading its contents. `status` continues to show the latest published attempt. If there are none, pending paths appear under `no_standalone_runs` along with any latest search. The storage roots `runs` and `failures` can be links. Use real directories for individual attempts and regular files for their markers. Links at those two levels are excluded from the index.
