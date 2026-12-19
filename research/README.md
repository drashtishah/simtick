# Hedge fund research projects

Pick a question. Run the project, inspect one decision, then change the assumption most likely to reverse the conclusion. Each brief links a public research question, paper or practitioner example. The portfolios are fictional, long-only equity books. The passenger project replays reported company data. These are research exercises, with no claim of investable performance or evidence about how often desks ask each question.

## Pick a project

| Desk question | Start here | What to challenge |
| --- | --- | --- |
| Is a value screen just an industry bet? | [earnings-yield](projects/earnings-yield/) | Switch the industry hit by a downturn. The sign reverses. |
| Could the trade use that financial report? | [signal-delay](projects/signal-delay/) | Inspect the signal date and the fill date around two price shocks. |
| Does less turnover improve net returns? | [rebalance-cost](projects/rebalance-cost/) | Remove fees and measure what changed while weights drifted. |
| How much protection does a single-name limit buy? | [sector-shock](projects/sector-shock/) | Check where the excess weight went and whether the limit still binds between resets. |
| Was performance driven by stocks or currencies? | [fx-attribution](projects/fx-attribution/) | Reconcile one EUR return and reverse the currency trend. |
| Is a macro series useful for company research? | [passenger-proxy](projects/passenger-proxy/) | Compare held-out traffic errors with lagged observations and check publication dates. |
| Can we trade at five times the capital? | [capacity](projects/capacity/) | Compare fills, cancellations, costs and the next price move. |
| Did the best backtest survive fresh draws? | [rule-selection](projects/rule-selection/) | Preserve three candidates, freeze one and keep the holdout separate. |

## First run

From the repository root with Python 3.8+ and the pinned Rust toolchain, run the following. Building the two executables requires Cargo dependencies. The studies run offline with the Python standard library. Every launcher run needs `simtick`. Only `capacity` and `all` also require the capacity executable.

```sh
cargo build --locked --release --bin simtick --example capacity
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
- The capacity and passenger exercises are deterministic, so the launcher runs them directly and snapshots the input and output. Their validation step also calculates the result. For plans, validation is static and cannot ensure every path will finish.
- `index.json` records the engine build, evidence IDs and checksums. Verification rechecks the saved copies, regenerates and replays portfolio evidence, verifies the frozen search and recomputes both direct exercises. Keep the same build, including the capacity executable for batches that use it. Keep an independent copy of the index if you need a trusted reference. The launcher cannot detect selection across other directories.

See the [feature list](features.md) for what each exercise still needs and the [review trail](../docs/reviews/2026-12-19-research-library.md) for source checks, challenges and fixes. To add an exercise, copy a nearby input into a new project folder, specify the test before running, add its command to `CASES`, a hand check and a failure case to [the tests](test_library.py), and review it under the [method procedure](../docs/research/method-review.md).
