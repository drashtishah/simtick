"""Audit one declared net-return search and stress the frozen cap offline."""
import argparse
import json
import math
import statistics
import tempfile
from fractions import Fraction
from pathlib import Path

if __package__:
    from .cost_sensitivity import cli
    from .oracle import portfolio
else:
    from cost_sensitivity import cli
    from oracle import portfolio

CAPS = [0.40, 0.35, 0.30]
EFFECT_BP, SD_BP, SE_BP = 100, 400, 25
N = math.ceil((SD_BP / SE_BP) ** 2)


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def design(project):
    search = cli(project, "search", "--example")
    plan = search["plan"]
    plan.update(primary="net_return", seeds=list(range(91001, 91033)),
                question="Does a cap chosen by mean annual net return beat uncapped weights?",
                hypothesis=f"Gain at least {EFFECT_BP} bp under independent and quarterly "
                           f"company shocks. Target {SE_BP} bp paired SE per model, "
                           f"planning SD {SD_BP} bp, same {N} holdout seeds.")
    assert plan["control"] == dict(weighting="market", cap=None, rebalance_months=1,
                                   signal_lag_months=0, cost_bps=10, top_k=None)
    variants = [dict(plan["control"], cap=cap) for cap in CAPS]
    plan["comparison"]["variant"] = variants[0]
    search.update(prefer="higher", holdout_count=N, additional_variants=variants[1:])
    return search


def collisions(entries):
    """Find holdout-to-any-other-search overlap, regardless of search order."""
    seen = {}
    hits = []
    for name, role, seeds in entries:
        for seed in seeds:
            uses = seen.setdefault(seed, [])
            for other, previous in uses:
                if name != other and "holdout" in (role, previous):
                    hits.append(dict(seed=seed, uses=[[other, previous], [name, role]]))
            uses.append((name, role))
    return hits


def repeats(declarations):
    groups = {}
    for name, declaration in declarations:
        groups.setdefault(json.dumps(declaration, sort_keys=True), []).append(name)
    return [ids for ids in groups.values() if len(ids) > 1]


def missing_challenges(declarations, expected, complete, present):
    return sorted(name for name, record in declarations
                  if record == expected and name in complete and name not in present)


def audit(project, *, preparing=None):
    entries, incomplete, challenges, declarations = [], [], [], []
    expected = design(project)
    complete = set()
    for folder in sorted((project / "searches").iterdir()):
        if not folder.is_dir():
            continue
        if not (folder / "result.json").exists():
            incomplete.append(folder.name)
        else:
            assert cli(project, "search", "--verify", folder.name)["verified"]
            complete.add(folder.name)
            if (folder / "challenge.json").exists():
                saved = read(folder / "challenge.json")
                del saved["audit"]  # Historical scan. Recompute current overlap below.
                assert saved == calculate(folder, expected), folder
                challenges.append(folder.name)
        for role, file, key in [("discovery", "design.json", "plan"),
                                ("holdout", "selection.json", "holdout_plan")]:
            path = folder / file
            if path.exists():
                record = read(path)
                entries.append((folder.name, role, record[key]["seeds"]))
                if role == "discovery":
                    declarations.append((folder.name, record))
    # The writer has calculated this one challenge and is assembling its
    # historical snapshot. A later --audit always requires the file on disk.
    missing = missing_challenges(declarations, expected, complete, set(challenges) | {preparing})
    hits = collisions(entries)
    repeated = repeats(declarations)
    return dict(checked=sorted({name for name, _, _ in entries}), incomplete=incomplete,
                challenges=challenges, missing_challenges=missing,
                holdout_reuse=hits, repeated_declarations=repeated,
                scope="Saved searches only. Standalone runs and other projects excluded.",
                exploratory=bool(hits or incomplete or repeated or missing or not complete))


def rebuild(scenario, frames, block):
    """Generate from innovations available by each close. Block one is a control."""
    firms = {c["id"]: c for c in scenario["companies"]}
    growth = [0] + [p["monthly_growth"] for p in scenario["phases"]
                    for _ in range(p["months"])]
    assert len(frames) == len(growth) == 13
    sales = {k: c["revenue"] for k, c in firms.items()}
    result = []
    for t, frame in enumerate(frames):
        assert frame["month"] == t
        if t == 0 or (t - 1) % block == 0:
            shocks = {s["id"]: s["company_shock"] for s in frame["stocks"]}
        stocks = []
        for stock in frame["stocks"]:
            k = stock["id"]
            c = firms[k]
            shock = frame["market_shock"] + stock["sector_shock"] + shocks[k]
            sales[k] *= (1 + growth[t]) * math.exp(shock)
            bill = c["tonnes"] * frame["carbon_price"] * (1 - c["pass_through"])
            profit = sales[k] * c["margin"] - bill
            floor = 0.01 * c["revenue"] * c["margin"]
            value = c["pe"] * max(profit, floor)
            if block == 1:
                for key, expected in [("revenue", sales[k]), ("equity_value", value),
                                      ("price", value / c["shares"])]:
                    assert math.isclose(stock[key], expected, rel_tol=1e-12), (t, k, key)
            equity = Fraction(str(value))
            price = equity / Fraction(c["shares"])
            stocks.append(dict(id=k, equity_value=equity, price=price))
        result.append(dict(month=t, stocks=stocks))
    return result


def returns(frames, cap):
    def net(limit):
        return float(portfolio(frames, Fraction(str(limit)), 1, 10)[-1]["nav"] - 1)
    control, variant = net(1), net(cap)
    return control, variant, 10000 * (variant - control)


def summary(deltas):
    sd = statistics.stdev(deltas)
    return dict(count=len(deltas), mean_bp=statistics.mean(deltas), sd_bp=sd,
                se_bp=sd / math.sqrt(len(deltas)))


