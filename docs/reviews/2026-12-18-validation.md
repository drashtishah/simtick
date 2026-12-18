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
