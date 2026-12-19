# Is a quarterly reset worth the drift?

A [portfolio researcher](https://quant.stackexchange.com/questions/64177/implementing-transaction-costs-to-portfolio-returns) asks how to convert stock trades into portfolio costs. [Frazzini, Israel and Moskowitz](https://www.aqr.com/Insights/Research/Working-Paper/Trading-Costs-of-Asset-Pricing-Anomalies) study implementation costs using actual trades. How much trading can a desk avoid by restoring equal weights in a fictional long-only basket every third month?

## Run the test

From the repository root, choose a new output directory. Replace RUN_ID with the returned ID.

```sh
python3 research/library.py run rebalance-cost --out .simtick/desk-cost
./target/release/simtick --project .simtick/desk-cost/rebalance-cost/project inspect --run RUN_ID --seed 62001 --month 1
./target/release/simtick --project .simtick/desk-cost/rebalance-cost/project inspect --run RUN_ID --seed 62001 --month 3
```

[The plan](plan.json) holds the same 12 stocks through expansion, order cuts, restocking and normal demand. Only `rebalance_months` changes from 1 to 3. Both accounts start at net asset value (NAV) 1 for free and pay 20 basis points (bp) per unit of one-way turnover, including resets at month 24. There is no liquidation.

**Prediction** — Quarterly minus monthly cumulative one-way turnover will average at most −0.10 over 24 months across seeds 62001–62012. In Simtick 0.10.0 it fell from 0.47429 to 0.28279, a **−0.19150** difference (sample SD 0.02431, Monte Carlo SE 0.00702). Quarterly resets saved fees on all 12 paths, averaging 3.992 bp of starting NAV. They earned higher net returns on only six. On seed 62010 quarterly saved 4.918 bp in fees yet trailed by 29.655 bp in net return.

## Reconcile a trade

If weights drift to 55/45 before a reset to 50/50, turnover is (0.05 + 0.05) / 2 = 0.05. At NAV 1 the fee is 1 × 0.05 × 0.002 = 0.0001, or 1 bp.

In seed 62001 at month 1, sum half the absolute changes from `pre_weights` to `weights` across all stocks. The monthly account pays 0.981772 × 0.020480 × 0.002 ≈ 0.00004021 NAV. The quarterly account waits. At month 3 its turnover is 0.03817 against 0.01841 for monthly.

**Challenge for the analyst** — Run `./target/release/simtick --project .simtick/desk-cost/rebalance-cost/project cost-sensitivity --run RUN_ID --cost-bps 0`. Turnover stays identical. Compare the two runs’ `pair.json` files. The mean quarterly net return advantage falls from 19.431 to 15.206 bp. Why does that change differ from fees saved? Earlier fees also change the capital earning subsequent returns.

On seed 62010, quarterly resets save 4.918 bp of opening NAV in fees while trailing monthly resets by 29.655 bp of net return. The flat rate is illustrative. Before choosing a schedule, measure tracking error while weights drift and estimate spreads, market impact and fill rates at the intended order sizes.
