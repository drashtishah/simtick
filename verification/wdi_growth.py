"""Check the bundled 2015–24 GDP series offline, optionally against the WDI CSV ZIP."""
import argparse
import csv
from decimal import Decimal, InvalidOperation
import io
import hashlib
import json
import math
from pathlib import Path
import re
import statistics
import sys
import zipfile

SNAPSHOT = Path(__file__).resolve().parents[1] / "scenarios/wdi-growth.json"
INDICATOR = "NY.GDP.MKTP.KD.ZG"
UNITS = "GDP growth (annual %)"
INFO = {
    "indicator": INDICATOR,
    "vintage": "2026-12-16",
    "first_year": 2015,
    "source": "https://data.worldbank.org/indicator/" + INDICATOR,
    "license": "CC BY 4.0",
}
YEARS = range(INFO["first_year"], 2025)


def require(condition, message):
    if not condition:
        raise ValueError(message)


def unique(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, f"Duplicate key {key}")
        result[key] = value
    return result


def read_csv(archive, prefix):
    matches = [f for f in archive.namelist() if f.startswith(prefix) and f.endswith(".csv")]
    require(len(matches) == 1, f"Expected one {prefix}*.csv")
    with archive.open(matches[0]) as raw:
        return list(csv.reader(io.TextIOWrapper(raw, encoding="utf-8-sig", newline=""), strict=True))


def percent(cell, code, year):
    if cell == "":
        return None
    require(re.fullmatch(r"-?[0-9]+(?:\.[0-9]+)?", cell), f"Invalid percentage for {code} {year}")
    return float(round(Decimal(cell), 6))


def from_zip(path):
    prefix = f"API_{INDICATOR}_"
    with zipfile.ZipFile(path) as archive:
        data = read_csv(archive, prefix)
        countries = read_csv(archive, "Metadata_Country_" + prefix)
        indicator = read_csv(archive, "Metadata_Indicator_" + prefix)

    require(len(indicator) == 2 and indicator[1][:2] == [INDICATOR, UNITS],
            "Unexpected indicator or units")
    require(countries and countries[0][:2] == ["Country Code", "Region"],
            "Missing country metadata header")
    regions = {}
    for row in countries[1:]:
        require(len(row) == len(countries[0]), "Malformed country metadata row")
        code, region = row[:2]
        require(code not in regions, f"Duplicate metadata for {code}")
        regions[code] = region
    # In this release INX is an all-missing group without a metadata row.
    require("INX" not in regions, "Unexpected INX metadata")
    regions["INX"] = ""

    require(data[:4] == [["Data Source", "World Development Indicators", ""], [],
                         ["Last Updated Date", INFO["vintage"], ""], []],
            "Wrong WDI source or vintage")
    header = ["Country Name", "Country Code", "Indicator Name", "Indicator Code"]
    header.extend(str(y) for y in range(1960, 2026))
    header.append("")  # WDI writes a trailing comma.
    require(data[4:5] == [header], "Unexpected header or missing, reordered or duplicate year")
    columns = {year: header.index(str(year)) for year in YEARS}
    profiles = {}
    for row in data[5:]:
        require(len(row) == len(header) and not row[-1], "Malformed GDP data row")
        name, code, units, series = row[:4]
        require((units, series) == (UNITS, INDICATOR), f"Wrong indicator or units for {code}")
        require(code not in profiles, f"Duplicate GDP row for {code}")
        require(code in regions, f"Missing metadata for {code}")
        values = [percent(row[col], code, year) for year, col in columns.items()]
        profiles[code] = {"name": name, "region": regions[code], "annual_pct": values}
    require(profiles.keys() == regions.keys(), "Missing GDP rows")
    return dict(INFO, profiles=profiles)


