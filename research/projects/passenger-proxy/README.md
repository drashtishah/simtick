# Would GDP help track a Mexican airport operator?

[Citadel’s data research team](https://www.citadel.com/careers/career-perspectives/real-people-real-impact-how-alternative-data-powers-investment-decisions-at-citadel/) discusses turning noisy data into timely investment research. Before paying for a more detailed demand feed, could a public series even describe company activity when measured over the same period?

This brief reproduces the ASUR Mexico arm of the [airport study](../../../docs/research/airport-exposure.md). It reuses that study’s closed 2025 sample as a worked example. There is no new holdout. The launcher reads the [pinned counts and GDP rates](../../../verification/airport_exposure.csv) through the existing [independent check](../../../verification/airport_exposure.py). All input data is local.

```sh
python3 research/library.py run passenger-proxy --out .simtick/traffic
python3 verification/airport_exposure.py --input OMA | ./target/release/simtick exposure -
```

**Read the error in percentage points.** The model fits log growth through zero in 2023–24, then translates actual quarterly GDP changes into passenger estimates. In 2025 Q1 the first regular GDP release showed +0.8% year on year. A fitted response of 2.071 gave +1.664% while passengers fell 4.795%. The error was 6.459 points.

| 2025 ASUR Mexico | Mean absolute error |
| --- | ---: |
| Fitted response | 3.189 |
| Same growth as GDP | 2.509 |
| Repeat previous passenger growth | 2.027 |
| Repeat mean training growth | 4.694 |

The original two-operator study required an improvement of at least 0.50 point overall and a win against all three controls at each firm. ASUR alone rules that out. Check `result.json` for the four individual misses and deletion sensitivity. The OMA command checks a different operator with different traffic coverage.

**Timing matters.** The first three GDP readings arrived after the respective company results. These are retrospective conditional estimates. An investable signal would require contemporaneously available observations and a separate test linking activity to earnings, prices and costs. No passenger slope is used as a sales parameter.
