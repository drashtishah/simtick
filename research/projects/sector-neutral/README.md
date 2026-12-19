# What can still go wrong after matching sector weights?

**Synthetic data throughout.** Four invented companies, three monthly returns, a deterministic USD path and no downloaded observations. The [original earnings screen](../earnings-yield/) held only metals. A [name limit](../sector-shock/) still left a sector bet. Here both portfolios start with the same sector targets. Can a stock choice alone change the outcome?

## Declare the comparison

In the [plan](plan.json), both portfolios invest 60% in metals and 40% in health at the opening and every second close. They rank positive earnings yields inside each sector. The benchmark keeps up to two stocks per sector, weighted by yield. The concentrated strategy keeps one. The only changed setting is `top_per_sector`. Companies stay in the same sectors. The accounts see the current close and pay 10 basis points per unit of one-way turnover after a free opening allocation.

The primary measure is concentrated minus benchmark net return over three months. Predict zero active gross return in month 1 and underperformance greater than four percentage points over all three months. Seed 67001 identifies one path with no random shocks. Repeating the path cannot measure uncertainty.

| Company | Sector | P/E | Opening earnings yield | Benchmark | Concentrated |
| --- | --- | ---: | ---: | ---: | ---: |
| Ore | Metals | 5 | 20% | 40% | 60% |
| Rock | Metals | 10 | 10% | 20% | 0% |
| Care | Health | 12 | 8⅓% | 26⅔% | 40% |
| Well | Health | 24 | 4⅙% | 13⅓% | 0% |

The two highest yields in the entire market belong to metals. Both health companies qualify here. Care receives the entire 40% health budget in the concentrated account. At the assumed fixed positive price/earnings ratios the ranking is static. This tests concentration under a common mandate.

## Trace a trade

1. Metals sales fall 20% in month 1. Both metals prices fall 20%. Health stays flat. Each account loses 12%, leaving NAV 0.88 per opening unit. Each now has 0.48 / 0.88 = 54.55% metals. Drift from the 60% target is −5.45 percentage points. Active metals weight against the other account is zero.
2. Prices stay flat in month 2. Both buy metals back to 60%. One-way turnover is 3/55. Fees are 0.88 × 3/55 × 0.001 = 0.000048 NAV. Each starts month 3 at 0.879952.
3. Ore earns 10% on $8 million annual sales. A new $200 charge on each of 1,000 annual tonnes reduces its earnings from $800,000 to $600,000. Its modeled price falls 25%. The benchmark loses 10% that month. The concentrated portfolio loses 15%. Their ending NAVs are 0.7919568 and 0.7479592. The measured cumulative gap is **−4.39976 percentage points**. The monthly gap of −5 points applies to the opening capital for month 3.

After the final move, the two metals weights are 5/9 and 9/17. The concentrated portfolio is 2.61 percentage points lighter in metals. Matching weights at resets permits relative bets to emerge between them.

## Reproduce and challenge

```sh
cargo build --locked --release --bin simtick
python3 research/library.py run sector-neutral --out .simtick/sectors-01
python3 research/library.py verify .simtick/sectors-01
python3 research/test_sector_neutral.py -v
```

Read `sector-neutral/attribution.json` in that directory. The per-close history lives under `overall.seeds[0].first.sector_exposure`. Compare month 2 before and after trading. To see each stock, substitute the printed run ID below.

```sh
./target/release/simtick --project .simtick/sectors-01/sector-neutral/project inspect --run RUN_ID --seed 67001 --month 2
```

- Move the same 1,000 tonnes from Ore to Rock. The concentrated strategy avoids the charge and finishes **4.39976 points ahead**. Remove the charge and the net gap is zero.
- Append a fourth month with health down 20%, the carbon price still 200 and metals sales flat. Health exposure entering that month is 8/17 versus 4/9. The concentrated account now trails by 0.52288 percentage points before fees on a sector-wide shock. The month 4 reset restores both targets after the loss.
- Give both accounts the same positions but remove fees on one side. Month 2 gross active return stays zero even though net returns differ.
- Subtract a 9% hurdle from the yield score. Neither health company qualifies. The run must stop and identify the sector and signal month. A global fallback would change the experiment.

The [regression declaration](case.json) and [tests](../../test_sector_neutral.py) pin outcomes in fractions, so 0.01 means one percentage point. These tests show how the rule behaves. They cannot tell us how often either stock would be hit or whether the rule earns a premium.

## Check the method against the literature

A [portfolio builder](https://community.portfolio123.com/t/restricting-sector-weight-to-x-of-its-market-weight/58367) asked how to stop a rule repeatedly buying technology shares relative to a benchmark. This experiment uses exact sector targets at resets. A maximum deviation from a changing market index is a different constraint.

- [MSCI Quality Indexes Methodology, May 2022, Appendix VI, p. 16](https://www.msci.com/eqb/methodology/meth_docs/MSCI_Quality_Indexes_Methodology_May2022.pdf#page=16) scales weights within sectors to the parent index at rebalancing. MSCI can redistribute an unrepresented sector. We fail that case to keep the comparison fixed.
- [S&P DJI, question 1](https://www.spglobal.com/spdji/en/education/article/talkingpoints-sp-500-sector-neutral-dividend-aristocrats-index/) describes a long-only dividend strategy with sector-level selection, yield weighting, constituent bounds and exceptions. We use earnings yields, a maximum count per sector and no simultaneous name cap.
- [Asness, Frazzini and Pedersen, pp. 27–28](https://www.aqr.com/-/media/AQR/Documents/Insights/Journal-Article/FAJ-LowRisk-Investing-Without-Industry-Bets.pdf#page=4) compare within-industry bets in a beta-scaled long–short design. Our 60/40 split is an illustrative allocation.
- [Ehsani, Harvey and Li, Appendix D, Figure D1](https://people.duke.edu/~charvey/Research/Published_Papers/P165_Is_sector_neutrality.pdf#page=23) show how removing sector information from signals can hurt long-only portfolios in historical resampling. Their adjustment and objective differ from matching capital weights here.

These comparisons motivate the controls. Our benchmark is fictional, classifications are fixed, the carbon charge is illustrative and same-close execution is optimistic. No market, factor or beta neutrality is implied.
