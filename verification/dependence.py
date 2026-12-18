"""Check the international example against annual GDP and monthly FX, separately."""
import argparse
import csv
from datetime import date
from decimal import Decimal
from hashlib import sha256
import io
from itertools import combinations
import json
from math import fsum, isclose, isfinite, log, log1p, sqrt
from pathlib import Path
import sys
from zipfile import ZipFile

SNAPSHOT = Path(__file__).with_suffix(".csv")
GDP = SNAPSHOT.parents[1] / "scenarios/wdi-growth.json"
CSV_HASH = "d4697e070109e305c6cd0786a4f9c9cf2979b3a692a0e48ec974f1ca08e8306a"
GDP_HASH = "89eb1ee13ad24f94b50b3c624546c273263357d63767b5735cf11be1de254724"
ECB_HASH = "99dded810d7bd34480b8bdef89dd15d4a3df3060b277e33053b67cd921eaa553"
WDI_HASH = "bb44debf30be3006cd9850e2c5068f16e5ae37cc9ef7344606cfcb7fead0d52f"
# Global coefficients at a483bc1. FRA and GBP are hypothetical peers.
COUNTRY = {"USA": .6, "DEU": .5, "JPN": -.2, "FRA": .5}
CURRENCY = {"EUR": .3, "JPY": -.4, "GBP": .3}
REGIONAL = {("DEU", "FRA"), ("EUR", "GBP")}
HEADER = ["period", *(c + "_gdp_pct" for c in COUNTRY), "USD_per_EUR", "JPY_per_EUR", "GBP_per_EUR"]
EARLY = range(2005, 2015)
YEARS = range(2015, 2025)
STRESS = (2020, 2021)
MONTHS = ["2014-12"] + [f"{y}-{m:02d}" for y in YEARS for m in range(1, 13)]


def require(ok, message):
    if not ok:
        raise ValueError(message)


def pinned(path, digest):
    data = path.read_bytes()
    require(sha256(data).hexdigest() == digest, f"Unexpected snapshot or vintage for {path.name}")
    return data


def extract(ecb, wdi, profiles):
    """Recover the extract from the pinned ZIPs and compare overlapping WDI years."""
    with ZipFile(io.BytesIO(pinned(wdi, WDI_HASH))) as archive:
        name = "API_NY.GDP.MKTP.KD.ZG_DS2_en_csv_v2_10984.csv"
        rows = list(csv.reader(io.StringIO(archive.read(name).decode("utf-8-sig"))))
    source = {r[1]: r for r in rows[5:] if r[1] in COUNTRY}

    def rate(code, year):
        return round(Decimal(source[code][rows[4].index(str(year))]), 6)

    for code in COUNTRY:
        require([float(rate(code, y)) for y in YEARS] == profiles[code]["annual_pct"],
                f"World Bank profile differs for {code}")
    out = io.StringIO()
    writer = csv.writer(out, lineterminator="\n")
    writer.writerow(HEADER)
    for y in EARLY:
        writer.writerow([y, *(rate(c, y) for c in COUNTRY), "", "", ""])

    with ZipFile(io.BytesIO(pinned(ecb, ECB_HASH))) as archive:
        daily = csv.DictReader(io.StringIO(archive.read("eurofxref-hist.csv").decode("ascii")))
        latest = {}
        for row in daily:
            day = row["Date"]
            month = day[:7]
            if MONTHS[0] <= month <= MONTHS[-1]:
                fx = [row[c] for c in ("USD", "JPY", "GBP")]
                if all(v not in ("", "N/A") for v in fx):
                    latest[month] = max(latest.get(month, ()), (day, *fx))
    require(sorted(latest) == MONTHS, "Incomplete set of ECB months")
    for month in MONTHS:
        day, *fx = latest[month]
        writer.writerow([day, "", "", "", "", *fx])
    return out.getvalue().encode("ascii")


def usd_quotes(usd, yen, pounds):
    require(all(isfinite(q) and q > 0 for q in (usd, yen, pounds)), "Invalid ECB quote")
    return {"EUR": usd, "JPY": usd / yen, "GBP": usd / pounds}


def panels(data, profiles):
    rows = csv.reader(io.StringIO(data.decode("ascii")), strict=True)
    require(next(rows, None) == HEADER, "Unexpected data columns")
    annual = {}
    for year in EARLY:
        row = next(rows, [])
        require(len(row) == 8 and row[0] == str(year) and row[5:] == [""] * 3,
                f"Missing or misaligned GDP for {year}")
        annual[year] = {c: log1p(float(v) / 100) for c, v in zip(COUNTRY, row[1:5])}
    for i, year in enumerate(YEARS):
        annual[year] = {c: log1p(profiles[c]["annual_pct"][i] / 100) for c in COUNTRY}

    require(all(isfinite(x) for row in annual.values() for x in row.values()), "Nonfinite GDP growth")

    monthly = {}
    previous = None
    for month in MONTHS:
        row = next(rows, [])
        require(len(row) == 8 and row[0][:7] == month and row[1:5] == [""] * 4,
                f"Missing or misaligned quotes for {month}")
        day = date.fromisoformat(row[0])
        quotes = usd_quotes(*map(float, row[5:]))
        if previous is not None:
            monthly[day] = {c: log(quotes[c] / previous[c]) for c in CURRENCY}
        previous = quotes
    require(next(rows, None) is None, "Unexpected trailing row")
    return annual, monthly


