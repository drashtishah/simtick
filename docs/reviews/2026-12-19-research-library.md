# Research library review

19 December 2026 · [Simtick base 47455d5](https://github.com/drashtishah/simtick/commit/47455d5fc2d3131740d3a9b1386408f3fcb7212f) · 0.10.0

## What can a researcher do with the engine today?

The review covered the new [eight-project library](../../research/README.md), launcher, acceptance tests, [account size example](../../examples/capacity.rs), coverage rules and CI changes. The Rust generator, portfolio methods, fit, selection, replay and account internals remain unchanged. The examples use local assumptions and existing registered methods. They cannot establish investment performance.

We searched practitioner studies, job descriptions and researcher questions before designing the exercises. The [feature list](../../research/features.md) links the outside requests to the missing capabilities. No interview, statistical survey or claim of institutional adoption is implied.

Each author declared their control, change, metric, sample and hurdle before examining the case. Fixed seeds run from 61001–61012 for signal delay, 62001–62012 for resets, 63001–63012 for sector risk, 64001–64012 for currency, 65001–65012 for earnings yield and 66001–66012 for discovery. A frozen winner receives 16 additional paths. Capacity is deterministic. The ASUR case reuses the already reviewed 2025 panel only to reproduce a result. The exercise thresholds are illustrative.

## Independent challenges

Separate Codex researchers designed the paired signal and risk projects. A fresh portfolio reviewer read the blind questions, compared plan inputs and reconstructed fees, portfolio values and results for 48 baseline pairs and 72 challenge pairs. A numerical skeptic separately checked the two remaining portfolio designs and the capacity example. Their high-precision share calculation agreed with both arms of 76 pairs to within 1.4 × 10⁻¹⁵ NAV units. A third reader checked the launcher and independently recomputed discovery and holdout outcomes from saved accounts.

| Exercise | Independent challenge and disposition |
| --- | --- |
| [Signal delay](../../research/projects/signal-delay/) | Seed 61001, month 7. Both books suffer the price shock. The delayed signal uses month 6 and restores Rift at 21.277%. Removing charges produces twelve ties. The 22.5% limit never binds. The clock is whole-frame only. |
| [Trading costs](../../research/projects/rebalance-cost/) | Seed 62010 saves 4.918 bp of starting NAV in fees and trails by 29.655 bp in net return. Removing fees preserves trades. Simultaneous changes to fee and schedule fail validation. |
| [Sector risk](../../research/projects/sector-shock/) | Reversing the sector hit reverses the measured benefit. On seed 63002 Etched rises from 20% to 22.275% between resets. Clarified the difference between reset and continuous limits. |
| [Currency](../../research/projects/fx-attribution/) | Reconciled all three local, FX and product contributions on 64001 at the first close. Reversing EUR drift changes the sign. Neither leg prices a currency hedge. |
| [Value](../../research/projects/earnings-yield/) | Independent weights are 11, 6, 3 and 1 parts of 21. The engineered industry selection persists with fixed multiples. Moving the downturn to healthcare reverses all twelve differences. |
| [Selection](../../research/projects/rule-selection/) | The declared 20% cap won discovery by 18.4 bp over the runner-up. A diagnostic deletion of 66012 changes the winner. The first selected holdout gained 4.663 points. The first full launcher test lost 0.775 point on a new draw. Keep both visible and treat all subsequent runs as software tests. The worked replication reproduces the original comparison. |
| [Capacity](../../research/projects/capacity/) | A trade of 0.125 opening NAV faces a limit of 0.05 in the large account. The remainder cancels. Both books fill when the ceiling rises to 25%. Reversing the last move reverses which account comes out ahead. No initial funding or liquidation trade was modeled. |
| [Passenger proxy](../../research/projects/passenger-proxy/) | ASUR mean fitted error is 3.189 points against 2.027 for the previous quarter. Clarified that GDP is observed contemporaneously and generally released later. See the [primary source checks](2026-12-18-exposure.md). |

### Code review and fixes

The independent Google Antigravity CLI pass used public excerpts at the base revision from the search, fill, backtest and analysis code. It had no access to the unpublished launcher or local runs. It flagged unit mismatches, sensitivity to tied scores and terminal fees, basket-wide scaling and cancelled residuals. These are documented and tested where applicable. The first holdout was drawn by the engine after selection. We rejected the suggestion of deterministic reuse after inspecting `fresh_seeds` and the two distinct saved selections. Distinctness is scoped to a declaration. Previously tested windows elsewhere remain an open issue.

The proposed zero-order failure did not reproduce on a flat window. The loop skips absent orders. The engine rejects an unrepresentable positive fill. On a one-step perturbation above a price of one, one side of an approximately 5.55 × 10⁻¹⁷ NAV trade rounded away. This limits exact conservation claims at machine precision. It did not affect the examples. An initial endowment is free, requested opening buys and liquidation are separate constraints.

The launcher reviewer found that a missing capacity executable could interrupt a batch after drawing a holdout. We moved dependency and input checks ahead of the first portfolio run and selection to the end. Added a separate capacity executable checksum because the engine source digest excludes examples. Check the saved selection on verification without redrawing. New directories are required to protect prior evidence. A failed batch can still leave partial data. The [feature list](../../research/features.md) tracks safe resume and cross-project reuse.

A final Codex reviewer checked the fixes, prerequisites, example paths and three-platform CI wiring. We moved local output examples under the ignored project directory, clarified the two build targets and tested both the changed example checksum and the order of execution.

### Verification

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --bin simtick --example capacity
SIMTICK_PROFILE=debug python3 research/test_library.py -v
python3 verification/test_methods.py -v
cargo test --locked --lib --bins --tests -- --list | python3 verification/methods.py --rust-tests
```

Formatting and Clippy passed. All 226 ordinary Rust tests passed. The separate release calibration was unchanged and was outside this review. The launcher tests exercised all eight cases, altered saved files, duplicate destinations, a custom null, invalid settings and order-size reversals. The `account_size` and `project_replay` records bind the new example, application inputs and tests to their claims. The register now tracks Python files in the library and every JSON declaration under its projects directory. The trusted source for any new research assumption remains its own methodology review.

## Reviewed checkpoint

[c76d450](https://github.com/drashtishah/simtick/commit/c76d45029e855c047acd21352288f8e245a1af0d) contains the library, feature requests, order-size wrapper, tests and fixes above. All four library tests and ten register tests passed. The 41 method records matched their fingerprints and compiled checks. The examples use the existing 0.10.0 engine and do not change its generator or account defaults.
