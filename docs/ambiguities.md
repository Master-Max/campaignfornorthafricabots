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
| `fuel/first-line-access` | Can 3 RHA spend 6 FP directly from 1 RNF’s first-line truck at [C3721](../engine/fixtures/opening-funding.md#controls-and-disputed-readings)? Compare §49.16’s local sources with §§53.11 and 53.24 on parent supplies and unloading. |
| `fuel/partial-supply` | §§49.14–18 distinguish starting stocks, off-loading, siphoning and truck cargo. Can 2 FP on board and 2 FP in a dump jointly pay a 4 FP charge? Check the [September scan, p. 2, column 3](https://grognard.com/scans/CNA%20Addenda%20Sep%2079.pdf#page=2) for same-hex supply and capacity. |

The [Rust example](../engine/fixtures/route.md) follows §49.13 for one path. With 2 FP on board and no other supply, B1219 to B1220 costs 2 CP. Charging 4 FP prevents movement. Applying the chart at the same scale would allow it for 1.6 FP. This is an open choice. The chart describes each vehicle, while the example uses a TOE Strength Point. September §49.13 limits the non-movement note to land units.

## Breakdown at a stop

Use `--rule 21.26` for repeat checks, `--rule 21.35` for losses and `--rule 21.38 --page 102` for the [table](../source/CampaignNorthAfrica.pdf#page=102). The [independent stop cases](../engine/fixtures/breakdown-cases.md) mark conditional results with an asterisk.

* **When to roll** — [§§21.24–27 and 21.33](../source/CampaignNorthAfrica.pdf#page=33) leave two procedural questions. In `breakdown/repeat-at-cap`, the accumulated BP band rises while both adjusted columns remain at 71+. In `breakdown/below-table-roll`, loss is impossible but drawing dice would change the roll history. The M 13/40 example shifts 1R while §21.12 prints 2R. See `rule-21-26/m13-rating` and [September item 052](../data/external/sep1979-crosswalk.json).
* **How many break down** — [§§21.34–35](../source/CampaignNorthAfrica.pdf#page=34) give seven losses from 20 Crusader points. Both 33% and one third round up to seven. For `rule-21-34/third`, the **derived arithmetic example** uses 100 Truck Points at 21 BP in normal weather. The 2L shift takes 21–30 to 4–10. Roll 66 gives the printed 33% and 33 losses. One third rounds up to 34 losses. This tests the arithmetic without assuming a historical formation of that size.
* **One Truck Point** — `breakdown/single-truck` asks whether the Truck Point equivalence in §21.34 also carries the §21.35 exception. A 10% result leaves the point mobile with that exception and breaks it otherwise.

## Chart questions

* [Terrain, p. 70](terrain-review.md) has nine unresolved cells under `chart-8-37/`. Start with `chart-8-37/r04-breakdown` for the dot after 3 or `chart-8-37/r11-stacking` for the reach of the printed text. See `chart-8-37/track-entry` and `chart-8-37/note-4-attachment` for the September changes.
* [Close assault, p. 99](../data/chart-readings/p099/assessment.json) leaves defender +2 rolls 34, 35 and 36 uncovered in `rule-15-79/gap`. Defender +4 covers 24–26 and 31–33 twice in `rule-15-79/overlap`. September item 040 changes the latter 10% row to 34–45. The register preserves both readings. The separate `chart-15-79/attacker-endpoint` retains the printed 13-18.
* [Morale, p. 100](../data/chart-readings/p100/assessment.json) skips roll 56 at level −4 in `rule-17-4/missing-roll`. Neither adjacent result is assigned to it.

## Land combat, opening positions and timing

The [land combat links and open cases](../data/ambiguities/land-combat.json) distinguish printed disagreements from the assumptions in each exercise.

* **Barrage and retreat.** The [engagement cases](../engine/fixtures/land-engagement.md) test both shots at pre-loss strength. See `rule-11-32/operator` and `rule-11-33/threshold-order` for conversion. The [p. 97 chart](../data/chart-readings/p097/lower-assessment.json) and p. 25 example disagree on both pins (`rule-12-6/armor-example`, `rule-12-6/infantry-example`). A pin prevents Retreat Before Assault. For unpinned units check `rule-13-22/new-control` before charging Break Off and `rule-13-26/friendly-presence` before passing through a friendly screen.
* **Anti-armor.** The [six-tank cases](../engine/fixtures/armor.md) distinguish eligible return targets (`rule-14-12/assaulting`) from optional extra losses (`rule-14-43/overpayment`). For `rule-14-32/defender`, applying the Commonwealth Rough shift to both p. 25 shots reproduces damage 4 and 3 on [p. 98](../data/chart-readings/p098/assessment.json). Shifting only fire at the Commonwealth changes return damage to 5. Hold damage fixed to test `armor/crusader-ii-protection`. The dated BAR issue `armor/german-early-bar` affects a [movement stop](../engine/fixtures/breakdown-cases.md), independently of fire.
* **Opening positions.** Check `setup/benghazi-hex`, `setup/aresca-battalion` and `setup/libya-artillery` before extending the [opening roster](../engine/fixtures/setup.md). The [atlas](../engine/fixtures/geography.md) treats A4827 and B4827 as distinct. See `rule-4-1/seams` for the separate overlay question. A listed position alone establishes no travel price.
* **Player windows.** The [Land turn](../engine/fixtures/land-turn.md) exchanges roles after Patrol. The [Logistics sequence](logistics-sequence-review.md) goes from M to the next stage (`rule-48-0/second-player`). For games without detailed Air, separate when a convoy faces attack (`rule-48-0/convoy-scope`) from when its cargo becomes available (`rule-48-0/convoy-arrivals`).

## Opening movement and pasta

The [Halfaya border fixture](../engine/fixtures/halfaya-border.md) records conditional control outcomes for the unresolved broad bars. `map/c3820-c3920-bars` and `map/c3920-c3921-bars` preserve the competing feature identifications, including the distinction between crossing effects and ZOC projection. Both examples retain geometric adjacency under either reading. The p. 190 readers disagree or leave the identity unknown, and the p. 188 key comparison does not identify these bars. Neither entry supplies a crossing price or ruling.

`rule-52-6/missing-stores` links the pilot's open §52.6 question to the [opening foot supply cases](../engine/fixtures/opening-foot-supply.md). It preserves both readings for units receiving no Stores and gives the −9 to −10 cohesion example that distinguishes their consequences. The separate `fuel/first-line-access` entry already tracks first-line access; use it for access questions rather than duplicating that issue here.

## Maintain a question

The [query](../ingestion/ambiguities.py) reads the [pilot](../data/evidence/pilot.json) and [annotations](../data/evidence/annotations/) directly. Each existing ID joins its anchor and local issue ID with a slash. Its original issue, reading, page, box and source file travel together. Multiple records can discuss the same problem from different rules. Counts measure records.

For a new question, add a short entry like [fuel/segments](../data/ambiguities/fuel.json) under [data/ambiguities](../data/ambiguities/). Choose a permanent lowercase `topic/question` ID. Include rule numbers as strings, PDF pages, a description, the impact and a null disposition. Record a decision with its scope and authority when available. To link an existing issue to another rule, page, chart or [September item](../data/external/sep1979-crosswalk.json), omit the issue body as in [charts.json](../data/ambiguities/charts.json). Keep the original disposition in its source file.

Run `--check` for validation and current totals. No generated register or per-rule prose transcription is needed. A search with no matches says only that the register has no matching entry.
