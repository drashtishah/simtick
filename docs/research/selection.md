# Does the chosen stock cap earn enough to matter?

## Protocol set before sampling

Compare the four firms and 12 months in `search --example`. Keep monthly market
weights, immediate fills, free initial holdings and a 10 bp fee on one-way
turnover including the last reset. Against the uncapped control, expect the
chosen cap to improve mean net return by at least **100 basis points** in
both models. That would add one unit per 100 invested over this fictional
year. This is a deliberately demanding teaching threshold.

1. Rank 40%, 35% and 30% caps in that order by **highest candidate mean net
   return** on 32 common discovery seeds, 91001 through 91032 inclusive.
   The first within 1e-12 of the best fractional return wins. Retain every
   score even if every rule loses.
2. Freeze that choice. Let Rust draw **256** distinct 53-bit OS-random
   holdout seeds excluding discovery and save the IDs before evaluating them.
   The target Monte Carlo SE for each model's paired mean is **25 bp**,
   a quarter of the threshold. Assume a 400 bp path SD for planning,
   so ceil((400 / 25)²) = 256 independent histories. No peeking or extension.
3. Challenge the same cap using those same 256 histories as inputs. Within
   each three-month block repeat each company's first log shock for all
   three months. Retain the original market and sector shocks, companies,
   sales growth, carbon charges, valuation, dates and trading assumptions.
   This makes persistent winners an adverse possibility for a cap.
   Report the change in effect within seed as well.

Report achieved SE even when the budget misses. A sample mean below +100 bp
in either model misses the descriptive hurdle. A larger mean with SE above
25 bp misses the precision target. Neither rule is a hypothesis test.

## Why the second generator matters

[The Rust generator](../../src/generator/draws.rs) draws independent monthly
normal log shocks. The [companion](../../verification/selection.py) uses
months 1, 4, 7 and 10 as the start of each firm's three-month blocks. The
monthly company shock still has SD 0.02. The annual sum now has variance
4 × 3² × 0.02², three times the original 12 × 0.02². Persistence changes
cumulative risk and expected compounded sales together. The scenario is
deliberately extreme and has no empirical calibration.

For example, set all innovations to zero except Kiln's +0.02 in month 1.
The stress model gives Kiln a month-three price of
`24 × 1.025³ × exp(0.06)`. The 30% cap starts with less Kiln than the
uncapped 24/42 weight and trails by 162.49 bp over the year. Changing
Kiln's discarded month-two shock to −0.10 leaves every stressed price
unchanged. Month-end holdings earn the next month's return.

The companion rebuilds ordinary sales and quotes from the saved innovations
before doing the same calculation with the block shocks. In each model it
recomputes both accounts with [fractional holdings](../../verification/oracle.py).
Only the ordinary model has Rust accounts for comparison. Each seed gives one
12-month difference in bp, 10,000 × (capped return − uncapped return).
For each series, including stressed minus ordinary differences within seed,
divide its sample SD by √n. The models share innovations and supply 256
paired comparisons.

The 400 bp SD is a planning assumption. As a scale check, opening weights
under the 30% cap differ by about −0.271 for Kiln and +0.090 for each
other firm. With fixed exposures, the company shocks alone imply a rough
annual stress SD of `10000 × 0.02 × 6 × sqrt(0.271² + 3 × 0.090²)`, about
376 bp. Sector shocks, drift and compounding can push it higher.
[Morris, White and Crowther, §5.3, p. 15](https://discovery.ucl.ac.uk/id/eprint/10066118/1/2019%20-%20Morris%20-%20simulation%20studies%20tutorial%20-%20stat%20med.pdf#page=15)
discuss choosing repetitions for Monte Carlo precision. Power would require
a specified test and rejection probability under an alternative. This
exercise estimates conditional means and their sampling errors.

## Reproduce and check the evidence

From the repository root, use a debug build and Python 3.8 or later.

```sh
cargo build --locked
project=$(mktemp -d)
python3 verification/selection.py --project "$project"
python3 verification/selection.py --project "$project" --audit
```

Use `python3 verification/selection.py --check` to test the design, ranking, reuse examples and adverse case without drawing a new holdout.

Omit `--project` on a new run for a disposable check. Keep the directory to
retain the Rust declaration, discovery and holdout runs, frozen selection
and result under `searches/ID/`. The companion adds `challenge.json` with
the model summaries, the reuse scan at creation and per-seed stress returns
(fractions) and differences (bp). The Rust command verifies each completed
search, regenerates markets and replays accounts. The companion rechecks
any saved challenge calculations against the same code and build. It
reports a fresh scan separately from the historical snapshot.

The scan compares declared seed IDs across searches in this parent project,
including holdout against discovery in either order and holdout against
holdout. For example, using one saved holdout seed in a new discovery plan
flags both IDs and their roles even when both Rust checks pass. Shared
discovery alone is expected. An identical declaration with fresh holdouts
is a separate warning because retrying until a favorable result compromises
the fixed budget. A collision, repeated declaration, unfinished search or absence of completed
searches flags the project as exploratory. A complete search matching the
declared design also needs its `challenge.json`. An audit reports missing
files under `missing_challenges` and flags the project as exploratory. The
writer excludes its own pending file while assembling the initial snapshot. Broken complete evidence stops the check. A clean
scan cannot detect standalone runs, removed files, another project or repeated
adaptation on earlier results. [Dwork et al., pp. 1–2](https://arxiv.org/pdf/1506.02629#page=1)
explain why adaptive reuse risks overfitting. This check offers no statistical
protection against reuse.

## First run

| Discovery cap | Mean candidate net return (bp) | Mean gain over control (bp) |
| ---: | ---: | ---: |
| 40% | 1,135.95 | 25.86 |
| 35% | 1,143.78 | 33.69 |
| 30% | 1,151.63 | 41.55 |

| Frozen 30% cap, 256 histories | Mean (bp) | SD (bp) | SE (bp) |
| --- | ---: | ---: | ---: |
| Ordinary gain over control | 36.55 | 266.62 | 16.66 |
| Quarterly shock gain over control | 31.51 | 439.47 | 27.47 |
| Change in gain | −5.05 | 330.09 | 20.63 |

Both sample means missed 100 bp. The quarterly shock SE exceeded 25 bp.
The change was small relative to its sampling error. A new run repeats
discovery and draws a new holdout, so expect different evaluation numbers.
Only the selected rule faced the holdout. The result says little about
which cap is best or what any cap earns in a real market.
