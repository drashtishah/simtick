# Regional shocks and account currency

The original [international example](international.md) asks how a USD investor fares with three home markets. The regional example holds four fictional companies linked to the United States, Germany, Japan, France and the United Kingdom. The investor measures performance in EUR. Germany, France, the UK, EUR and GBP share one extra shock. A French customer can affect Thread's sales even though Thread reports in pounds.

## See a close

```sh
cargo build --locked
export PATH="$PWD/target/debug:$PATH"
work=$(mktemp -d)
simtick example regional > "$work/plan.json"
simtick validate "$work/plan.json"
simtick --project "$work/book" run "$work/plan.json" > "$work/run.json"
id=$(python3 -c 'import json,sys;print(json.load(open(sys.argv[1]))["run_id"])' "$work/run.json")
simtick --project "$work/book" inspect --run "$id" --seed 7 --month 1
simtick --project "$work/book" verify --run "$id" --regenerate
cargo test --locked --test regional
```

Under `scenario.generation.world`, change `base_currency` to USD, EUR, JPY, GBP or another currency with a declared quote. USD needs no quote and is the default. A currency can serve as the account unit without any local issuer. A new code requires a matching quote with opening USD per unit, monthly log drift, monthly log SD and loading. Check the units yourself. All currency paths, company exposures and response coefficients remain assumptions.

To isolate the regional effect, copy this example, remove only the `regional` entries and rerun the same seeds. To isolate currency, change only `base_currency` and update the question. Comparing the two built-in examples directly confounds company geography, factor exposure and account currency.

## Two common factors

[Kose, Otrok and Whiteman (2003), p. 1216](https://www.aeaweb.org/articles?id=10.1257/000282803769206278) distinguish global, regional and country-specific fluctuations. We take the distinction from the paper. Simtick uses independent monthly normal draws and chosen loadings. The paper's estimation procedure and dynamic factor model are outside the implementation.

A country or currency can add `"regional": {"group": "Europe", "loading": 0.6}`. Give each group a case-sensitive name of 1–48 ASCII letters, digits, underscores or hyphens. Each [stream](../../src/generator/international.rs) has a stable key. Domain 6 draws one independent R per group and month. The opening frame uses zeros. See `world.regional_z` alongside `world.global_z`.

For global loading a, direct regional loading b and independent private draw E, the standardized innovation is

`Z = a G + b R + √(1 − a² − b²) E`.

The [validator](../../src/scenario/international.rs) requires a²+b² ≤ 1. Omitting the group or setting b to zero preserves the previous single-factor draws. Private risk vanishes when the squared sum reaches one. Distinct members of the same group have correlation a₁a₂ + b₁b₂. Different groups share just a₁a₂. Negative loadings are allowed.

| Pair | Global part | Regional part | Expected correlation |
| --- | ---: | ---: | ---: |
| Germany and France | 0.25 | 0.36 | 0.61 |
| EUR and GBP | 0.09 | 0.36 | 0.45 |
| Germany and EUR | 0.15 | 0.36 | 0.51 |
| US and Germany | 0.30 | 0 | 0.30 |

Moving France to another group reduces the first correlation to 0.25. Reversing only the GBP regional loading changes the second to −0.27. These are correlations of innovations. The [historical check](dependence.md) supports testing alternatives and provides no stable estimate for these coefficients.

## Which money changes hands?

The quote Q is always USD per unit. The rate for one unit of a firm's currency H in account currency B is Q_H / Q_B. Input company amounts remain opening USD equivalents. The charge is always USD per tonne. Determine operating earnings, retained carbon cost and the local equity floor using the [existing valuation](international.md#where-currency-enters). Translate each resulting stock amount and price into the account unit at that close. Share counts and `stocks[].local` keep their own units. If the company and investor have the same currency and the company retains no dollar charge, the two conversions cancel. The engine skips that round trip to avoid introducing a random rounding difference.

[Bloomberg, p. 72, equations 2–4](https://data.bloomberglp.com/professional/sites/10/Index-Methodology-2019-07-10.pdf#page=72) gives the unhedged return identity. The [inspector](../../src/cli/inspect.rs) computes local return L, change F in Q_H / Q_B and interaction LF. The sum must recover the stock return in B at account precision, otherwise the inspector displays a warning. A flat dollar stock loses 1/11 in EUR when USD per EUR rises by 10%. A flat euro stock has zero EUR return. A dollar charge can still change euro earnings.

For the example's proportional strategies, start both accounts at one and keep the same holdings and cost rates. At close t expect `NAV_B(t) = NAV_USD(t) × Q_B(0) / Q_B(t)`. The [tests](../../tests/regional.rs) check both arms, all 12 closes and opening. Rounding can differ by a few final digits. An absolute threshold in a custom rule must be expressed in the new units. Different decisions, fixed cash fees, hedges and taxes would break this simple comparison. This is an unhedged reporting convention with a single valuation time.

See the [review, counterexamples and checks](../reviews/2026-12-18-validation.md).
