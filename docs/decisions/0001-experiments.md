# 2026-12-16 · Controlled experiments

The user chooses the economic story. A seeded simulation creates fictional company financials. A valuation rule converts those financials into prices. This lets a reader challenge a link in the calculation. Directly specifying stock returns remains useful for tiny test cases.

A strategy is a set of rules for a long-only equity portfolio. Agents may compose rules from documented JSON inputs. The CLI should expose the rules, calculations, findings and outstanding review questions to another agent with only the project folder.

Change one thing per comparison. For a strategy test, share the exact same generated history. For a scenario test, keep the strategy fixed and align random surprises by month, sector and company. State the question, hypothesis and primary measure before comparing paths. Retain the plan and evidence so a later question can be a separate experiment.

The Rust library owns the calculations. The CLI handles translation and storage. Keep replaceable assumptions inside the relevant module and test their observable behaviour. Revisit a boundary when a change repeatedly needs unrelated files. [Modular design by Parnas](https://www.cs.lafayette.edu/~gexia/cs301/resources/parnas.html) and [the Rust book on separating concerns](https://doc.rust-lang.org/book/ch12-03-improving-error-handling-and-modularity.html) inform this approach.

An illustrative first experiment compares a 40% stock cap with uncapped market weights. If returns are identical across all names, the gross difference should be zero. If the overweight name falls, a cap can help. A rise can reverse the result. The finding depends on the fictional model.
