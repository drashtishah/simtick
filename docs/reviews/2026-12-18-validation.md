# Dated evidence and portfolio validation

18 December 2026 · Base `a483bc1eb66c185477fdf718259db01299cea946`

## Studies and decisions

The three [method register](../research/methods.json) additions below have separate notes, fixed comparisons, controls and failure cases. The questions and thresholds were recorded in scratch protocols before scoring. They were committed with the results, without a separate public preregistration. The studies leave the earlier India, European sales and sector holdouts and the archived rule selection unchanged.

### Dated sales

**Decision.** Keep the preceding firm's year-over-year growth as the control for this exercise. Neither GDP vintage met the required 0.5 percentage point gain and both-firm hurdle. See [release dates, source pages and exclusions](../research/dated-sales.md). The exercise measures deflated wireless service revenue. The two firms share the same two quarters and household price index.

The measurement reviewer checked the releases available by the June and September 2025 cutoffs. The final required predictor dates were June 26 and September 25. A later release stops scoring. The independent research director recomputed the four cases. The mean absolute errors were 0.455604, 1.758950 and 1.708950 percentage points for prior sales, advance GDP and third GDP. A later CPI extract may include corrections below published precision. The exploratory bounds based on rounded contemporaneous releases preserve the ranking, with a minimum gap of 0.044474 point. They cannot recover exact original CPI levels. No financial return forecast follows.

### Economic and currency dependence

**Decision.** Use the [regional comparison](../research/dependence.md) as a sensitivity check. Retain the old coefficients as example inputs. Neither the small sample nor common USD exposure identifies a cause. The research director independently read both official archives, matched all 121 monthly FX dates and 80 annual GDP cells, and checked 45 coefficients using differences of logs and separate correlation arithmetic. The observed EUR–JPY correlation was +0.503768 against the example's −0.12. The absolute discrepancy remained above 0.20 excluding 2020–21.

The proposed second factor reduced EUR–GBP error by 0.36 in each half. For German and French GDP the first half worsened by 0.36 and the second improved by 0.36. Retain the negative result. One early test mutation targeted the wrong rounded GDP value and left it unchanged. Repeating it on the actual cell confirmed rejection of a nonfinite value. The offline checker and the two-archive extraction agreed.

### Persistence at matched variance

**Decision.** The [3,600 fresh paired years](../research/persistence.md) met the 5 bp precision target. The cap advantage fell from 24.020087 to 18.304988 bp. The paired change of −5.715100 bp missed the 10 bp decline threshold. Neither mean reached the original 100 bp threshold. A 3.705800 bp Monte Carlo standard error gives no basis to claim an established decline. The second and third monthly firm-shock scales change even though expected sales and cumulative log variance agree at each close.

An independent calculation using separate ChaCha8 sampling, closed-form monthly valuations and fractional share accounting matched all three means, SDs and standard errors. At seed 2⁵³ it produced ordinary and persistent gains of −364.565066 and −249.878069 bp. Two reviewers confirmed the +0.02 impulse case, Kiln at 26.7563729014 in month three and a −81.08899 bp annual gain. An initial null test exposed rounding in the growth conversion. The example now uses the simple growth rate plus the gross rate times `expm1` of the combined log shock. A zero firm-shock scale removes the contrast. Retain the original 256 histories separately.

The register checker now covers Rust examples as well as source modules. CI checks the two offline empirical calculations and runs the fixed Rust experiment on Linux. A method digest covers its specified code, observations and interpretation. A successful check alone cannot validate assumptions.

## Regional paths, reporting currency and execution

