# Verification by failure mode

Run from the repository root with a current Rust toolchain and Python 3.8 or later.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
cargo build --locked --example capacity --example vintages
SIMTICK_PROFILE=debug python3 -m unittest discover -s research -p 'test_*.py' -v
python3 verification/oracle.py -v
python3 verification/delayed.py -v
python3 verification/cost_sensitivity.py
cargo test --locked --release --test calibration -- --ignored --nocapture
```

| Check | What it can catch |
| --- | --- |
| [Markets](market.rs) | Wrong charge, changing the past, reversed phase growth, unaligned shocks or missing covariance. The fixed-seed 10,000-month diagnostic targets the model's stated log-shock moments. |
| [Unit examples](../src/units.rs) | Confusing a holding with turnover, using a fee rate as a cap or deducting a return from NAV. Run the positive example and the three compiler rejection cases with `cargo test --locked --doc`. |
| [Research library](../research/README.md) | Mislabelled data, failed numerical checks, corrections reaching earlier fills, sensitivity to one path and replay that silently redraws a holdout. |
| [Sector portfolios](sector_portfolio.rs) and [CLI checks](../research/test_sector_neutral.py) | A cross-sector cutoff, an empty eligible sector, drift mistaken for active weight, rounding gains, or fees counted in gross returns. |
| [Portfolios](portfolio.rs) | Weights that fail to sum to one, incorrect redistribution, disappearing allocations, fees and trades credited to the wrong period. Includes generated cases with proptest. |
| [Experiments](experiment.rs) | Unannounced changes, duplicate seeds, timeline mismatch and incorrect paired uncertainty. |
| [CLI](cli.rs) | Broken handoffs, tampering, misleading filters, invalid findings, inconsistent standalone markets or failed replay. |
| [Previous releases](compatibility.rs) | Broken replay of a [0.2.1 search, 0.2.1 scenario or 0.3.0 reproduction](fixtures/README.md), or missing uncertainty reported as zero. |
| [History](history.rs) and [reproduction](management.rs) | A damaged row hiding other attempts, lost source records, inherited findings or new runs written into an older run. |
| [Comparisons](compare.rs) and [archives](export.rs) | Misaligned seeds, false equality across units, missing market files, overwritten destinations or lost answers. |
| [Independent Python calculations](../verification/README.md) | Disagreement with exact fractions, an exhaustive cap calculation or independently computed paired statistics. |
| [Lean 4](../verification/lean/README.md) | Errors in selected mathematical identities over exact natural numbers. |
| [Delayed account](../verification/delayed.md) | A trade using the wrong close despite a plausible signal label, including a scheduled month with no available signal. |
| [Search](search.rs) | A lost candidate, incorrect ranking, corrupted selection or overlap between discovery and holdout. Covers both preferred directions and a huge common control. |
| [Recovery](recovery.rs) | Misfiled failure reports, late simulation failure, blocked review writes and inconsistent evidence with recomputed hashes. |
| [Interactions](interactions.rs) | A wrong company or decision month hiding behind valid weights, incorrect fees and a change of share denomination altering an invariant strategy. |
| [Calibration](../verification/calibration.md) | Standard errors inconsistent with known analytic targets or observed variation across independent batches. The larger test runs separately. |
| [Kani](../verification/schedule.rs) | An early or missed observation in the production signal calendar. This harness covers the helper in isolation. |

## Why test combinations?

Following [NIST SP 800-142](https://csrc.nist.gov/pubs/sp/800/142/final), test interacting inputs together. All 156 combinations fit in a quick test. The first 144 span three weighting rules, two selection counts, two cap choices, three signal delays, two rebalance intervals and two fee levels. The other 12 apply all schedules and fees to independent sector rankings without global caps or cutoffs. For seed 7, issue twice as many Kiln shares at the start. The opening quote falls from $24 to $12. Double shares and half prices cancel in market value and price relatives. Compare all records, and independently check the actual stock IDs. A raw-price rule serves as a negative control. The fixture assumes that price-sensitive rules stay out of the invariant group and that no near tie straddles the cutoff.

The [CI workflow](../.github/workflows/verify.yml) runs the Rust and Python checks on Linux, macOS and Windows. A fixed Intel Mac reference checks July’s market shock, Kiln’s price, the signal date and closing NAV within explicit tolerances. This detects drift in one path. It gives no guarantee of byte-identical archives across platforms. The larger calibration runs on Linux.

## Mutation testing

With [cargo-mutants](https://mutants.rs/) installed, exercise the selected arithmetic and comparison operations in an isolated copy.

```sh
cargo mutants -f src/backtest/mod.rs -f src/generator/mod.rs -f src/experiment.rs \
  -F 'replace (\*|/|-|\+|!=|%|\+=) with .* in (run|value_company|generate|Plan::validate)$|delete field phase' \
  --no-shuffle --timeout 45
