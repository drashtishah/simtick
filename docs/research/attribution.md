# Which stocks and fees explain a saved result?

Run `simtick attribution --run ID` for a saved rule or scenario study. Add `--against SECOND_ID` to compare two studies in the same project. Both commands read the evidence without changing it. They verify hashes, replay portfolios on saved prices and regenerate markets from the plan and seeds. They require evidence that this build can reproduce. Keep a trusted copy of the original manifest if provenance matters. An internally consistent rewrite of the whole experiment could still pass.

## Read one seed first

Each row in `overall.seeds` and `phases[].seeds` contains a `first` study with its control, variant and effect. The effect is variant minus control. With a second study, `change` is the second effect minus the first for that seed. Each interval's `summary` describes the net return effect or, with two studies, its change. Each seed gets one vote. For a concentration study the declared `plan_primary` stays visible and this report explains net returns only.

Two studies must share the primary measure, exact seed set, ordered phase names and durations, and identical market bytes for each corresponding arm. The seed order may differ. Scenario comparisons can have separate control and variant markets. A changed variant market alone breaks the match. Matching markets leaves room for multiple rule differences. Inspect both plans before attributing a change to fees.

A phase from close 1 through close 2 starts with holdings after trading at 1. It includes the price move to 2 and the trade and fee at 2. The opening endowment at zero is free. For an interval beginning at close s, the contribution of one stock is

```text
sum over closes t after s through the end of
    (NAV[t-1] / NAV[s]) × weight[t-1] × (price[t] / price[t-1] − 1)
```

NAV is the account value after fees. This is the absolute attribution identity in [Andrew Scott Bay Frongello, *Attribution Linking: Proofed and Clarified* (2002), p. 57](https://frongello.com/support/works/jpmfall2002.pdf#page=4). The two-period equation is `Q₁ + (1 + R₁) Q₂`. Simtick applies it separately to each account and then subtracts the linked contributions. This convention assigns later gains according to how much was still invested. Other decompositions of a relative return can divide the interaction differently.

- `opening_weights` are fractions. `absolute_trades` adds the absolute changes from drifted to target weights by stock. Half their total equals one-way turnover.
- `fees` and `last_close_fee` are positive charges in original NAV units, starting from one. The latter is already included in fees. `cost_return` equals minus fees divided by the interval's opening NAV.
- Stock contributions plus `cost_return` reconcile to the net return. All three use fractions of interval opening NAV. Multiply a difference by 10,000 for basis points. Compound the phase growth factors of each account separately before subtracting returns.

## A two-month check

Kiln and Loom start at 24 and 6 million. Kiln doubles in month one. Loom doubles in month two. The uncapped market doubles overall. A 50% cap resets to equal holdings at both closes. With free trades the capped account grows from 1 to 1.5 to 2.25. Its advantage is 0.25.

At 100 basis points each reset trades one sixth of pre-trade value one way. The first fee is 0.0025. Month two begins with 1.4975 and earns 50% before the last fee of 0.00374375. Capped wealth ends at 2.24250625. The advantage shrinks by 0.00749375, or 74.9375 basis points. Fees account for 0.00624375. The other 0.00125 is the smaller gain on Loom because the first fee reduced invested wealth. Adding the two phase changes of −0.0025 each would miss this result.

Reproduce the example and adverse cases from the repository root.

```sh
cargo test --locked --test attribution
cargo test --locked fee_guards_check_saved_markets_and_pair_files_after_verification
```

For a saved example using Bash and jq, compare the cap on the same one-month sector decline at two fee settings.

```sh
first=$(simtick example sector | simtick run - | jq -r .run_id)
second=$(simtick cost-sensitivity --run "$first" --cost-bps 100 | jq -r .second.run_id)
simtick attribution --run "$first" --against "$second"
```

The free control loses 2%. The free capped portfolio loses 1.68%. Its positive 32 basis point effect describes a smaller loss.

## Failure cases and limits

[Tests](../../tests/attribution.rs) move a phase boundary while preserving total duration, swap one seed, change a primary measure, alter only the scenario's variant market and rehash an incorrect phase record. The last edit passes the digest check and fails replay. [Fee comparison tests](../../src/cli/sensitivity.rs) also exercise the post-verification guards on actual files. A wrong seed is tested there because full replay rejects the altered pair earlier.

A concentration study can succeed even when two enormous returns round to a tie. Attribution refuses unresolved return differences using the [engine's precision screen](../../src/analysis/README.md#precision-limits) on the original arm levels, including all four for changes. Monthly attribution warnings, nonfinite terms and reconciliation errors above `1e-12 × max(1, |expected|)` stop the report. These checks can reject genuine large-scale ties and cannot certify every smaller difference. The report retains each seed and stock in memory. Start with a small experiment. Repeating deterministic paths provides no new evidence.
