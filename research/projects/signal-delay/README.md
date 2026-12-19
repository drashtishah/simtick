# When does last month’s profit margin become too old?

A [researcher on Quantitative Finance](https://quant.stackexchange.com/questions/81620/when-is-cashflow-data-available-exactly) asks whether income and operating cash flow were visible at the earnings release or only in a later filing. Would a one-month delay leave a five-stock industrial portfolio exposed to a second carbon price increase?

## Run the test

From the repository root, choose a new output directory. Replace RUN_ID with the returned ID.

```sh
python3 research/library.py run signal-delay --out .simtick/desk-lag
./target/release/simtick --project .simtick/desk-lag/signal-delay/project inspect --run RUN_ID --seed 61001 --month 7
./target/release/simtick --project .simtick/desk-lag/signal-delay/project inspect --run RUN_ID --seed 61001 --month 8
```

[The plan](plan.json) ranks 12 fictional companies each month by annual earnings divided by sales. It weights the five highest positive margins proportionally, caps each at 22.5% and charges 15 basis points (bp) per unit of one-way turnover. Only `signal_lag_months` changes from 0 to 1. Both start with month 0 data and trade at each close. The carbon price rises from $0 to $40 per tonne in month 7 and to $75 in month 8.

**Prediction** — Over 18 months, mean net return with delayed data minus immediate data will be at most −50 bp across seeds 61001–61012. In Simtick 0.10.0 the difference was **−14.084 percentage points** (sample SD 1.667, Monte Carlo SE 0.481 points). All 12 differences were negative. These draws vary sales shocks while repeating the same charge schedule.

## Trace the loss

Hold Rift Cement’s sales at $1 billion for a hand check. At $40 a tonne its annual bill after passing on 25% is 1.6 million × $40 × 0.75 = $48 million. Earnings fall from $170 million to $122 million. Its margin falls from 17% to 12.2%.

On seed 61001, the month 7 margin for `rift-cement` is 12.183%. Both portfolios take that month’s price fall before trading. The control sells Rift. The delayed rule reads month 6 and restores a 21.277% weight. In month 8, 21.277% × −36.382% contributes **−7.741 percentage points** to its return before fees.

**Challenge for the analyst** — Keep the seeds. In copies of the plan, try `carbon_price` by phase of `[0, 0, 0, 0]` and `[0, 40, 0, 0]`. The first gives 12 ties within 1e−12 because margins stay fixed. The second reverses the mean gap to +15.880 points. Which assumption made stale data expensive?

The 22.5% cap never binds in these paths. Fixed earnings multiples transmit the shock directly to prices. To study real disclosures, match each field’s first publication, vendor arrival and revisions to an executable price. [SEC filing and XBRL feeds](https://www.sec.gov/search-filings/edgar-application-programming-interfaces) provide a starting point. A single monthly lag cannot tell when a press release first contained a particular figure.
