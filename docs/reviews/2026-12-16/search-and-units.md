# Can an agent pick a winner in a world with no advantage?

**16 December 2026.** These are two exploratory checks of Simtick 0.2.1 at [691465b](https://github.com/drashtishah/simtick/tree/691465b8629a80694b4303d07b572a98d89bd96b). The x86_64 macOS executable and Rust library used the production sources at 7a5ee7e. The code used by the engine and its bundled scenario matched across those revisions. This review adds no runtime behavior.

## Selection under a known null

The [sampling audit](sampling.md) compared two prespecified rules. Here the agent can choose which rule to report after seeing the outcomes. This illustrates the search problem studied by [White (2000)](https://onlinelibrary.wiley.com/doi/abs/10.1111/1468-0262.00152) and [Bailey et al. (2014)](https://ssrn.com/abstract=2308659). The exercise uses new simulation seeds for confirmation. It supplies no adjusted p-value or estimate of the probability of overfitting in real markets.

Create 16 firms named firm01 through firm16. Each has sales 1,000, margin 0.1, P/E 10, zero emissions and the same sector called common. Their share counts 1–16 serve as labels. All firms start at equal equity values and have identical return distributions. Their price levels differ, but the share divisor cancels from each price relative. The single neutral phase lasts 12 months, with no trend or carbon cost. Market, sector and company log shocks have standard deviations 0.015, 0.01 and 0.02 respectively. No simulated valuation reached its floor.

The market control and 16 candidates pay zero fees and hold their opening allocations through month 12. Set the rebalance interval to 13 months. Candidate j scores each stock as `1 − (shares − j)²`, so only stock j qualifies. Each has zero expected excess return over the market. The 16 realized excess returns average to zero on each path. Consequently the best in-sample mean is necessarily nonnegative. Its size is the interesting observation.

For repeat r from 0 to 99, take 128 consecutive seeds starting at `1000000 + 128 × r`. Select the highest mean paired excess return on the first 64. Freeze that rule and run it on the next 64 fresh histories. The 100 repeats use 12,800 distinct seeds. As a cross-check, the control wealth matched the mean of the 16 price relatives and each simulated candidate matched its own price relative within 1e−12.

| Search size | Mean selected 12-month advantage over market in the selection sample |
| ---: | ---: |
| 1 | +0.004 percentage points |
| 2 | +0.465 percentage points |
| 4 | +0.823 percentage points |
| 8 | +1.200 percentage points |
| 16 | +1.473 percentage points |

Only the 16-rule selection had a fresh evaluation. It averaged **−0.016 percentage points** over market on fresh histories, with Monte Carlo standard error 0.078 percentage points across the 100 repeats. The selected rule beat the market in 52 fresh batches. Smaller searches are descriptive prefix comparisons on the same discovery data. They were added after seeing the primary result. Distinct seeds are treated as independent. Common shocks and the shared benchmark make the candidate returns dependent.

A fresh GPT-6.3 Astra skeptic inspected the selection source and independently recalculated the original CSV summaries. The reviewer flagged the missing losing scores. A second pass retained every candidate mean and reproduced all previous columns exactly. This exercise simulates the selection procedure. It does not test a live autonomous agent or a different economic model.

## A new unit for the same company

[Metamorphic testing](https://eprints.whiterose.ac.uk/id/eprint/110335/1/segura16-tse.pdf) checks the relationship between two executions after a controlled transformation. Existing tests exercise some of these relationships. For this additional end-to-end check, run each of the four CLI example plans at seeds 7, 19 and 42, then double only Kiln’s share count for the entire history. This is a change in quotation units from the outset. It does not model a mid-history stock split.

Kiln’s price halved, starting at $12 instead of $24. After reversing those two unit changes, all 15 market files matched as parsed data. All 12 pairs had identical portfolio and pair files byte for byte, spanning 312 portfolio records. This expectation applies to rules insensitive to share denomination. A strategy that explicitly chooses the lowest raw price can legitimately change its holdings.

## What is still open

One reviewer recommended checking uncertainty estimates across batches in both steady and clustered volatility. Another highlighted independent checks of delayed execution and cross-platform agreement. The [earlier evidence](README.md) covers some examples. The strongest next protection for agent searches would log the entire candidate family, reserve unseen seed batches and freeze the chosen rule and primary measure before confirmation. A new search after looking at the confirmation results requires a fresh evaluation for a new confirmatory claim. Separate scenarios are needed to challenge model assumptions.


## Reproduce these probes

Start in the engine checkout with the locked dependencies. Use Rust 1.93 and Python 3.8 or later. Save the three listings as files in a separate folder and set `probe` to its absolute path. Save a copy of the original CSV before redirection if comparing a rerun.

```sh
cargo build --locked --release
rustc --edition 2024 -O --extern simtick=target/release/libsimtick.rlib -L dependency=target/release/deps "$probe/search.rs" -o "$probe/search"
"$probe/search" > "$probe/trials.csv"
python3 "$probe/summarize.py"
python3 "$probe/split.py"
```

<details>
<summary>search.rs</summary>

```rust
use simtick::{
    analysis::summarize,
    backtest::{self, Expr, Strategy, Weighting},
    generator::generate,
    scenario::{Company, Noise, Phase, Scenario},
};

const STOCKS: usize = 16;
const BATCH: u64 = 64;
const REPEATS: u64 = 100;
const START: u64 = 1_000_000;

// Share count tags each stock. All firms have the same opening equity.
fn scenario() -> Scenario {
    let companies = (1..=STOCKS)
        .map(|i| Company {
            id: format!("firm{i:02}"),
            sector: "common".into(),
            shares: i as f64,
            revenue: 1000.,
            margin: 0.1,
            pe: 10.,
            tonnes: 0.,
            pass_through: 0.,
        })
        .collect();
    Scenario {
        companies,
        noise: Noise {
            market: 0.015,
            sector: 0.01,
            company: 0.02,
        },
        phases: vec![Phase {
            name: "neutral".into(),
            months: 12,
            monthly_growth: 0.,
            carbon_price: 0.,
        }],
    }
}

fn candidate(i: usize, base: &Strategy) -> Strategy {
    let diff = Expr::Sub(Box::new([Expr::Shares, Expr::Constant((i + 1) as f64)]));
    let squared = Expr::Mul(Box::new([diff.clone(), diff]));
    let score = Expr::Sub(Box::new([Expr::Constant(1.), squared]));
    Strategy {
        weighting: Weighting::Score(score),
        ..base.clone()
    }
}

fn main() {
    let model = scenario();
    let market = Strategy {
        cost_bps: 0.,
        rebalance_months: 13,
        ..Strategy::default()
    };
    let rules: Vec<_> = (0..STOCKS).map(|i| candidate(i, &market)).collect();
    let excess = |seed: u64, indices: &[usize]| {
        let path = generate(&model, seed).unwrap();
        assert!(
            path.frames
                .iter()
                .flat_map(|f| &f.stocks)
                .all(|x| !x.floor_applied)
        );
        let nav = |rule| backtest::run(&path, rule).unwrap().records[12].nav;
        let control = nav(&market);
        let relative = |i: usize| path.frames[12].stocks[i].price / path.frames[0].stocks[i].price;
        let mean = (0..STOCKS).map(relative).sum::<f64>() / STOCKS as f64;
        assert!((control - mean).abs() < 1e-12);
        indices
            .iter()
            .map(|&i| {
                let ending = nav(&rules[i]);
                assert!((ending - relative(i)).abs() < 1e-12);
                ending - control
            })
            .collect::<Vec<_>>()
    };
    let all: Vec<_> = (0..STOCKS).collect();
    let names = (1..=STOCKS)
        .map(|i| format!("rule{i}"))
        .collect::<Vec<_>>()
        .join(",");
    println!("repeat,stock,train,holdout,selected_se,baseline,baseline_se,{names}");
    for rep in 0..REPEATS {
        let start = START + rep * 2 * BATCH;
        let mut train = vec![Vec::new(); STOCKS];
        for seed in start..start + BATCH {
            for (row, x) in train.iter_mut().zip(excess(seed, &all)) {
                row.push(x);
            }
        }
        let scores: Vec<_> = train.iter().map(|v| summarize(v).unwrap()).collect();
        let best = (0..STOCKS)
            .max_by(|&a, &b| scores[a].mean.total_cmp(&scores[b].mean))
            .unwrap();
        let holdout: Vec<_> = (start + BATCH..start + 2 * BATCH)
            .map(|seed| excess(seed, &[best])[0])
            .collect();
        let held = summarize(&holdout).unwrap();
        let means = scores
            .iter()
            .map(|s| s.mean.to_string())
            .collect::<Vec<_>>()
            .join(",");
        println!(
            "{rep},{},{},{},{},{},{},{means}",
            best + 1,
            scores[best].mean,
            held.mean,
            held.monte_carlo_se.unwrap(),
            scores[0].mean,
            scores[0].monte_carlo_se.unwrap()
        );
    }
}
```

</details>

<details>
<summary>summarize.py</summary>

```python
import csv
from pathlib import Path
from statistics import mean, stdev
from math import sqrt

with Path(__file__).with_name("trials.csv").open() as f:
    rows = [{k: float(v) for k, v in row.items()} for row in csv.DictReader(f)]
assert len(rows) == 100
baskets = [[r[f"rule{i}"] for i in range(1, 17)] for r in rows]
for rep, (row, basket) in enumerate(zip(rows, baskets)):
    assert row["repeat"] == rep
    assert max(basket) == basket[int(row["stock"]) - 1] == row["train"]
    assert abs(mean(basket)) < 1e-12
print("Rules searched | Selected mean excess in percentage points")
for count in [1, 2, 4, 8, 16]:
    print(count, 100 * mean(max(vals[:count]) for vals in baskets))
fresh = [r["holdout"] * 100 for r in rows]
print("Fresh 16-rule winners, percentage points", mean(fresh))
print("Monte Carlo SE of fresh mean", stdev(fresh) / sqrt(len(fresh)))
print("Positive fresh batches", sum(x > 0 for x in fresh))
```

</details>

<details>
<summary>split.py</summary>

```python
import json,subprocess,tempfile
from pathlib import Path
binary='./target/release/simtick'
def cli(*args,plan=None):
 return json.loads(subprocess.check_output([binary,"--project",str(root),*args],input=json.dumps(plan).encode() if plan else None))
def run(plan):
 result=cli('run','-',plan=plan)
 return root/'runs'/result['run_id']
with tempfile.TemporaryDirectory() as tmp:
 root=Path(tmp)
 rows=markets=pairs=0
 for example in ['cap','carbon','custom','lag']:
  plan=cli('example',example)
  before=run(plan)
  kiln=next(c for c in plan['scenario']['companies'] if c['id']=='kiln')
  kiln['shares']*=2
  after=run(plan)
  for seed in map(str,plan['seeds']):
   a,b=before/seed,after/seed
   for filename in ['market.json','variant_market.json']:
    if not (a/filename).exists():continue
    ma,mb=[json.loads((p/filename).read_text()) for p in [a,b]]
    for frame in mb['frames']:
     k=next(c for c in frame['stocks'] if c['id']=='kiln')
     k['shares']/=2
     k['price']*=2
    assert ma==mb
    markets+=1
   for filename in ['control.json','variant.json','pair.json']:
    assert (a/filename).read_bytes()==(b/filename).read_bytes(),(example,seed,filename)
    if filename!='pair.json':
     rows+=len(json.loads((a/filename).read_text())['records'])
   pairs+=1
 print('Pairs, markets, portfolio closes',pairs,markets,rows)
```

</details>
