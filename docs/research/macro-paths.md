# Does a 4% fall in GDP determine Kiln’s loss?

**No.** Prescribe a 4% real GDP contraction in the first quarter and 2% in the second. If materials sales track output one-for-one, Kiln loses 5.92% over six months. A separate asset model with unit exposure to a factor driven by growth, inflation and interest rates gives an 11.8% loss on the prescribed path below. Adding the two losses would count the GDP shock twice.

Run `cargo test --locked --test macro_paths` from the repository root. The [tests](../../tests/macro_paths.rs) call a [Rust research module](../../src/macro_paths.rs). All coefficients, constraints and shocks are fictional. The CLI, portfolio rules and generation defaults stay unchanged.

## Set a path or constrain one variable

[The Federal Reserve’s 2025 scenarios, tables 3.A and 4.A and variable notes](https://www.federalreserve.gov/publications/2025-stress-test-scenarios.htm) illustrate prescribed quarterly paths. Their U.S. real GDP and CPI growth figures are annualised percentages. Here `Quarter` takes **unannualised quarterly fractions** for real GDP growth g and inflation p, plus the quarterly interest rate’s gap r from baseline. A 100 bp gap is 0.01. Convert an annualised growth figure A in percent with (1 + A/100)^(1/4) − 1 before use. A quoted Treasury discount rate would need its own convention. We use no Fed values.

[Waggoner and Zha, proposition 2, equation 13](https://danielwaggoner.net/images/data/wp9822.pdf#page=11) condition Gaussian innovations on linear restrictions. In `conditional_mean`, let each innovation be an independent zero-mean Gaussian with standard deviation 0.01. First-quarter growth equals its innovation. Fixing g₁ leaves the other innovations at conditional mean zero. Each remaining variable equals the expression below plus its own innovation, so the mean path follows by substitution.

- p₁ = s × g₁ / 2, where s is +1 for demand and −1 for supply. r₁ = p₁ / 2.
- g₂ = g₁ / 2 with feedback off. With feedback on, subtract r₁ / 2 from that value.
- p₂ = p₁ / 2 and r₂ = r₁ / 2.

This single restriction leaves uncertainty in the other variables. The module evaluates only the mean path. It neither draws from the distribution nor fits a forecasting model. The regime labels describe assumed signs. The feedback switch changes only next quarter’s growth.

| Path | Q1 g, p, r | Q2 g, p, r | Q1, Q2 factor returns |
| --- | --- | --- | --- |
| Prescribed | −4%, +2%, +4% | −2%, 0%, 0% | −10%, −2% |
| Supply | −4%, +2%, +1% | −2%, +1%, +0.5% | −7%, −3.5% |
| Supply with feedback | −4%, +2%, +1% | −2.5%, +1%, +0.5% | −7%, −4% |
| Demand with feedback | −4%, −2%, −1% | −1.5%, −1%, −0.5% | −1%, 0% |

## Trace two alternative prices

[Van Beek, equations 4 and 10](https://arxiv.org/pdf/2004.09042#page=6) connects macro states to factor means and factors to asset returns. In `factor_returns` use one quarterly factor g − p − r, zero intercepts and residuals, and a constant asset beta. Multiply the factor by beta each quarter before compounding simple returns. With beta one on the prescribed path, 0.90 × 0.98 − 1 = −11.8%. Beta zero gives zero. The unit-beta loss evaluated on a conditional mean path need not equal expected compounded loss.

In `sales_market` the only driver is g. Assume sector output growth of g for materials and g/2 for apparel. Give company sales the same fractional change at fixed selling prices, ignoring CPI and rates. Use monthly growth (1 + sector growth)^(1/3) − 1 for three months, then repeat with Q2 inputs. Use the [four firms](../../scenarios/carbon.json), seed 7, zero noise, zero carbon price and the usual fixed multiples and floor. Kiln’s annualised sales fall from $10 million to $9.6 million after three months. At a 20% margin, 12 times earnings and a million shares, the price falls from $24 to $23.04. After Q2, 0.96 × 0.98 − 1 = −5.92%. Loom loses 2.98%. Replacing the prescribed path with supply without feedback leaves every generated price unchanged.

These are contemporaneous scenario assumptions. Changing Q2 leaves the Q1 calculations unchanged. Prescribed quarterly values guide all three monthly sales updates. There is no claim that a trader could observe the full quarter in advance. The comparison includes no fees, publication lags, fitted exposures or out-of-sample accuracy evidence.

## Score all three routes on one fictional holding

Hold Kiln for the same six months on the prescribed path. Fix the target as its simple price return, without fees or dividends. Materials output follows real GDP. At unchanged unit prices compare one-for-one sales, a fitted sales response and the direct unit-beta factor. Apply each separately.

Use two earlier fictional quarters of (output growth, sales growth) in percent, (−2, −1) and (+2, +1). The through-zero slope is (2 + 2)/(4 + 4) = 0.5. Keep it fixed. Set Kiln’s comparison prices to $24, $23.28 and $22.8144, giving a six-month return of −4.94%. Neither comparison quarter enters the fit. Score the absolute difference from that same return.

| Route | Six-month calculation | Return | Error in percentage points |
| --- | --- | ---: | ---: |
| One-for-one sales | 0.96 × 0.98 − 1 | −5.92% | 0.98 |
| Fitted sales | 0.98 × 0.99 − 1 | −2.98% | 1.96 |
| Direct factor | 0.90 × 0.98 − 1 | −11.80% | 6.86 |

This example checks units and scoring. Changing only the closing observation to $23.28 makes the fitted route closest. Neither ranking establishes predictive power. The [Indian study](india-sales.md) evaluates year-on-year nominal sales growth. A real test of all three price routes would require aligned release histories, contemporaneous factor exposures and investable price outcomes. We did not transfer the Indian slopes to real quarterly GDP.

## Set the loss threshold first

Require at least **10% six-month loss** for a fixed unit-beta holding. In `reverse_stress`, consider only supply with feedback. Enumerate Q1 GDP declines of n = 0 through 10 whole percent and return all losses and the first qualifying index. The fractional loss is 1 − (1 − 0.0175n)(1 − 0.01n). Every exact grid loss is a multiple of 0.000001, so round to that precision before testing equality. A 3% decline loses 8.0925%. A 4% decline loses 10.72%. A 30% loss threshold has no hit.

[Breuer et al., §2.3, p. 211](https://www.ijcb.org/journal/ijcb09q3a7.pdf#page=7) search for harmful scenarios inside a region defined by plausibility. This grid checks a threshold in one direction only. It assigns no likelihood, establishes no plausibility and cannot identify the smallest shock outside the grid.

A useful distinction from the independent review is that compounding the mean path differs from averaging compounded returns. With feedback and the stated independent residuals, the inflation and rate surprises u and v enter the unit factor as −1.5u − v in Q1 and −u − v in Q2. Their covariance adds 0.00025 to the expected two-quarter gross return in the unconstrained linear model. The grid reports a 10.72% loss at a 4% contraction on the conditional mean path. The corresponding theoretical expected loss under that Gaussian model is 10.695%. No residual draws or tail probabilities enter the grid.