def check_reference(profiles):
    # Independent 50-digit Decimal calculations, rounded here. Each pair is the
    # monthly growth fraction and the standard deviation of monthly log shocks.
    expected = {
        "IND": (0.004771872769668014, 0.01250482080614665),
        "USA": (0.002053366950111633, 0.005633248740706401),
        "WLD": (0.002311954303760544, 0.006520937338689360),
    }
    for code, (growth, noise) in expected.items():
        require(code in profiles, f"Missing reference profile {code}")
        values = profiles[code]["annual_pct"]
        require(None not in values, f"Incomplete reference profile {code}")
        logs = [math.log1p(value / 100) for value in values]
        drift = math.expm1(statistics.mean(logs) / 12)
        scale = statistics.stdev(logs) / math.sqrt(12)
        require(abs(drift - growth) < 1e-15 and abs(scale - noise) < 1e-15,
                f"Monthly growth or volatility mismatch for {code}")


def check(snapshot):
    require(isinstance(snapshot, dict) and snapshot.keys() == INFO.keys() | {"profiles"}
            and all(snapshot[key] == value for key, value in INFO.items())
            and type(snapshot["first_year"]) is int, "Wrong snapshot metadata")
    profiles = snapshot["profiles"]
    require(isinstance(profiles, dict) and len(profiles) == 266, "Expected 266 profiles")
    economies = complete_economies = complete_groups = missing = 0
    for code, profile in profiles.items():
        require(re.fullmatch("[A-Z]{3}", code) and isinstance(profile, dict)
                and set(profile) == {"name", "region", "annual_pct"}, f"Invalid profile {code}")
        name, region, values = profile["name"], profile["region"], profile["annual_pct"]
        require(isinstance(name, str) and name.strip() and isinstance(region, str),
                f"Invalid name or region for {code}")
        require(isinstance(values, list) and len(values) == len(YEARS), f"Wrong years for {code}")
        for year, value in zip(YEARS, values):
            require(value is None or (type(value) in (int, float) and math.isfinite(value)
                    and value > -100 and round(value, 6) == value), f"Invalid {code} {year}")
        missing += values.count(None)
        if region:
            economies += 1
            complete_economies += None not in values
        else:
            complete_groups += None not in values
    require(profiles.get("INX") == {"name": "Not classified", "region": "",
                                    "annual_pct": [None] * len(YEARS)}, "Unexpected INX profile")
    require((economies, complete_economies, complete_groups, missing) == (217, 199, 48, 95),
            "Unexpected WDI coverage or missing values")
    check_reference(profiles)


def render(snapshot):
    lines = [f'  "{key}": {json.dumps(snapshot[key])},' for key in INFO]
    rows = [f'    "{code}": {json.dumps(row, separators=(",", ":"))}'
            for code, row in sorted(snapshot["profiles"].items())]
    return ("{\n" + "\n".join(lines) + '\n  "profiles": {\n' + ",\n".join(rows) + "\n  }\n}\n").encode()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path, nargs="?", help="local World Bank CSV ZIP")
    parser.add_argument("--emit", action="store_true", help="write candidate JSON to stdout")
    args = parser.parse_args()
    if args.emit and not args.archive:
        parser.error("--emit requires a local ZIP")
    if args.archive:
        candidate = from_zip(args.archive)
        check(candidate)
        if args.emit:
            sys.stdout.buffer.write(render(candidate))
            return
    data = SNAPSHOT.read_bytes()
    check(json.loads(data, object_pairs_hook=unique))
    require(hashlib.sha256(data).hexdigest() ==
            "89eb1ee13ad24f94b50b3c624546c273263357d63767b5735cf11be1de254724",
            "Snapshot differs from the reviewed 2026-12-16 vintage")
    if args.archive:
        require(render(candidate) == data, "ZIP does not reproduce the committed snapshot")
        print("ZIP reproduces the snapshot byte for byte.")
    print("2015–24 complete for 199/217 economies and 48 aggregates. INX is unclassified. "
          "95 missing values. IND, USA and WLD monthly references verified.")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, InvalidOperation, csv.Error, zipfile.BadZipFile) as exc:
        sys.exit(str(exc))
