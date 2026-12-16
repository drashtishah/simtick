# Do the new checks catch mistakes that look plausible?

16 December 2026. Starting point [297223c](https://github.com/drashtishah/simtick/tree/297223c2dffa8a9d33e5496f90c4c1a2fe09d5e9). The [earlier probes](search-and-units.md) showed the risk of picking a lucky rule and the value of changing units without changing the company. The changes below make those checks repeatable. Each part received a fresh GPT-6.3 Astra review. The trial inputs are fictional.

## A failed run can tell the wrong story

The recovery probe replaced a real failure with an empty object or a report from another run. The old CLI exited successfully. A fresh adversarial reviewer then supplied a five-element array in place of the error object. Rust could deserialize the positional fields into a struct even though an agent could no longer read `error.code`. Both failures were reproduced. [624eb3a](https://github.com/drashtishah/simtick/commit/624eb3a) checks the ID, severity, event, nonempty named error strings and retry flag. The suite also blocks a review write, reconstructs a pending answer, retries after a second seed fails, and changes evidence along with its hash. It checks that regeneration or replay catches the changed numerical evidence. A simulated interruption cannot establish power-loss durability. Failure files have no signed provenance.

## A date label can agree with the plan while the trade is wrong

[4694fb7](https://github.com/drashtishah/simtick/commit/4694fb7) rebuilds a margin strategy in Python with exact fractional shares. The first deliberate error copied July’s immediate trade into a delayed run and kept the June label. The checker expected 36.363636% in Kiln and rejected 36.167349%. An independent calculation confirmed a fee of 0.000003099174 starting NAV units at the July close and a Kiln contribution of −2.964665 percentage points in August. See [the arithmetic and timing source](../../../verification/delayed.md).

The timing reviewer and Neon independently found that the first three fixtures could never skip a scheduled fill for lack of history. A temporary Rust build forced every positive lag to one month. All three original Python tests passed. [b1bbb04](https://github.com/drashtishah/simtick/commit/b1bbb04) adds a two-month delay. It caught spurious month-one targets on seeds 7, 19 and 42. Four checks now cover 260 account records and 40 inspected account closes. The noisy cases take market observations as given. The zero-noise case rebuilds the market as well.

## Some invariants survive the wrong holdings

The new [144-case grid](https://github.com/drashtishah/simtick/commit/c2addd5) doubles Kiln’s shares and halves its quote from inception. The test exercises all tuples in the [specified grid](../../../tests/README.md#why-test-combinations). A raw-price rule changes as expected. An independent reviewer suggested selecting the bottom stocks when a delayed custom score also uses a cap and top-k. That mutant passed the first grid. Sorting an independent set of scores at the observation date and checking the IDs caught the missing Kiln holding at month zero with lag 1, interval 1, a 50% cap, two holdings and zero fees. The grid stays small enough for every Rust test run.

## How much variation should we expect?

[The calibration diagnostic](https://github.com/drashtishah/simtick/commit/fde85bb) runs 512 batches of 64 matched histories per model. Innovations are shared across the two models. Each row below uses a separate assumption about volatility. The numbers describe the cap’s effect on twelve-month return, in **percentage points**. See [seed construction, thresholds and sources](../../../verification/calibration.md).

| Model | SD of batch means | RMS reported SE | Ideal SE | Wrong unpaired SE | Within two SEs of zero |
| --- | ---: | ---: | ---: | ---: | ---: |
| Steady | 1.0918 | 1.1300 | 1.1227 | 3.3719 | 490 of 512 |
| Quarterly volatility states | 1.1235 | 1.1279 | 1.1253 | 3.3868 | 493 of 512 |

A fresh research reviewer enumerated the 16 possible quarterly state sequences and confirmed the analytic targets. The paired RMS errors are within 1% of the ideal targets. Treating the arms as independent fails the 20% empirical check in both models. The test-only alternative matches monthly means and variances, while changing higher moments and dependence of squared returns. It cannot isolate persistence alone. Repeating the same 32 histories twice would leave the mean unchanged and reduce the reported standard error to about 70% of the original. Independence still matters.

## Rule selection and fresh evidence

The [Rust search command](https://github.com/drashtishah/simtick/commit/ea8aaa2) preserves a declaration, all discovery comparisons, the frozen plan and a single holdout against the shared control. See the [walkthrough](../../../src/cli/README.md#compare-candidates-and-check-the-selection) and [research rationale](../../research/controlled-experiments.md#what-a-holdout-answers). Three distinct reviews covered numerical selection, archive integrity and the revised implementation.

- The research reviewer reproduced the HHI changes for 40% and 30% caps to twelve decimal places on the three discovery seeds. Across eight fresh histories in that review, the 30% cap changed average HHI by −0.127305 against uncapped weights. On one of those histories HHI fell while net return underperformed by 2.322 percentage points. A holdout against the control cannot compare the winner with an untested rival.
- An early draft ranked the mean differences from the common control. For one month on seed 46 with company log-shock scale 30, the common return was about 6.05 × 10¹⁸. Subtracting it from −0.99 and +6.49417 produced identical floating-point answers. We reproduced index 0 winning incorrectly. Ranking the candidate means directly selected index 1. An unresolved extreme return ranking now stops before evaluation. A signed-zero change cannot create another fee candidate.
- An archive reviewer inserted contradictory duplicate keys into a result and a selection. Both originally passed parsing. The new check compares the exact canonical bytes and binds the manifests. A test author substituted a real replacement run at seed 2⁵³ + 1, which a previous draft accepted. Verification now enforces the generator’s 53-bit range as well as disjointness, count and uniqueness.
- A reviewer interrupted a holdout after the selection was saved. Missing results failed verification. The parent history now lists searches separately and routes incomplete ones to their nested history. The final reviewer confirmed that extra ordinary experiments on the same seeds do not invalidate an existing search. We qualified the claim in the report. An unsigned archive cannot guarantee exclusive use of a holdout or expose omitted searches elsewhere.

## Independent Google review

The first Neon task had no file index and read no files. A new isolated task with exact paths succeeded. Gemini 4 Neon Medium reported reading the failure producer, status reader, error type, recovery tests, portfolio runner, schedule helper and harness, delayed checker, original Python oracle, calibration test and accompanying note at [f12c5cf](https://github.com/drashtishah/simtick/commit/f12c5cf). It found the long-delay gap above and no additional blocking failure-record or calibration issue. It performed static review only. It did not cover every error producer, random stream, CLI or CI step. A separate review of the new search command reached its four-minute timeout with no usable answer. We rely on the independent Astra reviews and executed tests for that part.

## Did the tests catch intentional faults?

Run [the targeted mutation command](../../../tests/README.md#timing-and-selection-mutations) with cargo-mutants 27.1.0 in a disposable copy. At [50f2968](https://github.com/drashtishah/simtick/commit/50f2968), the first pass detected 23 of 25. The two survivors changed the leader exclusion from `!=` to `==` and replaced a subtraction with division in the return precision test. The previous huge tie still looked unresolved after division. [af78c74](https://github.com/drashtishah/simtick/commit/af78c74) tests both a resolvable leader versus zero and a repeated leader at 10⁹. The original set then caught all 25. A reviewer suggested [checking the exact tie boundary](https://github.com/drashtishah/simtick/commit/b47ae07) as well. Another pass with the revised scheduling helper and the strengthened precision cases also caught 25 of 25. The timing mutations differ between passes. These are targeted selections, with no claim of complete mutation coverage.

## Formal and cross-platform checks

[5599292](https://github.com/drashtishah/simtick/commit/5599292) extracted the signal calculation. The [first GitHub run](https://github.com/drashtishah/simtick/actions/runs/49715034193) passed the Linux and macOS suites. The original all-interval Kani attempt stalled during propositional reduction and reached the job’s 15-minute limit. No proof followed from that attempt.

[The revised check](https://github.com/drashtishah/simtick/commit/b7bbf11) separates the decision to trade from availability of the observation. The two Kani 0.68.0 obligations cover all unsigned 32-bit dates and lags given a scheduled flag, then the combined calendar for closes 0–255, intervals 1–255 and every unsigned 32-bit lag. The bounds and excluded parts are in [the verification guide](../../../verification/README.md#which-month-may-supply-the-signal). A fresh reviewer checked the decomposition. Both obligations ran in the [hosted timing job](https://github.com/drashtishah/simtick/actions/runs/49717376373/job/153152319889).

Use the [test commands](../../../tests/README.md) and [CI workflow](../../../.github/workflows/verify.yml) to reproduce the suite. The cross-platform reference compares selected numeric and timing outputs to the original Intel Mac run within explicit tolerances. Byte-exact replay remains build-dependent. No new Lean theorem was needed for this change. The existing proofs and Kani check different statements.

## Final verification

The [combined run at b7bbf11](https://github.com/drashtishah/simtick/actions/runs/49717376373) passed on Linux and macOS. Kani logged two successful harnesses and zero failures. Local checks on Intel macOS included Rust 1.93 formatting and Clippy, 80 default tests, the separate release calibration, five Python base tests, four delayed-account tests and the 3,328-value fee comparison. Both earlier local 64-history studies passed hash checking and market regeneration. The original 0.2.0 binary was used to replay that version. The 0.2.1 calculation still replays exactly. A new source digest means an existing baseline from older sources must be rerun before a new fee comparison.
