# Is this value signal a metals position?

A [public question about P/E rankings](https://quant.stackexchange.com/questions/66186/why-is-it-wrong-to-rank-stocks-by-p-e-ratio-sell-the-top-quartile-and-buy-the) motivates the long side of the test. [Asness, Frazzini and Pedersen, p. 1](https://www.aqr.com/-/media/AQR/Documents/Insights/Journal-Article/FAJ-LowRisk-Investing-Without-Industry-Bets.pdf#page=1) separate industry bets from within-industry selection in a low-risk strategy. Here we apply their question to earnings yield. This example cannot construct their portfolios or finance shorts.

## Test agreed before running

[Eight fictional issuers](plan.json) start with 12 million of equity each. Compare monthly market weights with weights proportional to the positive part of earnings divided by market capitalization minus 7.5%. Charge 10 bp per unit of one-way turnover. Expect the screen to deepen mean maximum drawdown by at least 3 percentage points over eight months on seeds 65001–65012. In months 4 and 5 metals sales fall 10% per month before noise. Health is flat before noise.

```sh
python3 research/library.py run earnings-yield --out .simtick/value
./target/release/simtick --project .simtick/value/earnings-yield/project inspect --run RUN_ID --seed 65001 --month 5
```

Replace RUN_ID with the ID the launcher prints. Start from the portfolio at month 0. Ore earns 2 million on a market value of 12 million. Its score is 1/6 − 0.075 = 0.091667. The four metals names receive weights 11/21, 6/21, 3/21 and 1/21. Health receives zero. The market portfolio starts with 50% in each industry.

**The screen is static.** With positive earnings and a fixed price/earnings multiple, earnings divided by market value is the reciprocal of that multiple. Sales surprises move earnings and market values together. The threshold keeps picking the same four companies. Using per-share price as the denominator would also introduce an unintended dependence on shares outstanding.

## What the test exposes

Mean maximum drawdown rose from 11.413% to 21.105%, a **9.692 point increase** with Monte Carlo standard error 0.767 point. All 12 paths had deeper losses. On seed 65001 both peak at opening NAV 1. The control trough is 0.844882 in month 6. The screened book reaches 0.753865 in month 5.

Change only the shocked sector from `metals` to `health` in a copy of the plan. On the same paths the difference reverses to **−7.006 points**. This shows how strongly the result depends on sector placement. Before attributing a return to stock selection we would need time-varying valuations and a separate portfolio with matched sector weights.
