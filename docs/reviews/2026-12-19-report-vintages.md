# Research questions as regression tests · 19 December 2026

Base [af08560ae70030322999d43112a15fe3141e102a](https://github.com/drashtishah/simtick/commit/af08560ae70030322999d43112a15fe3141e102a). This extends the [original eight-project review](2026-12-19-research-library.md). The proposed changes add the ninth study, a Rust example, data labels, declarations, a draft command, replay checks, CI and tests. Existing engine sources, portfolio conventions and the eight prior input designs stay unchanged.

## Question and evidence

Can two researchers agree on a margin rule and disagree on the trade solely because a financial update crossed a decision cutoff? The existing plan rejected a new `report_vintages` property. A uniform whole-month lag cannot represent one reported field, then a second, then an amendment. The [brief](../../research/projects/report-vintages/README.md) locates the practitioner question, SEC announcement rules and filing metadata, and the vendor availability convention. The vendor evidence is daily. Intraday boundary times here are invented. The experiment uses earnings and revenue to demonstrate the timing issue and does not determine when a specific company disclosed cash flow.

Before simulation we specified two firms, six closes, the last complete calendar quarter, top positive margin, common opening positions, one close to execute, zero costs, a vendor shortfall threshold of 0.10 NAV and expected ending NAVs of 1.20 and 0.75. No parameter fitting or market observations enter this study. The portfolio arithmetic is the regular Simtick backtest. Field selection lives in the example. The [register](../research/methods.json) adds `report_vintages` and updates `project_replay` and `account_size` for the shared launcher and tests.

## Independent passes

- **Source reader.** Checked whether first publication, regulatory acceptance and downstream delivery can be treated as the same timestamp. The references support separating them. They do not establish an actual customer's intraday access or a trading advantage.
- **Google CLI, Gemini 4 Neon Medium.** Reviewed excerpts of the public base only, covering the portfolio schedule, execution, revenue dates and launcher. The reviewer highlighted the free first allocation, repeated opening observation, same-close risk, stale reports, single versions, hardcoded project dispatch and limits of same-build replay. We label the endowment, execute subsequent signals one close later, show both timestamps and preserve field versions. The suggestion that direct studies bypass verification was incomplete. The launcher calls validation again and compares recomputed output. The proposed month-index issue is covered by the native consecutive-frame check. File hashes require a separately trusted index. This pass did not inspect the unpublished diff.
- **Independent numerical skeptic.** Reviewed the proposed Rust implementation, declared protocol, fixture, output and native account. Recalculated both paths and reported matching 720 records across 60 generated six-close histories and both feeds using an independent date and share-count calculation. Challenged order of delivery, older amendments, revised numbers and costs. A result alone describes only the selected facts and latest visible period. Preserve the input for an audit of incomplete periods.
- **Research director.** Reviewed the proposed brief, examples, challenges, evidence and feature list. Clarified that two deliveries miss by one second after 16 and 26 seconds of transit. Added exact timestamp assertions and isolated both events. Added the fixed-panel selection challenge. Removing discovery seed 66012 changes the preferred cap from 20% to 40% without touching a holdout.
- **Engineering reviewer.** Reviewed the catalog, launcher, declarations, test suite and CI. Reproduced the mistaken classification of calibrated and profile-based stress plans, the reserved name `all`, and a draft destination that broke discovery. Fixed all three and added tests. Regression checks now run during bundled runs and verification. An earlier miss retains its evidence and blocks the search. Overrides use a separate unverified label. A version 1 batch also replayed under the new launcher.

## Checks and limits

Public holdings are Birch, Birch, Alder, Alder, Birch, Birch. Vendor holdings are Birch, Birch, Birch, Alder, Alder, Birch. The public account earns 120/100, the vendor earns 90/120. Timely February delivery alone gives vendor NAV 0.90. Timely April delivery alone gives 1.00. Timely delivery of both gives parity. Flat prices remove the return gap. Reversing the price path changes the difference from −0.45 to +0.45. The result measures sensitivity on this constructed path. The challenge tests cover all nine projects and never demand a particular sign from a fresh search holdout.

Two deliberately faulty local builds substituted publication for receipt in the audit output and excluded exact-cutoff facts. The evidence-clock and cutoff tests failed respectively, then passed after restoring the implementation. The existing monthly schedule remains untouched.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --bin simtick --example capacity --example vintages
SIMTICK_PROFILE=debug python3 -m unittest discover -s research -p 'test_*.py' -v
python3 verification/delayed.py -v
cargo test --locked --lib --bins --tests -- --list | python3 verification/methods.py --rust-tests
python3 verification/test_methods.py -v
```

Local checks passed with 226 Rust tests and one ignored calibration test, four schedule checks and 24 research tests. No changes to sampling or uncertainty estimation. The [feature list](../../research/features.md) keeps general plan integration, fiscal calendars, stale facts and benchmark-relative controls open. A real feed would also need reliable receipt logs, field and currency normalization, withdrawals and membership history. Updating a check requires reviewing the method and evidence again. Replaying a batch cannot rule out unrecorded experiments elsewhere.

## Git checkpoint

[0363bf2e283867a3dfd1d59f5ad0c26b14aa164d](https://github.com/drashtishah/simtick/commit/0363bf2e283867a3dfd1d59f5ad0c26b14aa164d) contains the reviewed study, declarations, tests, method records and workflow. The 42 registered methods matched their inputs and named checks. All ten register tests passed. This follow-up links the checkpoint from the review and updates the main guide, roadmap and testing instructions.
