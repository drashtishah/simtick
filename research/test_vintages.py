"""Independent cutoff, accounting and adverse checks on the real Rust executable."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

if __package__:
    from . import library as lib
else:
    import library as lib


class Vintages(unittest.TestCase):
    def setUp(self):
        work = TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.path = Path(work.name) / "reports.json"
        self.data = json.loads(lib.source("report-vintages", None))
        self.facts = self.data["reports"]

    def run_study(self):
        self.path.write_bytes(lib.encoded(self.data))
        return lib.validate("report-vintages", self.path)

    def test_next_close(self):
        result = self.run_study()
        for name, positions, balances in (
            ("public", [0, 0, 1, 1, 0, 0], [1, 1, 1, 1.2, 1.2, 1.2]),
            ("vendor", [0, 0, 0, 1, 1, 0], [1, 1, 1, 1, 1, .75]),
        ):
            decisions = result[name]["decisions"]
            self.assertEqual(len(decisions), 6)
            for i, d in enumerate(decisions):
                row = d["record"]
                self.assertEqual(d["signal_at"], self.data["closes"][max(0, i-1)]["at"])
                self.assertEqual(d["fill_at"], self.data["closes"][i]["at"])
                self.assertEqual(row["weights"], dict(alder=positions[i], birch=1-positions[i]))
                self.assertAlmostEqual(row["nav"], balances[i])
                self.assertEqual(row["turnover"], abs(positions[i]-positions[max(0, i-1)]))
                for pair in d["observed"].values():
                    for field in ("earnings", "revenue"):
                        self.assertLessEqual(pair[field]["available_at"], d["signal_at"])
            opening = decisions[0]["observed"]["alder"]
            self.assertEqual(opening["latest_visible_period"], "2024-Q4")
            self.assertEqual(opening["period"], "2024-Q3")
            self.assertEqual(opening["revenue"]["value"], 100)
        self.assertAlmostEqual(result["vendor_minus_public_nav"], -.45)
        self.data["cost_bps"] = 10
        after = self.run_study()
        for name in ("public", "vendor"):
            self.assertAlmostEqual(after[name]["final_nav"], result[name]["final_nav"] * .999**2)

    def test_evidence_clocks(self):
        result = self.run_study()
        for arm, first in (("public", 2), ("vendor", 3)):
            for revision in (0, 1):
                fact = self.facts[-2 + revision]
                report = result[arm]["decisions"][first + 2*revision]["observed"]["alder"]
                self.assertEqual(report["period"], "2024-Q4")
                self.assertEqual(report["earnings"], {
                    "revision": revision, "value": (24, 12)[revision],
                    "published_at": fact["published_at"],
                    "available_at": fact["published_at" if arm == "public" else "received_at"],
                })

    def test_cutoff_and_no_delay(self):
        for fact, i, expected in ((self.facts[-2], 1, .9), (self.facts[-1], 3, 1.)):
            receipt = fact["received_at"]
            fact["received_at"] = self.data["closes"][i]["at"]
            self.assertAlmostEqual(self.run_study()["vendor"]["final_nav"], expected)
            fact["received_at"] = receipt
        for fact in self.facts:
            fact["received_at"] = fact["published_at"]
        equal = self.run_study()
        self.assertEqual(equal["public"], equal["vendor"])

    def test_future_revision(self):
        before = self.run_study()
        self.facts[-1]["value"] = 60
        after = self.run_study()
        for arm, change in (("public", 4), ("vendor", 5)):
            a, b = (r[arm]["decisions"] for r in (before, after))
            self.assertEqual(a[:change], b[:change])
            self.assertNotEqual(a[change]["record"]["weights"], b[change]["record"]["weights"])

    def test_late_delivery(self):
        self.facts[-2]["received_at"] = "2025-05-20T12:15:00Z"
        self.facts.append(dict(self.facts[-1], period="2024-Q3", value=90,
                               published_at="2025-05-25T10:00:00Z", received_at="2025-05-25T10:03:00Z"))
        before = self.run_study()
        self.facts.reverse()
        self.assertEqual(before, self.run_study())
        for arm in ("public", "vendor"):
            row = before[arm]["decisions"][-1]["observed"]["alder"]
            self.assertEqual((row["period"], row["earnings"]["revision"]), ("2024-Q4", 1))
            self.assertEqual(row["earnings"]["value"], 12)

    def test_opposite_prices(self):
        for close in self.data["closes"]:
            close["quotes"][0]["price"] = 100
        flat = self.run_study()
        for arm in ("public", "vendor"):
            self.assertEqual(flat[arm]["final_nav"], 1.)
        for close, price in zip(self.data["closes"][3:], (80, 80, 100)):
            close["quotes"][0]["price"] = price
        outcome = self.run_study()
        self.assertAlmostEqual(outcome["public"]["final_nav"], .8)
        self.assertAlmostEqual(outcome["vendor"]["final_nav"], 1.25)

    def test_opening_and_shape(self):
        opening = self.data["closes"][0]
        self.facts[-2].update(published_at=opening["at"])
        with self.assertRaisesRegex(ValueError, "matching opening"):
            self.run_study()
        opening["quotes"][0] = ["alder", 100]
        with self.assertRaisesRegex(ValueError, "named objects"):
            self.run_study()

    def test_invalid(self):
        valid = self.facts[-1]
        for change in (dict(issuer="ghost"), dict(field="revenues"), dict(period="2025-Q2"),
                       dict(revision=0), dict(unknown=3), dict(period="2024-Q0"),
                       dict(published_at="2025-02-29T09:00:00Z"),
                       dict(published_at="2025-01-01T09:00:00Z"),
                       dict(received_at="2025-04-30T19:59:34Z"),
                       dict(received_at="2025-04-30T24:00:00Z"), dict(received_at="2025-04-30")):
            self.facts[-1] = dict(valid, **change)
            with self.subTest(change=change), self.assertRaises(ValueError):
                self.run_study()
        self.facts[-1] = valid
        self.facts[0]["value"] = 0
        with self.assertRaisesRegex(ValueError, "positive revenue"):
            self.run_study()
        self.facts.pop(0)
        with self.assertRaisesRegex(ValueError, "no complete quarter"):
            self.run_study()
        self.data["closes"].pop(1)
        with self.assertRaisesRegex(ValueError, "consecutive"):
            self.run_study()


if __name__ == "__main__":
    unittest.main()