def pearson(x, y):
    require(len(x) == len(y) >= 3, "Need at least three aligned observations")

    def centered(values):
        require(all(map(isfinite, values)) and min(values) != max(values),
                "Undefined correlation for nonfinite or constant series")
        avg = fsum(values) / len(values)
        return [v - avg for v in values]

    a, b = centered(x), centered(y)
    return fsum(u*v for u, v in zip(a, b)) / sqrt(fsum(u*u for u in a) * fsum(v*v for v in b))


def flag(gap, outside):
    return gap * outside > 0 and min(abs(gap), abs(outside)) >= .20


def check_dependence(data, profiles):
    annual, monthly = panels(data, profiles)
    quotes = usd_quotes(1.2, 150, .8)
    require(all(isclose(quotes[c], q) for c, q in zip(CURRENCY, [1.2, .008, 1.50])),
            "Wrong USD cross rate")
    x, y = [-1, 0, 1], [0, -1, 1]
    require(pearson(x, y) == .5 and pearson(x, [1, -2, 1]) == 0, "Wrong Pearson coefficient")
    require(flag(.20, .20) and not flag(.21, -.21) and not flag(.19, .30), "Wrong gap screen")
    missing = b"\n".join(line for line in data.splitlines() if not line.startswith(b"2015-01-"))
    nonfinite = data.replace(b"2005,3.483550,", b"2005,nan,")
    for fn, args in [(usd_quotes, (1, 0, 1)), (pearson, (x, [1]*3)), (pearson, (x, y[:2])),
                     (panels, (missing, profiles)), (panels, (nonfinite, profiles))]:
        try:
            fn(*args)
        except ValueError:
            continue
        raise AssertionError(f"{fn.__name__} accepted an invalid input")

    # Independent checks using the two ZIPs and the uncentred sums formula.
    jan = monthly[date(2015, 1, 30)]
    require(isclose(jan["JPY"], .016025192637531174) and isclose(jan["GBP"], -.0349991795979681),
            "Unexpected January cross-rate changes")
    euro = [q["EUR"] for q in monthly.values()]
    yen = [q["JPY"] for q in monthly.values()]
    r = pearson(euro, yen)
    require(isclose(r, .5037677747) and isclose(pearson(euro, [-v for v in yen]), -r),
            "Check yen quote direction")
    require(isclose(pearson([annual[t]["USA"] for t in YEARS],
                            [annual[t]["DEU"] for t in YEARS]), .8037029016), "Check GDP units")
    return annual, monthly


def report(panel, loading, monthly):
    windows = {"all": YEARS, "outside": set(YEARS) - set(STRESS),
               "first": range(2015, 2020), "second": range(2020, 2025)}
    windows.update({"stress": STRESS} if monthly else {"earlier": EARLY})
    samples = {}
    for name, years in windows.items():
        samples[name] = [row for t, row in panel.items() if (t.year if monthly else t) in years]
        require(len(samples[name]) == len(years) * (12 if monthly else 1), f"Incomplete {name}")
    print("Monthly FX" if monthly else "Annual GDP", *(f"{k}={len(v)}" for k, v in samples.items()))
    print("Pair     model", *(f"{k:>10}" for k in samples), "  flag")
    for a, b in combinations(loading, 2):
        model = loading[a] * loading[b]
        r = {k: pearson([v[a] for v in s], [v[b] for v in s]) for k, s in samples.items()}
        flagged = flag(r["all"] - model, r["outside"] - model)
        print(f"{a}-{b} {model:5.2f}", *(f"{v:10.6f}" for v in r.values()), f"{str(flagged):>6}")
        if (a, b) in REGIONAL:
            alt = model + .6**2
            gains = [abs(r[k] - model) - abs(r[k] - alt) for k in ("first", "second")]
            print(f"  Regional {alt:.2f}, error reductions", *(f"{v:.6f}" for v in gains),
                  "passes", min(gains) >= .10)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archives", nargs=2, type=Path, metavar=("ECB_ZIP", "WDI_ZIP"))
    parser.add_argument("--emit", action="store_true", help="print the CSV from both ZIPs")
    args = parser.parse_args()
    profiles = json.loads(pinned(GDP, GDP_HASH))["profiles"]
    if args.emit:
        if not args.archives:
            parser.error("--emit requires --archives")
        sys.stdout.buffer.write(extract(*args.archives, profiles))
        return
    data = pinned(SNAPSHOT, CSV_HASH)
    if args.archives:
        require(extract(*args.archives, profiles) == data, "Source extract differs")
    annual, monthly = check_dependence(data, profiles)
    report(annual, COUNTRY, False)
    report(monthly, CURRENCY, True)


if __name__ == "__main__":
    main()
