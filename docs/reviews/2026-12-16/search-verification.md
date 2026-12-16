# Can two readers disagree about a verified search?

16 December 2026. Started at [3f38d36](https://github.com/drashtishah/simtick/tree/3f38d369fd350d8dfae2f10feebc94458bf726e7). An earlier independent Google review of search had timed out. This pass covered the frozen decision, report and underlying run manifests. The pricing model, trading rules, selection criterion and statistical calculations stayed fixed.

## A cap that disappears from the record

In the public example, the goal is lower mean HHI, a measure of concentration. The 30% cap wins on the three discovery paths. A reader should be able to find `0.3` at `holdout_plan.comparison.variant.cap` in `selection.json`.

A fresh GPT-6.3 Astra skeptic supplied two edits. I reproduced both in a disposable search and tried a third. For each edit I updated the selection checksum in `result.json` and left all three underlying runs alone.

| Change | What a reader sees |
| --- | --- |
| Add a top-level `primary` of `net_return` | Two different goals in one selection |
| Replace the winning strategy with `["market", null, 0.3, 1, 0, 10.0]` | A list with no named cap |
| Keep only `{"cap": 0.3}` in the strategy | The recorded fees and signal timing disappear |

All three passed the old check. Rust's JSON reader could recover the same strategy from a list or fill missing defaults. Comparing two decoded plans therefore missed the difference. [7e880f4](https://github.com/drashtishah/simtick/commit/7e880f44b550a76d96f9df209f3c795fac1673c7) rebuilds the entire selection using the writer, the checked discovery rows, the recomputed winner and the validated fresh seed list. It compares the exact bytes, including the individual result entries. Each edit now produces `evidence_mismatch` at `selection.json`. Intact and restored examples pass.

## Two checksums for one file

A fresh Astra reviewer of the fix supplied a second counterexample. Insert a false checksum for `plan.json` immediately before the real one in the holdout manifest. Update its digest in the report. The ordinary Rust map kept the last value. Both verification commands accepted the contradiction. Replacing the manifest or its build record with a list also passed.

[c53b3d6](https://github.com/drashtishah/simtick/commit/c53b3d66240f7fec670ec5f818bac5e3da8ffed3) checks each decoded filename as the reader receives it. A second occurrence now fails even when it spells the dot as `\u002e`. Both records require named fields. Another Astra reviewer showed that a three-character source digest survived a matching outer hash. Current builds now require 64 hexadecimal digits and a nonblank target. A final Astra pass checked the array detection and compatibility. A literal bracket inside a string, pretty-printed records and a legacy 0.2.0 manifest without build data pass.

The check belongs in the shared manifest reader because ordinary runs had the same defect. Malformed manifest content now reports `evidence_mismatch` at `manifest.json`, prefixed with the search stage when applicable. File access failures retain their I/O errors.

## Independent checks and limits

Two isolated `gemini-4-neon-medium` static reviews completed. The first read the search diff against 3f38d36, search and design modules and search tests. It found no additional selection defect and suggested changing a reported standard deviation of `0.0` to `-0.0`. The old verifier accepted that byte change. A one-month test now catches it in both ranking directions. The second read the initial manifest diff against 7e880f4, including its regression, plus archive, I/O and search modules. It recommended positive tests of reformatted and legacy files. It preceded the build format check and the optimization that inspects JSON shape only when a literal opening bracket occurs. Local checks covered those changes. Neither Google review executed code or accessed local experiments.

Two further Astra readers independently checked the scope of the concentration claim from saved holdings and ending wealth. Summing the squared weights at each close from 0 through 11 and averaging those twelve sums reproduced the saved paired results. Using closes 1–12 changes the answer because the last reset earns no subsequent return. Both readers found a path with lower concentration and lower ending wealth. The holdout compares the selected cap with uncapped weights. It cannot rank the two candidate caps. The observed holdout stayed out of selection.

The records remain unsigned. A consistent replacement of a whole study or undisclosed reuse of seeds can escape these checks. A correctly formatted source digest alone cannot authenticate the source.

## Reproduce from the engine root

The regression tests use disposable projects and update the outer hashes themselves.

```sh
cargo test --locked --test search
cargo test --locked --test cli different_builds_cannot_be_mixed_in_a_fee_study
```

The [full suite](../../../tests/README.md) passed on Intel macOS with Rust 1.93.0. It included formatting, Clippy, 82 default Rust tests, the separate release calibration, five Python base checks, four delayed-account checks and the independent fee calculation. [GitHub Actions at c53b3d6](https://github.com/drashtishah/simtick/actions/runs/49727949618) passed on Linux and macOS and ran the Kani calendar checks. Those proofs concern timing.

Both existing 64-history studies passed verification and regeneration. Their archived executables replayed both. The revised reader replayed the 0.2.1 study and verified all three runs in an existing search. Use the original executable for 0.2.0 replay. Private run IDs and files stay local.
