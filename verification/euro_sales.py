"""Compare same-quarter growth rules offline, optionally verifying the source extract."""
import argparse
import csv
from decimal import Decimal
import hashlib
import io
from itertools import product
import json
import math
from pathlib import Path
from statistics import fmean
import sys

SNAPSHOT = Path(__file__).with_suffix(".csv")
SHA256 = "fba34c50ed9e765d38da3fcd69084306d653bee6e4e3af0b81a51db45024afc5"
GEO = ("CZ", "DE", "ES", "FR", "IT", "PL", "PT", "SE")
NACE = ("C", "C10", "C29")
TIME = tuple(f"{y}-Q{q}" for y in range(2014, 2025) for q in range(1, 5))
TRAIN = TIME.index("2021-Q1") - 4  # growth starts four quarters after levels
HEADER = ["geo", "nace_r2", "quarter", "turnover", "turnover_status", "production",
          "production_status", "ppi", "ppi_status", "gdp", "gdp_status"]
SERIES = {"sts_intv_q": "NETTUR", "sts_inpr_q": "PRD", "sts_inpp_q": "PRC_PRR",
          "namq_10_gdp": "B1GQ"}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def unique(items):
    result = {}
    for k, v in items:
        require(k not in result, f"Duplicate JSON key {k}")
        result[k] = v
    return result


def source(folder, code, indicator):
    """Verify all dimensions and their positions before unravelling sparse JSON-stat."""
    data = json.loads((folder / (code + ".json")).read_text(encoding="utf-8"),
                      parse_float=Decimal, object_pairs_hook=unique)
    if indicator == "B1GQ":
        axes = dict(freq=["Q"], unit=["CLV_I20"], s_adj=["NSA"], na_item=[indicator])
        vintage = "2026-12-16T23:00:00+0100"
    else:
        axes = dict(freq=["Q"], indic_bt=[indicator], nace_r2=NACE, s_adj=["NSA"], unit=["I21"])
        vintage = "2026-12-17T11:00:00+0100"
    axes.update(geo=GEO, time=TIME)
    require(data["source"] == "ESTAT" and data["extension"]["id"] == code.upper()
            and data["updated"] == vintage, f"Wrong Eurostat table or vintage for {code}")
    require(data["id"] == list(axes) and data["size"] == list(map(len, axes.values())),
            f"Wrong dimensions for {code}")
    for name, labels in axes.items():
        index = data["dimension"][name]["category"]["index"]
        require(index == {label: i for i, label in enumerate(labels)}, f"Wrong {code} {name}")
    keys = list(product(axes.get("nace_r2", [None]), GEO, TIME))
    values, flags = data["value"], data.get("status", {})
    require(isinstance(values, dict) and isinstance(flags, dict)
            and all(type(v) in (int, Decimal) for v in values.values())
            and (values.keys() | flags.keys()) <= set(map(str, range(len(keys)))),
            f"Unexpected cell in {code}")
    return {key: (values.get(str(i), ""), flags.get(str(i), "")) for i, key in enumerate(keys)}


def extract(folder):
    turnover, production, ppi, gdp = [source(folder, *s) for s in SERIES.items()]
    text = io.StringIO()
    writer = csv.writer(text, lineterminator="\n")
    writer.writerow(HEADER)
    for geo, nace, t in product(GEO, NACE, TIME):
        key = nace, geo, t
        writer.writerow([geo, nace, t, *turnover[key], *production[key], *ppi[key],
                         *gdp[None, geo, t]])
    return text.getvalue().encode("ascii")


def read(data):
    rows = csv.reader(io.StringIO(data.decode("ascii")), strict=True)
    require(next(rows, None) == HEADER, "Wrong CSV header")
    panel, national = {}, {}
    for geo, nace, t in product(GEO, NACE, TIME):
        row = next(rows, [])
        require(len(row) == len(HEADER) and row[:3] == [geo, nace, t],
                f"Expected {geo} {nace} {t}")
        require(national.setdefault((geo, t), row[-2:]) == row[-2:], "Conflicting GDP")
        levels = []
        for i in range(3, len(row), 2):
            value, flag = row[i:i+2]
            if geo == "SE" and nace == "C10" and i in (3, 5):
                require((value, flag) == ("", "|C"), "Expected confidential Swedish food data")
                levels.append(None)
            else:
                number = float(value)
                require(flag in ("", "p") and 0 < number < math.inf,
                        f"Bad index or flag for {geo} {nace} {t}")
                levels.append(number)
        panel.setdefault((geo, nace), []).append(levels)
    require(next(rows, None) is None, "Unexpected trailing row")
    return panel


def growth(old, now):
    sales0, output0, ppi0, gdp0 = old
    sales, output, ppi, gdp = now
    return (100 * ((sales / ppi) / (sales0 / ppi0) - 1),
            100 * (gdp / gdp0 - 1), 100 * (output / output0 - 1))


def fit(y, x):
    denominator = sum(v*v for v in x)
    require(denominator > 0, "Cannot fit a slope to flat growth")
    return sum(a*b for a, b in zip(y, x)) / denominator


