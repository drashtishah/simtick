# Can a new build reproduce an earlier experiment?

**Simtick 0.3.0** starts from [ec197ad](https://github.com/drashtishah/simtick/tree/ec197adb8b9924023e3ce30fbf24444f43965742). The last code and test revision for this review is [28382f9](https://github.com/drashtishah/simtick/tree/28382f91a81ec854511dbe62da9a4f89bff66c5a). See the [command guide](../../../src/cli/README.md#manage-saved-experiments) for a complete example. The economic assumptions, portfolio rules, metric arithmetic and selection policy are unchanged.

A plan says which question to ask and which histories to generate. A manifest lists the evidence files with a fingerprint of each file. A reproduction has a new ID and its own manifest. The new result records which plan it repeated, which build produced the original, and whether the markets and results matched. A matching reproduction on a previously observed seed supplies no independent test of the hypothesis.

## What the reviews changed

Fresh GPT-6.3 Astra reviewers inspected the historical reader, comparison, copy operation, reproduction, history and integrated fixes in separate passes. The Google Antigravity reviews used `gemini-4-neon-medium` on isolated public Rust code, relevant diffs and synthetic examples. No private studies or review transcripts are part of this record. The reviewers looked at code. The checks below were run separately.

### Earlier writers

[40f3b42](https://github.com/drashtishah/simtick/commit/40f3b42) captured a one-month fictional search with the 0.2.1 executable **before** the Rust type change. In the opening portfolio, a 40% limit gives weights of 40%, 20%, 20%, 20%. Squaring and summing gives 0.28 HHI units. The 30% limit gives 0.253333… and candidate 1 wins. The test checks the losing rule, winner and saved holdout through the original selection.

[8210fc4](https://github.com/drashtishah/simtick/commit/8210fc4) replaced repeated JSON field lookups with `RunSummary`, a Rust struct. A misspelled field in Rust now fails compilation. Serialization still uses the original sorted JSON representation because replay compares bytes. Astra checked explicit null uncertainty for one history and traced an earlier 0.2.0 writer that omitted precision fields. [0f8ac7a](https://github.com/drashtishah/simtick/commit/0f8ac7a) preserved those omissions where appropriate and paired each accepted engine with its generator and build format.

Neon inspected the typed diff against the base, archive, run and search code, initial compatibility test, fixture notes and a 0.2.1 manifest and summary. It recommended covering a second market per seed and nonzero uncertainty. [bc73363](https://github.com/drashtishah/simtick/commit/bc73363) exercises both sides of the carbon example on seeds 7 and 19, including regeneration of four files and standard error equal to sample standard deviation divided by √2. The [hosted fixture check](https://github.com/drashtishah/simtick/actions/runs/49785927604) passed. The public 0.2.0 check reconstructs a historical summary shape. Only the 0.2.1 fixtures come directly from the previous writer. Exact replay of a different build can still fail on a prompt, formatting or last numerical digit.

### Comparing and preserving runs

Astra checked [comparison by seed](https://github.com/drashtishah/simtick/commit/f7a7b4d) and the [archive copy](https://github.com/drashtishah/simtick/commit/9a1471f). Neon reviewed the proposed changes on `bc73363`, including both test files, archive verification, review, run and CLI wiring. Matching the seed sets allows reversed input order. A separate check compares both market files for each seed. A seed match alone cannot establish a shared market.

Neon found that identical numerical distributions could set `same_aggregate` even when their units differed. Its example named an unsupported measure. The actual failing test used two supported measures, turnover and fees, with a 100% cap that never binds. Both effects are zero. The test failed before [a0a4ed9](https://github.com/drashtishah/simtick/commit/a0a4ed9) and passed after requiring the same primary measure and seed set. It also covers disjoint seeds. The signed difference test independently subtracts left from right for each seed, then checks the mean and largest absolute difference.

Archiving keeps the source in place. A new destination is reserved exclusively. Simtick checks the source, verifies the staged copy against a second source snapshot and publishes the manifest last. The tests include two answers to the same question, an occupied destination, corrupted files and links. Findings are separate from numerical evidence and are copied at archive time. Later answers stay in the project where they were written.

### Recording the source and displaying history

Astra inspected the working changes after `9a1471f` and `a0a4ed9`. Using a run's path as a destination project created another run inside it and broke subsequent archives. The failure was reproduced in a temporary folder. [e537113](https://github.com/drashtishah/simtick/commit/e537113) checks destination ancestry, makes the new record part of the verified evidence and leaves old findings behind. A later integration pass at [fca282c](https://github.com/drashtishah/simtick/commit/fca282c) caught a link that hides the name of the runs directory. The regression failed before [4dafb1a](https://github.com/drashtishah/simtick/commit/4dafb1a) and now checks that no nested folder appears.

[f2a18e7](https://github.com/drashtishah/simtick/commit/f2a18e7) uses the checked search report directly instead of reopening the files after verification, following Astra's review. A damaged market hides the result and reproduction details for that row. Other rows remain readable. A failed attempt has a separate failure record. History lists indexed attempts and does not recover missing manifests. [fca282c](https://github.com/drashtishah/simtick/commit/fca282c) also checks two cases suggested by Neon. The same ID compares across projects. A prior build's rule is rejected as a baseline for a fee study until reproduced in the current build. For a single month, a fee at the final reset leaves opening HHI unchanged.

A broad Neon pass over the reproduction and history changes timed out after five minutes. The partial response is inconclusive. It did suggest two checks that we could verify independently. First, a malformed source build with an updated local checksum passed verification. A failing test demonstrated this. Second, reproduction was hashing every new file three times. [28382f9](https://github.com/drashtishah/simtick/commit/28382f9) shares the build check with ordinary runs and reuses the manifest checked during comparison. It retains final verification after writing the record. Astra reviewed both follow-up fixes. A proposed strict comparison of the floating-point mean with the largest absolute difference was left out. The mean can round, and the stored result alone cannot establish that the source still agrees. Recheck both runs with `compare`.

A shorter Neon retry completed on the final `lineage.rs`, `history.rs`, `destination.rs` and the supporting diff from `fca282c`. It identified no remaining failure under ordinary local use. We ran its suggested cases separately with the release executable. A missing subdirectory under a run reached through linked storage was refused before writing. With the record rehashed, both a 0.2.0 source carrying a build and a 0.3.0 source missing one failed verification. Detailed history withheld the affected results.

## Repeat the checks

```sh
cargo test --locked --test compatibility --test compare --test export --test management --test history
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
python3 verification/oracle.py -v
python3 verification/delayed.py -v
python3 verification/cost_sensitivity.py
cargo test --locked --release --test calibration -- --ignored --nocapture
```

On Intel macOS with Rust and Cargo 1.100.1, formatting and Clippy passed. All 98 default Rust tests passed. The separate release calibration, five oracle cases, four delayed-signal cases and fee calculation also passed. The [GitHub run at 28382f9](https://github.com/drashtishah/simtick/actions/runs/49788541044) passed the Linux and macOS checks, the Linux calibration and the Kani check of the production signal calendar.

The independent Python calculations check the accounting, delayed signals and fee interaction. The large calibration checks steady and clustered volatility in 512 batches of 64 histories apiece. Neither these checks nor the calendar proof establish the economic realism of a model. The commands were also exercised on disposable projects, including a directory with a space in its name.

**Limits.** The manifest and source record are unsigned. Verification checks consistency against the locally saved fingerprints. Keep both projects to recheck a comparison. Use a quiet directory during copying. Concurrent hostile filesystem changes and power loss are outside the test scope. A local copy on the same disk offers no protection against losing that disk. Keep the whole search folder to preserve its selection. A copied candidate alone cannot reconstruct it.
