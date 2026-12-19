# Hedge fund research projects

Pick a question. Run the project, inspect one decision, then change the assumption most likely to reverse the conclusion. Each brief links a public research question, paper or practitioner example. The portfolios are fictional, long-only equity books. The passenger project replays reported company data. These are research exercises, with no claim of investable performance or evidence about how often desks ask each question.

## What is synthetic?

All nine portfolios trade fictional securities at invented or simulated prices. Eight exercises are entirely synthetic. **FX attribution** uses historical World Bank GDP growth to calibrate a synthetic market. **Passenger proxy** is the tenth exercise and uses observed Mexican airport traffic and GDP releases. It has no trades. A source for the question is separate from the data used to answer it. The list and each new report label the data. The launcher cannot establish provenance for a user-supplied override.

## Pick a project

| Desk question | Start here | What to challenge |
| --- | --- | --- |
| Is a value screen just an industry bet? | [earnings-yield](projects/earnings-yield/) | Switch the industry hit by a downturn. The sign reverses. |
| Does matching the benchmark eliminate a sector bet? | [sector-neutral](projects/sector-neutral/) | Follow a 60/40 allocation through a sector slump, a reset and a company-specific loss. Then move the loss to its rival. |
| Could the trade use that financial report? | [signal-delay](projects/signal-delay/) | Inspect the signal date and the fill date around two price shocks. |
| Can a delayed feed change which report we trade on? | [report-vintages](projects/report-vintages/) | Move a delivery back one second, then change a correction and check every earlier fill. |
| Does less turnover improve net returns? | [rebalance-cost](projects/rebalance-cost/) | Remove fees and measure what changed while weights drifted. |
| How much protection does a single-name limit buy? | [sector-shock](projects/sector-shock/) | Check where the excess weight went and whether the limit still binds between resets. |
| Was performance driven by stocks or currencies? | [fx-attribution](projects/fx-attribution/) | Reconcile one EUR return and reverse the currency trend. |
| Is a macro series useful for company research? | [passenger-proxy](projects/passenger-proxy/) | Compare held-out traffic errors with lagged observations and check publication dates. |
| Can we trade at five times the capital? | [capacity](projects/capacity/) | Compare fills, cancellations, costs and the next price move. |
| Did the best backtest survive fresh draws? | [rule-selection](projects/rule-selection/) | Preserve three candidates, freeze one and keep the holdout separate. |

## First run

From the repository root with Python 3.8+ and the pinned Rust toolchain, run the following. Building the three executables requires Cargo dependencies. The studies run offline with the Python standard library. Every launcher run needs `simtick`. The capacity and report timing exercises each need their own example executable. Build both for `all`.

```sh
cargo build --locked --release --bin simtick --example capacity --example vintages
python3 research/library.py list
python3 research/library.py validate all
python3 research/library.py run all --out .simtick/desk-01
python3 research/library.py verify .simtick/desk-01
```

Read **`.simtick/desk-01/report.md`** first. Each row of results links its exact input and full numerical output. Every run needs a new directory. A failed batch keeps its partial evidence and has no completed `index.json`. A search spends fresh paths even if you later discard it. To recheck existing evidence, use `verify`. To review a new hypothesis, choose a new output directory, record which results informed the choice and label reuse of a tested panel exploratory.

### Try one modification

```sh
file="$(mktemp)"
python3 - <<'PYTHON' > "$file"
import json
from pathlib import Path
plan = json.loads(Path("research/projects/earnings-yield/plan.json").read_text())
plan["scenario"]["phases"][1]["sector_growth"] = {"health": -0.10}
plan["question"] = "What happens when the downturn hits health?"
plan["hypothesis"] = "Avoiding health reduces mean maximum drawdown."
print(json.dumps(plan))
PYTHON
python3 research/library.py run earnings-yield --input "$file" --out .simtick/health
```

An input override applies to one project only. Update the question and hypothesis along with any changed design. For full flexibility use the native [CLI](../src/cli/README.md). For a custom traffic comparison, take the saved `passenger-proxy/input.json` as the format. Keep the series, drivers, units and reporting dates together.

## Read the results like a reviewer

