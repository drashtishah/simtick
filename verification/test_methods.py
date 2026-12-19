"""Adverse cases for the review register, all in memory."""
import json
import unittest
from tempfile import TemporaryDirectory
from pathlib import Path
from unittest.mock import patch

if __package__:
    from . import methods
else:
    import methods


class Register(unittest.TestCase):
    def setUp(self):
        self.cards = json.loads(methods.REGISTER.read_text(encoding="utf-8"))

    def test_duplicate(self):
        with self.assertRaises(ValueError):
            methods.validate(self.cards + self.cards[:1])
        with self.assertRaises(ValueError):
            json.loads('{"id":"a","id":"b"}', object_pairs_hook=methods.unique)

    def test_no_source_or_missing_check(self):
        for key, bad in (("source", "paper"), ("expected", "higher"), ("check", "unknown#x"),
                         ("review", "../unrelated"), ("adverse", "TODO")):
            with self.subTest(key=key), self.assertRaises(ValueError):
                methods.validate([dict(self.cards[0], **{key: bad})] + self.cards[1:])

    def test_shared_module_does_not_hide_a_dropped_method(self):
        with self.assertRaisesRegex(ValueError, "inventory.*hazards"):
            methods.validate([c for c in self.cards if c["id"] != "hazards"])

    def test_changed_interpretation_or_substituted_evidence(self):
        cards = {c["id"]: c for c in self.cards}
        for changes in (dict(verdict="Accept real-world use"), dict(expected="3"),
                        dict(check=cards["exit"]["check"], review=cards["noise"]["review"])):
            with self.subTest(changes=changes), self.assertRaisesRegex(ValueError, "hazards changed"):
                methods.validate([dict(c, **changes) if c["id"] == "hazards" else c
                                  for c in self.cards])

    def test_research_note_and_code_are_bound(self):
        card = self.cards[0]
        read = Path.read_bytes
        for name in (card["note"], card["files"][0]):
            path = methods.ROOT / name
            with patch.object(Path, "read_bytes", lambda p: read(p) + (b"!" if p == path else b"")):
                self.assertNotEqual(methods.fingerprint(methods.ROOT, card), card["digest"])

    def test_check_cannot_be_an_ordinary_rust_function_or_python_comment(self):
        for path, text in (("tests/market.rs", "fn wrong() {}"),
                           ("verification/india_sales.py", "# def wrong(): pass")):
            with patch.object(Path, "read_text", return_value=text):
                self.assertFalse(methods.named_check(methods.ROOT, dict(
                    files=[path], check=path + "#wrong")))

    def test_compiled_list_rejects_disabled_or_ambiguous_test(self):
        card = dict(check="src/cli/sensitivity.rs#guard")
        item = "cli::tests::guard: test"
        methods.check_compiled([card], [item])
        for lines in ([], ["guard: benchmark"], [item, "guard: test"]):
            with self.subTest(lines=lines), self.assertRaisesRegex(ValueError, "guard"):
                methods.check_compiled([card], lines)

    def test_examples_are_part_of_method_coverage(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            folder = root / "examples"
            folder.mkdir()
            (folder / "new_study.rs").touch()
            self.assertEqual(methods.required(root), {"examples/new_study.rs"})

    def test_research_library_inputs_and_runner_need_review(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            files = {"research/library.py", "research/projects/project/plan.json"}
            for name in files:
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.touch()
            self.assertEqual(methods.required(root), files)

    def test_new_code_and_stale_code(self):
        with patch.object(methods, "required", return_value={"src/new_rule.rs"}):
            with self.assertRaisesRegex(ValueError, "new_rule"):
                methods.validate(self.cards)
        self.cards[0]["digest"] = "0"*64
        with self.assertRaisesRegex(ValueError, "changed since"):
            methods.validate(self.cards)


if __name__ == "__main__":
    unittest.main()
