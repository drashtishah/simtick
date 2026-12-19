"""Check method evidence without executing commands from the review register."""
import argparse
import ast
import hashlib
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
REGISTER = ROOT / "docs/research/methods.json"
FIELDS = ("id", "question", "note", "source", "units", "assumption", "control",
          "expected", "adverse", "check", "verdict", "limit", "review", "digest")
# Existing transport/storage code. New source files require an explicit disposition.
INFRA = {
    "src/lib.rs", "src/main.rs", "src/error.rs",
    *("src/cli/" + name + ".rs" for name in
      "archive destination examples export guidance history ids io lineage mod query review".split()),
    "verification/methods.py", "verification/test_methods.py",
}


def required(root):
    paths = (list((root / "src").rglob("*.rs"))
             + list((root / "examples").rglob("*.rs"))
             + list((root / "verification").rglob("*.py"))
             + list((root / "verification").rglob("*.csv"))
             + list((root / "research").rglob("*.py"))
             + list((root / "research" / "projects").rglob("*.json"))
             + list((root / "scenarios").rglob("*.json")))
    return {p.relative_to(root).as_posix() for p in paths} - INFRA


def local(root, name):
    path = (root / name).resolve()
    if root not in path.parents or not path.is_file() or name != path.relative_to(root).as_posix():
        raise ValueError("Missing or noncanonical path " + name)
    return path


def fingerprint(root, card):
    # Bind the interpretation as well as the code, test, data and cited note.
    claim = {k: v for k, v in card.items() if k not in ("digest", "files")}
    h = hashlib.sha256(json.dumps(claim, sort_keys=True, separators=(",", ":")).encode())
    for name in sorted(card["files"] + [card["note"]]):
        data = local(root, name).read_bytes().replace(b"\r\n", b"\n")
        h.update(name.encode() + b"\0" + hashlib.sha256(data).digest())
    return h.hexdigest()


def inventory(root):
    guide = local(root, "docs/research/method-review.md").read_text(encoding="utf-8")
    section = guide.partition("## Claim inventory\n")[2].split("\n## ", 1)[0]
    ids = re.findall(r"`([a-z][a-z0-9_-]+)`", section)
    if not ids or len(set(ids)) != len(ids):
        raise ValueError("Missing or duplicate IDs in claim inventory")
    return set(ids)


def named_check(root, card):
    path, _, anchor = card["check"].partition("#")
    if path not in card["files"] or not anchor.isidentifier():
        return False
    text = local(root, path).read_text(encoding="utf-8")
    if path.endswith(".py"):
        return any(isinstance(node, ast.FunctionDef) and node.name == anchor
                   for node in ast.walk(ast.parse(text)))
    # Rust records name a test, never the routine under test. Permit #[ignore].
    pattern = r"(?m)^[ \t]*#\[test\]\s*(?:#\[ignore[^\n]*\]\s*)?fn\s+" + re.escape(anchor) + r"\s*\("
    return path.endswith(".rs") and re.search(pattern, text) is not None


def validate(cards, root=ROOT, show_digests=False):
    if not isinstance(cards, list) or not cards:
        raise ValueError("No methods")
    seen, covered, errors = set(), set(), []
    for card in cards:
        if not isinstance(card, dict) or set(card) != set(FIELDS) | {"files"}:
            raise ValueError("Each method needs exactly the template fields")
        for field in FIELDS:
            value = card[field]
            if not isinstance(value, str) or value.strip().lower() in ("", "todo", "tbd", "pending"):
                raise ValueError("Missing " + field)
        key = card["id"]
        if not re.fullmatch("[a-z][a-z0-9_-]+", key) or key in seen:
            raise ValueError("Invalid or repeated method ID " + key)
        seen.add(key)
        files = card["files"]
        if not isinstance(files, list) or not files or not all(isinstance(p, str) for p in files):
            raise ValueError(key + " needs source paths")
        if len(files) != len(set(files)):
            raise ValueError(key + " repeats a file")
        note = local(root, card["note"]).read_text(encoding="utf-8")
        link = r"\[" + re.escape(card["source"]) + r"\]\(https://[^\s/)]+/[^\s)]+\)"
        locator = r"(?:§+|\b(?:p{1,2}\.|tables?|paragraphs?|equations?|rules?|rows?|propositions?))\s*\d"
        if (not card["note"].endswith(".md") or not re.search(link, note)
                or not re.search(locator, card["source"], re.I)):
            raise ValueError(key + " needs a linked reference and numbered locator")
        if not re.search(r"\d", card["expected"]):
            raise ValueError(key + " needs a numerical example")
        review = local(root, card["review"])
        if not card["review"].startswith("docs/reviews/") or review.stat().st_size == 0:
            raise ValueError(key + " needs an independent review record")
        if not named_check(root, card):
            raise ValueError(key + " needs a real file#check in its file list")
        digest = fingerprint(root, card)
        covered.update(files)
        if show_digests:
            print(key, digest)
        elif digest != card["digest"]:
            errors.append(key + " changed since its review")
    different = inventory(root) ^ seen
    if different:
        errors.append("Claim inventory disagrees with register for " + ", ".join(sorted(different)))
    missing = required(root) - covered
    if missing:
        errors.append("Unreviewed files " + ", ".join(sorted(missing)))
    if errors:
        raise ValueError("\n".join(errors))
    return len(seen)


def check_compiled(cards, lines):
    # Cargo lists unit tests with a module prefix, integration tests often without.
    names = [line.strip()[:-6].split("::")[-1] for line in lines if line.strip().endswith(": test")]
    for card in cards:
        path, _, test = card["check"].partition("#")
        if path.endswith(".rs") and names.count(test) != 1:
            raise ValueError(f"{test} must appear exactly once in Cargo's test list")


def unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("Duplicate field " + key)
        result[key] = value
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--template", action="store_true")
    mode.add_argument("--rust-tests", action="store_true", help="check compiled Rust test names from stdin")
    mode.add_argument("--fingerprints", action="store_true", help="print current hashes without approval")
    args = parser.parse_args()
    if args.template:
        print(json.dumps(dict({k: "" for k in FIELDS}, files=[]), indent=2))
        sys.exit()
    try:
        cards = json.loads(REGISTER.read_text(encoding="utf-8"), object_pairs_hook=unique)
        count = validate(cards, show_digests=args.fingerprints)
        if args.rust_tests:
            check_compiled(cards, sys.stdin)
    except (ValueError, OSError) as e:
        sys.exit(str(e))
    if not args.fingerprints:
        print(f"{count} method records match their sources and checks. Scientific judgment remains with reviewers.")
