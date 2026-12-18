"""Reconcile cap effects on the same 64 one-year paths at three trading fees."""
import argparse
import json
import math
import statistics
import tempfile
from fractions import Fraction
from pathlib import Path

if __package__:
    from .cost_sensitivity import SEEDS, cli
    from .oracle import portfolio
else:
    from cost_sensitivity import SEEDS, cli
    from oracle import portfolio


def aligned(*columns):
    if len({len(column) for column in columns}) != 1:
        raise AssertionError("Mismatched evidence lengths")
    return zip(*columns)


def check(actual, expected):
    if not math.isclose(actual, expected, rel_tol=1e-12, abs_tol=1e-14):
        raise AssertionError(f"{actual} differs from {expected}")


def arm(path, name, frames, periods, cap, fee):
    """Rebuild holdings from saved prices and decompose each phase in opening NAV units."""
    rows = portfolio(frames, cap, 1, fee)
    saved = json.loads((path / f"{name}.json").read_text())["records"]
    for actual, expected in aligned(saved, rows):
        for key in ("month", "nav", "turnover", "cost"):
            check(actual[key], expected[key])
        for key in ("weights", "trades"):
            if actual[key].keys() != expected[key].keys():
                raise AssertionError((path, name, key))
            for stock, amount in expected[key].items():
                check(actual[key][stock], amount)

    prices = [{s["id"]: s["price"] for s in frame["stocks"]} for frame in frames]
    phases = []
    compounded = Fraction(1)
    start = 0
    for phase in periods:
        end = start + phase["months"]
        initial = rows[start]["nav"]
        pnl = dict.fromkeys(prices[0], 0)
        trades = dict.fromkeys(prices[0], 0)
        costs = 0
        for t in range(start + 1, end + 1):
            prev = rows[t - 1]
            costs += rows[t]["cost"]
            for stock, weight in prev["weights"].items():
                move = prices[t][stock] / prices[t - 1][stock] - 1
                pnl[stock] += prev["nav"] * weight * move
                trades[stock] += abs(rows[t]["trades"][stock])
        net = rows[end]["nav"] / initial - 1
        if (sum(pnl.values()) - costs) / initial != net:
            raise AssertionError((path, phase["name"], "stock reconciliation"))
        compounded *= 1 + net
        phases.append(dict(phase=phase["name"], net=net,
                           opening_weights=rows[start]["weights"],
                           absolute_trades=trades, fee=costs / initial,
                           contributions={k: v / initial for k, v in pnl.items()}))
        start = end
    if start != len(rows) - 1 or compounded != rows[-1]["nav"]:
        raise AssertionError((path, name, "compounding"))
    return dict(phases=phases, net=compounded - 1, paid=sum(r["cost"] for r in rows),
                last=rows[-1]["cost"])


def one_seed(path, periods, seed, fee):
    frames = json.loads((path / "market.json").read_text(), parse_float=Fraction)["frames"]
    pair = json.loads((path / "pair.json").read_text())
    if pair["seed"] != seed:
        raise AssertionError((path, "seed"))
    control = arm(path, "control", frames, periods, Fraction(1), fee)
    variant = arm(path, "variant", frames, periods, Fraction(2, 5), fee)
    effect = variant["net"] - control["net"]
    check(pair["overall"]["primary_delta"], effect)
    deltas = []
    for a, b, saved in aligned(control["phases"], variant["phases"], pair["phases"]):
        delta = b["net"] - a["net"]
        check(saved["primary_delta"], delta)
        deltas.append(delta)
    return dict(seed=seed, control=control, variant=variant, effect=effect,
                phases=deltas, extra_fees=variant["paid"] - control["paid"],
                final_fee_gap=variant["last"] - control["last"])


def sign(x):
    return 0 if abs(x) <= 1e-12 else (1 if x > 0 else -1)


def se_bp(rows, key):
    if len(rows) < 2:
        return None
    return statistics.stdev(float(r[key]) for r in rows) * 10_000 / math.sqrt(len(rows))