[Study checkpoint](https://github.com/drashtishah/simtick/commit/14c228e6884febafd9f9cb89b64006da53878c42) · [Regional conventions](../research/regional.md) · [Fill rules](../research/execution.md#what-if-only-part-of-the-order-fits)

**Scope and controls.** Keep the single-factor USD example, existing valuation inputs and strict liquidity policy as controls. New claims are `regional_factor`, `account_currency` and `partial_fills`. Check four fixed correlations to 0.05 at seed 7 for 8,192 closes. Check a change in unit over all 12 months of the two cap strategies with the same quotes, relative tolerance 1e−12 with a unit floor. Use the equal-weight (1,1) → (3,1) → (1,1) path and 25% participation for a known half rebalance. These are implementation checks. The empirical screens do not estimate prices, slippage or a full factor model.

**Model validator.** The four sample correlations for DE–FR, EUR–GBP, DE–EUR and US–DE were 0.612018, 0.458439, 0.516429 and 0.314667. Targets were 0.61, 0.45, 0.51 and 0.30. Separating France into another group and reversing the GBP regional sign produced 0.260682 and −0.269616 against 0.25 and −0.27. A separate calculation checked all five monetary fields and local amounts in the EUR and USD versions. Forge's retained annual charge at month seven was €9,054.95. The numerical and release reviewers supplied three failed tests before correction.

1. With global and regional loadings 0.96 and 0.28 the squared sum rounds to one. Two equal-scale quotes nevertheless had slightly different changes. Use the same squared norm for validation and residual variance. Preserve the old stream arithmetic for zero regional loading.
2. When every issuer uses the stochastic account unit and betas, industry shocks, company shocks and retained charges are zero, the account must be deterministic. Cancel opposing translations before valuation. A separate USD account can round local values a few last bits differently. Reconcile those amounts at the declared tolerance, with exact stock equality across seeds in the home account null.
3. A variant-only charge introduced return variation in an otherwise deterministic pair. The saved summary previously checked just the control. It now checks both arms. Rule searches already require one shared market.

**Trading reviewer.** Scaling every order by the same fraction avoids an implicit cash injection. Fees depend on executed amounts. A second review reverses a previous sale, fills 0.125 of the new 0.166625 purchase and leaves NAV 1.166125, then 2.249017843746651. Two exact participation cases failed before correction. The account must be able to sell 1.50 and 1.00 at 25% of volumes 6 and 4, or 5.25 and 4.25 at volumes 21 and 17 after holding. Reconstructing filled balances from rounded weights breached the ceiling by one floating-point step. Carry net balances until the next rebalance. The next lower limit still fails. A vanishing positive fill fraction raises an error instead of silently freezing the account. The new SEC spread and NVIDIA split controls use dated published inputs and synthetic paths.

**Independent Google CLI pass.** A separate read-only Neon review completed on the public `a483bc1` execution module, international inputs, generator, inspector and corresponding tests. Only those published source files were in the review folder. The reviewer confirmed the original scope, identified asymmetric clipping, stale weights, fee scaling and quote direction as risks for extensions, and highlighted rounding at a binding limit. The same 7/6 partial-fill control follows from independently marking 1.25 and 0.75. The inspector now also checks both underlying quote signs. Local reviewers inspected the new implementation and fixes. The external pass covered the public baseline only.

**Disposition.** Keep the new examples opt-in. Reassessed the earlier valuation, shock, calibration, execution, attribution and archive records sharing implementation files. Version 0.8.0 cannot declare a regional factor or non-USD account. Existing international plans omit the extra fields by default and preserve prior serialized market bytes. Executing a plan in another unit can affect absolute custom screens. Partial fills can leave an account temporarily outside target caps. Fees are still funded proportionally, without modelling separate funding orders. Impact, available volume, membership, settlement and notice dates need validation before any live replication.

## Reviewed build

[Simtick 0.9.0 implementation and fixes](https://github.com/drashtishah/simtick/commit/c26eaf2af734b9456aa05f3b8aeeb3509f79792b) · Build source SHA-256 `5a9213ec9fa49a89d55b69c96c44e29bba91cab0288f7d60338957bfc48ef56a`.

The local macOS run passed formatting, Clippy with warnings denied, 218 ordinary Rust tests, the separately enabled release sampling test, the release persistence comparison, 34 method records checked against compiled names and nine adverse checker tests. The portfolio, timing, cost, sector, market, fee and data diagnostics passed. The prior saved search audit reported no holdout reuse within its project. Binaries from 0.4.1, 0.5.0, 0.6.0, 0.7.0 and 0.8.0 wrote 39 disposable runs and 15 search runs for the compatibility check. Verification, replay and regeneration succeeded without changing the evidence files. The old USD international example retained identical market bytes for seeds 7, 19 and 42. Hosted checks and Kani are separate from the local results.
