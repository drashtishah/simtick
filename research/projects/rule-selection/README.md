# Would the cap we picked survive fresh draws?

[A researcher comparing parameter rankings](https://quant.stackexchange.com/questions/46210/in-sample-and-out-sample-backtest-performance-how-to-do-this) asks how to interpret different in-sample and out-of-sample results. [Bailey et al., pp. 6–7](https://www.davidhbailey.com/dhbpapers/backtest-prob.pdf#page=6) discuss the weaknesses of a single holdout. Simtick runs a declared selection exercise. It does not estimate the paper’s probability of overfitting.

## Lock the search

The [declaration](search.json) compares 20%, 30% and 40% name caps with uncapped market weights in the same eight-stock book. Lens begins at 48%. All variants reset monthly, pay 15 bp per unit of one-way turnover and face 12 months of shared market, industry and company shocks. Choose the highest mean variant net return on seeds 66001–66012. The first declaration within 10⁻¹² of the best wins. Then require at least **25 bp more net return** than the control on 16 fresh paths. The other candidates never see those paths.

```sh
python3 research/library.py validate rule-selection
python3 research/library.py run rule-selection --out .simtick/selection
python3 research/library.py verify .simtick/selection
```

Use `verify` to repeat the checks on the saved draw. Calling `run` with another directory launches another search. To inspect the individual holdout, use the nested directory `project/searches/SEARCH_ID` and `holdout.run_id` from `result.json`. At the parent, `search --verify SEARCH_ID` regenerates and replays the entire selection.

## Keep the runners-up

| Discovery cap | Candidate mean | Candidate minus control |
| --- | ---: | ---: |
| 20% | 12.691% | +1.339 pp |
| 30% | 12.506% | +1.154 pp |
| 40% | 12.200% | +0.848 pp |

Control mean was 11.352%. The winning margin over the next candidate was just 18.4 bp. As a diagnostic, excluding discovery seed 66012 changes the winning cap to 40%. Keep the original selection.

**The first draw** gave 6.191% for the selected 20% cap and 1.528% for its control. The paired gain was 4.663 percentage points with Monte Carlo standard error 1.917 points. The cap won on 12 of 16 paths. In a separate launcher test the **same discovery winner** trailed its control by 0.775 point with standard error 2.523 points. These are distinct draws. We did not repick the cap, pool the results or choose a stopping rule based on performance.

There is no stock-specific expected growth premium in this design. The same cap that reduces exposure to a falling Lens gives up exposure to a rising Lens. If Lens gains 10% and other prices are flat, a 20% starting weight earns 2% before fees compared with 4.8% for a 48% starting weight. A single successful draw does not demonstrate an edge or rank the other caps on new paths.

### Recreate the first comparison

For numerical replication only, run this fixed panel once with the original candidate zero and these **already seen** seeds. It recreates the chosen pair without repeating the selection. Use the [review record](../../../docs/reviews/2026-12-19-research-library.md) for independent checks.

```sh
python3 - <<'PY' | ./target/release/simtick --project .simtick/replication run -
import json
from pathlib import Path
plan = json.loads(Path("research/projects/rule-selection/search.json").read_text())["plan"]
plan["seeds"] = [
    233298466731057, 8572645645534255, 2430889115534213, 7780715069793234,
    7272778565561391, 4019036226315230, 5153389683725932, 1942083788957631,
    5613316925900491, 6858712481090581, 2255068091485791, 5362816851629855,
    4913975234575338, 2258023404637999, 4736966860618648, 3696349929135860
]
print(json.dumps(plan))
PY
```
