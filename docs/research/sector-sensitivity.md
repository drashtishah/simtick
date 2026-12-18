# Which firms bear a common contraction?

## From papers to a test

[Górnicka, Ogawa and Xu, p. 10](https://www.imf.org/-/media/files/publications/wp/2021/english/wpiea2021278-print-pdf.pdf#page=10) use an equal percentage decline in sector gross value added and firm sales as a baseline in their Indian corporate stress exercise. That inspires a transparent one-for-one control here. [Caceres et al., p. 16](https://www.imf.org/-/media/files/publications/wp/2020/english/wpiea2020238-print-pdf.pdf#page=16) regress revenue relative to assets on several scenario variables with sector-specific coefficients and firm effects. That gives a reason to vary exposure across industries. It also exposes a data gap. Simtick has sales but lacks balance-sheet assets and fitted coefficients.

The [test](../../verification/sector_sensitivity.py) invents a 2% **one-month** output contraction in each sector. A sensitivity multiplies that fractional change to give monthly sales growth. For example, 0.5 gives −1% and 1.5 gives −3%. This simple linear rule tests the consequence of exposure differences. It does not reproduce either paper’s estimation, sample, horizon or stress losses. Do not substitute annual GDP growth for this monthly input.

## Reproduce the comparison

Run `cargo build --locked` then `python3 verification/sector_sensitivity.py`. Start from `example sector` and replace its rates for both sectors. The [phase](../../src/scenario/mod.rs) selects the rate and [generate](../../src/generator/mod.rs) compounds annualised sales. Use fixed margins and multiples, zero carbon charges, no fees and a one-month horizon. The script verifies, regenerates and replays every run.

The uncapped market starts 5/7 in materials versus 3/5 for the capped market. If materials and apparel sensitivities are a and b, the quiet market return is −0.02 × (5a + 2b)/7. The capped return is −0.02 × (3a + 2b)/5. Divide both sensitivities by their market-weighted mean to isolate the allocation effect at a fixed market loss. Simply swapping two exposures changes the total loss.

| Materials, apparel | Quiet uncapped | Quiet cap effect | Noisy change in cap effect vs common | Paired SE |
| --- | ---: | ---: | ---: | ---: |
| 1, 1 | −2.000% | 0.00 bp | 0.00 bp | 0.00 bp |
| 0.5, 1.5 | −1.571% | −22.86 bp | −22.86 bp | 0.066 bp |
| 7/11, 21/11 | −2.000% | −29.09 bp | −29.06 bp | 0.077 bp |
| 1.5, 0.5 | −2.429% | +22.86 bp | +22.86 bp | 0.066 bp |
| 21/17, 7/17 | −2.000% | +18.82 bp | +18.80 bp | 0.050 bp |

The cap effect is capped minus uncapped return. The quiet check uses seed 7. The stochastic check restores the original log shock scales of 0.015, 0.01 and 0.02. Each of seeds 1–64 supplies an entire paired comparison under each mapping. Match stock IDs and all realised shocks within each seed, then subtract its common-case cap effect before taking the mean and standard error. The noisy common case itself averaged −5.37 bp. Its change from itself is identically zero. Rescaling fixes the loss only in the quiet control.

The allocation to the industry hit harder determines the sign here. The small paired SE concerns the hypothetical within-seed change. It says nothing about which exposure is empirically appropriate. For that, choose a region, dates and series, define a reported sales outcome and its denominator, and compare the two mappings on observations withheld from fitting.
