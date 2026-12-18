"""Reproduce the US wireless sales comparison offline, using exact ratios."""
import csv
from datetime import date
from fractions import Fraction
import hashlib
import io
import json
from pathlib import Path
from statistics import mean
import sys
from typing import NamedTuple

SNAPSHOT = Path(__file__).with_suffix(".csv")
SHA256 = "4cbbc604f7adf45187b53f38a7db051ce30ae72ed9e2187a8ed408928011b69d"
FIRMS = ("ATT", "VZ")
VINTAGES = ("advance", "third")
CUTOFFS = {2: date(2025, 6, 30), 3: date(2025, 9, 30)}


class Release(NamedTuple):
    released: date
    level: Fraction
    earlier: Fraction
    yoy: Fraction


def require(ok, message):
    if not ok:
        raise ValueError(message)


def read(data):
    rows = csv.reader(io.StringIO(data.decode("ascii")), strict=True)
    require(next(rows, None) == ["series", "period", "released", "level", "year_earlier",
                                  "published_yoy_pct"], "Wrong header")
    expected = {("CPI", f"2025-{m:02}") for m in range(1, 10)}
    expected.update((firm, f"2025-Q{q}") for firm in FIRMS for q in (1, 2, 3))
    expected.update((v, f"2025-Q{q-1}") for v in VINTAGES for q in CUTOFFS)
    data = {}
    for series, period, released, now, old, pct in rows:
        key = series, period
        require(key in expected and key not in data, f"Unexpected or duplicate {key}")
        row = Release(date.fromisoformat(released), Fraction(now), Fraction(old), Fraction(pct))
        require(row.level > 0 and row.earlier > 0, f"Invalid level for {key}")
        require(round(100 * (row.level / row.earlier - 1), 1) == row.yoy,
                f"Reported change disagrees with levels for {key}")
        data[key] = row
    require(data.keys() == expected, "Incomplete sample")
    return data


def sales(data, firm, quarter):
    row = data[firm, f"2025-Q{quarter}"]
    prices = [data["CPI", f"2025-{m:02}"] for m in range(3 * quarter - 2, 3 * quarter + 1)]
    return row, prices


def real_growth(row, prices):
    # The factor of three cancels in the ratio of quarterly averages.
    return 100 * (row.level * sum(p.earlier for p in prices)
                  / (row.earlier * sum(p.level for p in prices)) - 1)


def estimates(data, firm, q):
    cutoff = CUTOFFS[q]
    row, prices = sales(data, firm, q - 1)
    first, third = (data[v, f"2025-Q{q-1}"] for v in VINTAGES)
    require(first.released < third.released <= cutoff, "GDP unavailable or out of order")
    require(max(r.released for r in [row, *prices]) <= cutoff, "Prior sales or CPI unavailable")
    return dict(prior=real_growth(row, prices), advance=first.yoy, third=third.yoy)


def passes(pooled, firms):
    return all(pooled["prior"] - pooled[v] >= Fraction(1, 2)
               and all(f[v] < f["prior"] for f in firms.values()) for v in VINTAGES)


def study(data):
    details, firms = [], {}
    for firm in FIRMS:
        errors = []
        for q, cutoff in CUTOFFS.items():
            predictions = estimates(data, firm, q)
            row, prices = sales(data, firm, q)
            require(cutoff < min(row.released, prices[-1].released), "Target already released")
            available = max(r.released for r in [row, *prices])
            actual = real_growth(row, prices)
            errors.append({k: abs(actual - v) for k, v in predictions.items()})
            details.append(dict(firm=firm, cutoff=str(cutoff), score_on=str(available),
                                estimates_pct=predictions, actual_pct=actual, errors_pp=errors[-1]))
        firms[firm] = {k: mean(e[k] for e in errors) for k in errors[0]}
    pooled = {k: mean(f[k] for f in firms.values()) for k in firms[FIRMS[0]]}
    return dict(pairs=details, firm_mae_pp=firms, pooled_mae_pp=pooled, passes=passes(pooled, firms))


