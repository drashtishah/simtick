# What should be random in a synthetic market?

These are research directions. The model is still open.

A scenario can specify that an unexpected carbon charge begins in July. It can leave room for a strong or weak July in the wider market. Run the same scenario many times and we can ask how often a result depends on those background events.

## What connects a scenario to a stock price?

Consider two fictional factories. Each emits 1,000 tonnes of carbon dioxide a year. A new charge of $50 per tonne adds $50,000 in annual costs to each. If one factory can pass 80% of that cost to customers and the other can pass on only 20%, they absorb $10,000 and $40,000 a year respectively, assuming sales volumes stay fixed.

We still need to decide what investors already expected, how long the cost lasts and how to value future profits. Those dollar costs alone cannot tell us the share price changes. A surprise on announcement day and a recurring annual expense are different events.

The [Bank of England's scenario analysis guide](https://www.bankofengland.co.uk/quarterly-bulletin/2024/2024/measuring-climate-related-financial-risks-using-scenario-analysis) discusses exposure and cost pass-through. A [Bundesbank discussion paper](https://www.bundesbank.de/resource/blob/925490/bfbb0d0cb57f01b97f90388ccd72c6a2/472B63F073F071307366337C94F8C870/2024-08-06-dkp-30-data.pdf) studies how revisions in transition expectations affect equity valuations. The factory numbers above are invented for teaching.

## Starting points

| Question | What to study |
| --- | --- |
| Which climate events should we distinguish? | The [NGFS short-term scenarios](https://www.ngfs.net/system/files/2025-05/NGFS%20Short-term%20scenarios%20-%20Main%20takeaways.pdf) distinguish physical events such as droughts, changes in transition policy and combinations of both. |
| Can we fix parts of the future and still generate varied histories? | [Van Beek's conditional simulation framework](https://arxiv.org/abs/2004.09042) connects economic variables, financial factors and asset returns under specified conditions. |
| How can we isolate what changed? | [Glasserman and Yao](https://business.columbia.edu/sites/default/files-efs/pubfiles/4261/glasserman_yao_guidelines.pdf) study the use and limits of shared random draws in paired simulations. Keep shocks aligned by company and time when changing a scenario. |
| What could a simple generator miss? | [Cont's review of asset returns](https://finance.martinsewell.com/stylized-facts/volatility/Cont2001.pdf) gives us checks such as the frequency of extreme moves and whether turbulent periods cluster together. |

## Before implementation

Choose the first question we want to answer. Draw two possible histories by hand. Mark each value as specified by the scenario, drawn by chance or calculated from another value. Decide what the portfolio can observe on each date.

The share of simulations showing a particular outcome describes the assumptions we put in. It cannot tell us how likely a particular climate policy is to happen.
