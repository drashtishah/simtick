"""Check same-quarter make growth against the rest of the market, offline."""
import csv
from datetime import date
from fractions import Fraction
import hashlib
import io
import json
from pathlib import Path
from statistics import mean
import sys

SNAPSHOT = Path(__file__).with_suffix(".csv")
SHA256 = "39c2bb8712542e11367d763ddb0d9600966df93779719089835d426d24da3da7"
COUNTRIES = ("UK", "IE")
QUARTERS = (1, 2, 3, 4)
MAKES = ("Toyota", "Ford", "BMW", "Hyundai")
SERIES = ("all", *MAKES)


def require(ok, message):
    if not ok:
        raise ValueError(message)


def read(raw):
    rows = csv.reader(io.StringIO(raw.decode("ascii")), strict=True)
    require(next(rows, None) == ["country", "quarter", "vintage", "source", "basis", *SERIES],
            "Wrong columns")
    expected = {(c, y, q) for c in COUNTRIES for y in (2023, 2024, 2025) for q in QUARTERS}
    source = {}
    for country, period, vintage, table, basis, *levels in rows:
        year, q = map(int, period.split("-Q"))
        key = country, year, q
        require(key in expected and key not in source, f"Invalid or duplicate {key}")
        if country == "UK":
            require((vintage, table, basis) == ("2026-09-23", "df_VEH0160_UK", "quarter"),
                    "Wrong DfT snapshot")
        else:
            number = 5 if period == "2025-Q1" else 4
            released = date.fromisoformat(vintage)
            expected_month = (year + (q == 4), 3 * q % 12 + 1)
            require(table == f"CSO-Table-{number}" and basis == "YTD"
                    and (released.year, released.month) == expected_month, "Wrong CSO release")
        require(len(levels) == len(SERIES), f"Missing or extra counts at {key}")
        source[key] = dict(zip(SERIES, map(int, levels)))
    require(source.keys() == expected, "Incomplete panel")
    panel = {}
    for (c, y, q), levels in source.items():
        before = source[c, y, q - 1] if c == "IE" and q > 1 else {}
        row = {m: levels[m] - before.get(m, 0) for m in SERIES}
        require(min(row.values()) > 0 and row["all"] > sum(row[m] for m in MAKES),
                f"Inconsistent quarterly counts in {c} {y} Q{q}")
        panel[c, y, q] = row
    return panel


def growth(old, now, make):
    """Return year-on-year changes in percent for the make and all other makes."""
    a, b = old[make], now[make]
    rest_a, rest_b = old["all"] - a, now["all"] - b
    require(min(a, b, rest_a, rest_b) > 0, "Missing make or rest of market")
    return Fraction(100 * (b - a), a), Fraction(100 * (rest_b - rest_a), rest_a)


def rates(panel, year, countries):
    return {(c, q, m): growth(panel[c, year - 1, q], panel[c, year, q], m)
            for c in countries for q in QUARTERS for m in MAKES}


def fit(training):
    xy = xx = Fraction(0)
    for y, x in training:
        xy += x * y
        xx += x * x
    require(xx > 0, "No market variation away from zero")
    return xy / xx


def passes(prior, fixed, fitted):
    return min(prior, fixed) - fitted >= 1


