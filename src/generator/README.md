# From sales to share prices

[generate](mod.rs) starts with the specified annualized figures at month zero and no carbon charge. Each monthly frame keeps the input order. A phase boundary changes assumptions while carrying the preceding revenue forward.

1. Add the monthly market, sector and company shocks. Multiply previous revenue by (1 + monthly growth) and by the exponential of the sum. The growth setting describes the conditional median. The exponential raises the arithmetic mean above this median when noise is present.
2. Calculate annual net carbon cost as tonnes × current charge × (1 − pass-through). Earnings equal revenue × margin less this net cost. Surcharges paid by customers offset the bill directly and do not feed back into next month's base sales. The model holds emissions fixed and ignores changes in demand from passing costs to customers.
3. Multiply current annual earnings by the fixed P/E multiple to get an equity valuation. Investors treat the latest conditions as ongoing, with no anticipation of later phases. Divide by shares to obtain dollars per share. To keep prices positive even during losses, an illustrative floor of 1% of opening equity value applies. The output flags each use with `floor_applied` and retains actual earnings. This shortcut rules out defaults and can exaggerate recoveries.

[Draw streams](draws.rs) separate random generation from financial calculations. SHA-256 hashes the little-endian u64 seed, one domain byte (0 market, 1 sector, 2 company) and the UTF-8 key (empty, sector name or company ID). Each resulting ChaCha8 stream supplies one standard normal per month, scaled by the corresponding noise input. The frame stores the scaled draws. Reordering firms or changing a policy leaves surviving streams aligned. For reproducibility retain actual histories alongside inputs, seed and software versions.

The model omits dividends, debt, changes in investor sentiment and clustered volatility. Synthetic frequencies reflect the chosen assumptions. [Market tests](../../tests/market.rs) check arithmetic, paired histories and the expected covariance of shared shocks.

## Numerical boundaries

Since 0.2.1 the generator treats a net profit within `8 × f64::EPSILON × max(pre-charge profit, net carbon cost)` of zero as break-even. For partial pass-through, add half a floating-point step in the supplied fraction times the gross carbon bill. Zero and full pass-through are exact endpoints. This narrow convention prevents binary rounding from buying a firm solely because a $500,000 expense was stored as $499,999.9999999999. A floor touch within that distance in annual profit units raises no warning. The minimum price still holds. This is a local rounding policy. It cannot bound errors in compounded sales or arbitrary score formulas. The tests include a one-cent move on each side of both boundaries.