- In a regular paired test, the reported change is variant minus control across matched histories. A drawdown change of +1 percentage point means a deeper loss. 100 basis points (bp) equal one percentage point (pp). Turnover adds one-way trade fractions across the horizon. Monte Carlo standard error describes sampling under the fixed model. It cannot tell you whether the story is realistic.
- Each paired project has its own `project/` directory. Use the printed run ID and this directory with `inspect`, `logs` or `review`. The file `planning.json` has the planning questions. Give a second researcher `blind.json` before showing your interpretation. It contains prompts and evidence paths. Keep the test result and request an independent calculation as well as a replay. [AQR discusses why these checks differ](https://www.aqr.com/insights/perspectives/the-replication-crisis-that-wasnt).
- `result.json` reports the preselected metric. `attribution.json` always explains **net return** by seed, phase, position and fees, even when the primary metric is drawdown or turnover. The search reports all discovery results and one fresh comparison. Its attribution and blind review cover the selected holdout in the nested search project.
- The capacity, report timing and passenger exercises are deterministic, so the launcher runs them directly and snapshots the input and output. Their validation step also calculates the result. For plans, validation is static and cannot ensure every path will finish.
- `index.json` records the engine build, evidence IDs and checksums. Verification rechecks the saved copies, regenerates and replays portfolio evidence, verifies the frozen search and recomputes direct exercises. Keep the same build, including the example executables used. The launcher still reads version 1 batches. Version 2 also freezes each bundled declaration and checks its numerical expectation on run and replay. Keep an independent copy of the index if you need a trusted reference. The launcher cannot detect selection across other directories.

## Add a research question

Start from a public question or a research paper. Find the smallest portfolio in which the answer could change. Link it to a numbered gap in [features.md](features.md), write a test, then implement the missing capability. Use [the timing study](projects/report-vintages/) as a complete example. The [first review](../docs/reviews/2026-12-19-research-library.md) and [timing review](../docs/reviews/2026-12-19-report-vintages.md) record independent checks.

For a paired comparison, start a private draft from an existing design. This command creates three files, collects no prices and spends no simulation paths.

```sh
python3 research/library.py draft industry-control --from sector-neutral \
  --question "Does the margin ranking still work inside each industry?" \
  --source https://www.aqr.com/-/media/AQR/Documents/Insights/Journal-Article/FAJ-LowRisk-Investing-Without-Industry-Bets.pdf \
  --feature 2
```

1. In `.simtick/drafts/industry-control/README.md`, describe the gap and the outputs needed to decide it. Record the reference with a page or table, data source, units, control, intervention, decision clock, horizon, effect threshold and adverse case. Calculate one small answer by hand.
2. Edit `plan.json`. Its hypothesis and seeds start empty so the previous experiment cannot run by accident. Specify a new panel or document any reuse. The draft inherits the template’s assumptions. If the control cannot be expressed yet, record the failure and add a test before extending Rust. For a working sector control, use the [sector-neutral plan](projects/sector-neutral/plan.json). A changing parent index remains open.
3. Once expressible, use `python3 research/library.py validate sector-neutral --input .simtick/drafts/industry-control/plan.json` and run that override into a new directory. A custom run preserves evidence and skips the original project's expected value. Report any misses and trials. Keep private data outside Git.
4. Complete `case.json`. Use the existing `kind` for the executable and input format. Label `data` as `synthetic`, `calibrated` or `observed`. Set `check.path` to a dotted numeric result field, `expected` to an independently checked answer and `tolerance` to an absolute error in native units. Set `challenge` to the collected `test_module.test_function` that changes a consequential assumption. A regression confirms reproducibility. An economic hypothesis can still fail. A search checks only the discovery choice and never targets the sign of a fresh draw.
5. Move the reviewed public files together into `research/projects/SLUG/`. Link the folder from its numbered feature row and include the source link in its README. Each new paired project is discovered automatically. For another execution format also add its input, validation, evidence, reporting and build steps. Follow the [method review procedure](../docs/research/method-review.md) and register the changes. Keep the feature open until a second reader verifies its acceptance test.

Run `SIMTICK_PROFILE=release python3 -m unittest discover -s research -p 'test_*.py' -v` to exercise these checks. This suite includes a disposable fresh search. A mismatched numerical result in an earlier bundled project stops a batch before selection, retains evidence and leaves the batch incomplete. Use `verify` on an existing result when no fresh search is wanted.
