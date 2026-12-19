"""Exercise the actual CLI, research example and adverse cases in disposable projects."""
import contextlib
import io
import json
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
        expected = dict(zip(("earnings-yield", "signal-delay", "rebalance-cost", "sector-shock",
                             "fx-attribution"), (.096924, -.140838, -.19150, -.032770, .026429)))
        for slug, mean in expected.items():
            with self.subTest(slug=slug):
                row = self.load(slug + "/result.json")["variant_minus_control"]
                self.assertEqual(row["count"], 12)
                self.assertAlmostEqual(row["mean"], mean, delta=.000005)
                self.assertTrue(self.load(slug + "/blind.json")["blind"])
        self.assertAlmostEqual(self.load("passenger-proxy/result.json")["mae_pp"]["fitted"],
                               3.18910979, places=7)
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
