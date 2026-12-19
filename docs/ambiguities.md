# Ambiguity register

Use the register to find a question that can change play, its source and any recorded decision. Cite the stable ID in a mechanic or test. Keep an unresolved branch outside the claimed scope while work continues on other cases.

```sh
.venv/bin/python -m campaign.ambiguities --check
.venv/bin/python -m campaign.ambiguities --rule 49.13 --status open
.venv/bin/python -m campaign.ambiguities fuel/rounding
.venv/bin/python -m campaign.ambiguities --page 99 --json
.venv/bin/python -m campaign.ambiguities --search 'heavy vegetation'
.venv/bin/python -m campaign.ambiguities --source supplement
```

Filters combine. Rule numbers match exact strings in the recorded links. Pages refer to the original PDF reading or an explicitly linked page. Search covers IDs, issue text and cited readings. A single ID returns the full JSON record. Add `--json` to a filtered list for the same detail.

**Open** means the disposition is null, even if someone proposed a reading or used it in code. **Recorded** means a disposition exists. Read its scope before using it. Preserving a printed value decides only what to transcribe. Independent review and implementation acceptance remain separate.

## Cases that change movement

| ID | Source and consequence |
|---|---|
| `fuel/rounding` | [§49.13, p. 67](../source/CampaignNorthAfrica.pdf#page=67) charges a full rate for each five movement CP or fraction. Its rate-4 tank spends 12 CP and consumes 12 FP. The [§49.19 chart, p. 106](../source/CampaignNorthAfrica.pdf#page=106) gives 0.8 FP at 1 CP and 1.6 at 2 CP for rate 4. It has no 12 CP row. |
| `fuel/segments` | [§§49.15–16](../source/CampaignNorthAfrica.pdf#page=67) track travel since replenishment and charge before each Movement Segment. For two separate 2 CP moves without refueling, whole groups cost 8 FP if rounded per segment and 4 FP if accumulated. |
| `fuel/partial-supply` | §§49.14–18 distinguish starting stocks, off-loading, siphoning and truck cargo. Can 2 FP on board and 2 FP in a dump jointly pay a 4 FP charge? Check the [September scan, p. 2, column 3](https://grognard.com/scans/CNA%20Addenda%20Sep%2079.pdf#page=2) for same-hex supply and capacity. |

The [Rust example](../engine/fixtures/route.md) follows §49.13 for one path. With 2 FP on board and no other supply, B1219 to B1220 costs 2 CP. Charging 4 FP prevents movement. Applying the chart at the same scale would allow it for 1.6 FP. This is an open choice. The chart describes each vehicle, while the example uses a TOE Strength Point. September §49.13 limits the non-movement note to land units.

## Chart questions

* [Terrain, p. 70](terrain-review.md) has nine unresolved cells under `chart-8-37/`. Start with `chart-8-37/r04-breakdown` for the dot after 3 or `chart-8-37/r11-stacking` for the reach of the printed text. See `chart-8-37/track-entry` and `chart-8-37/note-4-attachment` for the September changes.
* [Close assault, p. 99](../data/chart-readings/p099/assessment.json) leaves defender +2 rolls 34, 35 and 36 uncovered in `rule-15-79/gap`. Defender +4 covers 24–26 and 31–33 twice in `rule-15-79/overlap`. September item 040 changes the latter 10% row to 34–45. The register preserves both readings. The separate `chart-15-79/attacker-endpoint` retains the printed 13-18.
* [Morale, p. 100](../data/chart-readings/p100/assessment.json) skips roll 56 at level −4 in `rule-17-4/missing-roll`. Neither adjacent result is assigned to it.

## Maintain a question

The [query](../ingestion/ambiguities.py) reads the [pilot](../data/evidence/pilot.json) and [annotations](../data/evidence/annotations/) directly. Each existing ID joins its anchor and local issue ID with a slash. Its original issue, reading, page, box and source file travel together. Multiple records can discuss the same problem from different rules. Counts measure records.

For a new question, add a short entry like [fuel/segments](../data/ambiguities/fuel.json) under [data/ambiguities](../data/ambiguities/). Choose a permanent lowercase `topic/question` ID. Include rule numbers as strings, PDF pages, a description, the impact and a null disposition. Record a decision with its scope and authority when available. To link an existing issue to another rule, page, chart or [September item](../data/external/sep1979-crosswalk.json), omit the issue body as in [charts.json](../data/ambiguities/charts.json). Keep the original disposition in its source file.

Run `--check` for validation and current totals. No generated register or per-rule prose transcription is needed. A search with no matches says only that the register has no matching entry.
