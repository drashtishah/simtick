# Reproduce a result from the command line

All data commands return JSON. Use `--help` for human help. `--json` is accepted and optional. A failed command has a nonzero exit code and a JSON error on standard error with a code, field, message, hint and retry flag. Files named `-` come from standard input.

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

Use `--project DIR` consistently to replace the default `.simtick`. The returned `next_argv` contains argument arrays with the project path. Use `history` to locate earlier attempts and `status --run ID` to resume a particular one.

- `validate` resolves defaults and compares the two strategies field by field. To test a different cap, copy the control and edit only the cap. Keeping a second change in costs produces `uncontrolled_comparison`. Dynamic checks such as positive scores run at each decision.
- `inspect` reports phase results by seed. Add a month to recover the stocks, signals, previous holdings, return contributions, decisions and fees. Sum stock contributions and add the negative cost return to recover that month's net return. Earlier holdings earn the price move. Check for an arm’s `attribution_warning` when contributions and fees fail to reconcile at the precision of the net return.
- `logs` retrieves the decision events. Filter by seed, month, severity or event. Pass `next_offset` as `--offset` to continue. A warning marks a valuation floor. Per-seed event files list the control history first, then the variant.
- `verify` checks the expected file list and hashes against the local manifest. Add `--regenerate` to rebuild each market from the plan and seed, including both sides when the scenario changes. Separately, `replay` recomputes portfolios, metrics, logs and review prompts on the saved markets. Byte comparisons can fail across builds or platforms. Keep the original folder intact.

A 0.2.1 manifest includes a SHA-256 digest of the Rust sources, build script, bundled scenario, Cargo manifest and lockfile, plus the target platform and Git revision when available for a clean build. It omits compiler flags. `verify` also reads 0.2.0 archives. Use the original executable for exact historical replay. For a new fee comparison the engine checks the source digest and target and replays a reused baseline. Run the original plan in the new build first if the old source is unknown. Each trial receives a new ID.

The schema describes the canonical JSON representation. Always run `validate` for additional constraints. Preserve unsigned integer seeds exactly. For clients that read numbers into binary64, choose seeds no larger than 9007199254740991 or use a lossless parser.

## Create a market or a rule

```sh
simtick schema --scenario
simtick generate scenarios/carbon.json --seed 7 --month 7
simtick generate scenarios/carbon.json --seed 7 --full > market.json
simtick example custom | simtick run -
simtick example carbon | simtick run -
```

`generate` takes the economic scenario object alone. With no file it uses the charged market from the bundled example. A summary includes the SHA-256 of the exact full output. `run` takes a complete version 1 plan, including the control and the change. The [formula vocabulary](../backtest/README.md) accepts nested JSON expressions. The rules have no access to future frames or external code.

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

A rejected static plan writes nothing. If the simulation fails after validation, its folder goes under `failures/ID` with a failure record. `history` lists markers. `status` checks that the failure names this run and contains a structured error. Failed attempts have no completed manifest, so these checks cannot detect every edit. An interrupted process can leave a hidden pending folder that is excluded from history. A retry creates a new attempt.

The plan input limit is 8 MiB. Up to 10,000 distinct seeds are handled one at a time, each with at most one million company observations including opening. Each pair lives in memory, and detailed output grows with every path. Try a few seeds and inspect storage before starting a large batch.
