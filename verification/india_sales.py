"""Retrospective quarterly Indian sector sensitivity comparison. No trading signals."""
import csv
import json
import math
import statistics
from datetime import date
from pathlib import Path
from fractions import Fraction

VINTAGE = date(2025, 8, 29)
TRAIN = ("2023Q1", "2023Q2", "2023Q3", "2023Q4")
TEST = ("2024Q2", "2024Q3", "2024Q4", "2025Q1")


def inputs(rows, sales, output):
    result = {}
    for i, r in enumerate(rows):
        if r["quarter"] != f"{2022+i//4}Q{i%4+1}" or int(r[output]) <= 0:
            raise ValueError("Missing or invalid output quarter")
        if not r[sales + "_sales_yoy"]:
            continue
        available = date.fromisoformat(r[sales + "_release"])
        if not r[sales + "_pr"] or available > VINTAGE:
            raise ValueError("Missing source or observation after vintage")
        t = i
        if t < 4:
            raise ValueError("No year-earlier level")
        growth = 100 * (Fraction(int(rows[t][output]), int(rows[t-4][output])) - 1)
        result[r["quarter"]] = growth, Fraction(r[sales + "_sales_yoy"])
    if tuple(result) != TRAIN + TEST:
        raise ValueError("Unexpected observation set")
    return result


def fit(points):
    # Zero intercept preserves the null of no output change and no sales change.
    denominator = sum(x*x for x, y in points)
    if not denominator:
        raise ValueError("Unidentified response to flat output")
    return sum(x*y for x, y in points) / denominator


def evaluate(samples):
    training = [samples[q] for q in TRAIN]
    slope = fit(training)
    constant = statistics.mean(y for x, y in training)
    predictions = {}
    for q in TEST:
        x, y = samples[q]
        predictions[q] = dict(observed=y, one_for_one=x, fitted=x*slope, mean=constant)
    scores = {}
    for method in ("one_for_one", "fitted", "mean"):
        errors = [r[method] - r["observed"] for r in predictions.values()]
        scores[method] = dict(mae_pp=statistics.mean(map(abs, errors)),
                              rmse_pp=math.sqrt(statistics.mean(e*e for e in errors)))
    return dict(sensitivity=slope, predictions_pct=predictions, scores=scores)


def study():
    with Path(__file__).with_name("india_sales.csv").open(newline="") as f:
        rows = list(csv.DictReader(f))
    result = {}
    for sales, output in (("manufacturing", "manufacturing_gva"),
                          ("non_it", "trade_services_gva")):
        sample = inputs(rows, sales, output)
        report = evaluate(sample)
        changed = dict(sample)
        for q in TEST:
            changed[q] = changed[q][0], Fraction(-99)
        assert evaluate(changed)["sensitivity"] == report["sensitivity"]
        # A separate one-quarter lag check. The same fixed slope is used without refitting.
        errors = []
        for q in TEST:
            i = next(i for i,r in enumerate(rows) if r["quarter"] == q)
            lagged = 100 * (Fraction(int(rows[i-1][output]), int(rows[i-5][output])) - 1)
            errors.append(abs(lagged * report["sensitivity"] - sample[q][1]))
        report["lagged_input_mae_pp"] = statistics.mean(errors)
        report["leave_one_out_mae_pp"] = {
            q: {method: statistics.mean(abs(r[method] - r["observed"])
                                         for key, r in report["predictions_pct"].items() if key != q)
                for method in ("one_for_one", "fitted", "mean")} for q in TEST}
        result[sales] = report
    return result


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run without -O for numerical checks")
    assert fit([(1, 2), (-2, -4)]) == 2
    # Earlier fictional quarters in the three-route comparison, in percent.
    assert fit([(Fraction(-2), Fraction(-1)), (Fraction(2), Fraction(1))]) == Fraction(1, 2)
    try:
        fit([(0, 1)])
    except ValueError:
        pass
    else:
        raise AssertionError("Flat output cannot identify a slope")
    print(json.dumps(study(), default=float, indent=2))
