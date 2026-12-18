# When does Kiln lose 48 cents?

At $50 per tonne, Kiln absorbs $40,000 a year. Capitalizing that annual cost at 12 times earnings takes 48 cents off a $24 share. If investors expect only **one monthly payment**, the discounted cost at implementation is about **a third of a cent**.

Run `cargo test --locked --test stress` from the repository root. The [examples](../../tests/stress.rs) use seed 7 and [four fictional firms](../../scenarios/carbon.json). The [Rust API](../../src/stress.rs) generates one immutable history per `History::new(&scenario, seed)`. Compare calls on that history. The examples set growth and noise to zero except where stated. Separate noisy checks use the bundled paths. Each diagnostic reads the original history independently. None changes the CLI, saved markets, stock eligibility or portfolio accounting.

## Change the date investors learn the news

[Weth et al., PDF pp. 17–18](https://www.bundesbank.de/resource/blob/925490/bfbb0d0cb57f01b97f90388ccd72c6a2/472B63F073F071307366337C94F8C870/2024-08-06-dkp-30-data.pdf#page=17) value expected dividends and consider a revision to expectations. Here the current pre-charge earnings rate continues indefinitely and each absorbed dollar reduces distributable earnings by one dollar. Use the monthly rate `r = 1/(12 × PE)` so a perpetual monthly stream of one twelfth of annual earnings yields the original multiple. This is an illustrative discount rate.

`quotes("kiln", 6, Some(8))` announces in month 6 and expires before month 8. Use one month for the second phase, starting in month 7, and zero charge in phase three. For permanence leave phase three taxed and pass `None`. Each quote includes the current month's bill due one month later. Before news the expected bill is zero. At announcement discount the remaining monthly bills, including any beyond the sample. Revalue each month on contemporaneous sales, retaining the same 1% opening equity floor.

| Information and duration | Month 6 USD/share | Month 7 | Month 8 |
| --- | ---: | ---: | ---: |
| Fixed multiple, one month | 24 | 23.52 | 24 |
| Surprise, one month | 24 | 23.996690 | 24 |
| Announced, one month | 23.996712 | 23.996690 | 24 |
| Surprise, forever | 24 | 23.52 | 23.52 |
| Announced, forever | 23.523310 | 23.52 | 23.52 |

Check the single bill against $40,000 ÷ 12 ÷ 1,000,000 shares × 144/145. Discount once more for the month 6 announcement. Advancing one month undoes that last discount. Charging the full news again in month 7 would count the bill twice. Changing future growth leaves the announcement quote alone. Conflicting expiry and observed charges fail. The comparison covers one level charge and price marks only. A temporary bill that disappears from the next quote still costs money to pay.

## Can the original shares rebound?

The [SEC's bankruptcy explanation, paragraphs 2–3](https://www.investor.gov/introduction-investing/investing-basics/glossary/bankruptcy-public-company) describes why old equity may be cancelled. The following triggers, immediate settlement date and recovery fraction are local stress assumptions. Neither a binding floor nor nonpositive earnings establishes insolvency.

Use just Kiln and Thread with opening equity of $24m and $6m. Charge $2,500 per tonne in month 1. Kiln breaks even. Remove the charge and grow both firms' sales 10% in month 2. `exits(NonpositiveEarnings, 0.1)` starts with all opening shares, removes failures permanently at that close and values four accounts per starting dollar. Each recovery pays 10% of the previous close on the actual holding. No fees, dividends or cash yield apply.

| Account | Month 1 | Month 2 | Month 2 check in millions of USD |
| --- | ---: | ---: | --- |
| Existing floor, no exit | 0.208 | 1.100 | 33 / 30 |
| Exit with zero recovery | 0.200 | 0.220 | 6.6 / 30 |
| Keep recovery in cash | 0.280 | 0.300 | (6.6 + 2.4) / 30 |
| Reinvest at exit close | 0.280 | 0.308 | (6 + 2.4) × 1.1 / 30 |

Reinvest pro rata by surviving capitalization. This buys the same additional fraction of each survivor. If no names remain, retain the last payout as cash. A second test makes Thread fail too and checks recovery on the extra shares. At $2,490 per tonne, Kiln still earns $8,000. Only `BindingFloor` forces an exit then. This boundary alone changes the month 2 zero-recovery result from 1.10 to 0.22.

## Where does a flood reach?

[NGFS, p. 1](https://www.ngfs.net/system/files/2025-05/NGFS%20Short-term%20scenarios%20-%20Main%20takeaways.pdf#page=1) separates physical, transition and combined scenarios. The [Bank of England, §4](https://www.bankofengland.co.uk/quarterly-bulletin/2024/2024/measuring-climate-related-financial-risks-using-scenario-analysis) discusses plant locations and supply chains. In `climate`, treat month 7 sales as annual units at $1 each. A flood cuts east-region volume by 20%. Only Kiln is there. Switch the frame's $50 charge off and on.

| Annual Kiln earnings | No policy | Policy |
| --- | ---: | ---: |
| No flood | $2,000,000 | $1,960,000 |
| Flood | $1,600,000 | $1,560,000 |

At fixed annual tonnes, the absorbed bill is $40,000 in both rows. A complete outage prevents all pass-through and leaves a $50,000 loss. Add one link. Loom depends on Kiln for half its output and loses 10%, falling from 4m to 3.6m units. A direct loss and a supplier loss act successively on remaining volume. A disconnected western firm keeps its sales.

1. **Vary emissions.** Following the activity times factor identity in [IPCC 2006, vol. 1, §1.2](https://www.ipcc-nggip.iges.or.jp/public/2006gl/pdf/1_Volume1/V1_1_Ch1_Introduction.pdf#page=6), use opening tonnes per unit. With demand elasticity zero, 8m units × 0.0001 tonnes per unit gives 800 tonnes. Kiln absorbs $32,000, leaving $1,568,000. The policy now costs $8,000 less during the flood.
2. **Vary demand.** [Fabra and Reguant, abstract](https://www.nber.org/papers/w19613) discuss inelastic demand in electricity auctions. Our elasticity is hypothetical. With output-linked emissions, Kiln's 20% pass-through adds $0.001 per unit. Multiply available volume by the gross price ratio raised to minus the elasticity magnitude. At elasticity one, sales volume falls to 8m / 1.001. Receipts including surcharge stay at $8m. Subtract $0.80 operating cost and $0.005 tax per unit sold to get $1,566,433.57 annual earnings.

This one-month snapshot assumes proportional costs, one site per firm, one supplier link and no inventories or recovery dynamics. The output proxy treats every sales change as volume. The probes demonstrate sensitivity under those assumptions. They cannot estimate real climate losses, default frequencies or market expectations.

The diagnostics use the [same annual earnings tolerance](../../src/generator/mod.rs) as the generator, including partial pass-through uncertainty. With flat sales and a permanent $2,500 charge per tonne from month 7, Forge is exactly at break-even. A tiny positive residual from subtracting the two flows would incorrectly distinguish the diagnostics from the base case. The climate calculation is a snapshot. It cannot estimate recovery probabilities or the price of a multi-year supply disruption.
