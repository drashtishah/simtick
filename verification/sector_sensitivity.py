"""Test hypothetical output-to-sales mappings within the one-month cap example."""
import json
import math
import statistics
import tempfile
from pathlib import Path

if __package__:
    from .cost_sensitivity import SEEDS, cli
else:
    from cost_sensitivity import SEEDS, cli

SHOCK = -0.02
# Materials and apparel sensitivities. Rescale by the opening market exposure
# to separate industry mix from the size of the deterministic market loss.
CASES = {"common": (1, 1), "apparel_sensitive": (0.5, 1.5),
         "apparel_rescaled": (7/11, 21/11), "materials_sensitive": (1.5, 0.5),
         "materials_rescaled": (21/17, 7/17)}


def read_pair(path, seed):
    pair = json.loads((path / "pair.json").read_text())
    frame = json.loads((path / "market.json").read_text())["frames"][1]
    assert pair["seed"] == seed and not any(s["floor_applied"] for s in frame["stocks"])
    draws = [(s["id"], frame["market_shock"], s["sector_shock"], s["company_shock"])
             for s in frame["stocks"]]
    return draws, pair["overall"]


def study(project, noisy):
    plan = cli(project, "example", "sector")
    plan.update(question="How does sector sales sensitivity change the cap effect?",
                hypothesis="Greater apparel sensitivity hurts the cap in a contraction.")
    if noisy:
        plan["scenario"]["noise"] = cli(project, "example", "cap")["scenario"]["noise"]
        plan["seeds"] = SEEDS
    baseline = {}
    reports = {}
    for label, (a, b) in CASES.items():
        plan["scenario"]["phases"][0]["sector_growth"] = {
            "materials": SHOCK * a, "apparel": SHOCK * b}
        run = cli(project, "run", "-", plan=plan)["run_id"]
        cli(project, "verify", "--run", run, "--regenerate")
        cli(project, "replay", "--run", run)
        effects, changes = [], []
        for seed in plan["seeds"]:
            draws, row = read_pair(project / "runs" / run / str(seed), seed)
            effect = row["primary_delta"]
            assert abs(effect - (row["variant"]["net_return"] - row["control"]["net_return"])) < 1e-13
            if label == "common":
                baseline[seed] = (draws, effect)
            assert draws == baseline[seed][0]
            if not noisy:
                market = SHOCK * (5*a + 2*b) / 7
                capped = SHOCK * (0.6*a + 0.4*b)
                assert abs(row["control"]["net_return"] - market) < 1e-13
                assert abs(row["variant"]["net_return"] - capped) < 1e-13
                if label.endswith("_rescaled"):
                    assert abs(market - SHOCK) < 1e-13
            effects.append(effect * 10000)
            changes.append((effect - baseline[seed][1]) * 10000)
        reports[label] = dict(effect_bp=statistics.mean(effects),
                              change_from_common_bp=statistics.mean(changes),
                              paired_change_se_bp=(statistics.stdev(changes) /
                                                   math.sqrt(len(changes))) if noisy else None)
    return reports


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run this diagnostic without -O to keep checks enabled")
    with tempfile.TemporaryDirectory() as folder:
        print(json.dumps({label: study(Path(folder), noisy) for label, noisy in
                          (("quiet", False), ("noisy", True))}, indent=2))
