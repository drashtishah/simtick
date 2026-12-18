"""Check saved CLI results against a small rational-arithmetic model."""
import json
import math
import os
import statistics
import subprocess
import tempfile
import unittest
from fractions import Fraction
from itertools import combinations
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BINARY = ROOT / "target/debug" / ("simtick.exe" if os.name == "nt" else "simtick")


def market(scenario):
    growth = {c["id"]: Fraction(1) for c in scenario["companies"]}
    opening = dict(name="opening", months=1, monthly_growth=0, carbon_price=0)
    frames = []
    for phase in [opening] + scenario["phases"]:
        for _ in range(phase["months"]):
            charge = phase["carbon_price"]
            stocks = []
            for c in scenario["companies"]:
                rate = phase.get("sector_growth", {}).get(c["sector"], phase["monthly_growth"])
                growth[c["id"]] *= 1 + rate
                sales = c["revenue"] * growth[c["id"]]
                bill = charge * c["tonnes"] * (1 - c["pass_through"])
                profit = sales * c["margin"] - bill
                minimum = Fraction(c["revenue"]) * c["margin"] / 100
                value = max(profit, minimum) * c["pe"]
                stocks.append(dict(id=c["id"], revenue=sales, carbon_cost=bill,
                                   earnings=profit, floor_applied=profit < minimum,
                                   equity_value=value, price=value / c["shares"],
                                   company_shock=0, sector_shock=0))
            frames.append(dict(month=len(frames), phase=phase["name"],
                               carbon_price=charge, market_shock=0, stocks=stocks))
    return frames


def allocate(values, cap):
    # Exhaustively try binding sets. Feasible for this four-company fixture.
    for size in range(len(values)):
        for fixed in combinations(values, size):
            free = sum(v for k, v in values.items() if k not in fixed)
            scale = (1 - size * cap) / free
            weights = {k: min(scale * v, cap) for k, v in values.items()}
            if sum(weights.values()) == 1:
                return weights
    raise ValueError("infeasible cap")


def portfolio(frames, cap, interval, bps, *, available=None):
    units = {}
    records = []
    for frame in frames:
        t = frame["month"]
        price = {s["id"]: s["price"] for s in frame["stocks"]}
        marked = {k: q * price[k] for k, q in units.items()}
        before = sum(marked.values()) if t else Fraction(1)
        drift = {k: v / before for k, v in marked.items()}
        reset = t % interval == 0 and (available is None or t in available)
        values = {s["id"]: s["equity_value"] for s in frame["stocks"]}
        targets = allocate(values, cap) if reset else {}
        trades = {k: targets[k] - drift[k] for k in drift} if reset else {}
        turnover = sum((v for v in trades.values() if v > 0), Fraction(0))
        fee = before * turnover * bps / 10000
        nav = before - fee
        if reset:
            units = {k: nav * w / price[k] for k, w in targets.items()}
        records.append(dict(month=t, pre_nav=before, pre_weights=drift,
                            targets=targets, trades=trades, rebalanced=reset,
                            weights=targets or drift, turnover=turnover, cost=fee, nav=nav))
    return records


def metrics(rows):
    nav = [r["nav"] for r in rows]
    hhi = sum(w*w for r in rows[:-1] for w in r["weights"].values())
    falls = (1 - b / a for a, b in combinations(nav, 2) if a >= b)
    return dict(max_drawdown=max(falls, default=0),
                net_return=nav[-1] / nav[0] - 1,
                turnover=sum(r["turnover"] for r in rows[1:]),
                fees=sum(r["cost"] for r in rows[1:]),
                mean_hhi=hhi / (len(rows) - 1))