def study(panel, countries=COUNTRIES):
    training = rates(panel, 2024, countries)
    beta = fit(training.values())
    held = rates(panel, 2025, countries)
    cells = []
    for (c, q, m), (actual, rest) in held.items():
        prior = training[c, 4, m][0] if q == 1 else held[c, q - 1, m][0]
        estimates = dict(prior=prior, fixed=rest, fitted=rest * beta, flat=0)
        errors = {k: abs(v - actual) for k, v in estimates.items()}
        cells.append(dict(country=c, quarter=q, make=m, actual_pct=actual,
                          estimates_pct=estimates, errors_pp=errors))

    def mae(rows):
        return {k: mean(row["errors_pp"][k] for row in rows) for k in cells[0]["errors_pp"]}

    pooled = mae(cells)
    country = {c: mae([r for r in cells if r["country"] == c]) for c in countries}
    quarter = {q: mae([r for r in cells if r["quarter"] == q]) for q in QUARTERS}
    annual = {}
    for c in countries:
        counts = {m: sum(panel[c, 2025, q][m] for q in QUARTERS) for m in SERIES}
        share = Fraction(100 * sum(counts[m] for m in MAKES), counts["all"])
        annual[c] = dict(counts=counts, four_make_share_pct=share)
    return dict(training_cells=len(training), held_cells=len(cells), beta=beta,
                pooled_mae_pp=pooled, country_mae_pp=country, quarter_mae_pp=quarter,
                passes=passes(pooled["prior"], pooled["fixed"], pooled["fitted"]),
                volumes_2025=annual, cells=cells)


def check(panel):
    old = dict(all=120, A=20)
    y, x = growth(old, dict(all=134, A=24), "A")
    require((y, x, abs(y - x)) == (20, 10, 10), "Incorrect subtraction")
    require(growth(old, dict(all=140, A=40), "A") == (100, 0), "Own growth leaked")
    require(fit([(y, x), (Fraction(0), Fraction(20))]) == Fraction(2, 5), "Fit error")
    for invalid in (lambda: fit([(y, 0)]), lambda: growth(dict(all=20, A=20), old, "A")):
        try:
            invalid()
        except ValueError:
            continue
        raise ValueError("Accepted an undefined ratio")
    require(passes(2, 3, 1) and not passes(3, 2, Fraction(101, 100))
            and not passes(2, 3, Fraction(101, 100)), "Wrong hurdle")
    require(panel["IE", 2025, 4]["Toyota"] == 614, "Cumulative count used as quarter")
    report = study(panel)
    changed = panel.copy()
    key = "UK", 2025, 1
    row = panel[key]
    changed[key] = dict(row, Toyota=row["Toyota"] + 1, all=row["all"] + 1)
    alternate = study(changed)
    require(report["beta"] == alternate["beta"], "Scoring year entered fit")
    first, second = (r for r in report["cells"] if r["country"] == "UK"
                     and r["make"] == "Toyota" and r["quarter"] <= 2)
    require(first["estimates_pct"]["prior"] == Fraction(100 * (25520 - 29825), 29825)
            and second["estimates_pct"]["prior"] == first["actual_pct"], "Wrong rolling lag")
    require(first["estimates_pct"] == alternate["cells"][0]["estimates_pct"],
            "Make changed its own benchmark")
    errors = report["pooled_mae_pp"]
    observed = tuple(round(float(errors[k]), 6) for k in ("prior", "fixed", "fitted", "flat"))
    require(not report["passes"] and round(float(report["beta"]), 6) == -0.569386
            and observed == (18.308635, 10.312421, 9.697062, 9.631765), "Unexpected 2025 result")
    # Separate sensitivity for the narrower new private car definition.
    ireland = study(panel, ("IE",))
    require(not ireland["passes"] and round(float(ireland["beta"]), 5) == -0.80979
            and round(float(ireland["pooled_mae_pp"]["fitted"]), 5) == 11.84830,
            "Irish sensitivity")
    report["ireland_only"] = {k: ireland[k] for k in ("beta", "pooled_mae_pp", "passes")}
    return report


if __name__ == "__main__":
    try:
        snapshot = SNAPSHOT.read_bytes().replace(b"\r\n", b"\n")
        require(hashlib.sha256(snapshot).hexdigest() == SHA256, "Changed source snapshot")
        print(json.dumps(check(read(snapshot)), indent=2, default=float, allow_nan=False))
    except (OSError, ValueError, KeyError, csv.Error, ZeroDivisionError) as exc:
        sys.exit(f"Invalid car comparison: {exc}")
