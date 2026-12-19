# Did the shares fall, or did the euro rise?

A euro portfolio manager has 60% in a US power company. Would equal weights help if the euro strengthened? At the first close, how much of the gap came from local prices and how much from exchange rates?

[A currency-conversion question](https://quant.stackexchange.com/questions/8057/how-to-adjust-local-currency-returns-to-us-eur-return) illustrates the trap of multiplying a percentage by a quote. [MSCI’s February 2026 stress exercise](https://www.msci.com/research-and-insights/blog-post/scenario-analysis-when-stocks-bonds-and-the-dollar-fall-together) shows why a dollar decline matters for a EUR account. This book has four invented stocks and no hedges.

## Test set before the run

[The plan](plan.json) changes only `weighting` from market value to equal. The USD stock drops from 60% to 25%, the JPY stock rises from 20% to 25% and the two EUR stocks rise from 20% to 50% together. Both books use identical markets, quarterly resets at the signal close and 12 basis points per unit of one-way turnover. Test whether equal weighting adds at least 50 basis points (bp) to mean six-month net EUR return across seeds 64001–64012.

[World Bank GDP growth](https://data.worldbank.org/indicator/NY.GDP.MKTP.KD.ZG) for 2015–24 sets [synthetic demand inputs](../../../docs/research/worldwide.md) under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Sales exposures and FX paths are assumed. USD per EUR has monthly log drift +0.010 and standard deviation 0.022.

## Reproduce from the repository root

```sh
out="$(mktemp -d)/study"
python3 research/library.py run fx-attribution --out "$out"
project="$out/fx-attribution/project"
sim=./target/release/simtick
id=$("$sim" --project "$project" status | python3 -c 'import json,sys; print(json.load(sys.stdin)["run_id"])')
"$sim" --project "$project" inspect --run "$id" --seed 64001 --month 1
```

**Check Beacon.** Read `control.contributions.beacon.currency_breakdown`. The dollar price falls from $60 to $59.03869, or −1.6022%. EUR per USD changes by 1.20 / 1.233349 − 1 = −2.7039%. Adding the two returns and their product (+0.0433 points) gives −4.2628% in euros. At 60% weight Beacon costs 255.77 bp. Apply each stock’s opening weight before adding the [components](../../../docs/research/regional.md). Month one has no fee. Totals use unrounded values.

| First close, bp | Local | FX | Product | EUR return |
| --- | ---: | ---: | ---: | ---: |
| Market | −8.26 | −188.20 | +2.06 | −194.39 |
| Equal | +136.65 | −100.06 | +0.41 | +37.01 |

At the first close, the equal portfolio gained 231.408 bp relative to the market portfolio. Local shares contributed 144.912 bp, currency contributed 88.146 bp and their interaction cost 1.650 bp. Figures in the table are rounded.

**Six months, Simtick 0.10.0.** Market weights averaged −3.57% and equal weights −0.93%. Equal minus market averaged **+264.29 bp**, ranging from −331.12 to +799.00 bp with Monte Carlo standard error 82.84 bp. It was positive on 10 of 12 paths. Both averages were losses. The first close on seed 64001 was the start of the strongest relative result.

**Challenge the assumption.** In separate copies, keep the seeds. Zero both quotes’ monthly log drift and standard deviation and the mean gap is +42.27 bp. Reverse only EUR drift to −0.010 in the original and the gap becomes −93.20 bp. Weighting changes stock exposures and trades too. A flat quote omits hedge costs and cannot price a hedge.
