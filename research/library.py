"""Run a research brief with the local Simtick build. No portfolio math lives here."""
import argparse
import hashlib
import html
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

if __package__:
    from . import catalog
else:
    import catalog

ROOT = Path(__file__).resolve().parents[1]
PROJECTS = catalog.PROJECTS
require = catalog.require
try:
    CARDS = catalog.discover()
except (OSError, ValueError) as exc:
    if __name__ == "__main__":
        sys.exit(f"Research library failed. {exc}")
    raise
CASES = {slug: (catalog.INPUT[c["kind"]], c["question"]) for slug, c in CARDS.items()}
EXAMPLES = {"capacity", "vintages"}


def kind(slug):
    return CARDS[slug]["kind"]


def binary(name):
    profile = os.environ.get("SIMTICK_PROFILE", "release")
    require(profile in ("debug", "release"), "Choose SIMTICK_PROFILE=debug or release")
    base = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / profile
    path = base / (name + (".exe" if os.name == "nt" else ""))
    require(path.is_file(), f"Missing {path}. Build the required executables first.")
    return path.resolve()


def call(*args, data=None):
    result = subprocess.run(args, input=data, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if result.returncode:
        raise ValueError(result.stderr.decode("utf-8", errors="replace").strip()
                         or f"{args[0]} exited {result.returncode}")
    return json.loads(result.stdout)


def sim(*args, data=None, project=None):
    prefix = ["--project", project] if project else []
    return call(binary("simtick"), *prefix, *args, data=data)


def encoded(value):
    return (json.dumps(value, allow_nan=False, indent=2, ensure_ascii=False) + "\n").encode()


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def source(slug, replacement):
    if replacement is not None:
        return replacement.read_bytes()
    filename = CASES[slug][0]
    if filename:
        return (PROJECTS / slug / filename).read_bytes()
    # Single source of dated observations, including the pinned snapshot check.
    return encoded(call(sys.executable, ROOT / "verification/airport_exposure.py", "--input", "ASUR"))


def validate(slug, path):
    if kind(slug) in EXAMPLES:
        return call(binary("examples/" + kind(slug)), path)
    if kind(slug) == "exposure":
        return sim("exposure", path)
    if kind(slug) == "search":
        return sim("search", path, "--validate")["resolved"]
    return sim("validate", path)["resolved"]


def describe(metric, row):
    dist = row["variant_minus_control"]
    unit, scale = {
        "max_drawdown": ("pp", 100), "net_return": ("pp", 100),
        "turnover": ("one-way turns", 1), "fees": ("opening NAV", 1), "mean_hhi": ("HHI", 1)
    }[metric]
    se = dist["monte_carlo_se"]
    precision = "unavailable" if se is None else f"{se * scale:.5f} {unit}"
    return (f"{metric} {dist['mean'] * scale:+.5f} {unit} · "
            f"MC SE {precision} · {dist['count']} pairs · {row['warning_events']} warnings"
            + (f" · {row['precision']}" if row.get("precision") else ""))


def brief(slug, result):
    if kind(slug) == "exposure":
        return [f"{result['series']} · {len(result['tests'])} test quarters · {result['scope']}",
                "Mean absolute error in percentage points.",
                ", ".join(f"{k} {v:.3f}" for k, v in result["mae_pp"].items())]
    if kind(slug) == "vintages":
        public, vendor = (result[s] for s in ("public", "vendor"))
        first = next((p["fill_at"] for p, v in zip(public["decisions"], vendor["decisions"])
                      if p["record"]["weights"] != v["record"]["weights"]), "none")
        return [f"First different closing positions · {first}",
                f"Final NAV from 1 · public {public['final_nav']:.6f} · vendor {vendor['final_nav']:.6f}",
                f"Vendor minus public · {result['vendor_minus_public_nav']:+.6f} NAV"]
    if kind(slug) == "capacity":
        lines = ["Signed cancellations in opening NAV units. Final NAV starts from one."]
        for key in ("small", "large"):
            acct = result[key]
            lines.append(f"{key} ({acct['opening_millions']:g} million) · "
                         f"cancelled {acct['month_1']['cancelled']} · final NAV {acct['final_nav']:.6f}")
        return lines
    if kind(slug) == "search":
        metric = result["primary"]
        lines = [f"Discovery candidate {i} ({row['change']['field']} = "
                 f"{json.dumps(row['change']['variant'])}) · mean level {row['variant_mean']:.6f} · "
                 + describe(metric, row) for i, row in enumerate(result["discovery"])]
        return lines + [f"Fresh holdout, candidate {result['selected_index']} only · "
                        + describe(metric, result["holdout"])]
    return [describe(result["primary"], result)]


def evidence(slug, folder, checked, record=None):
    """Re-read the engine's canonical files, including on verification. Never redraw a holdout."""
    project = folder / "project"
    search = kind(slug) == "search"
    if kind(slug) in (*EXAMPLES, "exposure"):
        return {}, {"result.json": checked}
    if record is None:
        output = sim("search" if search else "run", folder / "input.json", project=project)
        identifier = output["search_id" if search else "run_id"]
    else:
        identifier = record["id"]
    require(re.fullmatch(r"[0-9]{20}-[0-9]+", identifier), "Invalid evidence ID")
    if search:
        check = sim("search", "--verify", identifier, project=project)
        require(check["verified"], "Search verification failed")
        project = project / "searches" / identifier
        require(checked == json.loads((project / "design.json").read_bytes()), "Changed search input")
        report = json.loads((project / "result.json").read_bytes())
        run = report["holdout"]["run_id"]
    else:
        run = identifier
        saved = project / "runs" / run
        require(checked == json.loads((saved / "plan.json").read_bytes()), "Changed plan input")
        report = json.loads((saved / "summary.json").read_bytes())
    # Attribution first verifies, regenerates and replays the saved run.
    attribution = sim("attribution", "--run", run, project=project)
    require(all(attribution[k] for k in ("verified", "regenerated", "replayed")), "Replay failed")
    return {"id": identifier, "run": run}, {"attribution.json": attribution, "result.json": report}


def handle(slug, folder, checked, record=None, case=None):
    refs, files = evidence(slug, folder, checked, record)
    if record is None:
        for name, value in files.items():
            (folder / name).write_bytes(encoded(value))
        if "run" in refs:
            project = folder / "project"
            if kind(slug) == "search":
                project = project / "searches" / refs["id"]
            blind = sim("review", "--run", refs["run"], "--blind", project=project)
            (folder / "blind.json").write_bytes(encoded(blind))
    else:
        for name, value in files.items():
            require(encoded(value) == (folder / name).read_bytes(), f"Changed {slug}/{name}")
    names = ["input.json", *files]
    if case is not None:
        catalog.check_result(case, files["result.json"])
        names.append("case.json")
    if "run" in refs:
        names += ["planning.json", "blind.json"]
    refs["sha256"] = {n: digest(folder / n) for n in names}
    if record is not None:
        require(record == refs, f"Evidence mismatch in {slug}")
    lines = brief(slug, files["result.json"])
    if "attribution.json" in files:
        seed = files["attribution.json"]["overall"]["seeds"][0]
        exposure = seed["first"].get("sector_exposure")
        if exposure:
            lines[0] = lines[0].replace("· 1 pairs ·", "· 1 pair ·").replace(
                "All shocks are zero.", "No random shocks.")
            lines.append(f"Sector weights at the last close of seed {seed['seed']}. "
                         "Active is variant minus control. See Attribution for every close.")
            for name, row in exposure[-1]["sectors"].items():
                weights = row["after_trade"]
                safe = html.escape(json.dumps(name, ensure_ascii=False)[1:-1]).replace("`", "&#96;")
                lines.append(f"<code>{safe}</code> · control {weights['control']:.2%} · "
                             f"variant {weights['variant']:.2%} · active {weights['active']*100:+.2f} pp")
    return refs, lines


def prepare(slug, folder, replacement):
    folder.mkdir()
    path = folder / "input.json"
    path.write_bytes(source(slug, replacement))
    checked = validate(slug, path)
    if CASES[slug][0] in ("plan.json", "search.json"):
        plan = checked.get("plan", checked)
        review = sim("review", "--plan", "-", data=encoded(plan))
        (folder / "planning.json").write_bytes(encoded(review))
    return checked


def batch(out, names, replacement=None, verify=False):
    if verify:
        index = json.loads((out / "index.json").read_bytes())
        names = list(index["projects"])
        require(index["format"] in (1, 2) and names and set(names) <= CASES.keys(), "Unknown batch")
    else:
        catalog.outside_projects(out)
        out.mkdir(parents=True, exist_ok=False)
        index = {"format": 2, "projects": {}, "custom_input": bool(replacement)}
    capabilities = sim("capabilities")
    engine = {"version": capabilities["engine"], **capabilities["build"]}
    # The CLI build ID excludes examples. Pin each additional executable.
    for example in sorted(EXAMPLES.intersection(map(kind, names))):
        engine[example + "_binary_sha256"] = digest(binary("examples/" + example))
    if verify:
        require(index["engine"] == engine, "Use the recorded engine build to check this batch")
    else:
        index["engine"] = engine
    intro = ("Paired changes are variant minus control. Positive drawdown means a deeper loss. "
             "MC SE measures simulation uncertainty only. Discovery levels use raw metric units.")
    if index["format"] == 1:
        intro += " All portfolios are fictional. The bundled passenger study uses observed data."
    lines = ["# Simtick research results", "", intro, ""]
    if index["custom_input"]:
        lines += ["Custom input. The original brief’s expectations may no longer apply.", ""]
    # Fail on missing tools or invalid inputs before spending any discovery or holdout paths.
    prepared = {} if verify else {s: prepare(s, out / s, replacement) for s in names}
    for slug in names:
        folder = out / slug
        if verify:
            record = index["projects"][slug]
            require(digest(folder / "input.json") == record["sha256"]["input.json"],
                    f"Changed input in {slug}")
            checked = validate(slug, folder / "input.json")
        else:
            record = None
            checked = prepared[slug]
        case = None
        if index["format"] == 2 and not index["custom_input"]:
            path = folder / "case.json"
            if not verify:
                path.write_bytes(encoded(CARDS[slug]))
            require(not verify or digest(path) == record["sha256"]["case.json"],
                    f"Changed research declaration in {slug}")
            case = json.loads(path.read_bytes())
            catalog.validate(case)
            require(case["kind"] == kind(slug), "Changed project kind")
        refs, details = handle(slug, folder, checked, record, case)
        index["projects"][slug] = refs
        labels = [f"[Input]({slug}/input.json)", f"[Result]({slug}/result.json)"]
        if "run" in refs:
            labels += [f"[Attribution]({slug}/attribution.json)", f"[Blind review]({slug}/blind.json)"]
        title = slug if index["custom_input"] else f"{slug} · {CASES[slug][1]}"
        if index["format"] == 2:
            label = catalog.LABELS[case["data"] if case else "custom"]
            if case:
                title = f"{slug} · {case['question']}"
                label += f" · Feature {case['feature']} · [Question source]({case['source']})"
                labels.append(f"[Declaration]({slug}/case.json)")
                details.append(f"Regression passed · {case['check']['path']} "
                               f"within {case['check']['tolerance']:g} of {case['check']['expected']}")
            details.insert(0, label)
        lines += [f"## {title}", "", *[f"- {line}" for line in details], "", " · ".join(labels), ""]
        print(slug, refs.get("id", ""))
        for line in details:
            print(" ", line)
    report = "\n".join(lines).encode()
    if verify:
        require(report == (out / "report.md").read_bytes(), "Changed batch report")
        print("Verified saved inputs, results and report.")
    else:
        (out / "report.md").write_bytes(report)
        # Written last. A failed run retains its evidence but has no completed index.
        (out / "index.json").write_bytes(encoded(index))
        print("Report", out / "report.md")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    actions = parser.add_subparsers(dest="action", required=True)
    actions.add_parser("list")
    draft = actions.add_parser("draft", help="Start a paired question outside the reviewed library")
    draft.add_argument("slug")
    draft.add_argument("--from", dest="template", choices=[n for n in CASES if kind(n) == "plan"],
                       required=True)
    draft.add_argument("--question", required=True)
    draft.add_argument("--source", required=True)
    draft.add_argument("--feature", type=int, required=True)
    draft.add_argument("--out", type=Path, default=ROOT / ".simtick/drafts")
    for command in ("run", "validate"):
        op = actions.add_parser(command)
        op.add_argument("project", choices=[*CASES, "all"])
        op.add_argument("--input", type=Path, help="Use a custom declaration for one project")
        if command == "run":
            op.add_argument("--out", required=True, type=Path, help="New directory for this batch")
    actions.add_parser("verify").add_argument("folder", type=Path)
    args = parser.parse_args()
    if args.action == "list":
        for name, (_, title) in CASES.items():
            card = CARDS[name]
            print(f"{name:18} {title} · {catalog.LABELS[card['data']]} · Feature {card['feature']}")
    elif args.action == "draft":
        print(catalog.draft(args.out, args.slug, args.template, args.question, args.source, args.feature))
    elif args.action == "verify":
        batch(args.folder.resolve(), None, verify=True)
    else:
        if args.input and args.project == "all":
            parser.error("--input requires one project")
        names = list(CASES) if args.project == "all" else [args.project]
        if args.action == "run":
            batch(args.out.absolute(), names, args.input)
        else:
            with tempfile.TemporaryDirectory() as tmp:
                for name in names:
                    prepare(name, Path(tmp) / name, args.input)
                    print(name, "OK")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as exc:
        sys.exit(f"Research library failed. {exc}")
