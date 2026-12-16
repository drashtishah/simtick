# What does a July carbon charge do to a share price?

In [the example](../../scenarios/carbon.json), sales contract just as the charge arrives. To isolate the direct bill, run the same seed twice. Remove the charge in both the selloff and the recovery on the second run. Compare the same company in the same month. This holds the contraction fixed, so it leaves out any effect the policy itself might have on demand.

## Follow the bill

The [generator](../../src/generator/mod.rs) charges every annual tonne, subtracts the fraction recovered from customers and deducts the remainder from annualized earnings. With growth and noise set to zero, the July comparison is easy to check.

| Firm | Annual earnings without charge | Annual bill absorbed | Price without charge | Price with charge | Change |
| --- | ---: | ---: | ---: | ---: | ---: |
| Kiln | $2,000,000 | $40,000 | $24.00 | $23.52 | −2% |
| Forge | $500,000 | $10,000 | $12.00 | $11.76 | −2% |

Kiln absorbs four times the cost and starts with four times the earnings. Above the valuation floor, the percentage loss equals the bill absorbed divided by earnings without the charge. Both the multiple and the share count cancel. With noisy sales, the dollar gap per share stays fixed at the bill times P/E divided by shares, while the percentage varies. Even thousands of seeds cannot produce uncertainty in that dollar gap unless a floor binds or an input changes.

## Which assumptions should change with the question?

**What economic event occurred?** The [NGFS short-term scenarios, p. 1](https://www.ngfs.net/system/files/2025-05/NGFS%20Short-term%20scenarios%20-%20Main%20takeaways.pdf#page=1) separate physical shocks, transition shocks and combinations. Simtick specifies one common sales trend and a tax schedule. A phase called “selloff” sets no target return. For a drought exercise, specify affected locations and lost production separately. Check that an unaffected plant keeps its baseline sales when all other inputs are held fixed.

**Who bears the cost?** The [Bank of England’s discussion of corporate interdependencies](https://www.bankofengland.co.uk/quarterly-bulletin/2024/2024/measuring-climate-related-financial-risks-using-scenario-analysis) traces costs through suppliers and customers. [Fabra and Reguant](https://www.nber.org/system/files/working_papers/w19613/w19613.pdf#page=13) report a baseline estimate of €0.862/MWh in wholesale price per €1/MWh increase in marginal emissions cost in Spain’s day-ahead electricity market (Table 3.1, column 1, robust standard error 0.181). Auction rules and relatively unresponsive demand matter there. Forge’s 80% is fictional. Sweep pass-through from zero to one with identical draws. Full recovery should erase the direct price gap. Simtick holds tonnes fixed even as sales fall and allows customers to pay more without buying less. To study demand responses, separate units sold from unit prices before linking production to emissions.

**What does a tonne mean?** [MSCI’s June 2024 Climate VaR methodology, §§2–3](https://www.msci.com/documents/1296102/39141520/Updated_PUBLIC_CVaR_Meth%2Bdoc_EEC.pdf/719282fb-3775-c978-bfe1-01be17d1a4c4#page=4) applies scenario carbon prices to required emissions reductions for its direct policy cost estimate. It relates discounted net costs to enterprise value including cash. Simtick taxes all covered tonnes and values equity using current earnings. At $50 per tonne, Simtick charges $50,000 on all 1,000 tonnes. In an illustrative calculation of MSCI’s direct Scope 1 component, 100 tonnes of required reductions cost $5,000 before discounting. The full Climate VaR calculation includes other components. Keep these interpretations separate when importing scenario data.

**When did investors learn about the bill?** [Weth and colleagues, PDF pp. 11–12](https://www.bundesbank.de/resource/blob/925490/bfbb0d0cb57f01b97f90388ccd72c6a2/472B63F073F071307366337C94F8C870/2024-08-06-dkp-30-data.pdf#page=11) model a revision from investors’ baseline expectations to a different transition path. Simtick treats each current rate as continuing. A one-month charge and a permanent charge have identical first-month effects. Repeal restores the price gap to zero immediately. For an announced temporary tax, record announcement, effective and expiry dates. On announcement, compare the discounted remaining bills under old and new beliefs. Test that an expected start creates no second surprise. Keep future realized sales draws hidden from the valuation.

## What should vary across seeds?

[Van Beek’s conditional simulation framework, PDF pp. 4–7](https://arxiv.org/pdf/2004.09042#page=4) connects macroeconomic dynamics, financial factors and asset returns. Simtick instead adds independent normal market, sector and firm shocks to log sales growth with unit weights. The specified growth is the conditional median. The mean gross growth factor is `(1 + growth) × exp(total variance / 2)`. The example’s monthly variance is 0.000725. Two firms share 0.000325 covariance within a sector and 0.000225 across sectors. These are implications of the fictional inputs, checked in [market tests](../../tests/market.rs).

Keep [draw streams](../../src/generator/draws.rs) aligned by month, sector and firm. [Glasserman and Yao](https://business.columbia.edu/sites/default/files-efs/pubfiles/4261/glasserman_yao_guidelines.pdf) examine when common random numbers help. Pairing reduces variance of a difference when the paired outcomes covary positively. For strategies that change holdings, measure that covariance and report uncertainty from the differences across independent seed pairs.

[Cont’s review of returns](https://finance.martinsewell.com/stylized-facts/volatility/Cont2001.pdf) highlights extreme moves and volatility clustering. Compare tail frequencies and autocorrelation of absolute log returns on long, constant-policy paths before adding time-varying volatility. Separate months hitting the 1% opening-value floor and subsequent rebounds. The floor can hide losses and inflate recoveries. A twelve-month example cannot validate tail behavior or estimate the probability of a policy.
