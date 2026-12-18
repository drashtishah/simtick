# Worldwide generation review

18 December 2026 · Base `54a8be4daa71817683996297dcacb0b3a6daa77f` · [Reviewed 0.7.0 implementation and fixes](https://github.com/drashtishah/simtick/commit/3ff750dee38e1054c10aabcfbcdac5ee720952be)

Can we change the common growth process without inserting historical stock paths, and apply a declared loss relative to a matched baseline? Inspect the [source, assumptions, commands and worked examples](../research/worldwide.md). No strategy was selected or evaluated for predictive power. This was a deterministic verification exercise using the same fictional firms, seed 7 and the bundled phase schedule unless specified.

## Independent checks and decisions

- A local contributor extracted the ten WDI years and reviewed the ZIP structure and reference calculations. The independent research director compared all 2,660 cells and confirmed 199 complete economies and 48 complete aggregates. The lead reproduced the committed bytes from the original ZIP. We kept missing entries visible and blocked calibration for them. The numerical reviewer changed one Aruba value that was outside the three reference examples. The offline check now pins the entire snapshot digest as well.
- The director independently obtained 0.4771873% monthly trend and 0.01250482 monthly common log SD for India. They also used the first two months of seed 7, rescaling the market innovation and preserving the other shocks. On a two-month first phase, Kiln ends at $10,121,367.04 without a loss and $7,591,025.28 with a 25% stress. The Rust test checks both values to half a cent. A different contributor independently calculated the US parameters using a product of annual factors and sample SD. The lead confirmed the default phase-two result separately.
- The skeptic found that comparing only the rate could admit a 27-fold error in surviving sales near a total loss. At the other extreme a tiny EAS shock could disappear. Reproduced the failing boundaries. Check the smaller of the actual lost or remaining shares, require a resolvable monthly difference and reject growth replacements in the comparison. The follow-up found a one-unit rounding case with growth of 0.8, and a public constructor that allowed a flat control to be changed to 100% growth before a loss. Both failed as predicted and now have regression tests. The checks guard the stated path, without promising exact money arithmetic at arbitrary scales.
- A CLI reviewer showed that explicit input of the same built-in JSON could produce different phase labels and market hashes. File, stdin and omitted input now agree on that example and custom names survive. A 0.6.0 replay initially failed on summary bytes. The stored default now omits generation metadata just as the original did. New CLI responses identify the mode explicitly. Existing run directories were never migrated.
- The seven prior records sharing changed files cover valuation, sector exposure, the three macro studies, precision and compatibility. The new guard affects non-fictional inputs only. Existing macro and sampling fixtures explicitly use the fictional default. The valuation, pricing, randomness, accounting and paired-estimate algorithms are unchanged. Reran their checks before renewing the affected records.

## Limits

The [IMF study](https://www.imf.org/-/media/files/publications/wp/2021/english/wpiea2021278-print-pdf.pdf#page=10) motivates a sectoral sales proxy. Our country-wide rule and conversion of annual moments into independent monthly increments are stronger assumptions. They are unvalidated for individual firms. The published series can reflect revisions, fiscal years and exceptional events. A longer multi-economy test using information available at each decision remains open. The [method register](../research/methods.json) records these limits.

Reviews were local and independent. Automatic approval review had rejected disclosure of unpublished code through the Google CLI, so the candidate was kept local. Hosted platform, Kani and Lean checks were outside this pass.

## Local evidence

The tested 0.7.0 source digest is `50ba50a26bfd885b367a4d09d38d549fc16fd8a16d768e03882261fc56c2941e`. The digest includes the WDI snapshot. The starting plan schema remains compatible with earlier JSON. Rust callers constructing a Scenario literal now specify `generation: Default::default()` for a fictional market.

- macOS, locked offline dependencies. Formatting, Clippy on all targets with warnings denied and 190 Rust tests including doctests passed. The separate release calibration passed 512 batches of 64 histories per volatility model.
- All 24 method records matched, including the Cargo test list. Eight register tests, six independent arithmetic tests and four delayed-signal checks passed. Reran GDP extraction, India, cost, sector, volatility, fee and selection diagnostics. Rechecked the retained selection study without drawing a new holdout.
- Used original 0.4.1, 0.5.0 and 0.6.0 writers for disposable projects. Each passed verification, regeneration, replay and three nested search runs. The 192, 202 and 202 source files respectively remained unchanged.
- Ran the fictional example and the two Brazil examples in a temporary project. Checked status, regeneration, replay, attribution, a matched comparison and a disposable stress-mode search through verification. The temporary search tested software behaviour only.
