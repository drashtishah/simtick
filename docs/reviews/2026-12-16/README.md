# Simtick research audit · 16 December 2026

**Decision.** A 40% monthly stock cap reduced average weight concentration in all 64 fictional histories in the teaching experiment. It improved net return in 30. This evidence supports a claim about portfolio weights. It cannot establish lower investment risk, better expected returns or a real-world probability.

Nine independent GPT-6.3 Astra reviewers inspected [the original engine](https://github.com/drashtishah/simtick/tree/ca97822). Each report describes **that revision**. It includes a question, implementation references, literature or a verification method, calculations, reproduction steps and limits. Additional reviewers challenged the fixes, primary references, and presentation of the findings. The revised Rust executable was checked at [7a5ee7e](https://github.com/drashtishah/simtick/tree/7a5ee7e). See the [earlier review record](../2026-12-16-engine.md) for the original Google review scope.

## What each reviewer checked

The [follow-up testing review](testing-expansion.md) tracks the new search command, fault injection, calibration, cross-platform checks and calendar verification. See also [the original selection and denomination probes](search-and-units.md).

The [search verification review](search-verification.md) shows how an ambiguous record could pass replay, how the reader changed and which historical runs still work.

The [architecture review](architecture.md) follows one company through the Rust modules and compares two edits against the same saved experiment.

The [naming review](naming.md) looks at where a beginner might confuse a company with a sales shock or the two sides of a comparison. The [follow-up](naming-refactor.md) walks through a $100 portfolio and checks earlier runs after the renames.

The [Rust upgrade](rust-upgrade.md) checks the shared toolchain, how Simtick tracks it in saved runs and whether earlier results still replay.

The [experiment management review](experiment-management.md) traces 0.3.0 through older file formats, matched comparisons, private archive copies and a new reproduction record.

The [type safety review](type-safety.md) checks 0.4.0 against earlier accounts, tests which mistakes Rust rejects during compilation and explains where validation still matters.

The [redundancy review](redundancy.md) counts unused replay checksums, tests a shortcut that misses a damaged manifest and identifies repeated rules and test setup.

Paths in this table start at the repository root. The links go to the detailed reviews.

| Review | Implementation and tests | Evidence and disposition |
| --- | --- | --- |
| [Economics](economy.md) | `scenarios/carbon.json`, `src/scenario/mod.rs`, `src/generator/mod.rs`, `tests/market.rs` | Checked units, pass-through, capitalization, timing and floor against 52 high-precision valuations. Fixed a false profit and a spurious floor warning. |
| [Sampling](sampling.md) | `src/generator/draws.rs`, revenue recursion, scenario alignment, market and experiment tests | Recomputed factor covariance, lognormal means and a 10,000-seed null. Market mean 1.109235 versus predicted 1.109576, 0.42 standard errors apart. |
| [Strategy rules](rules.md) | `src/backtest/rules.rs`, `tests/portfolio.rs` | Independent decimal allocation over 936 decisions. Fixed cutoff instability and underflow. |
| [Accounting](trading.md) | `src/backtest/mod.rs`, transaction costs, portfolio and phase tests | Reconciled 1,824 values using fractional shares. Fixed false gains after extreme reversals and two summation problems. |
| [Measures](metrics.md) | `src/analysis/mod.rs`, `tests/experiment.rs` | Checked all five measures, phase boundaries and uncertainty. Fixed a wrong-sign mean, range problems and misleading total losses. |
| [Experiments](experiments.md) | `src/experiment.rs`, `src/cli/sensitivity.rs`, experiment and CLI tests | Checked controlled changes, matched seeds, fees and inference. Added guards for unresolved effects and a comparison with two trading strategies. |
| [Evidence](evidence.md) | `src/cli/{archive,run,io,query}.rs`, `tests/cli.rs` | Cross-build replay, regeneration, incomplete projects and failures. Added build identification, market regeneration and failure recovery. |
| [Agent interface](cli.md) | `src/cli/{examples,guidance,inspect,mod,review}.rs`, `src/{main,lib,error}.rs`, CLI tests | Checked 1,152 contributions, JSON and guidance. Fixed unedited answers, stale citations and incomplete history. Added an attribution warning. |
| [Verification](verification.md) | All four original Rust test files, `verification/{oracle,cost_sensitivity}.py`, `verification/lean/Simtick.lean` | Independent reconstruction, fault injection and scope of proof. Added detection for four previously surviving faults. |

This inventory covers all 20 production Rust files at the starting revision. [Build provenance](../../../build.rs), [numerical helpers](../../../src/numeric.rs) and [new](../../../tests/audit.rs) [tests](../../../tests/evidence.rs) were reviewed during follow-up. File coverage says where reviewers looked. It does not measure branch coverage or prove that all defects were found.

## Findings that changed the code

**Eligibility.** A carbon bill that exactly consumed Forge’s $500,000 profit left a tiny positive amount. A 50% cap turned that residue into half the portfolio. Repeal produced a false 25.5025 ending NAV. [17a2929](https://github.com/drashtishah/simtick/commit/17a2929) treats cancellation close to the scale of those flows as zero. A fresh reviewer found a second case at 98.75% pass-through. [39e5dbb](https://github.com/drashtishah/simtick/commit/39e5dbb) accounts for rounding the fraction against the whole bill. The [boundary convention](../../../src/generator/README.md#numerical-boundaries) can classify tiny genuine profits as zero.

**Selection.** The skeptic found different final digits in two theoretical yields of 1/12. A one-slot rule switched six times, changing one seed’s return by 2.961 percentage points. [8385cfb](https://github.com/drashtishah/simtick/commit/8385cfb) anchors each tie group at its largest score and breaks cutoff ties by ID. Raw scores determine weights. Closely spaced genuine differences can tie. A fixed anchor avoids chaining adjacent ties.

A separate Antigravity review by `gemini-4-neon-medium` read the diff from `ca97822` to `8385cfb`, the generator and rule files, their READMEs and both test files. It found no defect and proposed a three-way cutoff test with a tight cap. [6ca82c1](https://github.com/drashtishah/simtick/commit/6ca82c1) verifies that the two selected names are reordered by raw score before redistribution. Neon did not review the whole repository or later changes.

**Accounting and uncertainty.** [862bd8a](https://github.com/drashtishah/simtick/commit/862bd8a) rejects loss of precision in holdings and compensates sums. After the large-universe follow-up in `39e5dbb`, a 230,000-stock full switch gave turnover 0.9999999999999999. [29e7add](https://github.com/drashtishah/simtick/commit/29e7add) and [6e9c004](https://github.com/drashtishah/simtick/commit/6e9c004) correct mean and dispersion calculations and screen unresolved net returns. The first screen also rejected an ordinary 20-year shared history. The revised check accepts it and recovers the expected −1.607143 percentage point annual-charge effect. [The screen](../../../src/analysis/README.md#precision-limits) is a heuristic. Arbitrarily extreme or poorly conditioned formulas can still lose significant digits.

**Evidence.** [99826b9](https://github.com/drashtishah/simtick/commit/99826b9), [82db59d](https://github.com/drashtishah/simtick/commit/82db59d) and [7a5ee7e](https://github.com/drashtishah/simtick/commit/7a5ee7e) distinguish checksums, rebuilding from seeds and replay on saved markets. A fresh review found an unresolved fee interaction despite two well-separated arm effects. The comparison now considers all four returns. A baseline reused for fees must match source and target and replay successfully. The unsigned manifest cannot establish authenticity. Build flags and compiler identity are outside the source digest. Use the original executable for exact replay of earlier studies, including prompts.

## What survived independent challenge

The research director challenged “the cap worked.” Across three example histories, mean HHI fell 0.10464, while two histories had lower returns and deeper drawdowns. On seed 19 in month 10, Kiln reached 41.34% before the scheduled trade and 40% after it. A monthly reset cannot enforce a continuous cap. The findings drove narrower wording and a check for trading controls. The two reviewer tasks draw on [Shull, Rus and Basili’s perspective-based reading](https://www.cs.umd.edu/~basili/publications/journals/J79.pdf). [Zheng et al.](https://arxiv.org/abs/2311.10054) found no general accuracy gain from persona labels in factual question answering. Require concrete tests and evidence for every judgment.

Rebuild the teaching study with `example cap`, 10 basis points on both sides, seeds 1 through 64, monthly decisions and mean holding-period HHI as primary. The revised executable regenerated all 64 original markets byte for byte. Both runs passed 324 file checks each and replayed on their respective executables. Maximum absolute change across all full-period measures was 1.33 × 10⁻¹⁵. Mean paired HHI change was −0.109736 with Monte Carlo SE 0.001052. The capped portfolio underperformed in 34 histories, had a loss in 10 and experienced deeper drawdown in 25. Mean net return difference was −0.2273 percentage points.

For the separate 0 versus 25 basis point experiment, the average fee interaction was −1.61378 basis points. The immediate market control needs practically no trading. Delaying both signals one month changed the count to 33 positive and 31 negative. [The fee lesson](../../lessons/cost-sensitivity.md) explains why generalizing the sign would be a mistake.

## Recheck the evidence

Run from the repository root. For old studies, first identify the matching build. The research runs used locked dependencies on x86_64 macOS. No cross-platform agreement was tested.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
python3 verification/oracle.py -v
python3 verification/cost_sensitivity.py
lean verification/lean/Simtick.lean
```

- 64 Rust tests passed, including generated cases. Five Python checks passed. [eda5fb0](https://github.com/drashtishah/simtick/commit/eda5fb0) checks 3,328 NAVs from saved market inputs independently. Largest discrepancy on rerun was 1.11 × 10⁻¹⁵. Changing one intermediate NAV in either arm while leaving the reported pair untouched failed the check.
- [865bc14](https://github.com/drashtishah/simtick/commit/865bc14) caught all four deliberate faults in the [verification review](verification.md). The separate [mutation run](../../../tests/README.md#research-audit-mutations) caught 25 of 27 selected changes, with one timeout and one behaviorally equivalent survivor.
- Lean 4.12.0 checked four exact statements about capacity and the bill split. Those proofs exclude Rust and floating-point behavior.
- The [sampling recipe](sampling.md#reproduce-from-the-repository-root) and four example plans also passed on the updated code. All 15 distinct stored market files regenerated and all 12 pairs replayed. The [agent workflow](../../../src/cli/README.md) gives the commands.

**Open research risks.** A fresh source check confirmed the cited MSCI, NGFS, van Beek and Fabra–Reguant comparisons. The empirical electricity coefficient and an assumed share of a company bill have different units and meanings. Fixed multiples, pass-through, production, emissions, immediate information, free opening holdings and the 1% floor remain design choices. Realistic calibration, dependence across seeds, clustered volatility, tail behavior, market impact, default and out-of-sample strategy selection need separate evidence. See the [source guide](../../research/README.md).
