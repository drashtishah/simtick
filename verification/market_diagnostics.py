"""Compare fictional return tails, persistence, floors and shared risk at fixed policy."""
import json
import math
import random
import statistics
import tempfile
from pathlib import Path

if __package__:
    from .cost_sensitivity import cli
else:
    from cost_sensitivity import cli

MONTHS = 1200
SEEDS = range(801, 813)
LOW, HIGH = 0.02, 0.10
STEADY = math.sqrt((LOW**2 + HIGH**2) / 2)
LAGS = (1, 3, 12)


def correlation(x, y):
    if len(x) != len(y):
        raise ValueError("Unequal series")
    a, b = statistics.mean(x), statistics.mean(y)
    xx = [v - a for v in x]
    yy = [v - b for v in y]
    divisor = math.sqrt(math.fsum(v*v for v in xx) * math.fsum(v*v for v in yy))
    if not divisor:
        raise ValueError("Correlation undefined for a constant series")
    return math.fsum(u*v for u, v in zip(xx, yy)) / divisor


def scales(seed, length):
    # Half low and half high. Shuffle blocks independently from Simtick's draws.
    blocks = [LOW, HIGH] * (MONTHS // (2 * length))
    random.Random(100_000 * length + seed).shuffle(blocks)
    return [v for v in blocks for _ in range(length)]


def history(project, base, seed, schedule, market=0, sector=0):
    phases = [dict(name="fixed", months=1, monthly_growth=0, carbon_price=0,
                   noise=dict(market=market, sector=sector, company=s)) for s in schedule]
    scenario = dict(base, phases=phases)
    return cli(project, "generate", "-", "--full", "--seed", str(seed), plan=scenario)["frames"]


def path_measures(frames, index):
    stocks = [f["stocks"][index] for f in frames]
    floor = [s["floor_applied"] for s in stocks]
    result = dict(floor_months=sum(floor),
                  exits=sum(a and not b for a, b in zip(floor, floor[1:])))
    # Without a charge, a constant multiple and margin make unfloored prices
    # proportional to revenue. This control uses the very same innovations.
    for key in ("price", "revenue"):
        absolute = [abs(math.log(b[key] / a[key])) for a, b in zip(stocks, stocks[1:])]
        result[key + "_tail"] = sum(x > 3 * STEADY for x in absolute) / len(absolute)
        for k in LAGS:
            result[f"{key}_abs_lag_{k}"] = correlation(absolute[:-k], absolute[k:])
    return result


def risk_measures(frames):
    def shocks(i):
        return [f["market_shock"] + f["stocks"][i]["sector_shock"]
                + f["stocks"][i]["company_shock"] for f in frames[1:]]

    kiln, forge, loom = map(shocks, (0, 1, 2))
    return dict(variance=statistics.pvariance(kiln), same=correlation(kiln, forge),
                different=correlation(kiln, loom))


def mean(rows):
    return {key: statistics.mean(row[key] for row in rows) for key in rows[0]}


def study(project):
    base = cli(project, "example", "cap")["scenario"]
    assert [c["id"] for c in base["companies"]] == ["kiln", "forge", "loom", "thread"]
    assert correlation([1, 2, 3], [3, 2, 1]) == -1
    # One floor month followed by a return to the original price.
    toy = [{"stocks": [dict(price=p, revenue=p, floor_applied=(p == 1))]} for p in [100, 1] + [100]*20 + [101]]
    check = path_measures(toy, 0)
    assert check["price_tail"] == 2 / 22
    assert check["floor_months"] == check["exits"] == 1
    paths = {k: [] for k in ("steady", "shuffled_months", "quarters")}
    risks = {k: [] for k in ("company_only", "shared")}
    for seed in SEEDS:
        reference = None
        for name, schedule in zip(paths, ([STEADY]*MONTHS, scales(seed, 1), scales(seed, 3))):
            assert len(schedule) == MONTHS
            assert math.isclose(statistics.mean(s*s for s in schedule), STEADY**2)
            frames = history(project, base, seed, schedule)
            assert len(frames) == MONTHS + 1
            draws = [stock["company_shock"] / scale
                     for frame, scale in zip(frames[1:], schedule) for stock in frame["stocks"]]
            if reference is None:
                reference = draws
            assert all(math.isclose(a, b, rel_tol=1e-13) for a, b in zip(reference, draws))
            paths[name].extend(path_measures(frames, i) for i in range(4))
        risks["company_only"].append(risk_measures(history(project, base, seed, [0.05]*MONTHS)))
        risks["shared"].append(risk_measures(history(project, base, seed, [0]*MONTHS, 0.03, 0.04)))
    return dict(seeds=len(SEEDS), months=MONTHS, threshold=3 * STEADY,
                mean_per_stock_path={name: mean(rows) for name, rows in paths.items()},
                mean_per_history={name: mean(rows) for name, rows in risks.items()})


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run this diagnostic without -O to keep checks enabled")
    with tempfile.TemporaryDirectory() as folder:
        print(json.dumps(study(Path(folder)), indent=2))
