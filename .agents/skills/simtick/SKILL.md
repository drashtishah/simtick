---
name: simtick
description: Use for Simtick's fictional equity experiments. Design or run paired simulations, invent JSON portfolio rules, audit saved results, explain the Rust engine to a beginner, or change and test its models and CLI.
---

# Simtick

Start with the owner's question and the [README](../../../README.md). The owner chooses the economic story. Make routine implementation choices, say what you assumed and surface decisions that would change the question. For a beginner, follow one company's sales through earnings and price to a portfolio holding. Introduce a Rust term when it explains a step. Show what the owner can change and how to see the effect.

## Turn a story into a check

Write down the question, expected direction, primary measure, time span and seeds before comparing results. A seed selects a repeatable set of surprises. Specify the baseline and one change.

- For a rule, copy the control and change one declared strategy field on the identical market history.
- For a scenario, vary one supported phase input while keeping the strategy, calendar, firms and random surprises aligned. Check the [input units](../../../scenarios/README.md).
- For two interacting changes, repeat the same paired test at the second setting and compare the two differences on matched seeds. See the [fee example](../../../docs/lessons/cost-sensitivity.md).
- For a family of rules changing the same field, use [the declared search](../../../src/cli/README.md#compare-candidates-and-check-the-selection). Start with `simtick search --example` and `simtick schema --search`. Choose the primary measure, direction and holdout size before running. Run `simtick search FILE --validate`, then `simtick search FILE`. Record the parent project, search ID and nested project. Run `simtick search --verify ID` at the parent. Use the nested project for individual runs. Report all discovery scores and the selected rule’s holdout against the control separately. Keep failed attempts. Retesting on the same holdout after changing a rule makes the comparison exploratory.

**Try it by hand.** Four fictional firms worth 24, 6, 6 and 6 million give the largest firm 24/42, about 57% of the portfolio. Limit it to 40% and divide the rest equally. The weights become 40%, 20%, 20%, 20%. Square each fraction and add to measure concentration (HHI). It falls from about 0.388 to 0.28. With flat prices both portfolios earn zero. Reproduce this special case with `cargo test --locked --test experiment static_prices_and_phase_boundaries`. The CLI example below lets prices move.

## Run locally or resume

From the Simtick root with stable Rust, build the checkout and use its own help. For existing work, use `simtick history` and `simtick status --run ID` first. Keep the same `--project DIR` throughout if the evidence lives outside the default `.simtick`.

```sh
cargo build --locked --release
export PATH="$PWD/target/release:$PATH"
simtick --help
simtick capabilities
simtick schema
plan=$(mktemp)
simtick example cap > "$plan"
simtick validate "$plan"
simtick review --plan "$plan"
```

Resolve planning questions and check defaults before `simtick run "$plan"`. Start with a few seeds. Follow the returned `next_argv` and keep the project path, engine version, Git revision and run ID. On failure, read the error field and hint, preserve any failure record and retry with a corrected plan. Each follow-up gets a new run.

### Invent a rule within the schema

Start from `simtick example custom`. Explain the economic meaning of a score and check its units. For example, `{"score":{"div":["earnings","revenue"]}}` as the variant's `weighting` gives 0.1 for annual earnings of 2 million on sales of 20 million. Try a new ratio using only the [documented fields and operations](../../../src/backtest/README.md) visible in the signal month. Keep external code and future observations out of rules. Test zero denominators, nonpositive scores and too few eligible firms for the cap. Validation alone cannot catch every path. Inspect a decision and its fill date. Test delayed signals separately if immediate availability matters.

## Trace and challenge a result

Use the [CLI walkthrough](../../../src/cli/README.md) for exact arguments. For the cap example, set `run_id` to the returned ID.

```sh
simtick inspect --run "$run_id" --seed 7 --month 7
simtick logs --run "$run_id" --seed 7
simtick verify --run "$run_id" --regenerate
simtick replay --run "$run_id"
```

Reconcile prior holdings' return contributions less fees to the month's net return. For a cap, compare drifted `pre_weights` with post-trade `weights` at a scheduled reset. A stock can exceed the cap between decisions. Check warnings such as a valuation floor. Verification checks saved hashes. Adding `--regenerate` rebuilds both markets from the plan and seed where applicable. Replay recalculates on saved markets. Use the original build for byte-identical replay, including prompts. These checks cannot establish economic realism.

Report [variant minus control](../../../src/analysis/README.md) in the measure's units, seed count, spread and Monte Carlo standard error when available. Explain that more draws can narrow sampling error while assumptions stay uncertain. Label exploratory searches and retest selected rules on fresh seeds. State the limitation most likely to change the answer. Keep conclusions within the fictional model and avoid investment advice.

Give an independent reviewer the project and ID for `simtick review --run "$run_id" --blind`. Check disagreements against run-relative evidence paths. Use the returned `answer_format` and `simtick answer --run "$run_id" finding.json` to append findings. Preserve the original evidence and unresolved questions.

## Change one assumption at a time

Read the [Rust guide](../../../docs/decisions/0002-rust-and-agents.md) and use the README's module map. For a cap study change both `control.cost_bps` and `comparison.variant.cost_bps` together in a copy of the plan. A new fee calculation belongs in the Rust library. Keep CLI parsing and storage separate. Check [research notes](../../../docs/research/README.md) and primary sources for a new model claim. Document what the source supports, illustrative choices, units, limitations and a reproducible example. Keep proposals distinct from accepted [decisions](../../../docs/decisions/).

Check Git status and recent history. Preserve unrelated edits. Pin existing behavior with a small known-answer test before moving code. Separate a refactor from a change in behavior so either can be reverted alone. Test a failure too. For public JSON changes check schemas, examples, errors and replay compatibility together.

Run the [relevant tests](../../../tests/README.md), then `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` for Rust changes. Keep the runtime and analysis in Rust. Use the [independent Python checks](../../../verification/README.md) for affected arithmetic, property tests for invariants, targeted mutations to test detection and Lean for suitable exact identities. Distinguish a proof of a formula from verification of the implementation. Get a fresh review of each part, reproduce findings and fix consequential issues. Inspect the staged diff, exclude private data and run output, and keep each authorized Git checkpoint focused. Explain the change, checks, remaining uncertainty and how to undo it.

## Check the research and the claim

Read [the testing expansion](../../../docs/reviews/2026-12-16/testing-expansion.md) when auditing selection, uncertainty, lag or recovery. For calendar changes check the Rust grid, `python3 verification/delayed.py -v` after a debug build, and the production helper in Kani. For changes to sampling or the paired SE, run `cargo test --locked --release --test calibration -- --ignored --nocapture`. Never count two models sharing innovations as independent repeats.

Use the [audit map](../../../docs/reviews/2026-12-16/README.md) and `simtick capabilities`. For each affected part, give a fresh reviewer the revision, question, code, relevant tests and cited methods. Use GPT-6.3 Astra when available. Verify the source page or equation, identify what is assumed locally, check dimensions, independently recalculate a known answer, and try an adverse case. Include script or proof changes in the review. Record the outcome in Git. A change to a formula calls for a test that fails with the old error and passes after the fix.

Assign two independent perspectives for consequential findings. Start with the same blind evidence. Give the skeptic a concrete task such as constructing a null where the claimed effect must vanish, then perturb the cutoff or timing. Ask the demanding research director which single sentence can be published, which result contradicts a stronger claim and which control is missing. Keep criticism focused on evidence. Reviewers should give a seed, month, quantity, unit and a way to reproduce the result. Reconcile disagreements with an independent calculation. A persona label alone adds no evidence.

## Independent code review

For each substantive engine change, get a fresh Codex review and by default a second, focused review through the [official Antigravity CLI](https://antigravity.google/docs/faq/) when the project owner has enabled personal subscription use. The maintainer has requested this for public Simtick code. Use only authorized material on the maintainer's own account. Keep this tooling outside the Rust runtime and CI.

1. Check `agy login --status`, `agy models` and `agy usage --json` without submitting a prompt. Verify Google OAuth, plan quota in both time windows, the default account provider, no ADC override and no AI credit overages. Use the host workspace's account check if available. Prioritize media work when quota is tight. As a starting budget, defer optional code requests below half of either allowance or when already reserved for an active job. If unavailable, state the gap and proceed with independent local review. Never switch to paid APIs or add credits.
2. Use one available model per focused review. Prefer Neon for the interactions between simulation, accounting and analysis. Carbon can check a difficult calculation. Hydrogen can review a small CLI change. Use an exact listed model identifier. For a broad change start with the riskiest assumption and relevant tests.
3. In a clean temporary directory stage only public or explicitly cleared sources, tests and relevant diff. Exclude Git metadata, private findings, local runs and credentials. Record the reviewed revision. Start a fresh read-only task in that directory. For example, set `model` to the checked slug and use the following command.

```sh
agy --sandbox --settings '{"modelProvider":"","useG1Credits":false}' \
  --model "${model:?choose an available model}" --output-format json \
  --disable-slash-commands --print-timeout 300s \
  -p 'Inspect the staged Rust sources and tests using built-in readers only. No edits, shell or network. Trace the first period after a phase boundary. Report up to two correctness issues with file, function, counterexample and expected result. Distinguish assumptions from bugs. If clean, name the most valuable missing test.'
```

4. Check the exit code, JSON status, reviewed scope and actual response. A timeout or empty answer is inconclusive. Never treat a clean review as proof. Reproduce substantive claims with a local failing test or independent calculation before changing code. Save the outcome, disagreements, coverage gaps and tests in the checkpoint notes without private session metadata.

## Leave a review trail in Git

Start a resumed task with `git status --short`, `git log -p -- docs/reviews` and the relevant module history. Write one dated Markdown record per substantive review in `docs/reviews/`. Use [the first review](../../../docs/reviews/2026-12-16-engine.md) as an example. Record the question, exact base SHA and any local diff, material made available, actual reviewer and scope, exclusions, findings, disagreements, failed attempts, accepted and rejected suggestions with reasons, reproduction commands, verification results, links to fix commits and remaining work. Keep it factual and omit account data, raw sessions and private inputs.

Commit each independently reversible change with a descriptive subject. Use the body to explain why, who or what found the issue, what changed and how it was checked. Publish the review note as a follow-up that links those commits. Even a clean or inconclusive review deserves a short record. Check staged paths and never fold unrelated edits into the checkpoint.
