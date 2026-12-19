"""Research questions, data provenance and independently declared regression checks."""
import json
import math
from pathlib import Path
import re

PROJECTS = Path(__file__).resolve().parent / "projects"
INPUT = {"plan": "plan.json", "search": "search.json", "capacity": "window.json",
         "exposure": None, "vintages": "reports.json"}
LABELS = {"synthetic": "Synthetic", "calibrated": "Synthetic with historical calibration",
          "observed": "Observed company and GDP releases", "custom": "Custom input, provenance unverified"}
SLUG = r"(?!all$)[a-z][a-z0-9]*(?:-[a-z0-9]+)*"


def require(ok, why):
    if not ok:
        raise ValueError(why)


def number(x):
    return type(x) in (int, float) and math.isfinite(x)


def validate(case):
    require(isinstance(case, dict) and set(case) == {
        "question", "source", "feature", "kind", "data", "check", "challenge"
    }, "Incomplete or unknown research declaration")
    require(case["kind"] in INPUT and case["data"] in ("synthetic", "observed", "calibrated"),
            "Unknown input kind or provenance")
    require(isinstance(case["question"], str) and case["question"].strip()
            and re.fullmatch(r"https://[^/\s]+/[^\s)]+", case["source"]), "Missing question or source")
    require(type(case["feature"]) is int and case["feature"] > 0, "Expected feature number")
    require(isinstance(case["challenge"], str) and re.fullmatch(r"test_\w+\.test_\w+", case["challenge"]),
            "Name the challenge test")
    check = case["check"]
    require(isinstance(check, dict) and set(check) == {"path", "expected", "tolerance"}
            and re.fullmatch(r"\w+(?:\.\w+)*", check["path"]) and number(check["expected"])
            and number(check["tolerance"]) and check["tolerance"] >= 0, "Declare a numerical check")
    if case["kind"] == "search":
        require(check["path"] == "selected_index" and check["tolerance"] == 0,
                "Only check the discovery choice, never a fresh holdout")


def load_case(folder):
    require(re.fullmatch(SLUG, folder.name), "Invalid project name")
    case = json.loads((folder / "case.json").read_bytes())
    validate(case)
    require((folder / "README.md").is_file(), "Missing brief")
    filename = INPUT[case["kind"]]
    data = "observed" if case["kind"] == "exposure" else "synthetic"
    if filename:
        declaration = json.loads((folder / filename).read_bytes())
        if case["kind"] in ("plan", "search"):
            plan = declaration["plan"] if case["kind"] == "search" else declaration
            generation = plan["scenario"].get("generation", {})
            mode = generation.get("mode", "fictional")
            if mode in ("international", "calibrated") or (
                mode == "stress" and generation.get("profile") is not None
            ):
                data = "calibrated"
    require(data == case["data"], f"Check provenance, expected {data}")
    return case


def discover(root=PROJECTS):
    cases = {}
    for folder in sorted(root.iterdir()):
        if not folder.is_dir() or folder.name.startswith("."):
            continue
        try:
            cases[folder.name] = load_case(folder)
        except (OSError, ValueError, KeyError, AttributeError, TypeError) as exc:
            raise ValueError(f"Invalid project {folder.name}. {exc}") from exc
    # Prepare everything before spending holdout paths, and run searches last.
    return dict(sorted(cases.items(), key=lambda pair: pair[1]["kind"] == "search"))


def check_result(case, result):
    check = case["check"]
    for key in check["path"].split("."):
        require(isinstance(result, dict) and key in result, f"Missing {check['path']}")
        result = result[key]
    require(number(result) and abs(result - check["expected"]) <= check["tolerance"],
            f"{case['question']} Expected {check}, got {result}")


def outside_projects(folder):
    path = folder.resolve()
    require(PROJECTS != path and PROJECTS not in path.parents,
            "Save drafts and results outside the reviewed projects directory")


def draft(out, slug, template, question, source, feature):
    """Only scaffold paired plans. No new draw or implicit regression target."""
    require(re.fullmatch(SLUG, slug) and not (PROJECTS / slug).exists(), "Choose a new project slug")
    base = PROJECTS / template
    card = json.loads((base / "case.json").read_bytes())
    require(card["kind"] == "plan", "Choose a paired plan")
    card.update(question=question, source=source, feature=feature)
    validate(card)
    card.update(check=None, challenge=None)
    plan = json.loads((base / "plan.json").read_bytes())
    plan.update(question=question, hypothesis="", seeds=[])
    folder = out / slug
    outside_projects(folder)
    folder.mkdir(parents=True, exist_ok=False)
    for name, value in (("case.json", card), ("plan.json", plan)):
        (folder / name).write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    (folder / "README.md").write_text(
        f"# {question}\n\n[Research question]({source}) · Feature {feature}\n\n"
        "## Declare before running\n\nDescribe the gap, data, units, control, intervention, "
        "horizon, seeds and falsification threshold. Calculate one outcome independently.\n\n"
        "## Try to break the claim\n\nChange one assumption. Specify the adverse result and test.\n\n"
        "## Review\n\nRecord the observed result, limits, evidence, review and remaining work.\n",
        encoding="utf-8")
    return folder
