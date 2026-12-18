# A charge in July

For other markets see [worldwide generation modes](../docs/research/worldwide.md). The [WDI snapshot](wdi-growth.json) contains real annual GDP growth rates used to construct synthetic profiles. It is a calibration input. It cannot be passed to `generate` as a scenario. Use `simtick generate --mode calibrated --economy WLD --seed 7` or the stress options described in the walkthrough.

## The fictional carbon example


[carbon.json](carbon.json) describes four fictional firms over one year. All numbers are invented for teaching. Month zero is the opening valuation. Six months of rising sales give way to two months of contraction and four months of recovery. In July a new charge of $50 per tonne takes effect without warning. It stays in force during the recovery. The growth assumptions describe sales trends. Random shocks can reverse them.

To isolate the charge, set `carbon_price` to zero in **both** the selloff and recovery, keeping every other input and the seed fixed. The two worlds then share every revenue shock and the July contraction. Compare their July prices. Comparing June with July in a single world would mix all three effects.

## Inputs

- Each company has a unique `id` and a `sector` used for shared surprises. Opening `revenue` is annualized dollars before any surcharge. The profit `margin` and cost `pass_through` are fractions. Outstanding `shares`, the price-to-earnings multiple `pe`, and annual `tonnes` of CO₂ stay fixed.
- Each phase has a `name`, duration in `months`, fractional `monthly_growth` in base revenue and the full `carbon_price` in dollars per tonne. The charge replaces the preceding rate each month.
- The three `noise` settings are monthly standard deviations of log revenue shocks. A setting of 0.01 means one log percentage point. Set all three to zero for a deterministic history.

## Check by hand

Set all noise and growth inputs to zero. Kiln earns $2 million per year before July ($10 million × 20%). At 12 times earnings, one million shares are worth $24 each. Kiln and Forge each emit 1,000 tonnes and owe $50,000 annually in July. Kiln recovers 20% from customers and absorbs $40,000. Earnings fall to $1,960,000, so each share is worth $23.52. Forge recovers 80% and absorbs $10,000. Its price falls from $12 to $11.76. August prices are unchanged because July already reflected the ongoing bill.

Run `cargo test --test market annual_charge_is_capitalized_once` to check the arithmetic. See the [generator](../src/generator/README.md) for assumptions and [research notes](../docs/research/synthetic-markets.md) for the source of the example.

## Three ways to lose 2%

Run `simtick example sector > sector.json`, then `simtick run sector.json`. With seed 7, inspect month 1. The example compares a 40% stock cap with uncapped market weights. No fees, carbon charges or shocks apply. The four opening equity values in millions are 24, 6, 6 and 6. Materials therefore starts at 30/42 of the market and 60% of the capped portfolio. Apparel has the rest.

Change just the two indicated settings in the single phase and repeat each run. Growth is a fraction per month applied to annualised sales. A listed sector uses its own rate **in place of** the common rate. Leave the map out for common growth everywhere.

| monthly_growth | sector_growth | Uncapped | Capped | Capped minus uncapped |
| ---: | --- | ---: | ---: | ---: |
| −0.02 | `{}` | −2% | −2% | 0 bp |
| 0 | `{"materials":-0.028}` | −2% | −1.68% | +32 bp |
| 0 | `{"apparel":-0.07}` | −2% | −2.8% | −80 bp |

Kiln contributes +48 bp to the relative result in the materials case and Forge contributes −16 bp. The sign depends on which firms fall. These inputs are invented. No link from GDP to company revenue has been estimated.

For a different question, replace the whole `comparison` in the materials example with `{"kind":"sector_growth","sector":"materials","values":[0]}`. That holds the strategy fixed and removes the decline. Give one rate above −1 per phase in order. Exact company sector names are required. Without an override in the next phase, common growth resumes from the changed level. With noise enabled, both paths still use identical shocks. There are no supplier spillovers.

Run `cargo test --locked --test cli industry_selloffs` and, after a debug build, `python3 verification/oracle.py -v` for an independent multi-phase calculation.

## Change shared risk during a selloff

A phase may supply a complete `noise` object. Omission or null uses the scenario settings, even after a phase with an override. The monthly draws advance even when all three scales are zero. Try this in the selloff of `simtick example cap`, leaving the other two phases alone.

```json
{"name":"selloff","months":2,"monthly_growth":-0.08,"carbon_price":50,
 "noise":{"market":0.03,"sector":0.04,"company":0}}
```

Monthly log sales shock variance is 0.03² + 0.04² = 0.0025. With no company noise, the two firms in a sector share every shock. The cross-sector correlation of log sales shocks is 0.03² / 0.0025 = 0.36. Compare with `{"market":0,"sector":0,"company":0.05}` at equal variance and zero shared shocks. A fixed multiple cancels from a stock’s return. Charges and the floor can change return correlations. Check `cargo test --locked --test market switching_noise`.

These are prescribed changes in exposure. They do not estimate volatility from returns. Raising total log variance at fixed growth also raises expected sales through the exponential. Use separate rule experiments with matched seeds for different noise schedules. A scenario comparison keeps the scaled shocks fixed. A completely quiet schedule gives one distinct history regardless of seed count.
