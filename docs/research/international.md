# How do three economies reach one portfolio?

An investor holds four fictional companies in one unhedged USD account. Kiln reports in dollars but 30% of its sales exposure is German. Forge and Thread share a euro quote. Loom reports in yen. The [GDP profiles](worldwide.md) come from the World Bank. The firms, exposures, currencies assigned to countries, FX parameters and correlations are scenario choices. No security prices or historical currency paths enter the simulation.

Use the [regional example](regional.md) for a shared regional shock or another account currency. The conventions below describe the original USD example.

## Run and inspect

From the repository root, use a fresh directory for the following files.

```sh
cargo build --locked
export PATH="$PWD/target/debug:$PATH"
work=$(mktemp -d)
simtick example international > "$work/plan.json"
simtick validate "$work/plan.json"
simtick --project "$work/project" run "$work/plan.json" > "$work/result.json"
id=$(python3 -c 'import json,sys;print(json.load(open(sys.argv[1]))["run_id"])' "$work/result.json")
simtick --project "$work/project" inspect --run "$id" --seed 7 --month 1
simtick --project "$work/project" verify --run "$id" --regenerate
cargo test --locked --test international
```

The example compares uncapped weights with a 40% cap for seeds 7, 19 and 42 on the same paths. Both arms share the stock prices. In a carbon comparison the two arms have separate valuations but must have identical world frames and background shocks. The opening frame has starting quotes and zero innovations. The first price change belongs to month one. Under each arm inspect `world.countries`, `world.currencies`, `stocks[].local` and `contributions.forge.currency_breakdown`. All outer stock amounts and portfolio calculations use USD. Returns are fractions.

## Change countries or exposures

Start with the example plan above. Under `scenario.generation.world` use at least two different economies. To include Brazil, copy the entire `profile` from `simtick economies BRA` into a country entry. Choose a currency and a loading. Update the home and exposure codes of affected issuers. Define a quote for each non-USD currency used by those countries. USD always costs one dollar. The 199 complete economy profiles are eligible. The 48 complete aggregates belong to the single-profile modes. A three-letter uppercase currency label is a user convention. Check the country mapping and quote direction yourself.

Use exactly one issuer per company. A home determines the local unit, even when demand comes from elsewhere. Positive exposure fractions must sum to one within 1e−12. Set a finite `sales_beta` for each firm. Zero removes the macro effect on sales. A negative value reverses it. The [sector output test](sector-output.md) failed to justify automatic fitted betas. [European sales evidence](euro-sales.md) motivates a separate industry test. Neither dataset sets company parameters.

Keep common growth and market noise at zero and leave out sector growth overrides. Industry and company noise can vary by phase. The [validator](../../src/scenario/international.rs) checks all references, complete source observations, weights, quote signs, scales and loadings. It limits each path to four million combined regional, country, currency and sales exposure observations, including opening. Use the dedicated example without stacking another generation mode. The stand-alone single-market stress diagnostics assume a fixed USD floor and reject these scenarios.

## Which shocks move together?

The [one-factor construction in Moody’s, p. 5](https://www.maths.univ-evry.fr/pages_perso/crepey/Credit/Moodys%20FFT.pdf#page=5) combines one common standard normal draw with independent standard normal residuals. We borrow that construction for innovations and omit the credit default model. See also [Sharpe on factor risks and correlations](https://web.stanford.edu/~wfsharpe/mia/fac/mia_fac3.htm). The loadings here have no empirical fit.

Each month draw G once. For each country or non-USD currency with loading a in [−1,1], draw its own E and use Z = aG + √(1−a²)E. Its variance is one. Two distinct standardized innovations have correlation a₁a₂. A loading of zero gives an independent residual. At ±1, Z equals ±G. Keys separate countries, currencies, sectors and firms, so rearranging the world lists preserves the draws.

For each economy, take the mean m and sample standard deviation s of annual log GDP growth over 2015–24 from the [December vintage](worldwide.md#derive-the-monthly-inputs). Its monthly log growth is m/12 + sZ/√12. The reported `shock` is the second term. The [generator](../../src/generator/international.rs) multiplies each firm's weighted sum of country log growth by its sales beta. Add sector and company log shocks and exponentiate once to get the sales multiplier. This is geometric mixing with fixed exposures. For Kiln, US log growth of 0.01 and German log growth of −0.02 give 0.7 × 0.01 − 0.3 × 0.02 = 0.001 before other shocks. Sales exposures convey demand only. There is no second conversion for exports.

| Example | Loading | Opening USD per unit | Monthly log drift | Monthly log SD |
| --- | ---: | ---: | ---: | ---: |
| USA / DEU / JPN growth | 0.6 / 0.5 / −0.2 | — | profile | profile |
| EUR | 0.3 | 1.10 | 0 | 0.02 |
| JPY | −0.4 | 0.007 | 0 | 0.025 |

These settings imply US–German innovation correlation 0.30 and US–Japanese correlation −0.12. Realized correlations vary. Stock returns also depend on sales mixes, common sector shocks, currency, carbon costs and the price floor. A single Gaussian factor cannot represent arbitrary correlations, crisis dependence or persistent regional shocks. Annual GDP dispersion alone gives no evidence for independent monthly increments. Zero log drift still permits positive arithmetic mean growth.

## Where currency enters

Each currency quote Q is USD per local unit. Monthly log change is drift + SD × Z. Compute Q from its opening quote times the exponential of the compensated sum of log changes. Keep annualized revenue internally at opening FX. At each close multiply it and the opening 1% equity floor by the ratio of Q to its opening quote. Subtract the retained carbon bill in USD from translated operating earnings before applying the P/E and floor. Divide USD prices and sales by Q to display their local equivalents. USD carbon costs therefore also affect local earnings.

[Bloomberg, p. 72, equations 2–4](https://data.bloomberglp.com/professional/sites/10/Index-Methodology-2019-07-10.pdf#page=72) describes currency translation for index returns. We use the unhedged identity for individual stock prices. Given local price return L and quote return F, the USD return is (1+L)(1+F)−1 = L + F + LF. A 5% local gain and 10% FX gain yield 15.5%. The [inspector](../../src/cli/inspect.rs) reports the interaction separately before weighting. If the split cannot reconcile to the USD return within 1e−12 × max(1, |USD return|), it omits the split and reports `currency_warning`. Portfolio attribution uses the USD price ratio directly.

**Control.** Freeze local sales, carbon, industry shocks, company shocks and fees. Let the euro appreciate 10% each month with all other quotes flat. Forge and Thread start at $6 million each in a $42 million market. Their first combined gain is $1.2 million. The uncapped portfolio earns 1.2 / 42 and then 1.32 / 43.2. Local prices stay level. A second translation would fail both checks.

The account has no hedges, interest-rate parity, remittance costs, inflation conversion, foreign market holidays or local taxes. Choose independent sales and FX evidence before interpreting a scenario as an economic estimate. See the [review and counterexamples](../reviews/2026-12-18-international.md).
