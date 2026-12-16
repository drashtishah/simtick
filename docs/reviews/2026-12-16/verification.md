# Which errors could pass verification?

**16 December 2026 · Independent Codex review · [ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf](https://github.com/drashtishah/simtick/tree/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf)** · Clean snapshot. Reviewed both verification scripts, all four Lean statements and proofs, all four Rust integration suites and the documented mutation selections.

**Medium coverage risk.** Four deliberately incorrect changes each passed all 37 Rust tests, five Python tests and the fee checker. These are gaps in regression detection. I found no corresponding error in the original code. Each row describes a separate experiment in a disposable source copy. Make one substitution and repeat the four commands below.

| Location in src | Injected error | Suggested assertion |
|---|---|---|
| [analysis/mod.rs L32](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/analysis/mod.rs#L32) | Return `self.net_return` for `Metric::MaxDrawdown` | Set each metric as primary. For seed 1 in the free cap study, drawdown changes by −0.35483 percentage points while return changes by +0.87630. |
| [backtest/rules.rs L158](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/backtest/rules.rs#L158) | Change subtraction to addition in `Self::Sub` | Verify each operator and eligibility. With price 2 minus constant 3 the stock must be excluded. |
| [backtest/mod.rs L115](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/backtest/mod.rs#L115) | Append `.filter(\|&t\| t > 0 \|\| strategy.signal_lag_months == 0)` to `checked_sub(...)` | At lag one, equal weights and prices (1,1) → (2,1), month one uses month zero and trades 1/6 one way. |
| [cli/sensitivity.rs L110](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/cli/sensitivity.rs#L110) | Replace `summarize(&base)` with `summarize(&changed)` | Check both labelled cap effects. Free and paid means are −0.22087041 and −0.23700824 percentage points. |

[Earlier mutation counts](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/tests/README.md) cover selected operations on older builds. These four targeted changes used manual substitutions. The two [generated properties](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/tests/portfolio.rs#L130-L151) cover opening budget and cap bounds plus two-stock market tracking over one return. Add proportionality among free holdings and cases at the exact feasibility boundary. The [10,000-month check](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/tests/market.rs#L57-L84) tests selected moments on one seed. Serial dependence and tail shape remain open.

## Reproduction and independent calculation

```sh
cargo test --locked --offline
cargo build --locked --offline
python3 verification/oracle.py -v
python3 verification/cost_sensitivity.py
```

All passed on the original revision. [oracle.py](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/verification/oracle.py) uses rational, deterministic sales, carbon expenses, a valuation floor, exhaustive cap allocation, share accounting, positive weight trades, phase metrics and all peak–trough pairs. It checks an infeasible cap and a carbon counterfactual. The noisy 16-seed HHI check takes saved weights as given. [cost_sensitivity.py](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/verification/cost_sensitivity.py#L42-L84) matches market bytes and recomputes interaction statistics from Rust's saved primary differences.

For a stronger check I reconstructed the four portfolios per seed directly from the saved markets. Run this from the original build after the commands above.

```sh
python3 - <<'PY'
from verification import cost_sensitivity as cs, oracle
from fractions import Fraction as F
from pathlib import Path
import json, tempfile
with tempfile.TemporaryDirectory() as tmp:
    effects, error = [], 0
    for fee in (0, 25):
        root = cs.run(Path(tmp)/str(fee), fee)
        effects.append([])
        for seed in cs.SEEDS:
            d = root/str(seed)
            frames = json.loads((d/'market.json').read_text(), parse_float=F)['frames']
            ends = []
            for arm, cap in [('control', F(1)), ('variant', F(2,5))]:
                ref = oracle.portfolio(frames, cap, 1, fee)
                rows = json.loads((d/(arm+'.json')).read_text())['records']
                assert len(rows) == len(ref)
                error = max(error, max(abs(x['nav']-float(y['nav'])) for x,y in zip(rows,ref)))
                ends.append(ref[-1]['nav'])
            effects[-1].append(100*float(ends[1]-ends[0]))
    print(error)
    cs.report('change', [b-a for a,b in zip(*effects)])
PY
```

Maximum absolute NAV discrepancy across 3,328 closes was 1.33 × 10⁻¹⁵. Mean change was −0.01613784 percentage points, sample SD 0.00410863 and Monte Carlo SE 0.00051358. The sampling unit is a matched history. See [NIST §7.3.1.1](https://www.itl.nist.gov/div898/handbook/prc/section3/prc311.htm).

## Proof boundary

[Simtick.lean](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/verification/lean/Simtick.lean) bounds capped totals over natural numbers and derives infeasibility from insufficient capacity. It proves a scaled charge split by distributivity and monotonic company cost in retained units at fixed gross charge. Interpreting scaled amounts as fractions requires a positive common denominator. Allocation correctness, floating-point behavior and Rust equivalence remain outside these statements.

The lead reviewer independently ran `lean verification/lean/Simtick.lean` with Lean 4.12.0 (`dc2533473114`, Darwin x86_64). All four theorems checked and Lean reported each independent of axioms.

Economic realism requires its own evidence. [Sargent §§7–8](https://ics-websites.science.uu.nl/docs/vakken/msosi/VerificationValidationSargent.pdf) and [NASA-STD-7009B §§4.2.3–5](https://standards.nasa.gov/sites/default/files/standards/NASA/B/1/NASA-STD-7009B-Final-3-5-2024.pdf#page=28) distinguish implementation checks from validation for an intended use. The latter is a methodological reference.
