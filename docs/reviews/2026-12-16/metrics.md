# Do the portfolio statistics reconcile?

**16 December 2026 · Independent Codex review · [ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf](https://github.com/drashtishah/simtick/tree/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf)** · Unmodified source snapshot.

The 40% cap lowered mean weight concentration on all three example histories. It increased maximum drawdown on two. All five measures reconciled at ordinary scales. Extreme inputs exposed limits in averaging, dispersion and phase linking. This review changed no engine code.

## Findings by severity

**Medium for extreme comparisons.** In [analysis lines 166–180](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/analysis/mod.rs#L166-L180), dividing each value by the sample size rounds the inputs before compensated addition. A Rust probe calling `simtick::analysis::summarize(&[1e16, -9999999999999998., -2.25])` returned mean +0.25. These exactly representable terms sum to −0.25, giving mean −1/12. Compensation cannot restore lost input bits. [Higham (1993), p. 791, equation 3.11](https://nhigham.com/wp-content/uploads/2023/10/high93s.pdf#page=9) explains the cancellation hazard. The estimated standard error here exceeds 5 × 10¹⁵. The sign carries no statistical weight.

**Low for extreme ranges.** Three copies of `1e-323` produced a mean above the maximum. For `[1e308, -1e308]`, subtraction from the first observation overflows before `hypot` at lines 188–196. The function safely returns `analysis_range` although SD ≈ 1.4142 × 10³⁰⁸ and SE = 10³⁰⁸ fit. These are library probes. Test compensated addition before division with overflow protection, plus power-of-two rescaling for extreme dispersion.

**Low for linking extreme phases.** The CLI accepted a modified cap plan using only Kiln, seed 7, zero noise and carbon charges, net return primary, control 10 bps and variant 0 bps as the sole change. Set two 60-month phases to monthly growth 1 and −0.5. With zero trades NAV goes 1 → 2⁶⁰ → 1. Overall return is correctly zero. Subtracting one from 2⁻⁶⁰ rounds the second return to −1, so compounding reported returns gives −100%. Drawdown rounds to 100% too. Document this precision limit and use saved NAV ratios for linking. [GIPS Handbook, provision 2.A.24](https://www.gipsstandards.org/standards/gips-standards-for-firms/gips-standards-handbook-for-firms/) provides the geometric linking convention. No compliance claim follows.

## Independent checks

Run from the reviewed revision.

```sh
cargo test --locked --test experiment
cargo build --locked
d=$(mktemp -d)
b=target/debug/simtick
"$b" example cap > "$d/plan"
for metric in mean_hhi net_return max_drawdown fees turnover
do
  python3 -c 'import json,sys
p=json.load(open(sys.argv[1]))
print(json.dumps(dict(p,primary=sys.argv[2])))' "$d/plan" "$metric" |
    "$b" --project "$d" run -
done
rustc --edition 2024 -L dependency=target/debug/deps \
  --extern simtick=target/debug/libsimtick.rlib -o "$d/probe" - <<'RS'
fn main() {
    for v in [&[1e16,-9999999999999998.,-2.25][..], &[1e-323;3],
              &[1e308,-1e308], &[1e-12,-1e-12,1.001e-12,-1.001e-12]] {
        println!("{:?}", simtick::analysis::summarize(v))
    }
}
RS
"$d/probe"
```

Seven tests passed. For seeds 7, 19 and 42, I recalculated both arms from saved records in Python over months 0–6, 6–8, 8–12 and 0–12. Across five primary selections, 600 arm values, 60 primary differences and 45 distribution fields agreed within 4.45 × 10⁻¹⁶ absolute error.

| Variant minus control, twelve months | Mean | Sample SD | Monte Carlo SE |
|---|---:|---:|---:|
| Mean HHI | −0.10463539 | 0.00732758 | 0.00423058 |
| Net return fraction | −0.00381107 | 0.02080147 | 0.01200973 |
| Drawdown magnitude | −0.00021783 | 0.00817859 | 0.00472191 |
| One-way turnover | 0.05972256 | 0.02404404 | 0.01388184 |
| Fees in starting NAV units | 0.00006385 | 0.00002573 | 0.00001485 |

[Measure and compare](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/analysis/mod.rs#L63-L151) check month alignment and positive finite NAV. For 6–8, I multiplied successive NAV ratios, enumerated all earlier peaks and later troughs including close 6, averaged squared-weight sums from closes 6 and 7, and summed positive weight changes against drift at 7 and 8. Each purchase fraction times pre-trade NAV times 0.001 gives its fee. The boundary fee at 6 belongs to the preceding phase. Monthly closes can miss deeper losses. Peaks reset by phase. [MSCI IndexMetrics, pp. 44, 51–52](https://www.msci.com/documents/10199/402635a5-fd5d-498e-985a-1bec8ff8d8b1#page=44) gives one-way turnover, drawdown and reciprocal HHI. Simtick sums turnover without annualizing. Average HHI measures weight concentration alone.

I used Python statistics on one full-period difference per seed. [Glasserman and Yao §1](https://business.columbia.edu/sites/default/files-efs/pubfiles/4261/glasserman_yao_guidelines.pdf) explain how positive covariance reduces paired variance. [Morris et al. §5.2, Table 6](https://pmc.ncbi.nlm.nih.gov/articles/PMC6492164/) supports sample SD with denominator n−1 and mean SE = SD/√n for independent replications with finite variance. Both are null at n=1. HHI differences ranged from −0.11006737 to −0.09630126. A separate probe with ±1e−12 and ±1.001e−12 counted two ties and one of each sign, retaining all four values for uncertainty.

[Existing tests](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/tests/experiment.rs) cover offsets, symmetric cancellation and a continuing decline. Add asymmetric cancellation and the extreme phase case. This check assumes engine-produced holdings. It cannot establish model realism, rare-loss probabilities or freedom from seed selection.
