# How to review a new method

Use this sequence when changing a financial assumption, generator, estimator, ranking or analysis. The [method register](methods.json) connects each claim to a research note, implementation, test and review record. Run these commands from the repository root.

```sh
python3 verification/methods.py --template
python3 verification/methods.py
python3 verification/test_methods.py -v
cargo test --locked --lib --bins --tests -- --list | python3 verification/methods.py --rust-tests
```

## 1. Declare the question before looking at results

Name one quantity and its units, the sign and minimum effect worth acting on, control, treatment, horizon, calendar, information available at each decision and exclusion rules. Declare data sources and revision dates. For simulation, fix the seed plan, precision target, budget and stopping rule. Record what would falsify the claim. Keep the declaration and all attempts. If a choice followed inspection, label it exploratory.

## 2. Read the source against the code

Find the original paper or rule book. Name the edition, page, equation, proposition or table. Use a stable link. Check variable definitions, units, population, denominator and time basis. Identify competing methods. Record exactly which parts the code implements, what it simplifies, which parameters are invented and the function owning the rule. Describe data licences and release lags when relevant. A source for a question does not validate a local coefficient.

## 3. Make a small prediction that can fail

Calculate one numerical answer independently of the implementation. Write a regression test before a correction and preserve a case that fails with the original mistake. Include a null and a boundary or counterexample. Check paired seeds, unaffected firms, timing, cash and fees as applicable. For a fitted method, reserve outcomes before fitting, compare a simple benchmark and look for data revisions and shared inputs.

## 4. Review the calculation and the claim separately

Give a fresh reviewer the revision, proposed diff, sources and same blind evidence. A model validator traces inputs through the rule. A numerical skeptic tries to reverse the conclusion or force a boundary. Have another reader evaluate the strongest supportable claim and the control needed to go further. Use `simtick capabilities` for the ordered specialist questions. A saved study also supports `simtick review --run ID --blind`. Verify findings independently before fixing anything. Record agreements, rejected suggestions with reasons, unresolved objections, test results and exact commits under [reviews](../reviews/).

## 5. Register the decision

Add its ID to the inventory below. Append one object per distinct claim to [methods.json](methods.json) using the template. Set `note` to a repository-relative Markdown path and `source` to the exact numbered link label in that note. Include code, data and the named check in `files`. Use `relative/file#function_name` for `check`. Put a number and units in the independent expectation. State what was accepted or rejected and for which use. Include a link to the recorded review in `review`.

After rechecking the diff and running the named tests, use `python3 verification/methods.py --fingerprints`. For a new record, use `unreviewed` as its provisional digest. Copy only the hashes for reviewed changes into the matching records. Run the normal check again. A shared implementation can affect several claims. Reassess each one. No script approves the methodology, runs instructions from a note, or rewrites the register.

The check requires a record for financial Rust modules, additional source modules, Rust research examples, Python verification scripts, CSV inputs, scenario JSON, research library scripts and project declarations. Known infrastructure is listed in the checker. If a new file contains only transport code, explain its exclusion in review. Changes inside excluded files, new languages, the choice of evidence and the truth of an interpretation still need human scrutiny. A digest covers the claim fields, the review path, the cited research note and the files listed for that claim. A dated review can accumulate findings without changing a hash. The separate inventory catches dropped records even when two claims share every file. The Python check points to a function in a diagnostic, and a Rust check must name a test. CI also requires every named Rust test to appear exactly once in Cargo’s compiled list. Reviewers must still verify what the tests exercise. They cannot establish authorship or scientific merit.

## Worked decision

[Indian sales](india-sales.md) asks whether fitting one response per sector reduces mean absolute error. The untouched manufacturing rule predicted 3.3515% for July–September 2024 from GVA, close to the reported 3.3%. The fitted response predicted 1.0937%. Four held-out quarters favoured the simple benchmark. Removing one quarter changed its ranking against the training mean. Keep the fitted rule as an experiment and withhold any claim of real-time predictive power.

## Claim inventory

Keep one ID in backticks for each method. Explain additions or retirements in the corresponding dated review. Several claims can use the same implementation.

| Research area | Required IDs |
| --- | --- |
| Prices and sales | `valuation`, `noise`, `exposures`, `india` |
| Stress | `pricing_news`, `exit`, `hazards`, `elasticity` |
| Macroeconomics | `macro_condition`, `factor_route`, `reverse` |
| Worldwide generation | `gdp_calibration`, `sales_stress` |
| Portfolio rules | `allocation`, `accounting`, `execution`, `reports`, `index_groups`, `actions` |
| Analysis and reproducibility | `precision`, `attribution`, `fees`, `selection`, `compatibility` |
| Industry evidence | `euro_sales`, `sector_output` |
| Multi-country portfolios | `country_factors`, `fx_translation` |
| Dated comparisons | `dated_sales`, `dependence`, `persistence` |
| Regional and liquidity extensions | `regional_factor`, `account_currency`, `partial_fills` |
| Company activity | `auto_demand`, `asia_activity`, `price_bridge` |
| Conditional exposure | `exposure_fit`, `airport_exposure` |
| Research projects | `account_size`, `project_replay`, `report_vintages`, `sector_matching` |
