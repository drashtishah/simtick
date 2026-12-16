# Can another researcher reproduce the result?

Fresh Codex review of clean [ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf](https://github.com/drashtishah/simtick/tree/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf). I read the archive, run, I/O and query modules, their CLI callers and [integration tests](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/tests/cli.rs). I built both revisions with locked dependencies, Rust 1.93.0, x86_64 macOS. Findings describe the reviewed revision before fixes.

## Medium impact — two builds share an ambiguous version

[Manifest checks](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/cli/archive.rs#L72-L125) identify builds by package version and a fixed generator label. Both revisions say `0.2.0` and `annual-pe-v1`. An untouched older study replayed on its original build. The reviewed build verified 19 files, then replay failed on `summary.json`. The newer summary adds precision fields. The three markets, six portfolio files and three pair files matched byte for byte on fresh execution. Both means were −0.10463539410515257 HHI units.

[Fee sensitivity](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/cli/sensitivity.rs#L71-L99) accepted the older run and matched three markets. The 10 to 25 basis point change had zero effect on the cap's HHI difference, as expected. Matching markets alone leaves changes in portfolio calculations between builds uncontrolled.

From the reviewed revision, reproduce in a scratch project.

```sh
d=$(mktemp -d)
mkdir "$d/old"
git archive a3defdc | tar -x -C "$d/old"
cargo build --release --locked --manifest-path "$d/old/Cargo.toml"
cargo build --release --locked
old="$d/old/target/release/simtick"
new=target/release/simtick
"$new" example cap | "$old" --project "$d" run - > "$d/result"
id=$(python3 -c 'import sys,json; print(json.load(sys.stdin)["run_id"])' < "$d/result")
"$old" --project "$d" replay --run "$id"
"$new" --project "$d" verify --run "$id"
"$new" --project "$d" replay --run "$id"
"$new" --project "$d" cost-sensitivity --run "$id" --cost-bps 25
```

[Sandve et al., Rules 1, 3 and 4](https://journals.plos.org/ploscompbiol/article?id=10.1371/journal.pcbi.1003285) motivate preserving precise program versions and analysis steps. Record the source revision, local modifications, lockfile digest, compiler, target and evidence format. Distinguish incompatible reports from changed calculations. Recompute baseline pairs under the current build before reusing them for fee comparisons.

## What replay establishes

[Rules 5, 6 and 8](https://journals.plos.org/ploscompbiol/article?id=10.1371/journal.pcbi.1003285) support saving intermediate values, seeds and multiple levels of detail. For each of `cap`, `carbon`, `lag` and `custom`, pipe `example NAME` into `run -` in a fresh project. Run `verify` and `replay` with each ID. All 12 pairs replayed. Python hashlib confirmed 79 hashes. Paging `logs --limit 13` via `--offset` reproduced all 312 JSON events in order. For seeds 7, 19 and 42, feeding each plan's scenario to `generate - --seed S --full` reproduced every control market byte. Omitting the input reproduced all three charged carbon variants.

Appending a space to `19/market.json` in the custom study stopped verification and replay. Seed 7 inspection and summary status remained available by design. In a disposable cap study, changing saved market noise from 0.015 to 0.025 and updating only the plan hash let both checks pass. Regenerating changed all three markets. [Replay](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/cli/run.rs#L42-L71) explicitly uses saved markets. An optional regeneration check would test the seed-to-market link. The unsigned manifest assumes trusted storage. Cross-platform identity remains untested.

## Low impact — recovery and reporting

- [Input handling](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/cli/io.rs#L62-L83) rejected malformed input and 8 MiB plus one byte without recording attempts. Setting the carbon example's comparison values to `[1e308,0,0]` recorded a failed trial at seed 7, variant month 1, Kiln. Creating a regular file named `failures` before running hid that numerical error behind an I/O error and left a pending directory. [Report both errors](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/cli/run.rs#L141-L152) with the recovery path.
- Creating an empty `runs/09999999999999999999-1` directory made [history](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/cli/query.rs#L33-L71) list a completed run and default status return `unknown_run`. Check for a directory and manifest or failure record before classifying attempts. Test partial copies separately from interrupted writes.
