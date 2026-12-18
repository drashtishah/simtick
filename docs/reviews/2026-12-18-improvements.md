# When can the same market loss reverse the cap result?

18 December 2026 · Simtick 0.5.0 local working version · [Ranked queue](../roadmap.md)

The starting checkout was clean at `17d22c97a5ee1aed488e51ee916a5191caeb8191`. The reviewed result through `09768743cc7f6509feb9e44881aeefc5cde1a2f5` includes the changes below. Independent Codex reviewers read focused candidate changes in a disposable copy. The lead checked their findings and compared the tracked source files with the checkout. The earlier automatic approval review declined sending unpublished source to an external reviewer. This series used local reviews only.

## 1. Check a fixed market loss before choosing an economic model

The research director prioritised the [earlier hand-set experiment](2026-12-18-scenarios.md) and an old writer. [67f7911](https://github.com/drashtishah/simtick/commit/67f7911) recorded the queue and a disposable compatibility study. [4bb5dbc](https://github.com/drashtishah/simtick/commit/4bb5dbc) implements the [sector example](../../scenarios/README.md#three-ways-to-lose-2). The original reader failed the new test on an unknown phase field. The generator now applies the effective rate to sales and its precision check. An omitted override restores ordinary growth from the changed level. Unknown sectors, ambiguous duplicate rates, declines of 100% or more and fully masked treatments fail.

A skeptic proposed a mixed decline. When materials fall 1.6% and apparel falls 3%, the market loses 2% and the cap loses 2.16%. That adds a −16 bp control to the earlier 0, +32 and −80 bp results. The same reviewer identified a missing multi-phase check. With an inherited 10% gain followed by a 20% materials loss, Kiln ends at $8.8m of annual sales. Overriding that path with 0%, then +10%, gives $11m. Loom stays at $4.18m in both. Tests check plan, inspect, replay and regeneration, plus all unchanged draws. Guidance now identifies both kinds of separate market evidence.

[0976874](https://github.com/drashtishah/simtick/commit/0976874) tests [two interpretations of sector exposure](../research/sector-sensitivity.md) after checking the two IMF papers. A macro reviewer independently reconstructed 325 one-month pairs from prices and asked for an explicit sign check. It now runs for every pair. At equal quiet losses, swapping the more sensitive sector changes the cap effect from −29.09 to +18.82 bp after rescaling. This tests hypothetical sales responses. Estimating them requires a defined sample, dates, comparable company data and a held-out test.

## 2. Separate shared shocks, volatility and the floor

[bb0c7fd](https://github.com/drashtishah/simtick/commit/bb0c7fd) adds full phase noise overrides and uses the effective scales for search and uncertainty warnings. The first test failed on the old reader. The simulation reviewer checked quiet months 1–6, double market and quadruple sector scales in 7–8 and restoration in 9. The reviewer also identified stale quarterly stitching. The [calibration](../../verification/calibration.md) now generates one continuous annual history. The old analytical thresholds remain unchanged. A second research reader checked both cases and corrected the documentation of seed changes and fixed multiples.

| 512 batches of 64 histories | RMS reported SE | Analytic SE | Batch means within two SE of zero |
| --- | ---: | ---: | ---: |
| Steady | 0.011188 | 0.011227 | 485 |
| Clustered | 0.011235 | 0.011253 | 486 |

The SE units are fractional returns under a known two-firm null. The same innovations appear in both models. [6b43a78](https://github.com/drashtishah/simtick/commit/6b43a78) adds [monthly diagnostics and a shuffled-month control](../research/return-diagnostics.md). The statistics reviewer checked normal tail probabilities and flagged zero-return spells. Comparing price and revenue on identical paths gave lag-one correlations of absolute changes of 0.027 and −0.004 under steady scales. The first tiny floor test had a constant lagged series. Adding a final small move kept the correlation defined. Long-memory and real-data validation remain open.

## 3. Reconcile the fee result

[11c6569](https://github.com/drashtishah/simtick/commit/11c6569) tests the fee guards directly, a cap at one third and one floating-point step below, and proportional redistribution. The maintainer showed that 60%, 30%, 10% passes a free-weight ratio test on values 4, 3, 1 despite a correct answer of 50%, 37.5%, 12.5%. The strengthened property checks capped stocks too. The extracted guards still run after archive checks. End-to-end tests of these two rejection paths remain open.

[1f0a057](https://github.com/drashtishah/simtick/commit/1f0a057) reconstructs both accounts across [the same 64 histories](../../verification/README.md#why-did-the-cap-result-change). The performance reviewer requested independent byte comparison, a paired SE check and a known reversal. All three now run. An initial Python 3.8 failure on strict zip was fixed with explicit length checks.

| Fee per unit of turnover | Mean cap effect | Extra direct fees | Reduction in cap effect vs free | SE of reduction | Last fee gap |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 bp | −22.087 bp | 0 | 0 | 0 | 0 |
| 10 bp | −22.733 bp | 0.630 bp | 0.646 bp | 0.021 bp | 0.044 bp |
| 50 bp | −25.314 bp | 3.147 bp | 3.227 bp | 0.103 bp | 0.219 bp |

Direct fees and the last fee gap use initial wealth. Earlier deductions change later investment gains or losses. At 50 bp the mean cap effect itself has an SE of 18.730 bp. No sign reversed across these fee levels on the 64 paths. In the separate two-month positive control, seed 7, the capped portfolio leads by 0.795 bp just before the final fee and trails by 0.703 bp afterward. These results concern the bundled benchmark, which barely trades.

## 4. Follow a run across interruption and upgrades

[1139523](https://github.com/drashtishah/simtick/commit/1139523) exposes unverified pending run paths separately. The systems reviewer found that an initial change could hide a successful write through a linked storage root. A Unix test reproduced missing status. Keeping linked roots while excluding linked attempt directories and markers fixed it. Pending paths can still belong to active writers. No automatic repair or deletion was added.

The 0.4.1 writer produced a quiet run, a reproduction, four ordinary examples and a search. The new reader verified, replayed and regenerated all six runs, verified three search runs and left all 192 files unchanged. The separate 0.4.0 check again replayed all six and regenerated four. Both earlier deterministic paths differed as [previously recorded](2026-12-18-perspectives.md). Keep old binaries for historical byte checks. This is a local compatibility result on Intel macOS.

## Repeat from the engine root

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
PROPTEST_CASES=2048 cargo test --locked --test portfolio --bin simtick
cargo test --locked --release --test calibration -- --ignored --nocapture
cargo build --locked
python3 verification/oracle.py -v
python3 verification/delayed.py -v
python3 verification/cost_sensitivity.py
python3 verification/fee_grid.py --details
python3 verification/market_diagnostics.py
python3 verification/sector_sensitivity.py
python3 verification/compatibility.py "$WRITER_041" target/debug/simtick
```

Set `WRITER_041` to an original 0.4.1 binary before running the final line. The candidate passed formatting, Clippy, 146 regular Rust checks including doctests, the separate release calibration, six rational-model tests, four delayed-signal tests and the studies above. Builds used cached dependencies. No hosted CI, additional operating system, Kani or Lean runs were performed. The new inputs extend JSON plans while preserving earlier omissions. Rust callers building a Phase literal must supply `sector_growth: Default::default()` and `noise: None` for the earlier behaviour.
