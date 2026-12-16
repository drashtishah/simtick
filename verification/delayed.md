# Which price buys a delayed position?

In the [lag example](../src/cli/examples.rs), observe annual earnings divided by annual sales in June, buy the resulting allocation at July’s close and earn its first price return in August. These month names stand for months 6, 7 and 8 of the fictional year.

Run the [Python check](delayed.py) from the repository root with Python 3.8 or later.

```sh
cargo build --locked
python3 verification/delayed.py -v
```

## Follow Kiln with all shocks set to zero

Both accounts start with NAV 1. In June the four margins are 20%, 10%, 15% and 10%. Kiln’s target is 20/55, or 4/11. The $50 per tonne charge begins in July and costs Kiln $40,000 per year after pass-through. Kiln falls from $27.83264204 to $25.12603067 per share. Both accounts already owned Kiln and absorb the same July price loss.

| July close | Immediate | One month late |
| --- | ---: | ---: |
| Kiln score used | 19.625088% | 20% |
| Kiln weight before trading | 36.167349% | 36.167349% |
| Kiln target | 36.167349% | 36.363636% |
| Kiln trade, percentage points | 0 | +0.196287 |
| One-way turnover across all stocks | 0 | 0.294430% |
| Fee in starting NAV units | 0 | 0.000003099174 |

With no shocks, all companies’ sales grow at the same rate. While earnings stay above the floor, price changes then move these margin weights exactly to the next immediate target. The delayed account buys Kiln to restore its older weight. Its fee is pre-trade NAV 1.05259976 × turnover 0.00294430 × 10/10,000. With $1 initially invested it holds about 0.01523370 Kiln shares after fees.

Kiln ends August at $23.07754822. Its contribution is 4/11 × (23.07754822/25.12603067 − 1), about −2.964665 percentage points of the delayed account’s return. The whole account earns −8.109474% that month after the August reset fee. Twelve-month returns are 9.044132% immediate and 9.042998% delayed.

A false date can hide a wrong trade. In a temporary run, replacing the delayed July record with the immediate record while retaining `signal_month = 6` failed at `variant[7].targets.kiln`. The recorded target was 0.36167349 against an expected 0.36363636.

## Scope

The two-month delay case skips the scheduled reset in month one. Month two uses the opening observation. A deliberately broken build that treated every positive delay as one month passed the three original cases and failed this fourth case at month one.

The checker computes the zero-noise market from input companies and phases. For the three noisy seeds (7, 19 and 42), it accepts the saved market decimals as exact inputs. It tests monthly fills and a two-month schedule where July is a hold and July’s observation fills in August. Each decision uses positive margins for every stock without a cap. The [share model](oracle.py) values fractional holdings at current prices and counts purchases to determine turnover. A separate calculation checks the CLI’s July and August return contributions using the gain on shares held entering each month.

The comparison allows 1e−12 relative or 1e−14 absolute error for floating-point rounding. It covers 260 account records including opening endowments, year-end metrics and 40 inspected account closes. It does not verify random draws or estimate a realistic reporting delay. [MSCI, section VI, page 34](https://www.msci.com/downloads/web/msci-com/research-and-insights/blog-post/factors-in-focus-impact-of-inflation-on-style-factors/Index_Performance_in_Changing_Economic_Environment.pdf#page=34) discusses delayed and revised economic indicators. Moving the entire company signal back one month is [Simtick’s sensitivity test](../docs/research/portfolio-methods.md#construction-and-timing).
