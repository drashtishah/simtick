"""Measure how trading costs change the net return effect of a 40% cap."""

import json
import math
import statistics
import subprocess
import tempfile
from fractions import Fraction
from pathlib import Path

if __package__:
    from .oracle import portfolio
else:
    from oracle import portfolio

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


def effect(directory, seed, fee):
    """Use only saved market inputs to reconstruct both wealth paths."""
    path = directory / str(seed)
    market = json.loads((path / "market.json").read_text(), parse_float=Fraction)
    pair = json.loads((path / "pair.json").read_text())
    if pair["seed"] != seed:
        raise ValueError(f"Unexpected seed in pair for {seed}")
    ends = []
    for arm, cap in (("control", Fraction(1)), ("variant", Fraction(2, 5))):
        independent = portfolio(market["frames"], cap, 1, fee)
        rows = json.loads((path / f"{arm}.json").read_text())["records"]
        if len(rows) != len(independent):
            raise AssertionError(f"History length differs for {arm} on seed {seed}")
        for row, ref in zip(rows, independent):
            if row["month"] != ref["month"] or not math.isclose(
                row["nav"], ref["nav"], rel_tol=1e-12, abs_tol=1e-14
            ):
                raise AssertionError(f"Check {arm} on seed {seed}, month {ref['month']}")
        ends.append(independent[-1]["nav"])
        if seed == SEEDS[0]:
            print(f"{arm} net return = {100 * float(ends[-1] - 1):.8f}%")
    delta = float(ends[1] - ends[0])
    if not math.isclose(delta, pair["overall"]["primary_delta"], rel_tol=1e-12, abs_tol=1e-14):
        raise AssertionError(f"Paired effect differs for seed {seed}")
    return 100 * delta  # percentage points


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
            a = effect(zero, seed, 0)
            b = effect(paid, seed, 25)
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
