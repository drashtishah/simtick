"""Compare annual sector value-added growth with GDP offline or verify against the WDI ZIP."""
import argparse
import csv
from fractions import Fraction
import hashlib
import io
from pathlib import Path
from statistics import mean
import sys
from typing import NamedTuple
import zipfile

SNAPSHOT = Path(__file__).with_suffix(".csv")
ZIP_SHA256 = "abbe23673c4e33387e8a7bd02fe31ca26fff841377fa5ce855c18094b1ec52af"
CSV_SHA256 = "7c94feeefcc4e78f66c8cdbc2791b922506d3b4c692a28d2d35bc5ba12cd242c"
GDP = "NY.GDP.MKTP.KD.ZG"
SECTORS = {
    "NV.AGR.TOTL.KD.ZG": "Agriculture",
    "NV.IND.MANF.KD.ZG": "Manufacturing",
    "NV.SRV.TOTL.KD.ZG": "Services",
}
SERIES = [GDP, *SECTORS]
TRAIN = range(2015, 2021)
TEST = range(2021, 2025)
YEARS = [str(y) for y in (*TRAIN, *TEST)]
HEADER = ["code", "name", "region", "indicator", *YEARS]


def require(condition, message):
    if not condition:
        raise ValueError(message)


def from_zip(path):
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    require(digest.hexdigest() == ZIP_SHA256, "Expected the 16 November 2026 WDI bulk ZIP")
    with zipfile.ZipFile(path) as archive:
        with archive.open("WDICountry.csv") as raw:
            countries = csv.DictReader(io.TextIOWrapper(raw, encoding="utf-8-sig", newline=""))
            regions = {r["Country Code"]: r["Region"] for r in countries}
        # INX (Not classified) has no metadata in this release.
        regions["INX"] = ""
        rows = []
        with archive.open("WDICSV.csv") as raw:
            reader = csv.reader(io.TextIOWrapper(raw, encoding="utf-8-sig", newline=""), strict=True)
            header = next(reader)
            year_cols = [header.index(y) for y in YEARS]
            for row in reader:
                name, code, _, indicator = row[:4]
                if indicator in SERIES:
                    rows.append([code, name, regions[code], indicator, *(row[i] for i in year_cols)])
    out = io.StringIO()
    writer = csv.writer(out, lineterminator="\n")
    writer.writerow(HEADER)
    writer.writerows(sorted(rows))
    return out.getvalue().encode("utf-8")


def load(data):
    reader = csv.reader(io.StringIO(data.decode("utf-8")), strict=True)
    require(next(reader, None) == HEADER, "Unexpected years or columns")
    economies = {}
    groups = set()
    for row in reader:
        require(len(row) == len(HEADER), "Incomplete row")
        code, _, region, indicator, *cells = row
        if not region:
            groups.add(code)
            continue
        series = economies.setdefault(code, {})
        require(indicator in SERIES and indicator not in series, f"Unexpected series for {code}")
        series[indicator] = [Fraction(c) if c else None for c in cells]
    require(len(groups) == 49 and "INX" in groups and len(economies) == 217,
            "Unexpected WDI population")
    require(all(set(s) == set(SERIES) for s in economies.values()), "Missing series")
    return economies


class Errors(NamedTuple):
    gdp: Fraction
    constant: Fraction
    fitted: Fraction


def evaluate(gdp, sector):
    require(len(gdp) == len(sector) == len(YEARS), "Expected ten annual rates")
    data = list(zip(gdp, sector))
    training = data[:len(TRAIN)]
    test = data[len(TRAIN):]
    denominator = sum(x*x for x, y in training)
    require(denominator != 0, "Cannot fit a slope to zero GDP growth throughout training")
    slope = sum(x*y for x, y in training) / denominator
    constant = mean(y for x, y in training)
    errors = Errors(mean(abs(x - y) for x, y in test),
                    mean(abs(constant - y) for x, y in test),
                    mean(abs(slope*x - y) for x, y in test))
    return slope, constant, errors


def summarize(pairs):
    average = Errors(*(mean(column) for column in zip(*pairs)))
    wins = sum(e.fitted < min(e.gdp, e.constant) for e in pairs)
    gains = min(average.gdp, average.constant) - average.fitted >= Fraction(1, 2)
    majority = 2 * wins > len(pairs)
    return average, wins, gains, majority


