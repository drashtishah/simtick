"""Offline comparison of nominal UNIQLO Japan sales estimates. See asia-activity.md."""
import csv
from calendar import monthrange
from datetime import date
from fractions import Fraction
import hashlib
import io
import json
from pathlib import Path
from statistics import mean
from typing import NamedTuple, Optional

SHA256 = "4677e89348a3386b67097b792edf86392545d8860ce526e9e7aab65756a3b130"
MONTHS = tuple(date(y, m, monthrange(y, m)[1]) for y in (2024, 2025) for m in range(1, 13))
CONTROLS = ("sales", "customers", "fixed_basket")


class Month(NamedTuple):
    # All rates are percentage changes from the same month one year earlier.
    sales: Fraction
    customers: Fraction
    basket: Fraction
    known: date
    cpi: Optional[Fraction]
    released: Optional[date]


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def compound(customers, price):
    return customers + price + customers * price / 100


def consistent(row):
    """Can customer and basket growth reconcile with sales at one decimal?"""
    r = Fraction(1, 20)
    low = compound(row.customers - r, row.basket - r)
    high = compound(row.customers + r, row.basket + r)
    return low <= row.sales + r and high >= row.sales - r


def read(raw):
    rows = csv.reader(io.StringIO(raw.decode("ascii")), strict=True)
    require(next(rows) == ["month", "sales_index", "customer_index", "basket_index",
                           "issuer_known_by", "clothing_cpi_yoy_pct", "cpi_released",
                           "issuer_evidence", "cpi_evidence"], "Unexpected header")
    data = []
    for period, s, c, b, known, rate, released, issuer_link, cpi_link in rows:
        i = len(data)
        require(i < 24 and period == MONTHS[i].isoformat()[:7], "Missing or unexpected month")
        has_price = 11 <= i < 23
        require(issuer_link.startswith("https://") and bool(rate) == bool(released)
                == bool(cpi_link) == has_price, "Missing or unexpected evidence")
        row = Month(Fraction(s) - 100, Fraction(c) - 100, Fraction(b) - 100,
                    date.fromisoformat(known), Fraction(rate) if rate else None,
                    date.fromisoformat(released) if released else None)
        require(min(row.sales, row.customers, row.basket) > -100 and consistent(row),
                f"Unreconciled store data in {period}")
        require(row.known > MONTHS[i], "Premature issuer date")
        if has_price:
            require(row.released > MONTHS[i] and row.cpi > -100, "Invalid CPI")
        data.append(row)
    require(len(data) == 24, "Incomplete panel")
    return data


def estimates(training, prior, cutoff):
    require(len(training) == 12 and max(r.known for r in training) <= cutoff, "Late training")
    require(prior.known <= cutoff and prior.released <= cutoff, "Late monthly input")
    return dict(sales=prior.sales, customers=prior.customers,
                fixed_basket=compound(prior.customers, mean(r.basket for r in training)),
                clothing_cpi=compound(prior.customers, prior.cpi),
                fixed_sales=mean(r.sales for r in training))


def mae(errors):
    return {key: mean(row[key] for row in errors) for key in errors[0]}


def passes(scores):
    return all(scores[k] - scores["clothing_cpi"] >= Fraction(1, 2) for k in CONTROLS)


def study(data):
    require(len(data) == 24, "Incomplete panel")
    details, errors = [], []
    for i in range(12, 24):
        cutoff = MONTHS[i]
        prior, target = data[i - 1], data[i]
        predicted = estimates(data[:12], prior, cutoff)
        require(cutoff < target.known, "Recorded target date must follow cutoff")
        errors.append({k: abs(v - target.sales) for k, v in predicted.items()})
        details.append(dict(cutoff=str(cutoff), prior_known_by=str(prior.known),
                            cpi_release=str(prior.released), target_known_by=str(target.known),
                            predicted_pct=predicted, actual_pct=target.sales, error_pp=errors[-1]))
    total = mae(errors)
    dropped = {str(i+1): mae(errors[:i] + errors[i+1:]) for i in range(12)}
    return dict(months=details, mae_pp=total, passes=passes(total),
                first_half_pp=mae(errors[:6]), second_half_pp=mae(errors[6:]),
                omitted_month_mae_pp=dropped)


def check(data):
    require(compound(Fraction(10), Fraction(5)) == Fraction("15.5")
            and compound(Fraction(-10), Fraction(0)) == -10, "Growth factors")
    border = dict(sales=1, customers=1, fixed_basket=1, clothing_cpi=Fraction(1, 2))
    require(passes(border), "Boundary")
    for control in ("sales", "customers", "fixed_basket"):
        require(not passes({**border, control: Fraction("0.99")}), "Dropped " + control)
    require(not consistent(data[11]._replace(sales=Fraction("11.5"))), "December prose accepted")
    for i, fields in [(0, dict(known=date(2025, 2, 1))), (11, dict(released=date(2025, 2, 1))),
                      (12, dict(known=date(2025, 1, 31))), (12, dict(known=date(2025, 3, 1)))]:
        late = data.copy()
        late[i] = late[i]._replace(**fields)
        try:
            study(late)
        except ValueError:
            continue
        raise ValueError(f"Missed date error in {MONTHS[i]}")
    result = study(data)
    first = result["months"][0]
    require(first["predicted_pct"]["clothing_cpi"] == Fraction("14.219")
            and first["error_pp"]["clothing_cpi"] == Fraction("5.619"), "January lag")
    # The brief stale display passed the product check. Preserve the dates and CPI.
    stale = data.copy()
    stale[14] = data[14]._replace(sales=data[2].sales, customers=data[2].customers,
                                  basket=data[2].basket)
    alternative = study(stale)
    require(alternative["months"][2]["predicted_pct"] == result["months"][2]["predicted_pct"],
            "March target leaked into estimates")
    result["stale_march_mae_pp"] = alternative["mae_pp"]
    require(not result["passes"] and tuple(round(float(v), 5) for v in result["mae_pp"].values())
            == (9.65833, 9.275, 11.43183, 10.05954, 6.81389), "Unexpected 2025 comparison")
    for group in [result["first_half_pp"], result["second_half_pp"],
                  *result["omitted_month_mae_pp"].values()]:
        require(group["clothing_cpi"] > group["customers"], "Sensitivity reversed")
    require(result["omitted_month_mae_pp"]["10"]["clothing_cpi"] == Fraction("8.612")
            and round(float(result["stale_march_mae_pp"]["clothing_cpi"]), 4) == 10.2181,
            "Unexpected sensitivity")
    return result


if __name__ == "__main__":
    snapshot = Path(__file__).with_suffix(".csv").read_bytes().replace(b"\r\n", b"\n")
    require(hashlib.sha256(snapshot).hexdigest() == SHA256, "Changed data snapshot")
    print(json.dumps(check(read(snapshot)), default=float, indent=2))
