"""Reproduce the project briefs' challenges on the original panels, offline."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

if __package__:
    from . import library as lib
else:
    import library as lib


class Challenges(unittest.TestCase):
    def setUp(self):
        work = TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.project = Path(work.name)

    def check_effect(self, plan, metric, expected, places):
        """Compare the paired mean in the units and precision of the brief."""
        scale = {"max_drawdown": 100, "net_return": 10000, "turnover": 1}[metric]
        result = lib.sim("run", "-", data=lib.encoded(plan), project=self.project)
        self.assertEqual(result["primary"], metric)
        difference = result["variant_minus_control"]
        self.assertEqual(difference["count"], 12)
        self.assertAlmostEqual(difference["mean"] * scale, expected, places=places)
        return result["run_id"]

    def test_earnings_yield_shock_moves_to_health(self):
        # Eight-month drawdown gap in percentage points, seeds 65001–65012.
        plan = json.loads(lib.source("earnings-yield", None))
        self.check_effect(plan, "max_drawdown", 9.692, 3)
        growth = plan["scenario"]["phases"][1]["sector_growth"]
        growth["health"] = growth.pop("metals")
        self.check_effect(plan, "max_drawdown", -7.006, 3)

    def test_sector_shock_moves_to_retail(self):
        # Six-month drawdown gap in percentage points, seeds 63001–63012.
        plan = json.loads(lib.source("sector-shock", None))
        self.check_effect(plan, "max_drawdown", -3.28, 2)
        for phase in plan["scenario"]["phases"]:
            growth = phase["sector_growth"]
            growth["retail"] = growth.pop("chips")
        self.check_effect(plan, "max_drawdown", 1.24, 2)

    def test_fx_attribution_reverses_eur_drift(self):
        # Six-month net return gap in basis points, seeds 64001–64012.
        plan = json.loads(lib.source("fx-attribution", None))
        self.check_effect(plan, "net_return", 264.29, 2)
        currencies = plan["scenario"]["generation"]["world"]["currencies"]
        euro = next(c for c in currencies if c["code"] == "EUR")
        euro["monthly_log_drift"] *= -1
        self.check_effect(plan, "net_return", -93.20, 2)

    def test_rebalance_zero_fees_preserve_turnover(self):
        # Same 24-month trades on seeds 62001–62012, smaller quarterly return advantage.
        plan = json.loads(lib.source("rebalance-cost", None))
        run = self.check_effect(plan, "turnover", -.19150, 5)
        costs = lib.sim("cost-sensitivity", "--run", run, "--cost-bps", "0",
                        project=self.project)
        self.assertEqual(costs["matched_markets"], 12)

        def accounts(stage, fee, expected_bp):
            self.assertEqual(stage["cost_bps"], fee)
            overall = lib.sim("attribution", "--run", stage["run_id"],
                              project=self.project)["overall"]
            self.assertAlmostEqual(overall["summary"]["mean"] * 10000, expected_bp, places=3)
            return {row["seed"]: row["first"] for row in overall["seeds"]}

        paid = accounts(costs["first"], 20, 19.431)
        free = accounts(costs["second"], 0, 15.206)
        for seed in plan["seeds"]:
            for arm in ("control", "variant"):
                with self.subTest(seed=seed, arm=arm):
                    self.assertGreater(paid[seed][arm]["fees"], 0)
                    self.assertEqual(free[seed][arm]["fees"], 0)
                    self.assertEqual(paid[seed][arm]["turnover"], free[seed][arm]["turnover"])

    def test_passenger_future_outcome_cannot_change_fit_or_prior_predictions(self):
        # A hypothetical Q3 surprise should reach the rolling control only in Q4.
        study = json.loads(lib.source("passenger-proxy", None))
        before = lib.sim("exposure", "-", data=lib.encoded(study))
        self.assertEqual(before["train_through"], "2024-Q4")
        self.assertAlmostEqual(before["log_elasticity"], 2.071, places=3)
        quarter = study["observations"][-2]
        self.assertEqual(quarter["quarter"], "2025-Q3")
        quarter["activity_yoy_pct"] = 25
        after = lib.sim("exposure", "-", data=lib.encoded(study))
        self.assertEqual(after["log_elasticity"], before["log_elasticity"])
        old, new = before["tests"], after["tests"]
        self.assertEqual(new[:2], old[:2])
        self.assertEqual(new[2]["prediction_pct"], old[2]["prediction_pct"])
        self.assertNotEqual(new[2]["absolute_error_pp"], old[2]["absolute_error_pp"])
        self.assertEqual(new[3]["prediction_pct"], {**old[3]["prediction_pct"], "previous": 25})

    def test_discovery_without_last_seed(self):
        # The control is common. Ranking the paired means gives the same winner.
        design = json.loads(lib.source("rule-selection", None))
        plan = design["plan"]
        self.assertEqual(plan["seeds"].pop(), 66012)
        candidates = [plan["comparison"]["variant"], *design["additional_variants"]]
        returns = {}
        for candidate in candidates:
            plan["comparison"]["variant"] = candidate
            result = lib.sim("run", "-", data=lib.encoded(plan), project=self.project)
            self.assertEqual(result["variant_minus_control"]["count"], 11)
            returns[candidate["cap"]] = result["variant_minus_control"]["mean"]
        self.assertEqual(max(returns, key=returns.get), .4)
        self.assertFalse((self.project / "searches").exists())

    def test_rule_selection_rejects_duplicate_at_validation(self):
        design = json.loads(lib.source("rule-selection", None))

        def validate():
            return lib.sim("search", "-", "--validate", data=lib.encoded(design),
                           project=self.project)

        self.assertEqual(validate()["candidates"], 3)
        design["additional_variants"][0] = design["plan"]["comparison"]["variant"]
        with self.assertRaisesRegex(ValueError, "Duplicate candidate"):
            validate()
        self.assertFalse((self.project / "searches").exists())


if __name__ == "__main__":
    unittest.main()
