# How well does the paired standard error predict repeatability?

Run the [two-path arithmetic check and the larger diagnostic](../tests/calibration.rs) from the repository root.

```sh
cargo test --locked --test calibration
cargo test --locked --release --test calibration -- --ignored --nocapture
```

Two firms start at $3 million and $1 million. Market weights are 75% and 25%. A 50% cap moves a quarter of the portfolio from the large firm to the small one. Buy and hold for 12 months without fees. If the large firm earns 8% and the small one earns 4%, the cap changes the portfolio return from 7% to 6%. On every path the paired difference must equal a quarter of the small firm's return minus a quarter of the large firm's return. The two firms have identical return laws, so **the expected difference is zero**. The default check also verifies that two differences a and b give a standard error of `|a − b| / 2`.

## What changes between runs

The [generator](../src/generator/mod.rs) runs a full year with four three-month phases. Each phase replaces the company shock scale and monthly growth. Both portfolios use this same history. A binding valuation floor would invalidate the moment calculation, so the check fails if any floor binds. There are no market or sector shocks and no carbon costs.

- In the clustered case a fair coin each quarter chooses a monthly log shock standard deviation σ of 0.02 or 0.10 for both firms. Each firm gets independent innovations. Squared returns within the quarter tend to be large together. [Cont (2001), §2, item 6](https://finance.martinsewell.com/stylized-facts/volatility/Cont2001.pdf#page=2) motivates checking for such dependence. These quarterly states and scales are illustrative.
- In both cases set monthly growth to `exp(−σ²/2) − 1`. By the [lognormal moments](https://www.itl.nist.gov/div898/handbook/eda/section3/eda3669.htm), each firm's gross monthly return has mean one and variance `v(σ) = exp(σ²) − 1` conditional on the state. In the steady case choose σ ≈ 0.072191 so its variance equals the average V of the two state variances.
- Check the large firm's squared simple returns in the first two months of each quarter. The expected product divided by V² is 1 under steady volatility and `E[v(σ)²] / V² ≈ 1.853` under clustering. The test requires ratios of 0.8–1.2 and 1.4–2.4 respectively. The clustered case also changes higher moments and dependence between firms' squared returns. This comparison cannot isolate the effect of persistence alone.

For path index i from 0 through 32,767, one continuous generator stream uses seed `3000000 + i`. Through 0.4.1 this check joined four separately seeded quarters. The expected moments and thresholds are unchanged, but the first quarter also changes for every index above zero. A separate ChaCha8 stream seeded with `3500000 + i` supplies the four coins. The small check uses i = 40,000 and 40,001. The two models reuse the same innovations. Within each model, independent pseudorandom streams across histories are an assumption. Each of 512 disjoint batches of 64 histories gives one estimate. Months, firms and matched models add no independent replicates.

## What should pass

Compare the root mean square of [Simtick's reported Monte Carlo standard errors](../src/analysis/mod.rs) with the sample standard deviation of the 512 batch means, following [Morris, White and Crowther (2019), §5.2](https://pmc.ncbi.nlm.nih.gov/articles/PMC6492164/). Allow 20% relative disagreement. With approximately normal batch means, sampling noise in the empirical standard deviation alone is about `1 / sqrt(2 × 511)`, or 3.1%. As a negative control, adding the two arms' variances as though independent should fail the same check. This mistake triples the theoretical standard error here.

For a separate analytic target, the gross quarterly second moment Q is `(1 + V)³` under steady volatility and the average of `exp(3σ²)` across the two states under clustering. Each firm's annual variance is `Q⁴ − 1`. The two firms have zero return covariance because their innovations are conditionally independent and each conditional gross mean is one. Thus the paired SE for 64 histories is `sqrt((Q⁴ − 1) / (8 × 64))`. Require the RMS reported SE within 5% of this value. Check both the paired and market grand means against zero within five theoretical standard errors each.

The test also requires at least 89% of batch means to lie within two reported SEs of zero. Around 95% coverage, the Monte Carlo uncertainty in that fraction is roughly one percentage point. This broad check catches severe undercoverage. These fixed-seed tolerances are regression checks. They establish no general confidence interval guarantee for other rules, selected seeds or real markets.
