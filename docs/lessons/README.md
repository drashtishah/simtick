# Follow the build

Each milestone links to a focused Git checkpoint. The explanations refer to the current code, which includes later revisions.

| Question | Walkthrough | Checkpoint |
| --- | --- | --- |
| How does a carbon bill change a share price? | [Work through two factories](../../scenarios/README.md) | [Market generator](https://github.com/drashtishah/simtick/commit/100f019) |
| Can a portfolio invest fully under a cap? | [Prove the arithmetic](../../verification/lean/README.md) | [Lean proofs](https://github.com/drashtishah/simtick/commit/ae6dcfe) |
| Why trade if the target weights are unchanged? | [Follow a rebalance](../../src/backtest/README.md) | [Portfolio engine](https://github.com/drashtishah/simtick/commit/23f5cf1) |
| How can we test one thing at a time? | [Define a paired comparison](../../src/analysis/README.md) | [Comparison checks](https://github.com/drashtishah/simtick/commit/81d1047) |
| How can a second agent verify a claim? | [Inspect, verify and replay](../../src/cli/README.md) | [CLI](https://github.com/drashtishah/simtick/commit/9d0d0d1) |
| What happens if the signal arrives late? | [Delay the decision](../../src/backtest/README.md#delay-a-signal) | [Timing](https://github.com/drashtishah/simtick/commit/a3defdc) |
| How much does an estimated effect vary? | [Read the paired uncertainty](../research/controlled-experiments.md) | [Monte Carlo precision](https://github.com/drashtishah/simtick/commit/ce9b74d) |
| Does trading cost change the cap's effect? | [Reproduce a 64-history experiment](cost-sensitivity.md) | [Interaction test](https://github.com/drashtishah/simtick/commit/f477940) |
| How does Rust know what 0.30 means? | [Trace the units in a trade](type-safety.md) | [Typed portfolio accounts](https://github.com/drashtishah/simtick/commit/b546f72) |
