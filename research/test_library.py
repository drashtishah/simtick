"""Exercise the actual CLI, research example and adverse cases in disposable projects."""
import contextlib
import io
import json
import re
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

if __package__:
    from . import library as lib
else:
    import library as lib


class Desk(unittest.TestCase):
    def setUp(self):
        work = TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.home = Path(work.name)
        self.out = self.home / "results with spaces"
        stdout = contextlib.redirect_stdout(io.StringIO())
        stdout.__enter__()
        self.addCleanup(stdout.__exit__, None, None, None)

    def load(self, path):
        return json.loads((self.out / path).read_bytes())

    def test_run_replay_and_search(self):
        self.assertEqual(set(lib.CASES), {p.name for p in lib.PROJECTS.iterdir() if p.is_dir()})
        with patch.object(lib, "handle", wraps=lib.handle) as handled:
            lib.batch(self.out, list(lib.CASES))
        self.assertEqual(handled.call_args_list[-1].args[0], "rule-selection")
        index = self.load("index.json")
        self.assertEqual(set(index["projects"]), set(lib.CASES))
        self.assertEqual(index["engine"]["capacity_binary_sha256"],
                         lib.digest(lib.binary("examples/capacity")))
        wrong = self.home / "different-example"
        wrong.write_bytes(b"different")
        binary = lib.binary
        with patch.object(lib, "binary", lambda n: binary(n) if n == "simtick" else wrong):
            with self.assertRaisesRegex(ValueError, "recorded engine"):
                lib.batch(self.out, None, verify=True)
        self.assertEqual(index["format"], 2)
        self.assertEqual(index["engine"]["vintages_binary_sha256"],
                         lib.digest(lib.binary("examples/vintages")))
        report = (self.out / "report.md").read_text(encoding="utf-8")
        for slug, case in lib.CARDS.items():
            with self.subTest(slug=slug):
                self.assertEqual(self.load(slug + "/case.json"), case)
                lib.catalog.check_result(case, self.load(slug + "/result.json"))
                self.assertIn(lib.catalog.LABELS[case["data"]], report.split("## " + slug + " · ")[1].split("## ")[0])
                if case["kind"] == "plan":
                    self.assertTrue(self.load(slug + "/blind.json")["blind"])
        result = self.load("rule-selection/result.json")
        self.assertEqual(len(result["discovery"]), 3)
        self.assertEqual(result["selected_index"], 0)
        self.assertEqual(result["holdout"]["change"]["variant"], .20)
        self.assertEqual(result["holdout"]["variant_minus_control"]["count"], 16)
        # Check the original choice, never assert a sign for a random holdout.
        ref = index["projects"]["rule-selection"]
        folder = self.out / "rule-selection/project/searches" / ref["id"]
        selection = (folder / "selection.json").read_bytes()
        seeds = json.loads(selection)["holdout_plan"]["seeds"]
        self.assertTrue(set(seeds).isdisjoint(range(66001, 66013)))
        self.assertEqual(len(set(seeds)), 16)
        lib.batch(self.out, None, verify=True)
        self.assertEqual(selection, (folder / "selection.json").read_bytes())
        self.assertEqual(list(folder.parent.iterdir()), [folder])
        with self.assertRaises(FileExistsError):
            lib.batch(self.out, ["signal-delay"])
        (self.out / "earnings-yield/result.json").write_text("{}")
        with self.assertRaisesRegex(ValueError, "Changed earnings-yield"):
            lib.batch(self.out, None, verify=True)

    def test_catalog(self):
        # Every declared challenge must be among the tests the CI command collects.
        def names(suite):
            for item in suite:
                if isinstance(item, unittest.TestSuite):
                    yield from names(item)
                else:
                    module, _, test = item.id().rsplit(".", 2)
                    yield module.split(".")[-1] + "." + test

        folder = lib.PROJECTS.parent
        tests = set(names(unittest.TestLoader().discover(str(folder))))
        tracker = (folder / "features.md").read_text(encoding="utf-8")
        for slug, case in lib.CARDS.items():
            with self.subTest(slug=slug):
                self.assertIn(case["challenge"], tests)
                self.assertRegex(tracker, rf"(?m)^\| {case['feature']} \| .*\(projects/{re.escape(slug)}/\)")
                brief = (lib.PROJECTS / slug / "README.md").read_text(encoding="utf-8")
                self.assertIn(case["source"], brief)
        case = lib.CARDS["report-vintages"]
        for bad in (dict(check=None), dict(challenge=None), dict(feature=0),
                    dict(check=dict(case["check"], tolerance=-1)),
                    dict(check=dict(case["check"], expected=float("inf")))):
            with self.assertRaises(ValueError):
                lib.catalog.validate(dict(case, **bad))
        for result in ({}, {"vendor_minus_public_nav": .45}):
            with self.assertRaises(ValueError):
                lib.catalog.check_result(case, result)
        with self.assertRaisesRegex(ValueError, "discovery"):
            lib.catalog.validate(dict(lib.CARDS["rule-selection"], check=case["check"]))

    def test_draft(self):
        args = ("earnings-yield", "Does an industry shock matter?", "https://example.org/study", 2)
        folder = lib.catalog.draft(self.home, "industry", *args)
        plan = json.loads((folder / "plan.json").read_bytes())
        self.assertEqual((plan["question"], plan["hypothesis"], plan["seeds"]), (args[1], "", []))
        with self.assertRaises(FileExistsError):
            lib.catalog.draft(self.home, "industry", *args)
        with self.assertRaisesRegex(ValueError, "outside"):
            lib.catalog.draft(lib.PROJECTS, "bad-directory", *args)
        with self.assertRaisesRegex(ValueError, "outside"):
            lib.batch(lib.PROJECTS / "bad-directory", ["signal-delay"])
        for slug in ("../oops", "all"):
            with self.assertRaises(ValueError):
                lib.catalog.draft(self.home, slug, *args)
        with self.assertRaises(ValueError):
            lib.catalog.discover(self.home)
        path = folder / "case.json"
        card = json.loads(path.read_bytes())
        self.assertIsNone(card["check"])
        ref = lib.CARDS["earnings-yield"]
        card.update(check=ref["check"], challenge=ref["challenge"])
        path.write_bytes(lib.encoded(card))
        self.assertEqual(lib.catalog.discover(self.home), {"industry": card})
        path.write_bytes(lib.encoded(dict(card, data="observed")))
        with self.assertRaisesRegex(ValueError, "provenance"):
            lib.catalog.discover(self.home)

    def test_prevent_early_holdout(self):
        card = lib.CARDS["report-vintages"]
        with patch.dict(card["check"], expected=.45), self.assertRaisesRegex(ValueError, "Expected"):
            lib.batch(self.out, ["report-vintages", "rule-selection"])
        self.assertFalse((self.out / "rule-selection/project").exists())
        self.assertFalse((self.out / "index.json").exists())
        self.assertTrue((self.out / "report-vintages/result.json").is_file())

    def test_calibration_labels(self):
        folder = self.home / "study"
        folder.mkdir()
        (folder / "README.md").touch()
        profile = ["--economy", "USA"]
        shock = ["--phase", "2", "--loss-pct", "25"]
        for mode, options, label in (("calibrated", profile, "calibrated"),
                                     ("stress", profile + shock, "calibrated"),
                                     ("stress", shock, "synthetic")):
            plan = lib.sim("example", "cap", "--mode", mode, *options)
            for slug in ("signal-delay", "rule-selection"):
                card = lib.CARDS[slug]
                data = plan if card["kind"] == "plan" else {"plan": plan}
                (folder / lib.CASES[slug][0]).write_bytes(lib.encoded(data))
                (folder / "case.json").write_bytes(lib.encoded(dict(card, data=label)))
                self.assertEqual(lib.catalog.discover(self.home)["study"]["data"], label)
        folder.rename(self.home / "all")
        with self.assertRaisesRegex(ValueError, "project name"):
            lib.catalog.discover(self.home)

    def test_declaration_replay(self):
        slug = "report-vintages"
        lib.batch(self.out, [slug])
        with patch.dict(lib.CARDS[slug], question="Later title"):
            lib.batch(self.out, None, verify=True)
        path = self.out / slug / "case.json"
        path.write_bytes(lib.encoded(dict(lib.CARDS[slug], data="observed")))
        with self.assertRaisesRegex(ValueError, "Changed research declaration"):
            lib.batch(self.out, None, verify=True)

    def test_capacity(self):
        path = self.home / "window.json"
        config = json.loads(lib.source("capacity", None))

        def evaluate(**overrides):
            path.write_bytes(lib.encoded({**config, **overrides}))
            return lib.validate("capacity", path)

        values = evaluate()
        small, large = values["small"], values["large"]
        self.assertEqual(small["month_1"]["cancelled"], {})
        self.assertEqual(large["month_1"]["cancelled"], {"A": -.075, "B": .075})
        self.assertEqual(large["month_1"]["filled"], {"A": -.05, "B": .05})
        self.assertAlmostEqual(large["month_1"]["spread_cost"], .0001)
        self.assertAlmostEqual(large["final_nav"], 1.0165853333333333)
        self.assertAlmostEqual(small["final_nav"], 1.0414583333333333)
        self.assertEqual(evaluate(participation=0)["large"]["final_nav"], 1.)
        self.assertEqual(evaluate(participation=.25)["large"]["final_nav"], small["final_nav"])
        trend = evaluate(prices=[[1, 1], [1.5, 1], [2, 1]])
        self.assertGreater(trend["large"]["final_nav"], trend["small"]["final_nav"])
        for bad in (dict(participation=1.1), dict(large_millions=1), dict(prices=[[0, 1]]*3),
                    dict(volume_millions=[0, 1]), dict(typo=1)):
            with self.assertRaises(ValueError):
                evaluate(**bad)

    def test_preflight_before_search(self):
        binary = lib.binary

        def missing(name):
            if name == "examples/capacity":
                raise ValueError("Missing example")
            return binary(name)

        with patch.object(lib, "binary", missing), self.assertRaisesRegex(ValueError, "Missing"):
            lib.batch(self.out, ["rule-selection", "capacity"])
        self.assertFalse((self.out / "rule-selection/project").exists())
        self.assertFalse((self.out / "index.json").exists())

    def test_custom_input_is_frozen(self):
        custom = self.home / "alternate.json"
        plan = json.loads(lib.source("signal-delay", None))
        for p in plan["scenario"]["phases"]:
            p["carbon_price"] = 0
        custom.write_bytes(lib.encoded(plan))
        lib.batch(self.out, ["signal-delay"], custom)
        self.assertIn("provenance unverified", (self.out / "report.md").read_text(encoding="utf-8"))
        self.assertFalse((self.out / "signal-delay/case.json").exists())
        result = self.load("signal-delay/result.json")
        self.assertEqual(result["variant_minus_control"]["within_tolerance"], 12)
        plan["control"]["cost_bps"] = 100
        custom.write_bytes(lib.encoded(plan))
        lib.batch(self.out, None, verify=True)
        with self.assertRaisesRegex(ValueError, "uncontrolled_comparison"):
            lib.batch(self.home / "invalid", ["signal-delay"], custom)
        (self.out / "signal-delay/input.json").write_bytes(custom.read_bytes())
        with self.assertRaisesRegex(ValueError, "Changed input"):
            lib.batch(self.out, None, verify=True)


if __name__ == "__main__":
    unittest.main()
