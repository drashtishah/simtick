# Which report could the portfolio use at the close?

**Entirely synthetic.** Alder, Birch, their statements, releases, delivery times, revisions and prices are invented. No feed, subscription or market data download is involved.

[A researcher asks](https://quant.stackexchange.com/questions/81620/when-is-cashflow-data-available-exactly) whether net income and cash flow are both available at the earnings announcement. A single date on a statement cannot settle this. Try a simpler question with earnings and sales. If two investors follow the same margin rule, can one vendor update arriving a second after a cutoff change the next trade?

## What the sources establish

- [SEC Form 8-K, Item 2.02(a) and instructions 1 and 4, pp. 14–15](https://www.sec.gov/files/form8-k.pdf#page=14) covers earnings announcements and updates and distinguishes quarterly and annual filings.
- [SEC financial statement data, §5.1, p. 6](https://www.sec.gov/files/financial-statement-data-sets.pdf#page=6) distinguishes filing date and acceptance time. Section 5.3 on p. 8 identifies the period, duration and units of a number. A retrospective flag that a value was later superseded would leak the future.
- [LSEG Worldscope, Point-in-Time row, p. 9](https://www.lseg.com/content/dam/data-analytics/en_us/documents/brochures/data-for-quant-research-brochure.pdf#page=9) uses availability on the fundamentals feed. This date alone cannot establish a particular client’s receipt time to the second.

These sources motivate separate clocks. The 16-second February delay and 26-second April delay, direct access at publication and the following portfolio rule are experimental assumptions. We do not reconstruct any issuer’s release history.

## Test declared before running

Use the six UTC closes in [reports.json](reports.json). Both accounts begin with NAV 1, trade monthly and pay zero fees here. Revenue and earnings are single-quarter amounts in millions of the same currency. A vintage is one version of one field for one issuer and calendar quarter.

1. At each cutoff the public account sees versions published by then. The vendor account sees versions received by then. Equality counts. Never infer an earlier version from a later one.
2. For each issuer choose the most recent quarter with both fields. Within that quarter take the highest visible revision for each. Never mix quarters. A late older quarter or an out-of-order delivery cannot undo a newer eligible observation. Fail if an issuer has no complete pair.
3. Rank positive earnings divided by positive revenue. Hold the top name. The first close establishes matching, cost-free allocations. From February each close earns the old position’s price change before executing the previous close’s signal. January therefore determines both the endowment and the February reset. The final signal has no later fill. The [native account](../../../src/backtest/README.md) owns ranking, trading and fees.

The predeclared threshold is a vendor shortfall of at least 0.10 NAV on this path. The stricter [regression check](case.json) tests the hand calculation below.

| Close | What changes | Public holding after close | Vendor holding after close | Public NAV | Vendor NAV |
| --- | --- | --- | --- | ---: | ---: |
| Jan | Alder Q4 sales 120 alone. Q3 margins are 10/100 and 15/100 | Birch | Birch | 1.00 | 1.00 |
| Feb | Alder Q4 earnings 24 give 20%. Delivery misses the cutoff by one second | Birch | Birch | 1.00 | 1.00 |
| Mar | First different trade. Both accounts now see the original report | Alder | Birch | 1.00 | 1.00 |
| Apr | Alder rises from 100 to 120. Earnings revised to 12 give 10%. Delivery misses again | Alder | Alder | 1.20 | 1.00 |
| May | Only the public account saw the revision at the April cutoff | Birch | Alder | 1.20 | 1.00 |
| Jun | Alder falls from 120 to 90 | Birch | Birch | 1.20 | 0.75 |

The two accounts earn different intervals. The public account earns 120/100. The vendor account buys at 120 and earns 90/120. The run reproduces **−0.45 NAV** for vendor minus public, a difference of −45 percentage points of return. This deliberately constructed path establishes sensitivity to timing. It cannot estimate real delay costs.

## Reproduce and challenge

```sh
cargo build --release --locked --bin simtick --example vintages
python3 research/library.py run report-vintages --out .simtick/timing-01
python3 research/library.py verify .simtick/timing-01
python3 research/test_vintages.py -v
```

In `report-vintages/result.json`, compare `public.decisions[2]` and `vendor.decisions[2]`. Check the February signal, selected quarter, exact field versions, March prices and signed orders. The output records the selected inputs and latest visible period. Use the saved `input.json` to reconstruct every unpaired field and later delivery. For variants, copy that input and pass `--input FILE` to a new run.

- Set every receipt to publication. The complete accounts must match. Move only the February receipt to its cutoff and vendor NAV becomes 0.90. Move only April’s to its cutoff and vendor NAV becomes 1.00. The two effects interact through compounding.
- Change the correction to 60. All public records through April and vendor records through May must be unchanged.
- Change the last three Alder prices to 80, 80, 100. The public account ends at 0.80, the vendor at 1.25. With flat prices both finish at 1 before costs.
- The [tests](../../test_vintages.py) also reject duplicate versions, impossible UTC dates and receipt before publication.

## Scope

This Rust example resolves field versions before the regular monthly backtest. General plans retain their existing whole-month lag. Use fixed ordered issuers, positive prices, consecutive monthly cutoffs, UTC seconds, strictly increasing publication times by revision and calendar quarters already ended. The example accepts 2–600 closes and up to 100,000 facts. Inputs use floating-point numbers. A correction supplies a replacement value. There is no withdrawal, maximum age, intraday execution, exchange calendar, fiscal-year mapping, filing parser or imputation. Birch keeps its older report. A real study would need all relevant releases, a policy for stale data, normalized units, actual receipt records and the eligible universe at each date.
