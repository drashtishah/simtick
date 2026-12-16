# When can a paired result change sign?

Independent Codex review of clean [ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf](https://github.com/drashtishah/simtick/tree/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf). I reviewed [experiment.rs](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/experiment.rs), [sensitivity.rs](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/cli/sensitivity.rs), all [experiment tests](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/tests/experiment.rs) and [both sensitivity tests](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/tests/cli.rs#L237-L289). All nine passed. No engine edits.

## Medium severity · Large portfolios can reverse a known loss

The carbon example holds the market with fixed shares. The closing difference in annual charges multiplied by P/E removes $480,000 from Kiln, $120,000 from Forge and $75,000 from Loom. With no binding floor, the exact return difference is −675,000 / 42,000,000 = −0.01607143 on every history. I checked matched shocks and sales for all 13 closes on seeds 7, 19 and 42. The ordinary example agrees within 1.2 × 10⁻¹⁵. Its reported Monte Carlo error of 5.0 × 10⁻¹⁶ reflects rounding.

Stress the same identity with 360 recovery months at 10% monthly growth. Seeds 1–9 yielded five losses, one tie and **three gains** with no warnings. Seed 5 returned +1.625 in debug and release. Its closing equity values were identical across arms at machine precision. The control and charged NAVs were 851546106596533.9 and 851546106596535.5.

[Valuation](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/generator/mod.rs#L50-L55) can lose a small charge at huge sales levels. [Compounding](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/backtest/mod.rs#L84-L99) accumulates rounding independently before [subtraction](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/analysis/mod.rs#L128). A compensated average cannot recover the difference. Keeping 3% monthly growth for 300 recovery months and removing the charge in recovery produced three negative counts even though the exact effect is zero. Add both regressions and flag unresolved contrasts based on operand magnitude and accumulated precision before interpreting sign counts. This is an extreme range test. The default year remains well resolved.

## Why fees changed the cap effect

[Validation](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/experiment.rs#L53-L155) enforces unique seeds, one resolved top-level rule change or one replacement phase series. [Execution](https://github.com/drashtishah/simtick/blob/ca97822d85dfb3c0c04c9e18c4fa3e83b3ff7aaf/src/cli/run.rs#L16-L66) shares one market or checks shock alignment. A replacement formula can combine several economic choices. The comparison identifies their combined effect inside the model. The fee command checks stored hashes and seed labels and changes both fees together.

For each arm, let W be terminal wealth without fees and T each monthly one-way turnover. The loss at 25 basis points equals `W × (1 − ∏(1 − 0.0025 T))`, including the final reset. Weights and turnover were identical across fees, and all 64 market files matched byte for byte. Subtracting capped loss from control loss independently reproduced each reported interaction within 1.2 × 10⁻¹⁵ of opening NAV.

- Immediate market weights drift exactly with prices. Maximum measured cumulative control turnover was 9.65 × 10⁻¹⁶. The interaction must be nonpositive. All 64 were negative, averaging −1.61378 basis points of return, sample SD 0.41086 and standard error 0.05136.
- With both signals one month old, both rules trade. I found 33 positive and 31 negative changes, mean +0.05777 basis points with standard error 0.04767. On seed 12 capped turnover exceeded control, 12.82% versus 12.73%. Lower capped terminal wealth helped keep its loss smaller, 3.6723 versus 3.6926 basis points. Add this two-trader test.

## Limits on inference

One observation per seed preserves covariance per [Glasserman and Yao §1](https://business.columbia.edu/sites/default/files-efs/pubfiles/4261/glasserman_yao_guidelines.pdf#page=1). Treating fee levels as independent would yield 26.46 basis points of standard error. The paired calculation uses sample SD divided by eight per [Morris et al. §5.2, Table 6](https://pmc.ncbi.nlm.nih.gov/articles/PMC6492164/). Independent draws from a fixed model remain an assumption.

Keeping just the 30 favorable zero-fee histories would move the mean cap effect from −0.221 to +1.006 percentage points. Record all searches, freeze the choice and retest on unused seeds. [Harvey, Liu and Zhu, abstract](https://people.duke.edu/~charvey/Research/Published_Papers/P118_and_the_cross.PDF#page=1) motivate accounting for selection across factors. Their empirical thresholds concern different data. Two fee levels establish a local interaction. [Saltelli and Annoni §1](https://www.andreasaltelli.eu/file/repository/PublishedPageNumbers.pdf#page=2) explain the need to vary other assumptions too.

## Reproduce with jq and the checked CLI

```sh
cargo test --locked --test experiment
cargo test --locked --test cli sensitivity
d=$(mktemp -d)
simtick --project "$d" cost-sensitivity > "$d/result.json"
python3 - "$d" <<'PYTHON'
import json, math, pathlib, statistics, sys
d = pathlib.Path(sys.argv[1])
result = json.loads((d / "result.json").read_text())
effects = []
for seed in range(1, 65):
    a, b = [d / "runs" / result[x]["run_id"] / str(seed)
            for x in ("first", "second")]
    assert (a/"market.json").read_bytes() == (b/"market.json").read_bytes()
    def loss(arm):
        rows = json.loads((a/arm).read_text())["records"]
        growth = sum(math.log1p(-.0025*r["turnover"]) for r in rows)
        return -rows[-1]["nav"] * math.expm1(growth)
    effects.append(loss("control.json") - loss("variant.json"))
    def delta(path):
        return json.loads((path/"pair.json").read_text())["overall"]["primary_delta"]
    assert abs(effects[-1] - (delta(b)-delta(a))) < 2e-15
print(statistics.mean(effects)*10000, statistics.stdev(effects)*10000/8)
PYTHON
simtick example carbon | jq '.seeds=[range(1;10)] |
  .scenario.phases[2] |= (.months=360 | .monthly_growth=0.1)' |
  simtick --project "$d" run -
simtick example carbon | jq '.seeds=[range(1;10)] |
  .scenario.phases[2].months=300 | .comparison.values[2]=0' |
  simtick --project "$d" run -
id=$(simtick example cap | jq '.seeds=[range(1;65)] |
  .primary="net_return" | .question="Does the cap improve returns?" |
  .hypothesis="The cap improves returns." |
  (.control,.comparison.variant) |= (.cost_bps=0 | .signal_lag_months=1)' |
  simtick --project "$d" run - | jq -r .run_id)
simtick --project "$d" cost-sensitivity --run "$id"
```
