# Does matching sales shocks preserve the comparison?

**16 December 2026 · Independent Codex review · [ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf](https://github.com/drashtishah/simtick/tree/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf)** · Clean source tree.

**Result.** No sampling or pairing defect found in the reviewed paths. All 14 market and experiment tests passed. A new check of the four fictional firms found that equal weighting and market weighting agreed in average return within sampling error. That is a prediction of a specific control experiment.

## What one month implies

[generate](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/generator/mod.rs) multiplies annualized sales by `(1+g) exp(Z)`. The log surprise Z sums centered normal shocks for market, sector and company. Under the independence assumption its variance v is `0.015² + 0.01² + 0.02² = 0.000725`. Two firms share only their common factors. This follows the covariance algebra in [van Beek §2.2, equations 4–7](https://arxiv.org/pdf/2004.09042#page=6). His equations model returns. Applying unit exposures to log sales is Simtick's own assumption.

The [lognormal mean and median, NIST §1.3.6.6.9](https://www.itl.nist.gov/div898/handbook/eda/section3/eda3669.htm) give July median gross growth 0.92 and mean `0.92 exp(v/2) = 0.92033356`. Adding volatility raises expected sales at unchanged growth. Changing the model to hold arithmetic means fixed would change this experiment.

[Market tests](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/tests/market.rs) use 10,000 months on one seed for second moments. I reconstructed shocks from sales ratios across 10,000 seeds at the phase boundary. Zero population means make the following raw products estimates of covariances in squared log units.

| Kiln July shock multiplied by | Model | Observed mean |
|---|---:|---:|
| Itself | 0.000725 | 0.00071091 |
| Forge July | 0.000325 | 0.00031530 |
| Loom July | 0.000225 | 0.00022349 |
| Kiln June | 0 | 0.00000342 |

## What twelve months imply

Set charges and fees to zero. In the ideal model without a valuation floor, prices track sales. Given past information, all stocks have the same expected gross return each month. Any fully invested allocation chosen before that return therefore shares its conditional mean. Iteration gives expected terminal NAV `μ = 1.025⁶ × 0.92² × 1.03⁴ × exp(12v/2) = 1.10957567`. The floor remained enabled and never bound in these runs.

Market weights track the opening basket `w = (4,1,1,1)/7`. For monthly log covariance C, joint normality gives terminal gross covariance `μ²(exp(12 Cᵢⱼ)−1)`. Weighting by `wᵢ wⱼ` and summing gives market NAV standard deviation 0.080696. The mean of 10,000 independent histories has predicted standard error 0.000807.

| Seeds 0–9999 | Mean | Estimated standard error |
|---|---:|---:|
| Market NAV | 1.10923519 | 0.00080064 |
| Equal NAV | 1.10907978 | 0.00073712 |
| Equal minus market | −0.00015541 | 0.00030987 |

The market mean was 0.42 predicted standard errors from μ. Omitting the exponential adjustment yields 1.10475950, over five errors away. Assuming independent arms would give 0.00108829 for the difference's standard error. Pairing helped here because the outcomes covaried positively, per [Glasserman and Yao §1, pp. 884–885](https://business.columbia.edu/sites/default/files-efs/pubfiles/4261/glasserman_yao_guidelines.pdf#page=1).

## Limits of the evidence

[Streams](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/generator/draws.rs) hashes a fixed-width seed, a domain byte and exact key bytes with SHA-256 to seed separate ChaCha8 generators. Each supplies one normal sample per month, including at zero scale. The locked `rand_distr` 0.4.3 sampler can consume extra random words during rejection, consistent with [Doornik §§2 and 4](https://www.doornik.com/research/ziggurat.pdf#page=2). Separate states isolate those retries. [Plan validation](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/experiment.rs) preserves identities and dates for phase changes. [The runner](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/cli/run.rs) compares scaled shocks exactly and shares a single history for strategy changes.

**Low severity coverage gap.** Distinct keys and seeds give repeatable pseudorandom paths. Independence remains an assumption. The tests leave cross-seed dependence and rare tails largely unchecked. Revenue levels retain past shocks, even with independent monthly innovations. Fixed shock scales omit volatility clustering such as [Cont §2, items 6–7](https://finance.martinsewell.com/stylized-facts/volatility/Cont2001.pdf#page=2) describes for asset returns. The control cannot validate empirical returns, scenarios with fees or binding floors, or seed selection after seeing results.

## Reproduce from the repository root

```sh
cargo test --locked --test market --test experiment
json=$(cargo build --locked --lib --message-format=json | python3 -c '
import json,sys
for r in map(json.loads, sys.stdin):
    if r.get("target",{}).get("name")=="serde_json":
        print(next(f for f in r["filenames"] if f.endswith(".rlib")))')
probe=$(mktemp -d)
rustc --edition=2024 -L dependency=target/debug/deps \
  --extern simtick=target/debug/libsimtick.rlib \
  --extern serde_json="$json" \
  -o "$probe/check" - <<'RS'
use simtick::{scenario::Scenario, generator::generate, backtest::*};
fn main() {
    let mut s: Scenario = serde_json::from_slice(
        &std::fs::read("scenarios/carbon.json").unwrap()).unwrap();
    for p in &mut s.phases { p.carbon_price = 0.; }
    let m = Strategy { cost_bps: 0., ..Strategy::default() };
    let e = Strategy { weighting: Weighting::Equal, ..m.clone() };
    let mut a = [0.; 10];
    for seed in 0..10000 {
        let h = generate(&s,seed).unwrap();
        assert!(h.frames.iter().flat_map(|f| &f.stocks).all(|x| !x.floor_applied));
        let nav = |b| run(&h,b).unwrap().records[12].nav;
        let x = nav(&m);
        let y = nav(&e);
        let d = y-x;
        let z = |i:usize,t:usize|
            (h.frames[t].stocks[i].revenue/h.frames[t-1].stocks[i].revenue
                /if t==6 {1.025} else {0.92}).ln();
        let u = z(0,7);
        for (v,y) in a.iter_mut().zip([x,x*x,y,y*y,d,d*d,u*u,u*z(1,7),u*z(2,7),u*z(0,6)]) {
            *v += y;
        }
    }
    let b = a.map(|v|v/10000.);
    for i in [0,2,4] {
        println!("mean {} SE {}",b[i],((b[i+1]-b[i]*b[i])/9999.).sqrt());
    }
    println!("{:?}",&b[6..]);
}
RS
"$probe/check"
```