```

On the initial implementation, version 27.1.0 of the tool tested 66 selected changes. Two escaped detection. One removed the opening phase label and one reversed the sales growth rate. After adding [the regression case](market.rs), rerunning the targeted set caught all 66. The count can change as the code evolves. This run preceded the signal-delay and precision additions. It covers a subset of the code.

On [the 0.2.0 build](https://github.com/drashtishah/simtick/commit/d48d6cf), the tests caught all 23 changes in a second selection. Fourteen altered the calculations for sample standard deviation and Monte Carlo standard error. Two forced a scheduled rebalance to happen always or never. Seven altered fee comparisons, market and seed matching, or the subtraction that measures how the cap effect changes with fees. The command below targets that historical revision. For the current calendar, use [timing and selection mutations](#timing-and-selection-mutations).

```sh
cargo mutants -f src/backtest/mod.rs -f src/analysis/mod.rs -f src/cli/sensitivity.rs \
  -F 'replace (/|-) with .* in (summarize|sensitivity)$|replace match guard m %|replace (==|!=) with .* in (at_cost|sensitivity)$' \
  --no-shuffle --timeout 45
```

## What a passing result means

The checks exercise the stated assumptions. Another economic model may produce different results. See [the research notes](../docs/research/README.md) before interpreting a comparison.

## Timing and selection mutations

Use a disposable checkout. The in-place option temporarily changes the Rust files. Include the binary tests for the ranking boundary as well as the CLI and portfolio tests.

```sh
cargo mutants --in-place -f src/cli/search/design.rs -f src/cli/search.rs -f src/backtest/schedule.rs \
  -F 'in (Search::winner|fresh_seeds|signal_month|observation)$|replace (Search::winner|fresh_seeds|signal_month|observation) ->' \
  --no-shuffle --timeout 25 -C '--bin=simtick' -C '--test=search' -C '--test=interactions'
```

See [the review](../docs/reviews/2026-12-16/testing-expansion.md) for the two mutations that initially survived and the follow-up.

## Research audit mutations

At [99826b9](https://github.com/drashtishah/simtick/commit/99826b9), run in a disposable clean copy because `--in-place` temporarily changes the sources.

```sh
cargo mutants --in-place -f src/numeric.rs -f src/backtest/rules.rs -F 'replace (\*|/|-|\+|\+=|<=|&&|!=) with .* in (Sum::add|product|resolve_cutoff)$' --no-shuffle --timeout 25 -C '--test=portfolio' -C '--test=experiment' -C '--test=audit'
```

Of 27 selected mutations, tests caught 25. Replacing `end += 1` by `end *= 1` timed out because a tie group could no longer advance. Replacing `start + 1` by `start * 1` survived. Starting at the leader adds a comparison of that finite positive score with itself, then advances to the same index, so the latter change is behaviorally equivalent. This is a targeted sample. [Four additional hand-injected faults](../docs/reviews/2026-12-16/verification.md) that escaped the original suite now fail [specific regression tests](audit.rs).
