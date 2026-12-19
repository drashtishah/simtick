# Can the larger account finish its rebalance?

[AQR’s trading cost study](https://www.aqr.com/Insights/Research/Working-Paper/Trading-Costs-of-Asset-Pricing-Anomalies) asks about break-even fund size. We start with a narrower question. How much of a single rebalance must a larger account cancel at the same market volume? [Boyd et al., §4.5, PDF p. 40](https://web.stanford.edu/~boyd/papers/pdf/cvx_portfolio.pdf#page=40) motivates bounding trade size by a fraction of available volume. The common fill fraction, spread, volumes and price path are illustrative [Simtick conventions](../../../docs/research/execution.md#what-if-only-part-of-the-order-fits).

```sh
cargo build --locked --release --bin simtick --example capacity
python3 research/library.py run capacity --out .simtick/size
./target/release/examples/capacity research/projects/capacity/window.json
```

## Work the order in millions

The [input](window.json) compares **already invested** accounts of 10 and 50 million in the same currency. Both start equal in A and B at prices (1, 1). At the only review the prices are (1.5, 1). Trading volume is 25 million in A and 50 million in B. Each side pays half of a 20 bp spread. There is no impact, slippage, opening trade, final reset or liquidation. This deterministic example uses no seeds.

Before running we expected the small account to fill in full and the large one to miss at least 5% of opening NAV on the purchase. A 10% participation ceiling allows 2.5 million of sales in A and 5 million of purchases in B. Both legs scale down together. Positive numbers in `filled` and `cancelled` are buys.

| At review | Small | Large |
| --- | ---: | ---: |
| A and B before trading, millions | 7.5 and 5 | 37.5 and 25 |
| Desired sale of A and purchase of B, each | 1.25 | 6.25 |
| Executed on each side | 1.25 | 2.50 |
| Cancelled on each side | 0 | 3.75 |
| Closing A weight | 50% | 56% |
| Spread paid in opening NAV units | 0.00025 | 0.00010 |

The [Rust example](../../../examples/capacity.rs) divides each market volume by the account’s initial size. The execution module takes a maximum 0.05 opening NAV in A for the large account, fills 40% of both orders and cancels 0.075 on each side. The lower fee reflects displaced trading. The next close marks the holdings without retrying the order.

## Reverse the last move

When A returns to 1, final NAVs are 1.041458 and 1.016585. Change the last A price to 2 and the larger account ends ahead at 1.483215 versus 1.458042. With participation at 0.25, both accounts finish the initial trade and have the same normalized result. At zero they trade nothing. Do not infer a deployable fund size. Entry, forced exit, changing volumes, impact and order priority could all matter.
