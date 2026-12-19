"""Independent checks on the synthetic benchmark, fills and reported exposures."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

if __package__:
    from . import library as lib
else:
    import library as lib


class SectorNeutral(unittest.TestCase):
    def setUp(self):
        work = TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.home = Path(work.name)
        self.plan = json.loads(lib.source("sector-neutral", None))
        self.control = self.plan["control"]
        self.variant = self.plan["comparison"]["variant"]
        self.rule = self.variant["weighting"]["sector"]

    def compare(self):
        result = lib.sim("run", "-", data=lib.encoded(self.plan), project=self.home)
        self.run_id = result["run_id"]
        report = lib.sim("attribution", "--run", self.run_id, project=self.home)
        self.assertTrue(all(report[k] for k in ("verified", "regenerated", "replayed")))
        return report["overall"]["seeds"][0]["first"]

    def inspect(self, month):
        return lib.sim("inspect", "--run", self.run_id, "--seed", "67001",
                       "--month", str(month), project=self.home)

    def test_sector_active(self):
        self.assertEqual(lib.sim("example", "sector-neutral"),
                         lib.sim("validate", "-", data=lib.encoded(self.plan))["resolved"])
        pair = self.compare()
        rows = pair["sector_exposure"]
        self.assertEqual([r["month"] for r in rows], [0, 1, 2, 3])
        self.assertEqual([r["variant_rebalanced"] for r in rows], [True, False, True, False])
        metal = [r["sectors"]["metals"] for r in rows]
        self.assertIsNone(metal[0]["pre_trade"])
        for month, row in enumerate(rows):
            self.assertEqual(row, self.inspect(month)["sector_exposure"])
            a, b = row["sectors"].values()
            self.assertAlmostEqual(a["after_trade"]["active"] + b["after_trade"]["active"], 0)
        for arm in ("control", "variant"):
            self.assertEqual(metal[0][arm + "_budget"], .6)
            self.assertAlmostEqual(metal[0]["after_trade"][arm], .6)
            self.assertAlmostEqual(metal[1]["after_trade"][arm], 6/11)
            self.assertAlmostEqual(metal[2]["pre_trade"][arm + "_drift"], -3/55)
            self.assertAlmostEqual(metal[2]["after_trade"][arm + "_drift"], 0)
            self.assertAlmostEqual(pair[arm]["turnover"], 3/55)
            self.assertAlmostEqual(pair[arm]["fees"], .000048)
        self.assertAlmostEqual(metal[1]["after_trade"]["active"], 0)
        self.assertAlmostEqual(rows[1]["gross_active_return"], 0)
        self.assertAlmostEqual(rows[3]["gross_active_return"], -.05)
        self.assertAlmostEqual(metal[3]["after_trade"]["active"], 9/17 - 5/9)
        self.assertAlmostEqual(pair["control"]["net_return"], .879952*.9 - 1)
        self.assertAlmostEqual(pair["variant"]["net_return"], .879952*.85 - 1)
        self.assertAlmostEqual(pair["effect"]["net_return"], -.0439976)
        self.assertEqual(pair["variant"]["opening_weights"], dict(ore=.6, rock=0, care=.4, well=0))
        for name, weight in dict(ore=.4, rock=.2, care=4/15, well=2/15).items():
            self.assertAlmostEqual(pair["control"]["opening_weights"][name], weight)

    def test_reverse_company(self):
        # Keep the entire path and both rules. Move the tax burden to Rock.
        companies = self.plan["scenario"]["companies"]
        companies[0]["tonnes"], companies[1]["tonnes"] = 0, 1000
        other = self.compare()
        self.assertAlmostEqual(other["effect"]["net_return"], .0439976)
        self.plan["scenario"]["phases"][-1]["carbon_price"] = 0
        null = self.compare()
        self.assertAlmostEqual(null["effect"]["net_return"], 0)
        self.assertTrue(all(abs(r["gross_active_return"]) < 1e-12 for r in null["sector_exposure"]))

    def test_separate_fees_and_drift(self):
        # Identical picks, different fees. The gross gap is zero even at the reset.
        self.rule["top_per_sector"] = 2
        self.plan["comparison"]["field"] = "cost_bps"
        self.variant["cost_bps"] = 0
        rows = self.compare()["sector_exposure"]
        self.assertAlmostEqual(rows[2]["gross_active_return"], 0)
        self.assertAlmostEqual(rows[2]["net_active_return"], .001 * 3/55)
        self.assertAlmostEqual(rows[3]["net_active_return"], 0)

    def test_unconstrained_reference(self):
        self.control["weighting"] = "equal"
        pair = self.compare()
        opening = pair["sector_exposure"][0]["sectors"]["metals"]
        self.assertIsNone(opening["control_budget"])
        self.assertIsNone(opening["after_trade"]["control_drift"])
        self.assertAlmostEqual(opening["after_trade"]["active"], .1)
        self.assertAlmostEqual(pair["sector_exposure"][1]["gross_active_return"], -.02)

    def test_validation(self):
        schema = lib.sim("schema")["$defs"]
        self.assertIn("top_per_sector", json.dumps(schema))
        self.assertEqual(lib.sim("capabilities")["weighting"]["choices"][-1], self.variant["weighting"])
        source = lib.encoded(self.plan)
        with self.assertRaisesRegex(ValueError, "duplicate sector budget"):
            lib.sim("validate", "-", data=source.replace(b'"metals": 0.6', b'"metals": 0.1, "metals": 0.6'))
        for budgets in ({}, {"metals": 1}, {"metals": .6, "care": .4},
                        {"metals": .6, "health": .39}, {"metals": 1, "health": 0}):
            with self.subTest(budgets=budgets), self.assertRaisesRegex(ValueError, "budgets"):
                self.rule["budgets"] = budgets
                lib.sim("validate", "-", data=lib.encoded(self.plan))
        self.rule["budgets"] = {"metals": .6, "health": .4}
        for key, value in (("top_k", 1), ("cap", .7)):
            self.variant[key] = value
            with self.assertRaisesRegex(ValueError, "top_per_sector"):
                lib.sim("validate", "-", data=lib.encoded(self.plan))
            del self.variant[key]
        self.rule["top_per_sector"] = 0
        with self.assertRaisesRegex(ValueError, "top_per_sector"):
            lib.sim("validate", "-", data=lib.encoded(self.plan))

    def test_missing_health(self):
        # Even with two qualifying metals, the 40% health budget cannot be filled.
        self.rule["score"] = {"sub": [self.rule["score"], {"constant": .09}]}
        with self.assertRaisesRegex(ValueError, "Sector health at signal month 0"):
            self.compare()

    def test_no_drift_from_rounded_targets(self):
        for phase in self.plan["scenario"]["phases"]:
            phase.pop("sector_growth", None)
            phase["carbon_price"] = 0
        for strategy in (self.control, self.variant):
            strategy["cost_bps"] = 0
            strategy["rebalance_months"] = 1
        self.rule["budgets"]["metals"] += 9e-13
        pair = self.compare()
        self.assertAlmostEqual(pair["effect"]["net_return"], 0, delta=1e-15)
        self.assertAlmostEqual(pair["variant"]["turnover"], 0, delta=1e-15)

    def test_inspection_precision(self):
        self.plan["primary"] = "turnover"
        phase = self.plan["scenario"]["phases"][0]
        del phase["sector_growth"]
        phase["monthly_growth"] = 1e16
        self.run_id = lib.sim("run", "-", data=lib.encoded(self.plan), project=self.home)["run_id"]
        row = self.inspect(1)
        self.assertIsNone(row["sector_exposure"]["net_active_return"])
        self.assertIsNone(row["net_return_delta"])

    def test_roundoff_does_not_repeat(self):
        self.plan["scenario"]["companies"][0]["pe"] = 3
        self.plan["scenario"]["phases"] = [dict(name="flat", months=24, monthly_growth=0, carbon_price=0)]
        for rule in (self.control, self.variant):
            rule.update(rebalance_months=1, cost_bps=0)
        pair = self.compare()
        for arm in ("control", "variant"):
            self.assertEqual(pair[arm]["net_return"], 0)
            self.assertEqual(pair[arm]["turnover"], 0)

    def test_named_fields(self):
        self.variant["weighting"] = {"sector": [self.rule["budgets"], self.rule["score"], 1]}
        with self.assertRaises(ValueError):
            lib.sim("validate", "-", data=lib.encoded(self.plan))

    def test_shock_after_drift(self):
        # Active sector weights arise before the next reset. The unchanged
        # carbon bill makes the fourth month's only price move a health shock.
        self.plan["scenario"]["phases"].append(dict(
            name="health slump", months=1, monthly_growth=0, carbon_price=200,
            sector_growth={"health": -.2}))
        last = self.compare()["sector_exposure"][4]
        self.assertAlmostEqual(last["gross_active_return"], -.2*(8/17 - 4/9))
        self.assertAlmostEqual(last["sectors"]["health"]["after_trade"]["active"], 0)
        self.assertNotEqual(last["gross_active_return"], last["net_active_return"])

    def test_sector_name_stays_in_one_line(self):
        label = "metals\n\n## Another result\n\n- control <b>`"
        custom = self.home / "input.json"
        custom.write_bytes(lib.encoded(self.plan).replace(b'"metals"', json.dumps(label).encode()))
        out = self.home / "output"
        lib.batch(out, ["sector-neutral"], custom)
        lib.batch(out, None, verify=True)
        text = (out / "report.md").read_text(encoding="utf-8")
        self.assertEqual(text.count("\n## "), 1)
        self.assertNotIn("<b>", text)
        self.assertIn(label, json.loads((out / "sector-neutral/attribution.json").read_bytes())
                      ["overall"]["seeds"][0]["first"]["sector_exposure"][0]["sectors"])

    def test_archive_boundary(self):
        self.compare()
        path = self.home / "runs" / self.run_id / "manifest.json"
        manifest = json.loads(path.read_bytes())
        manifest["engine"] = "0.10.0"
        path.write_bytes(lib.encoded(manifest))
        with self.assertRaisesRegex(ValueError, "plan.json"):
            lib.sim("verify", "--run", self.run_id, project=self.home)


if __name__ == "__main__":
    unittest.main()
