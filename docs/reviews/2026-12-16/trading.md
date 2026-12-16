# Which holdings earn each return?

**16 December 2026 · Independent Codex review · [ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf](https://github.com/drashtishah/simtick/tree/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf)**

I checked all of [backtest/mod.rs](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/backtest/mod.rs), strategy validation and fees, the [timing specification](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/backtest/README.md), portfolio tests and the phase-boundary case on the original revision. The timing and ordinary fee calculations reconciled. Three numerical limits deserve regression tests. These findings describe the reviewed version.

## Medium severity for extreme supplied histories

An equal-weight portfolio holds A and B for three months without trades or costs. Both prices return to their starting levels. Final NAV should equal 1. The Rust library gives **1.1587541944549955**.

[Lines 86–110](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/backtest/mod.rs#L86-L110) skip unheld stocks and reject holdings rounded to zero. A's first price relative is about 1.5 × 10⁻³²³. The product with its weight rounds to a positive subnormal number with very few significant digits. Recovery magnifies the error. The generator's valuation floor rules out this particular fall from opening. For supplied histories, reject subnormal intermediate values or use scaled arithmetic and test this round trip.

```sh
cargo build --locked
d=$(mktemp -d)
cat > "$d/reversal.rs" <<'RS'
use simtick::{generator::{Market,Frame,Stock},backtest::{run,Strategy,Weighting}};
fn main() {
    let frames=[1e200,1.5e-123,1.,1e200].into_iter().enumerate().map(|(i,a)|
        Frame{month:i as u32,stocks:[a,1.].into_iter().enumerate().map(|(j,p)|
            Stock{id:j.to_string(),shares:1.,price:p,..Default::default()}
        ).collect(),..Default::default()}).collect();
    let s=Strategy{weighting:Weighting::Equal,rebalance_months:4,cost_bps:0.,..Default::default()};
    println!("{}",run(&Market{frames},&s).unwrap().records[3].nav);
}
RS
rustc --edition=2024 "$d/reversal.rs" -L dependency=target/debug/deps \
  --extern simtick=target/debug/libsimtick.rlib -o "$d/reversal"
"$d/reversal"
```

## Low severity for sign counts and the upper fee limit

**False win.** All 100 firms follow identical prices. Repeated addition of weighted price relatives and compounding produce a net return difference of +2.021494083237485 × 10⁻¹². The [absolute tie threshold](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/analysis/mod.rs#L214-L216) counts one positive result and zero ties. The economic effect is negligible. Test compensated summation and a tolerance sensitive to scale.

```sh
cargo build --locked --release
export PATH="$PWD/target/release:$PATH"
d=$(mktemp -d)
simtick example lag | jq '
  .scenario.companies=[range(100) as $i|.scenario.companies[0]+
    {id:("F"+($i|tostring)),margin:1,pe:1,shares:1,revenue:1,tonnes:0}] |
  .scenario.noise |= map_values(0) |
  .scenario.phases=[{name:"all",months:120,monthly_growth:0.025,carbon_price:0}] |
  .seeds=[7] | .question="Do identical price paths tie?" |
  .hypothesis="Both strategies should tie." |
  .control={weighting:"equal",cost_bps:0} |
  .comparison={kind:"rule",field:"top_k",variant:(.control+{top_k:1})}
' | simtick --project "$d" run - | jq '.variant_minus_control'
```

**Full switch.** Use 18 firms F000–F017 with unit margin, P/E and shares, zero pass-through and noise. The first nine have sales and tonnes of 2 each. The others have sales 1 and zero tonnes. Set growth zero and charge 1 for one month. Select the nine highest earnings each month. At 10 bps the CLI reports turnover 1.0000000000000002. At 9999.999999999998 bps it fails with `invalid_market` because [the fee consumes NAV](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/backtest/mod.rs#L135-L146). Exact turnover is 1 and a positive residual should survive. Check the unit upper bound within rounding error before charging fees.

## Timing, accounting and coverage

[Boyd et al. §§2.5–2.6](https://web.stanford.edu/~boyd/papers/pdf/cvx_portfolio.pdf#page=16) give the self-financing and next-period holdings equations. Simtick applies price relatives to prior holdings, normalizes their values and charges fees on scheduled resets including the last close. [MSCI IndexMetrics p. 44](https://www.msci.com/documents/10199/402635a5-fd5d-498e-985a-1bec8ff8d8b1#page=44) confirms half the absolute weight changes at common prices. Simtick sums one-way turnover over the horizon. MSCI annualizes it and [p. 55](https://www.msci.com/documents/10199/402635a5-fd5d-498e-985a-1bec8ff8d8b1#page=55) doubles one-way turnover to count purchases and sales before applying the cost per dollar traded. Simtick deducts a single proportional fee. Trades describe allocation changes. Same-close signals assume instant execution. Lag delays all inputs together. The free opening assignment always uses month zero. Prices exclude dividends. External splits require adjusted inputs.

```sh
cargo test --locked --test portfolio
cargo test --locked --test experiment paired_growth_reconciles
simtick example lag > "$d/lag.json"
id=$(simtick --project "$d" run "$d/lag.json" | jq -r .run_id)
simtick --project "$d" verify --run "$id"
simtick --project "$d" replay --run "$id"
```

Nine portfolio tests and the boundary test passed. Verification matched 19 files and replay reproduced all three pairs. Independently, I tracked fractional shares using exact rational values from saved JSON, normalized observed earnings margins and charged 10 bps on pre-fee purchases. Across 78 records including openings, 1,824 numeric checks differed by at most 7.08 × 10⁻¹⁶. Seed 7 closed at 0.94700110 and 0.94702997 for delays zero and one.

Separately, two-month scheduling with lag three skipped month 2 and used observations 1 and 3 at closes 4 and 6. Truncating at 4 preserved the prefix. Nine malformed histories covering missing frames, empty holdings universe, dates, IDs, ordering, prices and shares returned `invalid_market`.
