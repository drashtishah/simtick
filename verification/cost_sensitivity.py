"""Measure how trading costs change the net return effect of a 40% cap."""

import json
import math
import statistics
import subprocess
import tempfile
from pathlib import Path

BINARY = Path(__file__).resolve().parents[1] / "target/debug/simtick"
SEEDS = list(range(1, 65))


def cli(project, *args, plan=None):
    result = subprocess.run(
        [str(BINARY), "--project", str(project), *args],
        input=json.dumps(plan) if plan else None,
        text=True,
        stdout=subprocess.PIPE,
        check=True,
    )
    return json.loads(result.stdout)


def run(project, cost):
    plan = cli(project, "example", "cap")
    plan.update(
        seeds=SEEDS,
        primary="net_return",
        question=f"At {cost} bps, how does a 40% cap change full-year net return?",
        hypothesis="The cap effect on net return is smaller at 25 bps than at 0 bps.",
    )
    plan["control"]["cost_bps"] = cost
    plan["comparison"]["variant"]["cost_bps"] = cost
    summary = cli(project, "run", "-", plan=plan)
    run_id = summary["run_id"]
    cli(project, "verify", "--run", run_id)
    print(f"{cost} bps, warning events = {summary['warning_events']}")
    return project / "runs" / run_id


def effect(directory, seed):
    pair = json.loads((directory / str(seed) / "pair.json").read_text())
    if pair["seed"] != seed:
        raise ValueError(f"Unexpected seed in pair for {seed}")
    overall = pair["overall"]
    if seed == SEEDS[0]:
        for arm in ("control", "variant"):
            print(f"{arm} net return = {100 * overall[arm]['net_return']:.8f}%")
    return 100 * overall["primary_delta"]  # percentage points


def report(label, values):
    sd = statistics.stdev(values)
    se = sd / math.sqrt(len(values))
    print(f"{label}: mean {statistics.mean(values):.8f}, SD {sd:.8f}, SE {se:.8f}")
    return statistics.mean(values), sd, se


def main():
    with tempfile.TemporaryDirectory() as tmp:
        zero = run(Path(tmp) / "free", 0)
        paid = run(Path(tmp) / "paid", 25)
        free_effects, paid_effects, changes = [], [], []
        print(f"Seed {SEEDS[0]} at 0 then 25 bps")
        for seed in SEEDS:
            market = Path(str(seed)) / "market.json"
            if (zero / market).read_bytes() != (paid / market).read_bytes():
                raise ValueError(f"Market mismatch for seed {seed}")
            a = effect(zero, seed)
            b = effect(paid, seed)
            free_effects.append(a)
            paid_effects.append(b)
            changes.append(b - a)

        print(f"{len(changes)} histories, all figures below in percentage points")
        report("Cap effect at 0 bps", free_effects)
        report("Cap effect at 25 bps", paid_effects)
        expected = report("Change in cap effect", changes)
        rust = cli(Path(tmp) / "rust", "cost-sensitivity")["change_in_effect"]
        for key, value in zip(("mean","sample_sd","monte_carlo_se"),expected):
            if not math.isclose(100 * rust[key], value, rel_tol=1e-11, abs_tol=1e-13):
                raise AssertionError(f"{key} disagrees with independent calculation")
        print("Rust interaction matches independent Python checks.")


if __name__ == "__main__":
    main()