def evaluate(points, start=TRAIN):
    y, gdp, production = zip(*points[:TRAIN])
    mean, bg, bp = fmean(y), fit(y, gdp), fit(y, production)
    errors = []
    for t in range(start, len(points)):
        actual, g, p = points[t]
        _, prev_g, prev_p = points[t-1]
        estimates = dict(mean=mean, gdp=g, production=p, fitted_gdp=bg*g,
                         fitted_production=bp*p, lag_gdp=prev_g, lag_production=prev_p)
        errors.append({k: abs(actual - v) for k, v in estimates.items()})
    mae = {k: fmean(e[k] for e in errors) for k in errors[0]}
    return dict(mean_pct=mean, gdp_slope=bg, production_slope=bp), mae


def summarize(scores):
    mae = {key: fmean(row[key] for row in scores) for key in scores[0]}
    wins = sum(r["production"] < min(r["gdp"], r["mean"]) for r in scores)
    passes = (min(mae["gdp"], mae["mean"]) - mae["production"] >= 0.5
              and 2*wins > len(scores))
    return dict(pairs=len(scores), wins_both=wins, mae_pp=mae, passes=passes)


def check():
    require(growth([100]*4, [100]*4) == (0, 0, 0), "Zero growth")
    trial = growth([100]*4, [121, 105, 110, 103])
    require(all(math.isclose(x, y) for x, y in zip(trial, (10, 3, 5))), "Deflation or units")
    training = [(6, 3, 1), (-2, -1, -1)] * 12
    params, errors = evaluate(training + [(10, 3, 5)] * 16)
    require(params == dict(mean_pct=2, gdp_slope=2, production_slope=4), "Training fit")
    require(errors == dict(mean=8, gdp=7, production=5, fitted_gdp=4, fitted_production=10,
                           lag_gdp=7.25, lag_production=5.375), "Holdout scores or lag")
    require(evaluate(training + [(-99, 42, 42)] * 16)[0] == params, "Test leakage")
    win = dict(production=1, gdp=1.5, mean=2)
    tie = dict(production=1, gdp=2, mean=1)
    require(summarize([win])["passes"] and not summarize([win, tie])["passes"]
            and not summarize([dict(win, mean=1.49)])["passes"],
            "Require half a point and a strict paired majority")
    try:
        fit([1], [0])
    except ValueError:
        return
    raise ValueError("Accepted all-zero growth in a predictor")


def study(panel, details):
    scores, excluded, later = {}, {}, []
    for (geo, nace), rows in panel.items():
        name = geo + "/" + nace
        missing = [t for t, row in zip(TIME, rows) if None in row]
        if missing:
            excluded[name] = len(missing)
            continue
        points = [growth(a, b) for a, b in zip(rows, rows[4:])]
        params, mae = evaluate(points)
        if details:
            later.append(evaluate(points, start=TRAIN + 4)[1])
        scores[name] = dict(training=params, mae_pp=mae)
    require(excluded == {"SE/C10": 44}, "Unexpected coverage")
    summary = {"all": summarize([v["mae_pp"] for v in scores.values()])}
    for industry in NACE:
        summary[industry] = summarize([v["mae_pp"] for k, v in scores.items()
                                       if k.endswith("/" + industry)])
    pooled = summary["all"]
    require((pooled["pairs"], pooled["wins_both"], pooled["passes"]) == (23, 22, True)
            and tuple(round(pooled["mae_pp"][k], 6) for k in
                      ("mean", "gdp", "production", "lag_gdp", "lag_production"))
            == (8.132205, 8.123006, 2.414700, 9.470957, 9.727420),
            "Held-out results disagree with independent checks")
    report = dict(excluded_quarters=excluded, results=summary)
    if details:
        report["by_pair"] = scores
        report["exploratory_excluding_SE_CZ"] = summarize([
            v["mae_pp"] for k, v in scores.items() if k[:2] not in ("SE", "CZ")])
        report["exploratory_2022_24_mae_pp"] = summarize(later)["mae_pp"]
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", nargs="?", type=Path, help="four local Eurostat JSON files")
    parser.add_argument("--emit", action="store_true", help="write extracted CSV to stdout")
    parser.add_argument("--details", action="store_true", help="include each pair in JSON")
    args = parser.parse_args()
    if args.emit and not args.folder:
        parser.error("--emit requires a folder")
    check()
    data = extract(args.folder) if args.folder else SNAPSHOT.read_bytes()
    report = study(read(data), args.details)
    require(hashlib.sha256(data).hexdigest() == SHA256, "Unexpected Eurostat snapshot")
    if args.emit:
        sys.stdout.buffer.write(data)
        return
    if args.folder:
        require(data == SNAPSHOT.read_bytes(), "Eurostat extract differs from the snapshot")
    print(json.dumps(report, indent=2, allow_nan=False))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError, csv.Error) as exc:
        sys.exit(f"Invalid Eurostat input or result: {exc}")
