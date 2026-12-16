# Verification by failure mode

Run from the repository root with a current Rust toolchain and Python 3.8 or later.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
python3 verification/oracle.py -v
python3 docs/lessons/cost_sensitivity.py
```

| Check | What it can catch |
| --- | --- |
| [Markets](market.rs) | Wrong charge, changing the past, reversed phase growth, unaligned shocks or missing covariance. The fixed-seed 10,000-month diagnostic targets the model's stated log-shock moments. |
| [Portfolios](portfolio.rs) | Weights that fail to sum to one, incorrect redistribution, disappearing allocations, fees and trades credited to the wrong period. Includes generated cases with proptest. |
| [Experiments](experiment.rs) | Unannounced changes, duplicate seeds, timeline mismatch and incorrect paired uncertainty. |
| [CLI](cli.rs) | Broken handoffs, tampering, misleading filters, invalid findings, inconsistent standalone markets or failed replay. |
| [Independent Python calculations](../verification/README.md) | Disagreement with exact fractions, an exhaustive cap calculation or independently computed paired statistics. |
| [Lean 4](../verification/lean/README.md) | Errors in selected mathematical identities over exact natural numbers. |

## Mutation testing

With [cargo-mutants](https://mutants.rs/) installed, exercise the selected arithmetic and comparison operations in an isolated copy.

```sh
cargo mutants -f src/backtest/mod.rs -f src/generator/mod.rs -f src/experiment.rs \
  -F 'replace (\*|/|-|\+|!=|%|\+=) with .* in (run|value|generate|Plan::validate)$|delete field phase' \
  --no-shuffle --timeout 45
```

On the initial implementation, version 27.1.0 of the tool tested 66 selected changes. Two escaped detection. One removed the opening phase label and one reversed the sales growth rate. After adding [the regression case](market.rs), rerunning the targeted set caught all 66. The count can change as the code evolves. This run preceded the signal-delay and precision additions. It covers a subset of the code.

## What a passing result means

The checks exercise the stated assumptions. Another economic model may produce different results. See [the research notes](../docs/research/README.md) before interpreting a comparison.