def check_controls():
    # Two repeats of (1, 3), (2, 4), (0, 2) give 22/10 and 18/6.
    x = list(map(Fraction, [1, 2, 0] * 2 + [-1, 0, 2, 5]))
    y = list(map(Fraction, [3, 4, 2] * 2 + [-2, 1, 5, 11]))
    b, constant, errors = evaluate(x, y)
    require((b, constant) == (Fraction(11, 5), 3), "Incorrect training estimates")
    require(errors == Errors(Fraction(11, 4), Fraction(17, 4), Fraction(9, 20)),
            "Incorrect held-out errors")
    replaced = [Fraction(-99)] * 4
    for a, c in ((x, y[:6] + replaced), (x[:6] + replaced, y)):
        require(evaluate(a, c)[:2] == (b, constant), "Test values changed the training estimates")
    try:
        evaluate([Fraction(0)] * 6 + x[6:], y)
    except ValueError:
        pass
    else:
        raise AssertionError("Accepted unidentified slope")
    tie = evaluate(x, x)[2]
    require(summarize([tie, errors])[1:] == (1, True, False), "Ties or half counted as wins")
    require(summarize([Errors(1, 2, Fraction(1, 2))])[2:] == (True, True),
            "Exactly half a point should qualify")
    for gdp, constant in ((1, 2), (2, 1)):
        require(summarize([Errors(gdp, constant, Fraction(3, 4))])[2:] == (False, True),
                "Must improve on both controls by half a point")


def study(economies, details):
    excluded = [code for code, s in economies.items() if any(None in rates for rates in s.values())]
    print(f"{len(excluded)} incomplete economies excluded", *sorted(excluded))
    print("Missing observations by indicator")
    for indicator in SERIES:
        print(indicator, sum(s[indicator].count(None) for s in economies.values()))
    results = {}
    excluding_guyana = []
    for indicator, name in SECTORS.items():
        results[name] = []
        if details:
            print(f"{name} — code, slope, mean growth (%), GDP / mean / fitted errors (pp)")
        for code, s in economies.items():
            if code in excluded:
                continue
            slope, constant, errors = evaluate(s[GDP], s[indicator])
            results[name].append(errors)
            if details and code != "GUY":
                excluding_guyana.append(errors)
            if details:
                print(code, *(f"{float(v):.6f}" for v in (slope, constant, *errors)))
    results["All"] = [pair for group in results.values() for pair in group]
    if details:
        e, wins, gains, majority = summarize(excluding_guyana)
        print("Exploratory excluding Guyana: GDP, mean and fitted MAE (pp), wins, hurdles",
              *(f"{float(x):.6f}" for x in e), wins, gains, majority)
    # Independent Decimal calculation from the ZIP via the training loss at −1, 0 and 1.
    overall, wins, gains, majority = summarize(results["All"])
    require((len(results["All"]), wins, gains, majority) == (519, 193, False, False)
            and tuple(round(float(e), 8) for e in overall) == (5.06111096, 6.09454624, 5.00385444),
            "Global pooled result differs from reference")
    print("Mean absolute errors in percentage points")
    print("Sector             GDP      Mean    Fitted    Wins/Pairs    Gain>=0.5    Majority")
    for name, pairs in results.items():
        errors, wins, gains, majority = summarize(pairs)
        print(f"{name:14} {float(errors.gdp):8.4f} {float(errors.constant):9.4f} "
              f"{float(errors.fitted):9.4f} {wins:7}/{len(pairs):<7} {str(gains):>10} "
              f"{str(majority):>11}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", nargs="?", type=Path, help="local WDI_CSV.zip")
    output = parser.add_mutually_exclusive_group()
    output.add_argument("--emit", action="store_true", help="print the CSV from the ZIP")
    output.add_argument("--details", action="store_true", help="show every complete pair")
    args = parser.parse_args()
    if args.emit and not args.archive:
        parser.error("--emit requires the local WDI archive")
    check_controls()
    if args.archive:
        candidate = from_zip(args.archive)
        load(candidate)
        if args.emit:
            sys.stdout.buffer.write(candidate)
            return
    data = SNAPSHOT.read_bytes()
    require(hashlib.sha256(data).hexdigest() == CSV_SHA256, "WDI snapshot has changed")
    if args.archive:
        require(candidate == data, "ZIP does not reproduce the snapshot")
        print("ZIP reproduces the snapshot byte for byte.")
    study(load(data), args.details)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, csv.Error, zipfile.BadZipFile) as exc:
        sys.exit(str(exc))
