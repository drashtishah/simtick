# Sector matching in Simtick 0.11.0 · 19 December 2026

Base [024916fa4da20a456e8a7e19c2a716cb639862d1](https://github.com/drashtishah/simtick/commit/024916fa4da20a456e8a7e19c2a716cb639862d1). The proposed diff adds a native weighting rule, static and dynamic validation, one sector exposure history, a CLI example, a new synthetic project, replay compatibility, a method record and tests. The monthly price generator, accounting calendar, cost formula, sampling law and existing weighting choices are unchanged.

## What we tested

Can a researcher isolate a within-sector choice by matching the sector allocations at each reset? The previous version rejected the new weighting declaration. A global top-two screen would select both metals producers here. A global cap cannot express how much to invest in health.

Before the run, we specified one deterministic three-month USD path on seed 67001. Both accounts use positive earnings yields and rebalance every two months to 60% metals and 40% health at 10 bp per unit of turnover. The only treatment is keeping one name per sector instead of up to two. We predicted a zero active gross return in the first sector shock and a shortfall of more than four percentage points in cumulative net return when the largest metal holding alone absorbs a charge. The [brief](../../research/projects/sector-neutral/README.md) records the exact calculation, source locators, inputs, counterexamples and limitations.

## Independent readings and decisions

- **Source review.** A separate researcher compared MSCI sector-weight normalization, S&P dividend selection, the AQR within-industry long–short paper, and Ehsani, Harvey and Li on long-only signal adjustment. The first two give closer construction precedents. The others probe the scope of the claim. We checked the relevant passages. We deliberately fail an uninvestable sector. The sources allow different exceptions. None supplies our percentage split or simulated outcomes.
- **Google CLI, Gemini 4 Neon Medium.** The independent pass read only public base excerpts of the backlog, rules, monthly account, experiment and attribution code. It flagged the risk of silently transferring a shortfall into another sector, assuming the target persists between trades, and scaling a later monthly difference by the wrong opening capital. We reject simultaneous global cutoffs or caps, require each sector to be investable at a signal and report actual pre-trade and closing holdings. Both arms earn on their own prior capital. This was a design review of the public base, without the unpublished diff.
- **Numerical skeptic.** The reader checked the proposed implementation, input and output independently. The month 2 sale of health and purchase of metals each represent 3/55 of NAV. Both pay 0.000048 NAV. The month 3 gap is −5 percentage points on 0.879952 capital, or −4.39976 points over three months. Reversing the burden gives +4.39976. A 9e−13 surplus in the supplied weights created a false gain on a flat monthly path and failed attribution. The regression failed before the fix. We now normalize accepted rounded inputs. A growth rate of 1e16 produced a raw gap of 4 despite an unresolved comparison. Both sector inspection fields now use the same precision decision.
- **Engineering reviewer.** Tested the updated CLI, reporting, transitions and the library against five earlier 0.10.0 examples. Found that multiplying normalized group weights can still leave a one-bit residual on each close. Reproduced with a 3× multiple on Ore and flat monthly resets. Testing allocations in 0.1 percentage point steps then exposed a second rounding error at 19.8% metals when rounding the sum before subtracting the unit budget. We include the budget inside the compensated sum and reconcile on the largest selected holding. The reader also found that a positional array passed as a sector rule and a multiline sector name could insert a heading in the report. We require named fields and escape labels while keeping original evidence. Catalog tests now link all three relevant briefs to feature 2.
- **Research director.** Checked the matched path and the opposite result. Requested a fourth month after portfolio weights diverge. We kept the charge fixed and lowered both health prices 20%. Starting health weights 8/17 versus 4/9 give −4/765 gross active return before the reset. The test separates fees and confirms the reset restores the budgets. Eligibility requires a positive score. The declared count is an upper bound.

## Verification and remaining work

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --bin simtick --example capacity --example vintages
SIMTICK_PROFILE=debug python3 -m unittest discover -s research -p 'test_*.py' -v
python3 verification/sector_sensitivity.py
cargo test --locked --release --test calibration -- --ignored --nocapture
cargo test --locked --lib --bins --tests -- --list | python3 verification/methods.py --rust-tests
python3 verification/test_methods.py -v
```

The new `sector_matching` entry binds the numerical claim, the example, tests and implementation. The reviewed source files are shared. The other affected fingerprints cover existing weighting, eligibility, precision, scheduling, fees and attribution, CLI modes and compatibility, company exposure and project replay. Their earlier verdicts and references remain in place. The build now includes the embedded example in its source digest. Older native runs can be verified under the existing generator rules. Exact library batches still require the executables recorded in their index.

The demonstration isolates concentration for two fixed sectors. A static positive P/E ratio locks in the rank on this path. It provides no estimate of a return premium, beta exposure or protection under different company shocks. Missing sectors, changing classifications, a time-varying benchmark and simultaneous name caps require explicit policies. See the [feature queue](../../research/features.md).

Local validation passed 230 Rust tests, the separately invoked release calibration, 37 research tests, four schedule checks, six rational-account checks and the sector sensitivity check. The 999-allocation flat-price sweep passed. All 43 method records and ten register tests passed. The register changes one claim inventory entry and refreshes 18 shared fingerprints. Using the retained 0.10.0 writer with the new reader, `verification/compatibility.py` verified, replayed and regenerated 11 ordinary runs, replayed three search runs and left all 282 evidence files unchanged. The two earlier library report formats also replayed with their original executables.

## Git checkpoint

[cc9cba2d329df29dbf047d06e0e5feeefdfd1ddb](https://github.com/drashtishah/simtick/commit/cc9cba2d329df29dbf047d06e0e5feeefdfd1ddb) contains the engine, CLI, study, tests and method register. The documentation follow-up connects the new case to the main guide, roadmap and test matrix. Existing experiments retain their original inputs.
