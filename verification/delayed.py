"""Check the lag example using exact margins, fill prices and fractional shares."""
import json
import tempfile
import unittest
from fractions import Fraction
from pathlib import Path

if __package__:
    from . import oracle
    from .cost_sensitivity import cli
else:
    import oracle
    from cost_sensitivity import cli

check = oracle.Oracle().check


def account(frames, lag, interval):
    """Queue each observation for its fill. Month zero is a free endowment."""
    signals = {frame["month"] + lag: frame for frame in frames}
    signals[0] = frames[0]
    decisions = []
    inputs = []
    for t, frame in enumerate(frames):
        signal = signals.get(t) if t % interval == 0 else None
        margins = {}
        if signal:
            for stock in signal["stocks"]:
                margin = Fraction(stock["earnings"]) / stock["revenue"]
                if margin <= 0:
                    raise ValueError("This fixture requires all positive margins")
                margins[stock["id"]] = margin
        decisions.append(dict(signal_month=signal["month"] if signal else None,
                              scores=margins,
                              reasons={k: "proportional" for k in margins}))

        # The share oracle uses equity_value only as an allocation score.
        # Replace it with margin at observation, leaving fill prices untouched.
        stocks = [dict(id=s["id"], price=s["price"], equity_value=margins.get(s["id"]))
                  for s in frame["stocks"]]
        inputs.append(dict(month=t, stocks=stocks))

    rows = oracle.portfolio(inputs, cap=Fraction(1), interval=interval, bps=10,
                            available=signals)
    for row, decision in zip(rows, decisions):
        row.update(decision)
    return rows


def close(frames, rows, t):
    """Attribute the price move to shares held *before* this month's trade."""
    previous = rows[t - 1]
    opening = previous["nav"]
    prices = {s["id"]: s["price"] for s in frames[t - 1]["stocks"]}
    contributions = {}
    for stock in frames[t]["stocks"]:
        key = stock["id"]
        weight = previous["weights"][key]
        shares = opening * weight / prices[key]
        gain = shares * (stock["price"] - prices[key])
        contributions[key] = dict(opening_weight=weight, opening_price=prices[key],
                                  contribution=gain / opening)
    gross = sum(c["contribution"] for c in contributions.values())
    cost = -rows[t]["cost"] / opening
    return dict(record=rows[t], contributions=contributions, opening_nav=opening,
                gross_return=gross, cost_return=cost, net_return=gross + cost)


class Delayed(unittest.TestCase):
    def verify(self, noisy, interval, lag=1):
        with tempfile.TemporaryDirectory() as tmp:
            project = Path(tmp)
            plan = cli(project, "example", "lag")
            self.assertEqual(plan["seeds"], [7, 19, 42])
            if not noisy:
                plan["scenario"]["noise"] = dict(market=0, sector=0, company=0)
                plan["seeds"] = [7]
            for rule in (plan["control"], plan["comparison"]["variant"]):
                rule["rebalance_months"] = interval
            self.assertEqual(plan["comparison"]["variant"]["signal_lag_months"], 1)
            plan["comparison"]["variant"]["signal_lag_months"] = lag
            run = cli(project, "run", "-", plan=plan)["run_id"]
            for seed in plan["seeds"]:
                with self.subTest(seed=seed):
                    folder = project / "runs" / run / str(seed)
                    market = json.loads((folder / "market.json").read_text(),
                                        parse_float=Fraction if noisy else float)
                    if noisy:
                        frames = market["frames"]
                    else:
                        scenario = json.loads(json.dumps(plan["scenario"]), parse_float=Fraction)
                        frames = oracle.market(scenario)
                        check(market["frames"], frames, "market")
                    self.assertEqual([f["month"] for f in frames], list(range(13)))
                    self.check_seed(project, run, seed, folder, frames, interval, lag)

    def check_seed(self, project, run, seed, folder, frames, interval, delay):
        expected = {}
        for arm, lag in (("control", 0), ("variant", delay)):
            expected[arm] = account(frames, lag, interval)
            records = json.loads((folder / f"{arm}.json").read_text())["records"]
            check(records, expected[arm], arm)
            for actual, row in zip(records, expected[arm]):
                for key in ("scores", "reasons"):
                    self.assertEqual(actual[key].keys(), row[key].keys(),
                                     f"{arm}[{row['month']}].{key}")

        a, b = (oracle.metrics(expected[arm]) for arm in ("control", "variant"))
        pair = json.loads((folder / "pair.json").read_text())
        self.assertEqual(pair["seed"], seed)
        overall = pair["overall"]
        check(overall, dict(control=a, variant=b, primary_delta=b["net_return"] - a["net_return"]),
              "pair.overall")

        for t in (7, 8):
            actual = cli(project, "inspect", "--run", run, "--seed", str(seed), "--month", str(t))
            returns = {}
            for arm, rows in expected.items():
                label = f"{arm}[{t}]"
                attributed = close(frames, rows, t)
                returns[arm] = attributed["net_return"]
                check(actual[arm], attributed, label)
                self.assertNotIn("attribution_warning", actual[arm], label)
                check(actual[arm], frames[t], label)
                signal = rows[t]["signal_month"]
                if signal is not None and signal < t:
                    check(actual[arm]["lagged_signal"], frames[signal], label + ".lagged_signal")
                else:
                    self.assertNotIn("lagged_signal", actual[arm])
            check(actual["net_return_delta"], returns["variant"] - returns["control"],
                  f"month[{t}].net_return_delta")

    def test_no_noise(self):
        self.verify(noisy=False, interval=1)

    def test_example(self):
        self.verify(noisy=True, interval=1)

    def test_hold_in_july_fill_in_august(self):
        self.verify(noisy=True, interval=2)

    def test_monthly_reset_waits_for_two_month_signal(self):
        self.verify(noisy=True, interval=1, lag=2)


if __name__ == "__main__":
    unittest.main()