class Oracle(unittest.TestCase):
    def check(self, actual, expected, path):
        if isinstance(expected, dict):
            for key, value in expected.items():
                self.check(actual[key], value, f"{path}.{key}")
            if path.endswith((".weights", ".pre_weights", ".targets", ".trades")):
                self.assertEqual(actual.keys(), expected.keys(), path)
        elif isinstance(expected, list):
            self.assertEqual(len(actual), len(expected), path)
            for i, value in enumerate(expected):
                self.check(actual[i], value, f"{path}[{i}]")
        elif isinstance(expected, (int, float, Fraction)) and not isinstance(expected, bool):
            self.assertIn(type(actual), (float, int), path)
            self.assertTrue(math.isclose(actual, expected, rel_tol=1e-12, abs_tol=1e-14),
                            f"{path} got {actual}, expected {float(expected)}")
        else:
            self.assertEqual(actual, expected, path)

    def setUp(self):
        self.plan = json.loads(subprocess.check_output([BINARY, "example"]))
        self.plan["seeds"] = [17]
        self.plan["scenario"]["noise"] = dict(market=0, sector=0, company=0)
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.project = Path(directory.name)

    def launch(self):
        return subprocess.run([BINARY, "--project", self.project, "run", "-"],
                              input=json.dumps(self.plan), text=True, capture_output=True)

    def verify(self, cap, interval=1, bps=10):
        result = self.launch()
        self.assertEqual(result.returncode, 0, result.stderr)
        folder = self.project / "runs" / json.loads(result.stdout)["run_id"] / "17"

        def read(name):
            return json.loads((folder / (name + ".json")).read_text())

        scenario = json.loads(json.dumps(self.plan["scenario"]), parse_float=Fraction)
        frames = market(scenario)
        self.check(read("market")["frames"], frames, "market")
        control = portfolio(frames, Fraction(1), interval, bps)
        variant = portfolio(frames, cap, interval, bps)
        self.check(read("control")["records"], control, "control")
        self.check(read("variant")["records"], variant, "variant")

        def period(name, start, end):
            a = metrics(control[start:end+1])
            b = metrics(variant[start:end+1])
            key = self.plan["primary"]
            return dict(phase=name, start=start, end=end, control=a, variant=b,
                        primary_delta=b[key] - a[key])

        phases = []
        start = 0
        for phase in scenario["phases"]:
            end = start + phase["months"]
            phases.append(period(phase["name"], start, end))
            start = end
        self.check(read("pair"), dict(seed=17, phases=phases,
                                      overall=period("overall", 0, start)), "pair")

    def test_industry_paths(self):
        phases = self.plan["scenario"]["phases"]
        phases[0]["sector_growth"] = {"materials": 0}
        phases[1]["sector_growth"] = {"materials": -0.028, "apparel": -0.07}
        self.verify(Fraction(2, 5))

    def test_carbon(self):
        self.verify(Fraction(2, 5))

    def test_floor_and_two_month_resets(self):
        self.plan["scenario"]["phases"][1]["carbon_price"] = 5000
        self.plan["primary"] = "fees"
        for rule in [self.plan["control"], self.plan["comparison"]["variant"]]:
            rule.update(rebalance_months=2, cost_bps=125)
        self.plan["comparison"]["variant"]["cap"] = 0.3
        self.verify(Fraction(3, 10), 2, 125)

    def test_remove_carbon_charge(self):
        seeds = [7, 19, 42]
        self.plan.update(seeds=seeds, primary="net_return",
                         question="What if the carbon charge never starts?",
                         hypothesis="Removing the charge raises net return.",
                         comparison=dict(kind="scenario", field="carbon_price", values=[0, 0, 0]))
        result = self.launch()
        self.assertEqual(result.returncode, 0, result.stderr)
        summary = json.loads(result.stdout)
        scenario = json.loads(json.dumps(self.plan["scenario"]), parse_float=Fraction)
        control = market(scenario)
        for phase in scenario["phases"]:
            phase["carbon_price"] = 0
        variant = market(scenario)

        # Fixed shares imply market return equals total equity growth.
        def equity(frame):
            return sum(s["equity_value"] for s in frame["stocks"])

        def delta(start, end):
            return (equity(variant[end]) / equity(variant[start])
                    - equity(control[end]) / equity(control[start]))

        gain = delta(0, -1)
        self.assertGreater(gain, 0)
        phases = [dict(primary_delta=delta(a, b)) for a, b in [(0, 6), (6, 8), (8, 12)]]
        for seed in seeds:
            folder = self.project / "runs" / summary["run_id"] / str(seed)
            for file, expected in [("market", control), ("variant_market", variant)]:
                frames = json.loads((folder / (file + ".json")).read_text())["frames"]
                self.check(frames, expected, f"{seed}.{file}")
            pair = json.loads((folder / "pair.json").read_text())
            self.check(pair, dict(seed=seed, phases=phases, overall=dict(primary_delta=gain)),
                       f"{seed}.pair")
        self.check(summary["variant_minus_control"],
                   dict(mean=gain, min=gain, max=gain, count=3, positive=3,
                        negative=0, within_tolerance=0, sample_sd=0, monte_carlo_se=0), "summary")
        self.assertTrue(summary["all_noise_zero"])

    def test_paired_uncertainty(self):
        self.plan = json.loads(subprocess.check_output([BINARY, "example", "cap"]))
        self.plan["seeds"] = list(range(1, 17))
        result = self.launch()
        self.assertEqual(result.returncode, 0, result.stderr)
        summary = json.loads(result.stdout)
        folder = self.project / "runs" / summary["run_id"]
        deltas = []
        for seed in self.plan["seeds"]:
            a, b = [json.loads((folder / str(seed) / (arm + ".json")).read_text())
                    for arm in ["control", "variant"]]
            def hhi(path):
                return statistics.mean(math.fsum(x*x for x in row["weights"].values())
                                       for row in path["records"][:-1])
            deltas.append(hhi(b) - hhi(a))
        sd = statistics.stdev(deltas)
        self.assertGreater(sd, 0)
        self.check(summary["variant_minus_control"],
                   dict(mean=statistics.mean(deltas), sample_sd=sd,
                        monte_carlo_se=sd/math.sqrt(len(deltas))), "noisy pairs")
        self.assertFalse(summary["all_noise_zero"])

    def test_infeasible_cap(self):
        self.plan["comparison"]["variant"]["cap"] = 0.24
        result = self.launch()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("invalid_strategy", result.stderr)


if __name__ == "__main__":
    unittest.main()
