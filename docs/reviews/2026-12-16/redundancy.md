# Redundancy review · Simtick 0.4.0

The [cleanup follow-up](../2026-12-17-cleanup.md) records which changes shipped and how we checked them.

**First recommendation** — Skip the extra checksum calculation after a successful replay comparison. Keep the comparison itself. The next small cleanups are one shared definition of zero noise and two pairs of identical test helpers.

We reviewed [164b5a802119268d37ce6291b6b38f3d9d219036](https://github.com/drashtishah/simtick/tree/164b5a802119268d37ce6291b6b38f3d9d219036) with a clean working tree. All changes described as probes ran in disposable copies. This review changes documentation only.

## Replay builds a list it throws away

A manifest lists the expected checksum of each saved file. [Archive verification](../../../src/cli/archive.rs#L171-L238) checks the files against that list. [Replay](../../../src/cli/run.rs#L266-L277) then recalculates the backtest from the saved markets and compares the bytes to the original output. These checks answer different questions.

After a match, [Archive::bytes](../../../src/cli/archive.rs#L134-L151) also computes another SHA-256 checksum and puts it in a new map. Replay uses the run ID, never reads that map and skips saving it. A new run does need the map.

| Operation on the example projects | Full archive checks | Replay byte comparisons | Unused checksum insertions |
| --- | ---: | ---: | ---: |
| Replay one three-seed rule run | 1 | 19 | 19 |
| Verify a search with two candidates and a holdout | 6 | 82 | 82 |
| Detailed history with just that search | 6 | 82 | 82 |
| Reuse a 64-seed baseline for a fee comparison | 3 | 324 | 324 |

With four shared files and five files per seed, the two three-seed candidates and eight-seed holdout have 19 + 19 + 44 = 82 files. This excludes the manifests themselves. A separate scenario market or a reproduction record changes the file count. The 64-seed case checked the baseline twice and the new fee run once. Only the baseline was replayed.

**Probe** — In a temporary build, move the single checksum insertion inside the write branch, just after the file write. All 116 regular Rust checks passed. The separate release calibration was outside this probe. Responses matched the installed 0.4.0 build for replay, regeneration, search verification, detailed history and the 0.2.1 and 0.3.0 examples. Appending one space to a copy of the seed 7 control file failed verification. Updating its checksum let verification pass, but both builds still rejected the altered bytes during replay.

## Which repeated checks should stay?

[Search verification](../../../src/cli/search.rs#L221-L244) first checks a candidate, reconstructs the entry, regenerates its markets and then calls replay, which checks the files again. [Reusing a fee baseline](../../../src/cli/sensitivity.rs#L68-L76) also performs a second check. Both Astra and Neon suggested passing the previously checked plan and manifest directly into replay. We would keep the second check for now.

**Counterexample** — In a disposable search, insert a test hook immediately after regeneration and before replay. Replace the candidate manifest with an empty JSON object. The existing second check reported `candidate[0].manifest.json` as damaged. A temporary replay helper reusing the earlier verification reported `verified: true`. Both paths passed with the hook disabled. The second check detects this particular change. It cannot guarantee an atomic snapshot while another process is writing. Any redesign must specify which version of each file was checked.

Also keep [reproduction's source and child checks](../../../src/cli/lineage.rs#L71-L108). The source can change as the child runs, and adding the reproduction record changes the child manifest. Preserve the independent Python accounting checks, Kani calendar proof, platform matrix and tests with distinct corruption cases.

## Small maintenance improvements

* [Run summaries](../../../src/cli/run.rs#L180-L184) and [search validation](../../../src/cli/search/design.rs#L69-L75) independently check whether market, sector and company shocks are all zero. Put the predicate on `Noise` and keep the responses separate. For seeds 7, 19 and 42, zero noise marked the run deterministic and blocked search. Setting just one source to 0.01 allowed search and cleared the flag in each of the three cases.
* Two pairs of CLI helpers have identical bodies. [Compare](../../../tests/compare.rs#L4-L14) and [search](../../../tests/search.rs#L6-L16) change the working directory. [Evidence](../../../tests/evidence.rs#L5-L14) and [management](../../../tests/management.rs#L10-L19) inherit it. Share setup within each pair and preserve that difference. Keep the default-project, separate output stream and standard input tests distinct. The [selection](../../../tests/search.rs#L320-L331) and [manifest](../../../tests/search.rs#L363-L374) tests can also share their setup. They detect different failures.

## Measure before adding complexity

* Neon spotted repeated market generation. Verification regenerated 14 markets for 11 distinct seeds. Both candidates use the same discovery scenario and seeds 7, 19 and 42. Each of the three pairs of saved market files matched byte for byte. Reusing the expected digest for each discovery seed within one verification could avoid three generations. Still check every candidate's files against its own manifest and the expected digest, replay each run and regenerate the holdout separately. This proposal assumes deterministic generation and would remove an incidental repeatability check.
* [New searches](../../../src/cli/search.rs#L170-L195) reopened 14 pair files for variant values already available [during execution](../../../src/cli/run.rs#L134-L157). Returning the values internally could avoid these reads. Preserve the same seed order, direct variant means and independent reconstruction from disk during verification. Recovering the variant from rounded differences can lose the winning margin.
* In a three-seed, 12-month example with two portfolios, we counted 72 [stock-order sorts](../../../src/backtest/mod.rs#L86-L126) and 144 [monthly concentration calculations](../../../src/analysis/mod.rs#L94-L106). Stock order is fixed across frames. Monthly concentration contributes to both the whole period and its phase. Profile before storing extra state. Preserve ascending ID summation order, separate phase drawdown peaks and the [rounding regression](../../../tests/portfolio.rs#L92-L109).

## Scope and reproduction

Three independent GPT-6.3 Astra reviews covered the engine, CLI and test infrastructure. A fourth challenged the replay and mutation probes. Google Antigravity `gemini-4-neon-medium` read isolated copies of CLI archive, run, search and sensitivity code and the search tests. Reviewers received no private studies. A scan of 31 Rust files in `src` and 15 in `tests` compared eight consecutive trimmed lines after skipping blanks and full-line comments. The only matches under `src` were overlapping setup lines in two inspection tests. This simple scan cannot find every equivalent algorithm or unused public interface.

Run the suite in a disposable checkout before adding diagnostics. For counts, add temporary counters before building. Place them at entry to `verify_selected`, before the byte comparison and before the replay-only map insertion in `Archive::bytes`, at each pair load in `entry`, and inside the per-market check in `regenerate`. Count these separately from elapsed time. The following commands use only fresh example projects.

```sh
cargo test --locked
cargo build --locked
sim=target/debug/simtick
work=$(mktemp -d)
"$sim" search --example > "$work/design.json"
"$sim" --project "$work/search" search "$work/design.json" > "$work/result.json"
id=$(python3 -c 'import json,sys; print(json.load(sys.stdin)["search_id"])' < "$work/result.json")
"$sim" --project "$work/search" search --verify "$id"
"$sim" --project "$work/search" history --details
"$sim" --project "$work/fees" cost-sensitivity > "$work/fees.json"
base=$(python3 -c 'import json,sys; print(json.load(sys.stdin)["first"]["run_id"])' < "$work/fees.json")
"$sim" --project "$work/fees" cost-sensitivity --run "$base"
```

The probes counted operations. No wall-clock speedup was measured. The digest reuse, shared helpers and numerical optimizations remain proposals. No run format or financial assumption changed.
