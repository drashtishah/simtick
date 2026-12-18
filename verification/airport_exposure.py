"""Offline Mexican passenger check. Use Decimal levels and logs independently of Rust."""
import argparse
import csv
from decimal import Decimal as D, localcontext
import hashlib
import io
import json
from pathlib import Path
import subprocess

SHA256 = "614d7c909f3f366e26c76bddd76ee62733176becc3305b75f7bf1be8446903ff"
FIRMS = ("OMA", "ASUR")
CONTROLS = ("unit", "previous", "train_mean")
QUARTERS = [f"{year}-Q{q}" for year in (2023, 2024, 2025) for q in range(1, 5)]


def require(ok, why):
    if not ok:
        raise ValueError(why)


def growth(a, b):
    require(int(a) > 0 and int(b) > 0, "Nonpositive passenger count")
    return 100 * (D(b) / D(a) - 1)


def load():
    raw = Path(__file__).with_suffix(".csv").read_bytes().replace(b"\r\n", b"\n")
    require(hashlib.sha256(raw).hexdigest() == SHA256, "Changed source snapshot")
    rows = list(csv.DictReader(io.StringIO(raw.decode("ascii"))))
    require([r["quarter"] for r in rows] == QUARTERS, "Calendar mismatch")
    data = []
    for i, r in enumerate(rows):
        oma = growth(r["oma_prior"], r["oma_current"])
        printed = D(r["oma_reported_pct"])
        require(round(oma, 1) == printed, "Different reported OMA change")
        if i >= 4:
            for firm in ("oma", "asur"):
                require(r[firm+"_prior"] == rows[i-4][firm+"_current"], "Restated base count")
        require(bool(r["gdp_may_2026_pct"]) == (i >= 8), "Wrong revision period")
        data.append(dict(first=D(r["gdp_first_pct"]),
                         revised=D(r["gdp_may_2026_pct"] or r["gdp_first_pct"]),
                         ASUR=growth(r["asur_prior"], r["asur_current"]), OMA=oma, printed=printed))
    return data


def request(rows, firm, vintage):
    obs = [dict(quarter=q, driver_yoy_pct=r[vintage], activity_yoy_pct=r[firm])
           for q, r in zip(QUARTERS, rows)]
    return dict(series=firm + " Mexico", activity="Terminal passengers",
                driver="Mexico real GDP, " + vintage + " test quarters",
                train_through="2024-Q4", observations=obs)


def average(values):
    return sum(values) / len(values)


def slope(pairs):
    x, y = zip(*pairs)
    energy = sum(v*v for v in x)
    require(energy > D("1e-12"), "Singular fit")
    return sum(a*b for a, b in zip(x, y)) / energy


def score(rows, firm, vintage):
    x = [(1 + row[vintage] / 100).ln() for row in rows]
    y = [row[firm] for row in rows]
    train = list(zip(x[:8], [(1 + rate / 100).ln() for rate in y[:8]]))
    beta = slope(train)
    deleted = [slope(train[:j] + train[j+1:]) for j in range(8)]
    tests = []
    for j in range(8, 12):
        predictions = dict(fitted=100 * ((beta * x[j]).exp() - 1),
                           unit=rows[j][vintage], previous=y[j-1], train_mean=average(y[:8]))
        errors = {k: abs(v - y[j]) for k, v in predictions.items()}
        tests.append(dict(quarter=QUARTERS[j], prediction_pct=predictions,
                          activity_yoy_pct=y[j], driver_yoy_pct=rows[j][vintage],
                          absolute_error_pp=errors))
    by_method = {k: [e["absolute_error_pp"][k] for e in tests] for k in predictions}
    return dict(log_elasticity=beta, train_mean_pct=average(y[:8]), tests=tests,
                stability=dict(leave_one_out_min=min(deleted), leave_one_out_max=max(deleted),
                               sign_flip=min(deleted) < 0 < max(deleted)),
                mae_pp={k: average(v) for k, v in by_method.items()},
                worst_error_pp={k: max(v) for k, v in by_method.items()})


def verdict(firms):
    require(set(firms) == set(FIRMS), "Incomplete comparison")
    pooled = {k: average([f[k] for f in firms.values()]) for k in ("fitted", *CONTROLS)}
    passes = all(pooled[k] - pooled["fitted"] >= D("0.5") and
                 all(f[k] - f["fitted"] > D("1e-9") for f in firms.values()) for k in CONTROLS)
    return dict(pooled_mae_pp=pooled, passes=passes)


def compare(expected, actual, path):
    if isinstance(expected, dict):
        for k, v in expected.items():
            compare(v, actual[k], path + "." + k)
    elif isinstance(expected, list):
        require(len(expected) == len(actual), path)
        for i, v in enumerate(expected):
            compare(v, actual[i], path + "." + str(i))
    elif isinstance(expected, D):
        require(abs(expected - D(str(actual))) <= D("1e-9"), path)
    else:
        require(expected == actual, path)


def check(data, binary=None):
    require(growth("100", "121") == 21 and growth("100", "81") == -19, "Count change")
    border = dict(fitted=D(1), unit=D("1.5"), previous=D("1.5"), train_mean=D("1.5"))
    require(verdict(dict.fromkeys(FIRMS, border))["passes"], "Boundary")
    for control in CONTROLS:
        for a, b in [("1.49", "1.50"), ("1", "3")]:
            pair = {f: {**border, control: D(v)} for f, v in zip(FIRMS, (a, b))}
            require(not verdict(pair)["passes"], "Dropped control or firm hurdle")
    output = {}
    for vintage in ("first", "revised"):
        firms = {}
        for firm in FIRMS:
            report = score(data, firm, vintage)
            if binary:
                payload = json.dumps(request(data, firm, vintage), default=float)
                result = subprocess.check_output([binary, "exposure", "-"], input=payload, text=True)
                compare(report, json.loads(result), firm + "." + vintage)
            firms[firm] = report
        output[vintage] = dict(firms=firms, **verdict({k: v["mae_pp"] for k, v in firms.items()}))
    expected = (D("4.879005"), D("5.213190"), D("2.514326"), D("3.186400"))
    require(tuple(round(v, 6) for v in output["first"]["pooled_mae_pp"].values()) == expected
            and round(output["revised"]["pooled_mae_pp"]["fitted"], 6) == D("4.886127")
            and all(not v["passes"] for v in output.values()), "Airport benchmark changed")
    rounded = [dict(r, OMA=r["printed"]) for r in data]
    output["printed_oma"] = verdict({k: score(rounded, k, "first")["mae_pp"] for k in FIRMS})
    require(not output["printed_oma"]["passes"]
            and round(output["printed_oma"]["pooled_mae_pp"]["fitted"], 6) == D("4.880638"),
            "Unexpected rounding sensitivity")
    altered = [dict(r) for r in data]
    altered[8]["OMA"] = D(90)
    alternative = score(altered, "OMA", "first")
    original = output["first"]["firms"]["OMA"]
    require(alternative["log_elasticity"] == original["log_elasticity"] and
            alternative["tests"][1]["prediction_pct"]["previous"] == 90,
            "Wrong split or rolling control")
    return output


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--input", choices=FIRMS, help="emit the first-release CLI input")
    mode.add_argument("--binary", help="also compare every Rust result with the Decimal study")
    args = parser.parse_args()
    with localcontext() as context:
        context.prec = 40
        data = load()
        report = request(data, args.input, "first") if args.input else check(data, args.binary)
        print(json.dumps(report, indent=2, default=float, allow_nan=False))