def release_bounds(data, firm, q):
    """Enclose real growth using only CPI changes printed in the 2025 releases."""
    row, prices = sales(data, firm, q)
    # Table 2 monthly changes within each quarter, in tenths of a percentage point.
    changes = {1: (-1, -1), 2: (-2, -4), 3: (-11, 0)}[q]
    for old, new, value in zip(prices, prices[1:], changes):
        require(round(1000 * (new.level / old.level - 1)) == value, "Monthly CPI mismatch")

    def endpoint(direction):
        # Normalize the first current month to one. Enclose the two sums
        # separately so they need not attain the extreme at the same time.
        delta = Fraction(direction, 2000)
        a, b = (1 + Fraction(x, 1000) for x in changes)
        now = 1 + (a - delta) + (a - delta) * (b - delta)
        weights = (1, a + delta, (a + delta) * (b + delta))
        old = sum(w / (1 + p.yoy / 100 - delta) for w, p in zip(weights, prices))
        return 100 * (row.level * old / (row.earlier * now) - 1)

    return endpoint(-1), endpoint(1)


def rounding_check(data):
    margins = []
    for firm in FIRMS:
        for q in CUTOFFS:
            lo, hi = release_bounds(data, firm, q)
            prev_lo, prev_hi = release_bounds(data, firm, q - 1)
            max_control_error = max(hi - prev_lo, prev_hi - lo)
            for v in VINTAGES:
                # Every GDP estimate is below even the lowest target here.
                min_gdp_error = lo - data[v, f"2025-Q{q-1}"].yoy
                margins.append(min_gdp_error - max_control_error)
    require(min(margins) > Fraction(4, 100), "Ranking uncertain at CPI release precision")
    return min(margins)


def check(data):
    row = Release(date(2025, 4, 1), Fraction(121), Fraction(100), Fraction(21))
    prices = [row._replace(level=Fraction(n)) for n in (100, 110, 120)]
    require(real_growth(row, prices) == 10 and real_growth(row, [row] * 3) == 0, "Deflation")
    half = dict(prior=1, advance=Fraction(1, 2), third=0)
    require(passes(half, dict(ATT=half, VZ=half))
            and not passes(dict(half, third=Fraction(51, 100)), dict(ATT=half, VZ=half))
            and not passes(half, dict(ATT=half, VZ=dict(half, advance=1))), "Wrong hurdle")
    for key in (("third", "2025-Q1"), ("ATT", "2025-Q1"), ("CPI", "2025-03")):
        late = data.copy()
        late[key] = data[key]._replace(released=date(2025, 7, 1))
        try:
            study(late)
        except ValueError:
            continue
        raise ValueError(f"Accepted a late input for {key}")
    changed = data.copy()
    for key in (("ATT", "2025-Q2"), ("CPI", "2025-06")):
        changed[key] = data[key]._replace(level=Fraction(1))
    require(estimates(changed, "ATT", 2) == estimates(data, "ATT", 2), "Target leakage")
    report = study(data)
    errors = report["pooled_mae_pp"]
    require(not report["passes"] and tuple(round(float(errors[k]), 6)
            for k in ("prior", "advance", "third")) == (0.455604, 1.758950, 1.708950),
            "Unexpected four-pair result")
    report["min_advantage_bound_pp"] = rounding_check(data)
    return report


if __name__ == "__main__":
    try:
        snapshot = SNAPSHOT.read_bytes().replace(b"\r\n", b"\n")
        require(hashlib.sha256(snapshot).hexdigest() == SHA256, "Changed source snapshot")
        print(json.dumps(check(read(snapshot)), indent=2, default=float, allow_nan=False))
    except (OSError, ValueError, KeyError, csv.Error, ZeroDivisionError) as exc:
        sys.exit(f"Invalid sales comparison: {exc}")