def summary(fee, rows, free, periods):
    def mean_bp(key):
        return float(statistics.mean(r[key] for r in rows) * 10_000)

    for row, base in aligned(rows, free):
        row["wealth_drag"] = base["effect"] - row["effect"]
    return dict(cost_bps=fee, effect_bp=mean_bp("effect"),
                se_bp=se_bp(rows, "effect"), wealth_drag_se_bp=se_bp(rows, "wealth_drag"),
                phase_effect_bp={p["name"]: float(statistics.mean(r["phases"][i] for r in rows) * 10_000)
                                 for i, p in enumerate(periods)},
                extra_fees_bp=mean_bp("extra_fees"), wealth_drag_bp=mean_bp("wealth_drag"),
                final_fee_gap_bp=mean_bp("final_fee_gap"),
                reversed_seeds=[r["seed"] for r, b in aligned(rows, free)
                                if sign(r["effect"]) * sign(b["effect"]) < 0],
                reversed_by_last_fee=[r["seed"] for r in rows
                                      if sign(r["effect"]) * sign(r["effect"] + r["final_fee_gap"]) < 0])


def reversal_control(project):
    # Only Kiln changes. The other three companies keep equal capitalisations.
    plan = cli(project, "example", "sector")
    plan["question"] = "Can the last rebalance fee reverse the cap result?"
    plan["hypothesis"] = "The cap wins before the last reset and loses after it."
    plan["scenario"]["companies"][0]["sector"] = "kiln_only"
    periods = [dict(name=name, months=1, monthly_growth=0, carbon_price=0,
                    sector_growth={"kiln_only": rate})
               for name, rate in (("dip", -0.10), ("rise", 0.13))]
    plan["scenario"]["phases"] = periods
    paths = []
    for fee in (0, 50):
        for rule in (plan["control"], plan["comparison"]["variant"]):
            rule["cost_bps"] = fee
        run = cli(project, "run", "-", plan=plan)["run_id"]
        cli(project, "verify", "--run", run)
        paths.append(one_seed(project / "runs" / run / "7", periods, 7, fee))
    free, paid = paths
    report = summary(50, [paid], [free], periods)
    # Market return = (4/7) * 0.017. Opening cap weight is 0.4 each month.
    benchmark = Fraction(4, 7) * Fraction(17, 1000)
    check(free["effect"], 0.96 * 1.052 - 1 - benchmark)
    check(paid["effect"] + paid["final_fee_gap"], 0.95988 * 1.052 - 1 - benchmark)
    check(paid["final_fee_gap"], 0.95988 * 0.24 * 0.13 * 0.005)
    if report["reversed_seeds"] != [7] or report["reversed_by_last_fee"] != [7]:
        raise AssertionError("Missing known sign reversal")
    return dict(free_bp=10000 * free["effect"],
                before_last_bp=10000 * (paid["effect"] + paid["final_fee_gap"]),
                after_last_bp=10000 * paid["effect"])


def study(project, details):
    plan = cli(project, "example", "cap")
    plan.update(seeds=SEEDS, primary="net_return",
                question="How do fees change the 40% cap effect over one year?",
                hypothesis="Higher fees reduce the net advantage of the cap.")
    for rule in (plan["control"], plan["comparison"]["variant"]):
        rule["cost_bps"] = 0
    periods = plan["scenario"]["phases"]
    first = cli(project, "run", "-", plan=plan)["run_id"]
    results = []
    for fee in (0, 10, 50):
        if fee:
            comparison = cli(project, "cost-sensitivity", "--run", first, "--cost-bps", str(fee))
            current = comparison["second"]["run_id"]
        else:
            current = first
        cli(project, "verify", "--run", current)
        rows = []
        for seed in SEEDS:
            path = project / "runs" / current / str(seed)
            base = project / "runs" / first / str(seed)
            if (path / "market.json").read_bytes() != (base / "market.json").read_bytes():
                raise AssertionError((seed, "unmatched markets"))
            rows.append(one_seed(path, periods, seed, fee))
        if fee == 0:
            free = rows
        report = summary(fee, rows, free, periods)
        if fee:
            check(comparison["change_in_effect"]["mean"], -report["wealth_drag_bp"] / 10_000)
            check(comparison["change_in_effect"]["monte_carlo_se"], report["wealth_drag_se_bp"] / 10_000)
        if details:
            report["paths"] = rows
        results.append(report)
    return dict(paired_seeds=len(SEEDS), results=results, reversal_control=reversal_control(project))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--details", action="store_true", help="include seed and phase records")
    with tempfile.TemporaryDirectory() as folder:
        print(json.dumps(study(Path(folder), parser.parse_args().details), default=float, indent=2))
