# Does the frozen cap lose ground when a shock lasts a quarter?

In 3,600 new fictional years, the 30% cap's mean advantage over uncapped
market weights fell by 5.72 basis points (bp). The paired Monte Carlo
standard error was 3.71 bp. The decline fell short of our 10 bp threshold.
The [original 256 histories and their result](selection.md) remain separate.

## Design fixed before scoring

Use the four firms and 12 months in [carbon.json](../../scenarios/carbon.json)
and the already selected 30% cap. Both accounts start with free holdings.
At every monthly close use current market values to reset for the next
return. Charge 10 bp on one-way turnover including the final reset.
Keep common and sector shocks, the growth path and carbon bills identical
within each seed. Change only how the firm shocks unfold within a quarter.

A monthly cap sells some of a winner as its price rises. We expected this
to hurt more when gains continue. For each seed calculate the cap's gain
as 10,000 times capped minus uncapped annual net return. Our primary
criterion was a mean **persistent minus ordinary gain of −10 bp or less**.
Also compare each mean gain with the original +100 bp hurdle. These are
descriptive criteria. Neither establishes significance.

### What stays equal

Ordinary firm shocks are independent monthly normals with mean zero and
SD 0.02 in log units. In months 1, 4, 7 and 10 take the ordinary firm
shock X. Ignore the next two firm draws. In month k of this quarter add
`(√k − √(k−1)) X` to log sales. The first move continues in the same
direction with diminishing size. The rule uses no future draws.

The three cumulative effects are X, √2 X and √3 X. Their variances are
0.0004, 0.0008 and 0.0012, exactly as for independent monthly draws.
Four independent quarters contribute **0.0048** to annual log variance.
Including market and sector shocks gives
`12 × (0.015² + 0.01² + 0.02²) = 0.0087` in either model.
The cumulative log shock at each close has the same normal distribution
in both models. For variance v the expected sales multiplier is exp(v/2).
Kiln's expected month-12 annual sales in either model are therefore
`10,000,000 × 1.025⁶ × 0.92² × 1.03⁴ × exp(0.0087/2)`, or 11,095,756.74.

These equalities describe the model. Finite samples and individual paths
can differ. Within-quarter shocks have perfect positive correlation and
smaller second and third monthly SDs. The comparison cannot separate that
change in monthly risk from persistence. Repeating X at full strength,
as in the earlier stress, would triple annual firm variance.

### Precision and fresh seeds

Following [Morris, White and Crowther (2019), §5.3](https://onlinelibrary.wiley.com/doi/full/10.1002/sim.8086),
choose the budget for the precision of the primary contrast. The thresholds
and shock pattern are local assumptions. At opening the cap changes Kiln's
weight by d = 0.30 − 24/42 and each other weight by −d/3. Fixed weights
give a rough annual firm-shock SD of
`10,000 × 0.02 × √(12 × (d² + 3(d/3)²)) = 217.14 bp`.
The two quarter sums X+Y+Z and √3 X have correlation 1/√3. Multiplying
by √(2 − 2/√3) gives about 200 bp for their effect on the paired change.
Allow 300 bp for planning to accommodate drift and compounding. Target
SE ≤ 5 bp, giving (300/5)² = **3,600** histories.

Use each Rust integer seed from 2⁵³ through 2⁵³ + 3,599 inclusive once.
These exceed discovery IDs and the earlier search's 53-bit holdout range.
The generator hashes all eight bytes of each seed. Keep these as `u64`
because browser number conversions can merge adjacent seeds. Stop on
errors. No exclusions, extension or further selection. Reproduction uses
the same seeds and adds no observations.

## Results and checks

Each row uses 3,600 observations. Divide the sample SD by 60 for the SE.
Subtract gains within each seed before summarising the last row.

| Annual comparison | Mean (bp) | SD (bp) | SE (bp) |
| --- | ---: | ---: | ---: |
| Ordinary gain | 24.020 | 265.213 | 4.420 |
| Persistent gain | 18.305 | 266.898 | 4.448 |
| Paired change | −5.715 | 222.348 | 3.706 |

The primary precision target was met. Both gains missed +100 bp. The
direction of the underlying effect remains uncertain. These fictional
paths supply no estimate of actual company persistence.

In [the Rust example](../../examples/persistence.rs), `persistent` routes
each realised firm growth rate through the engine's deterministic growth
inputs so the same valuation and carbon calculations price both markets.
The [tests](../../tests/persistence.rs) apply a one-SD impulse in each
possible month, then sum squared log responses to check cumulative
variance. With only Kiln's first shock at +0.02 its month-three price is
`24 × 1.025³ × exp(0.02√3) = 26.7563729014`. Using independent
[fractional share accounting](../../verification/oracle.py), end values per
unit invested are 1.1109398274 uncapped and 1.1028309286 capped, a loss
of 81.089 bp relative to the control. Changing the second shock to −0.10
leaves the persistent path unchanged. Setting firm noise to zero removes
the change in gain even with common and sector shocks.

```sh
cargo test --locked --test persistence
cargo run --locked --example persistence
```
