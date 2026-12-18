"""Reconcile three 2025 sales releases offline. Use exact fractions until display."""
import csv
from datetime import date
from fractions import Fraction as F
import hashlib
import io
import json
from math import prod
from pathlib import Path
from statistics import mean

SNAPSHOT = Path(__file__).with_suffix(".csv")
SHA256 = "09e7ef042e98567b4e16ea928fb2a8c7383af05593c64e330be85fbf24a921ef"
LATER = {"Nestlé": "restatement", "Danone": "filing", "Unilever": "annual"}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def read():
    data = SNAPSHOT.read_bytes().replace(b"\r\n", b"\n")
    require(hashlib.sha256(data).hexdigest() == SHA256, "Changed release snapshot")
    rows = {}
    for row in csv.DictReader(io.StringIO(data.decode("utf-8")), strict=True):
        firm, doc = row.pop("group"), row.pop("document")
        require(firm in LATER and doc in ("release", LATER[firm]) and (firm, doc) not in rows,
                "Unexpected or duplicate document")
        require(row.pop("unit") == ("CHF" if firm == "Nestlé" else "EUR"), "Wrong units")
        stamp = date.fromisoformat(row.pop("date"))
        rows[firm, doc] = stamp, {k: F(v) for k, v in row.items() if v}
    require(len(rows) == 2 * len(LATER), "Incomplete panel")
    return rows


def compound(*rates):
    return 100 * (prod(1 + F(rate, 100) for rate in rates) - 1)


def bridge(firm, r):
    # Use the printed price and volume components. The two Unilever figures
    # reproduce its displayed underlying subtotal at release precision.
    operations = r["price"] + r["volume_mix"]
    if firm == "Unilever":
        require(operations == r["organic"], "Unilever subtotal mismatch")
        control = compound(operations, r["acquisitions"], r["disposals"])
        full = compound(control, r["currency_line"])
    else:
        extra = r["hyperinflation"] if firm == "Danone" else 0
        control = operations + r["net_scope"] + extra
        full = control + r["currency_line"]
    return operations, control, full


def compare(first, later):
    return dict(missing=sorted(first.keys() - later.keys()),
                changed={k: [first[k], later[k]] for k in first if k in later and first[k] != later[k]},
                compared=len(first.keys() & later.keys()))


def meets_limits(control_errors, full_errors):
    return max(full_errors) <= F("0.30") and mean(control_errors) - mean(full_errors) >= F("0.50")


def study(rows):
    details, control_errors, full_errors, unavailable = {}, [], [], []
    for firm, later in LATER.items():
        released, r = rows[firm, "release"]
        dated, repeat = rows[firm, later]
        require(released < dated <= date(2026, 12, 18), "Invalid comparison date")
        target = r["reported"]
        require(round(100 * (r["sales_2025_m"] / r["sales_2024_m"] - 1), 1) == target,
                "Sales levels disagree with reported change")
        operations, control, full = bridge(firm, r)
        control_errors.append(abs(control - target))
        full_errors.append(abs(full - target))
        detail = dict(release=str(released), later=str(dated), comparison=compare(r, repeat),
                      price_and_mix_pct=operations, published_organic_pct=r["organic"],
                      without_currency_line_pct=control, with_currency_line_pct=full,
                      reported_pct=target, gap_pp=full - target)
        if firm == "Nestlé":
            detail["with_printed_organic_pct"] = full + r["organic"] - operations
        if "fx_only" not in r:
            unavailable.append(firm)
        else:
            # Exploratory. The two rounded subcomponents replace their parent.
            keep_price = compound(control, r["extreme_price_in_currency"])
            detail["without_fx_only_pct"] = keep_price
            detail["with_fx_split_pct"] = compound(keep_price, r["fx_only"])
            detail["sequential_price_volume_pct"] = compound(
                r["price"], r["volume_mix"], r["acquisitions"], r["disposals"], r["currency_line"])
        details[firm] = detail
    return dict(groups=details, no_separate_fx=unavailable,
                fx_only_verdict="withheld" if unavailable else "requires separate scoring",
                without_currency_line_mae_pp=mean(control_errors),
                with_currency_line_mae_pp=mean(full_errors),
                whole_lines_within_limits=meets_limits(control_errors, full_errors))


def check():
    toy = dict(price=F(10), volume_mix=F(0), organic=F(10), acquisitions=0, disposals=0,
               net_scope=0, currency_line=F(-10))
    require(bridge("Unilever", toy) == (10, 10, -1) and bridge("Nestlé", toy) == (10, 10, 0),
            "Confused rates and contributions")
    require(bridge("Unilever", dict(toy, currency_line=0)) == (10, 10, 10), "Zero currency")
    require(meets_limits([F(".8")], [F(".3")]) and not meets_limits([1], [F(".301")])
            and not meets_limits([1, 1, 1], [F(".31"), 0, 0])
            and not meets_limits([F(".799")], [F(".3")]), "Wrong limits")
    rows = read()
    report = study(rows)
    require(report["no_separate_fx"] == ["Nestlé", "Danone"]
            and report["fx_only_verdict"] == "withheld", "Missing FX treated as observed")
    require(report["without_currency_line_mae_pp"] == F("5.582274")
            and report["with_currency_line_mae_pp"] == F("0.014259502") / 3,
            "Unexpected reconstruction")
    require(all(not d["comparison"]["changed"] for d in report["groups"].values()),
            "Changed disclosure at published precision")
    groups = report["groups"]
    require(sum(g["comparison"]["compared"] for g in groups.values()) == 24
            and groups["Nestlé"]["comparison"]["missing"] ==
            ["currency_line", "net_scope", "reported", "sales_2024_m"], "Comparison coverage")
    require(groups["Unilever"]["without_fx_only_pct"] == F("2.75805611")
            and groups["Unilever"]["with_fx_split_pct"] == F("-3.71570142493"),
            "Extreme pricing lost or double counted")
    stamp, later = rows["Danone", "filing"]
    rows["Danone", "filing"] = stamp, dict(later, price=F(2))
    changed = study(rows)
    require(changed["groups"]["Danone"]["comparison"]["changed"] == {"price": [F("1.8"), 2]}
            and changed["with_currency_line_mae_pp"] == report["with_currency_line_mae_pp"],
            "Missed revision or rescored with later data")
    return report


if __name__ == "__main__":
    print(json.dumps(check(), indent=2, ensure_ascii=False, default=float, allow_nan=False))
