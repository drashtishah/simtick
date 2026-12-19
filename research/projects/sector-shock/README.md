# How much of a chip sell-off does a stock limit absorb?

A risk manager sees one chipmaker at 40% of an equity book. Cutting it to 20% sends some money to the other two chipmakers. How much protection remains if all three lose orders together?

[Man Group](https://www.man.com/insights/many-hats-multi-strat-risk) asks risk teams to stress groups of positions. [MSCI’s August 2026 analysis](https://www.msci.com/research-and-insights/quick-take/scenario-analysis-the-ai-supply-chain-under-stress) illustrates shared chip supply-chain risk. The eight firms, limits and sales path here are fictional.

## Test set before the run

[The plan](plan.json) changes only `cap` from unrestricted to 0.20. Both long-only USD books use market values, quarterly resets at the signal close and 15 basis points per unit of one-way turnover. The opening allocation is free. Chip sales fall 20% in month one. The next two monthly trends are −8% each, followed by three at +4%, with random shocks from month two onward.

Count the cap as protective if mean six-month maximum drawdown falls by at least 2 percentage points across seeds 63001–63012. Measure each loss from its own running month-end peak after fees.

## Reproduce from the repository root

```sh
out="$(mktemp -d)/study"
python3 research/library.py run sector-shock --out "$out"
project="$out/sector-shock/project"
sim=./target/release/simtick
id=$("$sim" --project "$project" status | python3 -c 'import json,sys; print(json.load(sys.stdin)["run_id"])')
"$sim" --project "$project" inspect --run "$id" --seed 63001 --month 1
```

**Check the first loss.** Etched’s $100 million annual sales at a 20% margin and 20 times earnings imply $400 million of equity. Its price falls from $40 to $32. Capping Etched saves 4 points, but the additional Wafer and Diode positions give back 1.67. Chip weight falls from 65% to 53.33%, so the loss falls from 13% to 10.67%. This first close is identical across seeds.

**Six months, Simtick 0.10.0.** Mean drawdown fell from 20.57% to 17.29%. Capped minus uncapped averaged **−3.28 points** across 12 paths, ranging from −5.21 to −0.46, with Monte Carlo standard error 0.45 points. Inspect month 3 on seed 63001. Both books hit their troughs there, at 0.76595 and 0.80230 per starting dollar. The cap rule buys Etched back from 16.37% to 20% after the loss. On seed 63004 drawdown improved by 0.46 points but final net return lagged by 1.51 points. [Attribution](../../../docs/research/attribution.md) explains returns. Use the NAV records for drawdown.

The cap applies only at a reset. On seed 63002, Etched moves from 20% at month 3 to 22.275% at month 5 and back to 20% at month 6.

**Challenge the assumption.** In a copy, replace the key `chips` with `retail` in each `sector_growth` map. On the same draws the cap **increased mean drawdown by 1.24 points**. Retail starts at 19% versus 25.33% capped, so this changes the size of the market loss too. The model fixes margins and valuation multiples and omits supplier spillovers, leverage and forced sales.