def evaluate(folder, row, cap, scenario, holdout):
    run = folder / "runs" / row["run_id"]
    seeds = read(run / "plan.json")["seeds"]
    scores, effects, stress = [], [], []
    for seed in seeds:
        root = run / str(seed)
        frames = read(root / "market.json")["frames"]
        pair = read(root / "pair.json")["overall"]
        a, b, d = returns(rebuild(scenario, frames, 1), cap)
        for arm, value in [("control", a), ("variant", b)]:
            assert abs(pair[arm]["net_return"] - value) < 1e-12, (seed, arm)
        scores.append(b)
        effects.append(d)
        if holdout:
            x, y, z = returns(rebuild(scenario, frames, 3), cap)
            stress.append(dict(seed=seed, baseline_bp=d, control=x, variant=y, effect_bp=z))
    details = summary(effects)
    score = statistics.mean(scores)
    assert abs(score - row["variant_mean"]) < 1e-12
    for source, field in [("mean", "mean_bp"), ("sample_sd", "sd_bp"),
                          ("monte_carlo_se", "se_bp")]:
        assert abs(row["variant_minus_control"][source] * 10000 - details[field]) < 1e-8
    return dict(cap=cap, variant_mean=score, **details), stress


def select(means):
    best = max(means)
    return next(i for i, mean in enumerate(means) if best - mean <= 1e-12)


def calculate(folder, search):
    assert read(folder / "design.json") == search
    report = read(folder / "result.json")
    scenario = search["plan"]["scenario"]
    discovery = [evaluate(folder, row, CAPS[i], scenario, False)[0]
                 for i, row in enumerate(report["discovery"])]
    winner = select([row["variant_mean"] for row in discovery])
    assert winner == report["selected_index"]
    cap = CAPS[winner]
    base, pairs = evaluate(folder, report["holdout"], cap, scenario, True)
    alternative = summary([p["effect_bp"] for p in pairs])
    change = summary([p["effect_bp"] - p["baseline_bp"] for p in pairs])
    for row in discovery + [base]:
        row["variant_mean_bp"] = 10000 * row.pop("variant_mean")
    for model in [base, alternative]:
        model.update(precision_met=model["se_bp"] <= SE_BP, hurdle_met=model["mean_bp"] >= EFFECT_BP)
    return dict(search_id=folder.name, discovery=discovery, holdout=base,
                quarterly_company_shocks=alternative, paired_change=change, pairs=pairs)


def checked_design(project):
    search = design(project)
    adverse_case(search["plan"]["scenario"])
    checked = cli(project, "search", "-", "--validate", plan=search)
    assert checked["valid"] and checked["resolved"] == search
    return search


def study(project):
    search = checked_design(project)
    response = cli(project, "search", "-", plan=search)
    folder = project / "searches" / response["search_id"]
    result = calculate(folder, search)
    result["audit"] = audit(project, preparing=folder.name)
    with (folder / "challenge.json").open("x", encoding="utf-8") as output:
        json.dump(result, output, indent=2, allow_nan=False)
    del result["pairs"]
    return result


def adverse_case(scenario):
    # Only Kiln has a surprise. In month one the cap gives up some of its gain.
    frames = []
    for t in range(13):
        stocks = [dict(id=c["id"], sector_shock=0,
                       company_shock=0.02 if t == 1 and c["id"] == "kiln" else 0)
                  for c in scenario["companies"]]
        frames.append(dict(month=t, market_shock=0, carbon_price=50 if t >= 7 else 0,
                           stocks=stocks))
    challenge = rebuild(scenario, frames, 3)
    for t in (1, 2, 3, 4):
        price = challenge[t]["stocks"][0]["price"]
        expected = 24 * 1.025**t * math.exp(0.02 * min(t, 3))
        assert math.isclose(price, expected, rel_tol=1e-12)
    assert returns(challenge, 0.30)[2] < -150
    # A later shock inside a block must have no effect, even on earlier fills.
    frames[2]["stocks"][0]["company_shock"] = -0.1
    assert challenge == rebuild(scenario, frames, 3)


def main():
    if not __debug__:
        raise SystemExit("Run without -O to keep checks enabled")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--project", type=Path, help="Keep all evidence in this project")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="Test the design without drawing a holdout")
    mode.add_argument("--audit", action="store_true", help="Recheck saved searches only")
    args = parser.parse_args()
    assert select([0.15, 0.150000000001, 0.1]) == 1
    assert select([0.0, 1e-12]) == 0
    assert repeats([("a", {"plan": 1}), ("b", {"plan": 1})]) == [["a", "b"]]
    entries = [("a", "discovery", [11]), ("a", "holdout", [22]),
               ("b", "discovery", [11, 22]), ("b", "holdout", [33]),
               ("c", "holdout", [11, 33])]
    assert [h["seed"] for h in collisions(entries)] == [22, 11, 11, 33]
    declarations = [("missing", 1), ("other", 2), ("saved", 1), ("unfinished", 1)]
    assert missing_challenges(declarations, 1, {"missing", "other", "saved"}, {"saved"}) == ["missing"]
    if args.check:
        if args.project:
            parser.error("--check uses a disposable project")
        with tempfile.TemporaryDirectory() as tmp:
            project = Path(tmp)
            checked_design(project)
            assert not (project / "searches").exists()
            print("Design, ranking, reuse and adverse scenario checked without sampling.")
        return
    if args.audit:
        if not args.project:
            parser.error("--audit requires --project")
        result = audit(args.project)
    elif args.project:
        result = study(args.project)
    else:
        with tempfile.TemporaryDirectory() as tmp:
            result = study(Path(tmp))
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
