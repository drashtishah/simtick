# Does fitting a GDP slope improve sector output estimates?

**Keep the one-for-one GDP benchmark for this comparison.** Fitting a separate slope for each economy and sector reduced average error by only 0.057 percentage points against GDP and by 1.091 against the training mean. It beat both controls in 193 of 519 pairs. The rule needed at least 0.5 point against **each** control and 260 wins to justify further work. It missed both requirements.

| Sector | GDP | Training mean | Fitted GDP | Wins / pairs |
| --- | ---: | ---: | ---: | ---: |
| All | 5.0611 | 6.0945 | 5.0039 | 193/519 |
| Agriculture, forestry and fishing | 8.3020 | 7.5485 | 7.3045 | 57/173 |
| Manufacturing | 5.0380 | 6.8012 | 5.9958 | 56/173 |
| Services | 1.8433 | 3.9340 | 1.7113 | 80/173 |

Entries are mean absolute errors in percentage points. Manufacturing did worse with the fitted rule. Even in agriculture, where fitting improved on GDP by nearly a point, it improved on the mean by only 0.244 points. Decisions use unrounded values.

## What did the test measure?

Compare annual real GDP growth x with annual real sector value-added growth y in the same economy and year, both in percent. For each economy–sector pair, use **2015–20** to compute the arithmetic mean of y and the least-squares slope b = Σxy / Σx². A line through zero assumes zero sector growth when GDP is flat. Freeze the mean and slope. During **2021–24** compare y with x, the training mean and b × x. Average the four absolute errors for each rule within each pair, then give the 519 pairs equal weight. Each rule faces the same 2,076 test observations. A win requires a strictly lower four-year error than both controls for that pair.

**Try it by hand.** Repeat the fictional (GDP, sector) growth pairs (1, 3), (2, 4), (0, 2) twice for training. The mean is 18/6 = 3% and the slope is 22/10 = 2.2. Withhold GDP growth of −1, 0, 2, 5% and sector growth of −2, 1, 5, 11%. The fitted estimates are −2.2, 0, 4.4, 11%. Their absolute errors total 1.8 points, giving 0.45 on average. GDP alone scores 2.75 and the mean scores 4.25.

These are same-year associations. Sector value added contributes to GDP, so the measures share inputs. Value added deducts intermediate consumption. Sales can change even when value added stays flat. The test cannot identify firm revenues, monthly responses or causal effects. Six training years include the pandemic shock and four test years include the rebound. National reporting calendars vary and these later releases can revise earlier years. A forecast test would require data available at the time and a fresh period. This study changes no [Simtick calibration](worldwide.md).

**Exploratory sensitivity after scoring.** Removing Guyana reverses the small advantage over GDP. Across the remaining 516 pairs the fitted rule scores 4.9482 points against GDP at 4.9112. Uzbekistan's published manufacturing growth of 504.64% in 2018 also warrants scrutiny. Its fitted error is 91.886 points, versus 0.520 for GDP. We retained both observations for the original decision. Use `--details` to reproduce the sensitivity and inspect individual errors.

## Which economies qualify?

Use all 217 codes with a geographic region in `WDICountry.csv`. Require ten observations in all four series. This leaves **173 economies**. Exclude 48 groups with no region and the unclassified `INX` entry without country metadata. The [CSV](../../verification/sector_output.csv) keeps all 266 codes and the original blanks. Among economies, 85 GDP, 255 agricultural, 341 manufacturing and 238 services observations are missing.

The 44 incomplete economies are `ABW ASM BGR CAF CHI CHN COG CUW ERI FRO GIB GIN GRL GUM IMN LBN LBR LBY LIE MAC MAF MCO MNP MWI NCL NRU PRI PRK PYF SDN SMR SOM SSD SXM SYR TJK TKM TUV TZA USA VEN VGB VIR YEM`. China lacks manufacturing growth and the United States lacks all three sector series in these years. Coverage depends on reporting through 2024. The resulting average describes the complete sample, with equal weight for each economy regardless of size.

## Data and reproduction

World Bank, *World Development Indicators*, bulk archive dated 16 November 2026, accessed 18 December 2026. Sources include national statistical agencies, central banks, the OECD and World Bank staff. All four indicators carry [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). See [World Bank WDI, WDISeries.csv rows 651, 660, 679 and 728](https://databankfiles.worldbank.org/public/ddpext_download/WDI_CSV.zip), counting CSV records including the header. In that order the definitions cover [agriculture, forestry and fishing](https://data.worldbank.org/indicator/NV.AGR.TOTL.KD.ZG), [manufacturing](https://data.worldbank.org/indicator/NV.IND.MANF.KD.ZG), [services](https://data.worldbank.org/indicator/NV.SRV.TOTL.KD.ZG) and [GDP](https://data.worldbank.org/indicator/NY.GDP.MKTP.KD.ZG).

We selected these indicators and years from `WDICSV.csv`, joined region by code, sorted the rows and retained the published growth rates at source precision. GDP comes from the same November archive as the sectors. The engine's December GDP snapshot is separate. All calculations and conclusions here are ours.

Run the [offline check](../../verification/sector_output.py) with Python 3.8 or newer. Add `--details` for every included pair. The check replaces test inputs and outcomes separately to confirm neither changes the slope or mean. It rejects all-zero training GDP growth and checks ties and both decision boundaries.

```sh
python3 verification/sector_output.py
python3 verification/sector_output.py --details
python3 verification/sector_output.py /path/to/WDI_CSV.zip
python3 verification/sector_output.py /path/to/WDI_CSV.zip --emit > /tmp/sector-output-candidate.csv
```

The last two commands optionally verify the CSV byte for byte or regenerate it from the original local archive. The download link changes over time. The required ZIP has SHA-256 `abbe23673c4e33387e8a7bd02fe31ca26fff841377fa5ce855c18094b1ec52af`.
