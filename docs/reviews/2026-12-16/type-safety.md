# Simtick 0.4.0 · Which mistakes can Rust catch?

The [0.3.0 baseline](https://github.com/drashtishah/simtick/tree/b4f6d583e0218d4ecd139276208b4a185e56297c) and [tested 0.4.0 code](https://github.com/drashtishah/simtick/tree/70be9914cc5b130c33c61a7fdb25235768d627ac) use the same portfolio and sampling assumptions. The [beginner lesson](../../lessons/type-safety.md) follows one rebalance. We changed the Rust interfaces, tightened plan parsing and checked the effects on existing evidence.

## Records and evidence

Fresh GPT-6.3 Astra passes examined history and failure recovery separately from ranking, comparisons and old search reconstruction. The first compatibility check used a [real 0.3.0 reproduction](https://github.com/drashtishah/simtick/commit/7d5dc29) of a public 0.2.1 test plan. We checked its source hashes as well as its numbers. The [comparison change](https://github.com/drashtishah/simtick/commit/240abdb) keeps the primary measure and distribution together. The [search and history change](https://github.com/drashtishah/simtick/commit/d655672) reads named fields and separates a verified run from a failed attempt or a damaged row.

A test removing a field from a selection initially reported a candidate mismatch. It now identifies `selection.json` itself. Tests also reject positional arrays masquerading as failure records or diagnostics. Existing diagnostic extensions survive. Search verification still checks the exact serialized record and rebuilds the selection from the underlying runs.

A separate Google Antigravity review with `gemini-4-neon-medium` read the comparison, search, query and history sources at `d655672` and a focused test diff.

* Neon questioned matching pairs across primary measures. On 0.3.0, setting the cap to 100% gave three identical pair files when switching the primary measure from turnover to fees. Both changes were zero. The files contain all measures and a difference, with the chosen measure specified in the plan. A separate Astra review supported keeping file equality visible. The [new test](https://github.com/drashtishah/simtick/commit/edffc50) requires `same_pairs` true, `same_primary`, `same_results` and `same_aggregate` false, and no numeric comparison across units.
* Neon raised a possible missing default in old selections. The staged excerpt excluded the older fixture. The previous verifier already required exact reconstructed bytes. The public 0.2.1 search and a disposable search created by 0.3.0 both verified. We retained strict checks. A future change to serialized defaults needs its own compatibility test.

## Names and identifiers

Astra reviewed the [six strategy settings](https://github.com/drashtishah/simtick/commit/64af138), [identifier separation](https://github.com/drashtishah/simtick/commit/bc0c9be), dispatch, serialization, the changed tests and the follow-up parser fix. Each setting round-trips in a plan. Validation still compares every resolved field. The schema test matches the names to the actual strategy.

Neon read `ids.rs`, `experiment.rs` and changes to selected callers at `bc0c9be`. It found that a scenario field such as `{"carbon_price":null}` could pass as a name. We reproduced the discrepancy with the earlier executable, saw the regression fail and [required a string for either comparison](https://github.com/drashtishah/simtick/commit/7869f5f). A misspelled rule name now produces `invalid_json` at parsing. A known name declaring the wrong change still produces `uncontrolled_comparison`. The plan and search schemas now list the six choices.

Neon requested CLI checks beyond ID conversion. The [CLI tests](../../../tests/cli.rs) cover malformed text, missing IDs and a run used under a search command. Both kinds have the same spelling. Filesystem lookup must still establish that an ID exists in the selected project. Malformed saved IDs can fail earlier during deserialization.

In a disposable copy of `7869f5f`, we misspelled `primary` and `variant_mean` separately. Rust rejected both with E0609. It rejected a run ID given to search verification with E0308 and `StrategyField::Caps` with E0599. Restoring the sources allowed compilation.

## Accounting and precision

An independent Astra calculation supplied a [declining portfolio test](https://github.com/drashtishah/simtick/commit/9a961e1) before the [unit changes](https://github.com/drashtishah/simtick/commit/b546f72). Two fresh Astra passes checked operations and rounding, test strength and serialization. With prices 4/4, 2/4 and 1/4, start with equal weights and reset at month two. Pre-trade wealth is 0.625 and turnover is 0.30. A 25 basis point fee costs 0.00046875 in NAV units, leaving 0.62453125. The second monthly return is −803/4800. The test passed on both sides of the refactor.

Astra pointed out the extra tree created for temporary holdings in the draft. The final code sorts a vector by stock ID before summing and creates typed weights only after division. This preserves the prior accumulation order. No speedup was measured. A fresh reviewer requested pinning that order with an exact value. Omitting the sort produced 1.0000000000000002 instead of 1.0 after reversing the rows in the rounding test.

The first Google accounting request returned only a progress message. A focused retry read the unit types and portfolio engine at `b546f72` plus the opening portfolio tests. Neon independently confirmed the declining account. Its excerpt stopped during a loop, explaining the apparent incomplete test. The complete test compiled locally. Its second finding led to a [normalization test](https://github.com/drashtishah/simtick/commit/70be991). Two price relatives of 1e-155 and 1e155 leave individually representable holdings, but a weight near 1e-310 loses precision. Weakening the check to reject only zero made this test fail. Restoring the guard passed all 20 portfolio tests. Google reviewed isolated public material only.

## Release checks

Astra flagged two version checks before the release. With just the package version changed, the 0.3.0 fixture failed at `manifest.json`. Allowing its build uncovered a second rejection at `reproduction.json`. [Both gates](https://github.com/drashtishah/simtick/commit/4aa4f93) now recognize 0.3.0. A 0.4.0 child can name a 0.3.0 reproduction as its source. A 0.2.1 writer still cannot claim a reproduction record. A fresh release review checked the older hashes and restrictions. The public 0.2.0 summary test reconstructs that format and does not certify numerical replay by the original executable.

Run the [full verification sequence](../../../tests/README.md) with the pinned Rust toolchain. For focused checks use the following commands.

```sh
cargo test --locked --doc
cargo test --locked --test compatibility --test management --test history --test search --test compare
cargo test --locked --test cli id_errors
cargo test --locked --test experiment --test portfolio
```

At `70be991`, formatting, Clippy with warnings denied and 116 ordinary Rust checks passed, including three compiler rejection examples. The separate release calibration passed in both volatility settings. Five independent Python arithmetic tests, four delayed-account tests and the fee interaction check passed. [GitHub Actions](https://github.com/drashtishah/simtick/actions/runs/49796328351) passed on Linux and macOS and checked the calendar with Kani. The [lesson and verification guide](https://github.com/drashtishah/simtick/actions/runs/49796832152) passed the same workflow. An earlier macOS job could not acquire a hosted runner. We retried it separately.

For a cross-version check, generate `example cap`, `lag`, `custom` and `carbon` under both builds, use separate temporary projects and keep seeds 7, 19 and 42. Compare the plans, summaries and per-seed JSON files. A first byte comparison correctly distinguished new run IDs in `summary.json` and its follow-up commands. Replacing only the ID in those summaries gave 59 matching files. All 48 monthly inspections matched without substitution at months 0, 1, 7 and the final month. Both input schemas differed only in the strategy field enumeration. A separate check of four existing projects matched 55 read-only responses byte for byte. These are compatibility checks on one machine.

A final Astra reader checked the lesson, examples and arithmetic. We corrected the sample field access and qualified the type in the deliberately wrong call. A standalone Cargo example compiled and produced the expected return. The altered example gave E0308. A first direct compiler invocation had failed to locate the library dependencies.

## Limits and reversal

Rust callers must use the new settings and unit constructors. A typed number can still carry a wrong value, and two NAVs can still be reversed. Signed trades, scores, some flexible JSON fields and multi-measure differences remain untyped. The wrappers leave range and economic checks to the engine. These changes establish no new claim about performance in real markets.

To repeat the baseline comparison, build `b4f6d58` in a separate checkout. Keep projects made by 0.4.0 with their compatible reader. The older executable cannot verify a newer manifest. Use fresh output directories when trying either version.
