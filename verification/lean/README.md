# Checking the arithmetic

From the repository root, use [Lean 4.12.0](https://github.com/leanprover/lean4/releases/tag/v4.12.0) with its bundled core library.

```sh
lean --version
lean verification/lean/Simtick.lean
```

A successful check of the file reports that all four theorems are independent of axioms and exits with status zero.

## Portfolio capacity

Express every weight, the cap and the target in the same whole units. In basis points, three holdings capped at 3,000 each can carry at most 9,000 of the 10,000 needed for full investment. `capped_total` proves the bound for any list. `infeasible_cap` rules out reaching the target when combined capacity falls short. These results concern a single allocation. They say nothing about weights after prices move.

## Carbon charge

Use a positive common denominator called `scale` for the fraction passed to customers. In the [illustrative factory example](../../docs/research/synthetic-markets.md), 1,000 tonnes at $50 per tonne costs $50,000. Passing on 80 out of 100 leaves the company paying $50,000 × 20 / 100 = $10,000. Passing on 20 leaves it paying $40,000.

`split_charge` proves that the two shares add up to the gross charge. `absorbed_cost` proves that increasing pass-through cannot increase the company's share at the same gross cost. Both compare amounts multiplied by the common denominator to avoid rounding.

Lean checks these mathematical statements over exact natural numbers. The proofs do not verify the Rust implementation, floating-point rounding, or the economic assumptions.
