# A charge in July

[carbon.json](carbon.json) describes four fictional firms over one year. All numbers are invented for teaching. Month zero is the opening valuation. Six months of rising sales give way to two months of contraction and four months of recovery. In July a new charge of $50 per tonne takes effect without warning. It stays in force during the recovery. The growth assumptions describe sales trends. Random shocks can reverse them.

To isolate the charge, set `carbon_price` to zero in **both** the selloff and recovery, keeping every other input and the seed fixed. The two worlds then share every revenue shock and the July contraction. Compare their July prices. Comparing June with July in a single world would mix all three effects.

## Inputs

- Each company has a unique `id` and a `sector` used for shared surprises. Opening `revenue` is annualized dollars before any surcharge. The profit `margin` and cost `pass_through` are fractions. Outstanding `shares`, the price-to-earnings multiple `pe`, and annual `tonnes` of CO₂ stay fixed.
- Each phase has a `name`, duration in `months`, fractional `monthly_growth` in base revenue and the full `carbon_price` in dollars per tonne. The charge replaces the preceding rate each month.
- The three `noise` settings are monthly standard deviations of log revenue shocks. A setting of 0.01 means one log percentage point. Set all three to zero for a deterministic history.

## Check by hand

Set all noise and growth inputs to zero. Kiln earns $2 million per year before July ($10 million × 20%). At 12 times earnings, one million shares are worth $24 each. Kiln and Forge each emit 1,000 tonnes and owe $50,000 annually in July. Kiln recovers 20% from customers and absorbs $40,000. Earnings fall to $1,960,000, so each share is worth $23.52. Forge recovers 80% and absorbs $10,000. Its price falls from $12 to $11.76. August prices are unchanged because July already reflected the ongoing bill.

Run `cargo test --test market annual_charge_is_capitalized_once` to check the arithmetic. See the [generator](../src/generator/README.md) for assumptions and [research notes](../docs/research/synthetic-markets.md) for the source of the example.
