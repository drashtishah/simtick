# How strongly does one activity move with its driver?

Start with one company, one activity and one proposed driver. Use the same geographic boundary, frequency and growth horizon for each pair. The command measures how well the observed driver explains a later period. A forecast would also require the driver to be available in time.

```sh
cargo build --locked
target/debug/simtick exposure --schema
target/debug/simtick exposure --example | target/debug/simtick exposure -
python3 verification/airport_exposure.py --input ASUR | target/debug/simtick exposure -
```

## A ferry illustration

Suppose passenger numbers move with the square of the regional output factor. A 10% increase gives 1.10² = 1.21, or **21% more passengers**. A 10% decline gives 0.90² = 0.81, or **19% fewer**. Zero growth leaves passengers unchanged.

The example uses those three pairs and one more (+5%, +10.25%) for 2024. It estimates a log elasticity of two. In 2025 the driver changes by +10% and −10%. Actual traffic rises 20% then falls 17%. Absolute errors are 1 and 2 percentage points, averaging **1.5**. The other errors average 8.5 for a one-for-one response, 23.375 for the previous quarter and 18.5 for the training mean. This toy is built to fit. The [airport study](airport-exposure.md) uses independent observations.

## Set the test before reading the outcomes

Save the source dates, definitions, growth convention, intended use, acceptable improvement and split with your study. The [review procedure](method-review.md) applies even when the answer is negative. The input is one JSON object, for example the output of `exposure --example`. Use `exposure FILE` to read a saved copy.

- Name the `series`, `driver` and `activity`. Enter simple year-on-year percentages, so 2 means 2%. Deflate nominal sales consistently before testing a real sales relationship.
- Supply 5 to 400 consecutive calendar quarters. Each observation needs `quarter` in YYYY-Qn form, `driver_yoy_pct` and `activity_yoy_pct`. Values must be finite and strictly greater than −100%. Missing quarters, duplicates and a zero level cannot be filled automatically.
- Include at least four quarters through `train_through` and at least one later quarter. These are mechanical minima. Even eight observations can provide weak evidence. The command cannot verify publication dates, geographic weights or the independence of the sample.
- Keep the input, output and binary version together. This read-only command creates no run, never downloads data and leaves the simulator unchanged.

## What is estimated?

Use natural log growth x = ln(1 + driver/100) and y = ln(1 + activity/100). Apply the [NIST least squares criterion, §4.4.3.1](https://www.itl.nist.gov/div898/handbook/pmd/section4/pmd431.htm) to y = βx. Minimizing the sum of squared log residuals gives β = Σxy / Σx². The zero intercept is our restriction. It forces zero driver growth to imply zero activity growth. Independent growth, trends and changes in market share can break it.

The [Rust calculation](../../src/exposure.rs) uses compensated sums. It rejects a fit if Σx² is at most 10⁻¹² in the full training set or after omitting any training quarter. It reports the range of the deletion fits and whether they contain both signs. These diagnostics measure sensitivity, without a confidence interpretation. The 400-quarter cap bounds the cost of recomputing every deletion.

For each later quarter apply the frozen slope to the observed driver. Convert back with 100 × (exp(βx) − 1). Reject predictions that overflow or round to a complete loss. Only the previous-quarter control updates with observed outcomes. The one-for-one rule uses the current driver. The fourth estimate repeats the arithmetic mean of training activity growth. Compare mean and worst absolute error in percentage points. A fit in log units need not minimize either measure. Exponentiating a log prediction does not in general give an expected level.

The [international generator](international.md) uses a sales response to **monthly** weighted country log growth. A lone country at weight one has the same mathematical form. The [tests](../../tests/exposure.rs) verify that doubling a fictional exposure squares its isolated growth factor. Annual changes measured every quarter overlap. A passenger elasticity measured this way does not supply a monthly sales coefficient, a currency sensitivity or a return estimate.
