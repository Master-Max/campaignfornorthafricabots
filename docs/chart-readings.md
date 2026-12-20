# Chart readings · S03

The [partial §19.32 formation diagram](#libyan-formation-diagram-on-page-174) adds one lookup ID with 23 symbols. The counts below cover only the rectangular charts.

Query 62 lookup IDs for 60 chart titles on [PDF pp. 96–110](../source/CampaignNorthAfrica.pdf#page=96), [pp. 133–134](../source/CampaignNorthAfrica.pdf#page=133), [p. 138](../source/CampaignNorthAfrica.pdf#page=138), [p. 142](../source/CampaignNorthAfrica.pdf#page=142), [Pescatori on p. 148](../source/CampaignNorthAfrica.pdf#page=148), [Libyan Tank Command on p. 149](../source/CampaignNorthAfrica.pdf#page=149), [selected rows on pp. 169–170](../source/CampaignNorthAfrica.pdf#page=169), [pp. 172–173](../source/CampaignNorthAfrica.pdf#page=172), [p. 177](../source/CampaignNorthAfrica.pdf#page=177) and [p. 179](../source/CampaignNorthAfrica.pdf#page=179). The two refit panels on p. 105 have separate IDs. The bombardment key on p. 108 also has its own ID. Run from the repository root. Routine CLI queries use only the extracted records and Python’s standard library. They verify both reader digests, the pinned assessment, the recorded source and crop identities and the reconciliation. They return `source_verified: false` because they do not open the PDF.

```sh
.venv/bin/python -m campaign.chart_readings --page 96
.venv/bin/python -m campaign.chart_readings --page 97
.venv/bin/python -m campaign.chart_readings --page 97 --panel lower
.venv/bin/python -m campaign.chart_readings --page 98
.venv/bin/python -m campaign.chart_readings --page 99
.venv/bin/python -m campaign.chart_readings --page 100
.venv/bin/python -m campaign.chart_readings --page 101
.venv/bin/python -m campaign.chart_readings --page 102
.venv/bin/python -m campaign.chart_readings 20.3 20 2
.venv/bin/python -m campaign.chart_readings 21.38 1 10
.venv/bin/python -m campaign.chart_readings 22.15 4 3
.venv/bin/python -m campaign.chart_readings --page 103
.venv/bin/python -m campaign.chart_readings 27.91 9
.venv/bin/python -m campaign.chart_readings --page 104
.venv/bin/python -m campaign.chart_readings 24.17 16 4
.venv/bin/python -m campaign.chart_readings --page 105
.venv/bin/python -m campaign.chart_readings '38.37 A' 1 2
.venv/bin/python -m campaign.chart_readings '38.37 B' 1 8
.venv/bin/python -m campaign.chart_readings --page 106
.venv/bin/python -m campaign.chart_readings --page 107
.venv/bin/python -m campaign.chart_readings 41.5 18 12
.venv/bin/python -m campaign.chart_readings --page 108
.venv/bin/python -m campaign.chart_readings '41.5 key'
.venv/bin/python -m campaign.chart_readings 46.3 7 10
.venv/bin/python -m campaign.chart_readings 58.5 1 11
.venv/bin/python -m campaign.chart_readings --page 109
.venv/bin/python -m campaign.chart_readings 54.17 1 3
.venv/bin/python -m campaign.chart_readings 54.2 1 5
.venv/bin/python -m campaign.chart_readings --page 110
.venv/bin/python -m campaign.chart_readings 54.5 12 2
.venv/bin/python -m campaign.chart_readings 55.3 4 5
.venv/bin/python -m campaign.chart_readings --verify-source --page 133
.venv/bin/python -m campaign.chart_readings 4.46a 19 10
.venv/bin/python -m campaign.chart_readings 4.46a 25 4
.venv/bin/python -m campaign.chart_readings --page 138
.venv/bin/python -m campaign.chart_readings 4.47 14 10
.venv/bin/python -m campaign.chart_readings 4.48 1 6
.venv/bin/python -m campaign.chart_readings 4.49 23 8
.venv/bin/python -m campaign.chart_readings 4.49 26
.venv/bin/python -m campaign.chart_readings --page 142 --panel supply 32.47 6 4
.venv/bin/python -m campaign.chart_readings --verify-source --page 148 --panel pescatori
.venv/bin/python -m campaign.chart_readings '4.44b Pescatori' 10 4
.venv/bin/python -m campaign.chart_readings --verify-source --page 149 --panel tank-command
.venv/bin/python -m campaign.chart_readings '4.44b Libyan Tank Command' 3 3
.venv/bin/python -m unittest tests.test_tank_command
.venv/bin/python -m campaign.chart_readings --verify-source --page 169 --panel c3920
.venv/bin/python -m campaign.chart_readings '4.46b C3920' 1 10
.venv/bin/python -m campaign.chart_readings '4.46b C3920' 5 2
.venv/bin/python -m campaign.chart_readings 32.46 1 2
.venv/bin/python -m campaign.chart_readings --page 179 --panel convoy 56.4 1 10
.venv/bin/python -m campaign.chart_readings --page 179 --panel capacity
.venv/bin/python -m campaign.chart_readings 56.5 2 4
.venv/bin/python -m campaign.chart_readings 49.19 1 5
.venv/bin/python -m campaign.chart_readings 45.5 1 3
.venv/bin/python -m campaign.chart_readings 17.4 13 8
.venv/bin/python -m campaign.chart_readings 40.8 4 11
.venv/bin/python -m campaign.chart_readings 19.5 12 1
.venv/bin/python -m campaign.chart_readings 39.5 19
.venv/bin/python -m campaign.chart_readings 29.61 2 4
.venv/bin/python -m campaign.chart_readings 15.79 23 2
.venv/bin/python -m campaign.chart_readings 16.8 2 2
.venv/bin/python -m campaign.chart_readings 6.3 23 2
.venv/bin/python -m campaign.chart_readings 15.53 5
.venv/bin/python -m campaign.chart_readings 16.6 1 1
.venv/bin/python -m campaign.chart_readings 7.2 4
.venv/bin/python -m campaign.chart_readings 9.4 6 3
.venv/bin/python -m campaign.chart_readings 11.4 2 2
.venv/bin/python -m campaign.chart_readings 12.6 2 6
.venv/bin/python -m unittest tests.test_chart_readings
```

An exact chart ID selects its packet. Optionally supply a one-based body row, then a column. The result retains the whole row, chart context, notes, source crop, reader digests and applicable assessment findings. With no ID, the default and `--page 97` both summarize the upper panels. Use `--panel lower` for the other p. 97 packet. Use `--page 98` for the second full page. Alone, `--panel full` still selects p. 96. On p. 179 the default is §56.4. Use `--page 179 --panel capacity` or the ID `56.5` for the capacity table. Inconsistent selectors fail.

| Scan packet | Lookup IDs | Rows | Body positions | Note blocks | Different reader fields |
|---|---|---:|---:|---:|---:|
| [96](../data/chart-readings/p096/assessment.json) | 6.3, 15.53, 16.6 | 52 | 112 | 3 | 7 |
| [97 upper](../data/chart-readings/p097/assessment.json) | 7.2, 9.4 | 13 | 39 | 3 | 0 |
| [97 lower](../data/chart-readings/p097/lower-assessment.json) | 11.4, 12.6 | 16 | 149 | 1 | 0 |
| [98](../data/chart-readings/p098/assessment.json) | 14.6, 15.89, 27.93, 16.7, 16.8 | 29 | 368 | 7 | 3 |
| [99](../data/chart-readings/p099/assessment.json) | 15.79 | 25 | 500 | 4 | 5 |
| [100](../data/chart-readings/p100/assessment.json) | 17.4, 17.6, 52.8, 40.8 | 39 | 352 | 4 | 0 |
| [101](../data/chart-readings/p101/assessment.json) | 19.5, 39.5, 29.61 | 67 | 118 | 7 | 34 |
| [102](../data/chart-readings/p102/assessment.json) | 20.3, 21.38, 22.15 | 31 | 120 | 11 | 11 |
| [103](../data/chart-readings/p103/assessment.json) | 22.44, 22.8, 29.7, 27.91 | 30 | 136 | 15 | 4 |
| [104](../data/chart-readings/p104/assessment.json) | 24.17 | 18 | 108 | 2 | 5 |
| [105](../data/chart-readings/p105/assessment.json) | 24.18, 35.23, 38.37 A, 38.37 B, 45.6 | 21 | 101 | 12 | 19 |
| [106](../data/chart-readings/p106/assessment.json) | 40.4, 42.27, 49.19, 41.39, 45.4, 46.4, 45.5 | 23 | 171 | 8 | 5 |
| [107](../data/chart-readings/p107/assessment.json) | 41.5 | 34 | 408 | 0 | 14 |
| [108](../data/chart-readings/p108/assessment.json) | 41.5 key, 46.3, 50.2, 58.5 | 36 | 278 | 5 | 99 |
| [109](../data/chart-readings/p109/assessment.json) | 52.7, 54.12, 54.17, 54.2 | 11 | 93 | 17 | 5 |
| [110](../data/chart-readings/p110/assessment.json) | 54.5, 55.3 | 25 | 80 | 10 | 4 |
| [133 and key on 134](../data/chart-readings/p133/assessment.json) | 4.46a | 26 | 260 | 8 | 0 |
| [138](../data/chart-readings/p138/assessment.json) | 4.47 | 32 | 320 | 4 | 1 |
| [142 supply](../data/chart-readings/p142/assessment.json) | 32.47 | 6 | 24 | 2 | 2 |
| [148 Pescatori](../data/chart-readings/p148/assessment.json) | 4.44b Pescatori | 11 | 66 | 2 | 5 |
| [149 Libyan Tank Command](../data/chart-readings/p149/assessment.json) | 4.44b Libyan Tank Command | 12 | 72 | 4 | 14 |
| [169–170 C3920](../data/chart-readings/p169/assessment.json) | 4.46b C3920 | 5 | 50 | 4 | 3 |
| [172](../data/chart-readings/p172/assessment.json) | 4.48 | 21 | 210 | 5 | 3 |
| [173](../data/chart-readings/p173/assessment.json) | 4.49 | 28 | 280 | 6 | 8 |
| [177 supply](../data/chart-readings/p177/assessment.json) | 32.46 | 6 | 48 | 1 | 1 |
| [179 convoy](../data/chart-readings/p179/assessment.json) | 56.4 | 3 | 39 | 1 | 0 |
| [179 capacity](../data/chart-readings/p179/capacity-assessment.json) | 56.5 | 7 | 28 | 1 | 0 |
| **Total** | **62** | **627** | **4530** | **147** | **252** |

Body positions include row labels and explicit blanks. `reader_differences` counts raw field differences in a summary and gives both raw values in an individual chart query. Missing note segments appear as JSON null. `resolutions` reports the recorded scan decisions, including corrections where both readers used the same convention. A successful query has zero unresolved `disagreements`. The [earlier limited acceptance](backlog.md#decision-record) covers the two upper panels on p. 97. The new assessments check print. They do not adjudicate interpretations, verify duplicate booklets or change a review gate.

## Page 96

The [first](../data/chart-readings/p096/a.json) and [second](../data/chart-readings/p096/b.json) readers agreed on all body positions. The [scan assessment](../data/chart-readings/p096/assessment.json) preserves one paragraph each for §§6.3 and 15.53. Joining the second reader’s three and four note segments respectively with single spaces must reproduce the first reader’s paragraphs exactly. Those two boundaries account for the seven differing field addresses.

- **6.3** has 40 rows. Rows 6, 10, 18 and 22 head groups with blank charges. Rows 23 and 24 read `3*` and `2*`. The condition appears inside the paragraph after the TEC and CPA definitions. Row 29 reads `1/3 CPA`, row 33 reads `3/2` and row 39 reads `5 or 10 + TEC`.
- **15.53** gives adjustments by the largest unit on each side. The first two columns share the heading “Largest Unit On:”. The column says “Smaller Side Is” and the key says “Smaller Size Is”. Compare the [body case](../data/rules/land.md#rule-15-53) and [September item 037](../data/external/september-1979.json) separately.
- **16.6** places the asterisk after DIE in the first column heading. The initial interval reads `0...3`. The paired values list killed before captured. The Recce condition belongs to the header.

## Page 97 upper panels

The [assessment](../data/chart-readings/p097/assessment.json) records the group span and marker coordinates checked separately against the scan. [Reader A](../data/chart-readings/p097/a.json) and [reader B](../data/chart-readings/p097/b.json) recorded identical fields. The asterisks are local to their respective panels.

- **7.2** has 18 cells. [7.13–7.15 and 7.2](../data/rules/land.md#rule-7-13) describe date dependence, the roll and the scenario exception. The chart gives dates for Commonwealth and map conditions for Axis. Keep the Tripoli/Tunisia exclusion and the [open questions](initiative-sources.md).
- **9.4** has 21 cells. Compare [9.22](../data/rules/land.md#rule-9-22), [9.25–9.29](../data/rules/land.md#rule-9-25), [9.33](../data/rules/land.md#rule-9-33) and [9.4](../data/rules/land.md#rule-9-4) for unit equivalents, HQ, shells and road space. “Unit Equivalent” spans Full and Shell. The Shell lines in rows 4 and 5 remain joined without invented separators. Row 6 alone carries †. Row 7 has a whole point per five or fraction.
- The [at-press addenda](../data/rules/land.md#addendum-3-62) have no direct 7.2 or 9.4 entry. The 3.62 information restriction mentions trucks and replacement points. On [September 1979 scan](../ingestion/sources.md) p. 1, middle column, 9.16 corrects a paragraph letter. Compare [sep1979-027](../data/external/september-1979.json), whose retyping uses a different column. Neither changes a recorded cell here.

## Page 97 lower panels

The [scan assessment](../data/chart-readings/p097/lower-assessment.json) records two conventions shared by [reader A](../data/chart-readings/p097/lower-a.json) and [reader B](../data/chart-readings/p097/lower-b.json).

- **11.4** has three prose sections. The lookup labels `Type` and `Text` appear in `lookup_columns` only. The scan shows no printed column headings, so `columns` is empty and individual cells return `heading: null` alongside `lookup_heading`. The calculations print × and ÷ 10. Compare [§11.32](../data/rules/land.md#rule-11-32) separately.
- **12.6** has nine numbered columns followed by Target Class and Result. Only the 85 ranges in rows 1–13, columns 1–9 change from two dots in the captures to three dots in the output. The 31 dashes and lone `66` at row 3, column 3 stay literal. The Infantry asterisk occurs in the result key. The four class labels occupy rows 2, 6, 9 and 12. Blank class cells stay blank. Tests verify the printed intervals cover each of the 36 sequential two-die labels once per class and column, including the consecutive transitions `16` to `21` and `56` to `61`. This is a check of printed coverage only. Compare [the barrage clarification](../data/rules/land.md#addendum-12-0) separately.

## Page 98

[Reader A](../data/chart-readings/p098/a.json) included the covered columns with each group label. [Reader B](../data/chart-readings/p098/b.json) recorded labels alone. The [assessment](../data/chart-readings/p098/assessment.json) checks the three groups against [the scan](../source/CampaignNorthAfrica.pdf#page=98). Lookup returns labels and separate spans. Every repeated column must match the span in order.

- **14.6** pairs all 36 sequential dice labels. The header `0*` refers to `1...4` raw points before terrain effects. The `Nr` key says Armor Protection Points. [§14.41](../data/rules/land.md#rule-14-41) calls results Damage Points. Preserve both descriptions.
- **15.89** and **27.93** run from die 1 to 6 across the page. The percentage rows read `% Prisoners` and `% Planes:` respectively.
- **16.7** uses `#` in the count key and prints `All` at die 6 under 3 Net Patrol Points. Compare the [information clarification](../data/rules/land.md#addendum-16-51) separately.
- **16.8** prints `1...4`, `5`, `6` down the stub. Only the paired Killed / Captured result `0 / 1*` carries the note about complete elimination of the Patrolling Force.

## Page 99

The [close assault table](../source/CampaignNorthAfrica.pdf#page=99) spans columns 2–16 under Final Close Assault Differential and 17–19 under Overrun. Row 12 repeats the 18 bands and changes both edge headings to `Dfndr. Losses`. Cell queries use those headings from row 12 onward.

The [assessment](../data/chart-readings/p099/assessment.json) keeps all 500 positions from [reader A](../data/chart-readings/p099/a.json). Row 23 reads `Retreat: 1Hex` at left and `RETREAT: 1 Hex` at right. In rows 23–25 the distances occupy column 2, leaving the result blank. The first dash appears in column 3. [Reader B](../data/chart-readings/p099/b.json) recorded a space in the left label and dashes in column 2. Both readers’ fifth notes describe the layout. They remain in the differences and resolutions only. The four printed notes retain `ragne` and the CAPT reference to (15.7), where [§15.73d](../data/rules/land.md#rule-15-73) cites 15.89.

Tests compare all 36 sequential labels against nine loss rows per side and band. Of 1,296 cases, 1,287 match exactly one row. The query exposes three findings in `loss_coverage`.

| Side and band | Printed intervals | Coverage |
|---|---|---|
| Attacker −2 | `13-18` | Only 13–16 are valid pairs in this interval. The next interval starts at 21. |
| Defender +2 | `24-33`, `41-52` | 34, 35 and 36 have no match. |
| Defender +4 | `21-33`, `24-45` | 24, 25, 26, 31, 32 and 33 match both 15% and 10%. |

The separate `sum_coverage` records where defender Capt and one-hex retreat share sums. These checks preserve the printed ranges without filling gaps or choosing between matches.

## Page 100

[Reader A](../data/chart-readings/p100/a.json) and [reader B](../data/chart-readings/p100/b.json) agree at every address. The [scan](../source/CampaignNorthAfrica.pdf#page=100) still requires two layout changes, recorded in the [assessment](../data/chart-readings/p100/assessment.json).

- **17.4** prints Disorganization Level where [§17.22](../data/rules/land.md#rule-17-22) uses Cohesion Level. Of 936 combinations of 26 levels and 36 sequential rolls, 935 match exactly once. **Roll 56 at level −4 has no printed result.** Row 13 reads `42...55` under −2 and `61...66` under −3. The query keeps the gap in `coverage`. See the [SURR exception](../data/rules/land.md#rule-17-26) separately.
- **17.6** gives 3, 6, 1, 12 and 6 Operations Stages. The key distinguishes assigned-unit training of Commando points, uncrating guns and the morale increase for an untrained Commonwealth unit.
- **52.8** prints two attempts with two die lines each. The query repeats the applicable attempt and puts the three editorial headings in `lookup_columns`. The print has no header row.
- **40.8** prints ten TacAir bands followed by Result. Both captures put Result first. Queries restore the printed order for headers and values. Each band covers all 36 sequential rolls once. The two notes preserve shifts, target-specific result units and the treatment of ports.

## Page 101

The [assessment](../data/chart-readings/p101/assessment.json) compares [reader A](../data/chart-readings/p101/a.json) and [reader B](../data/chart-readings/p101/b.json) with the [upright scan](../source/CampaignNorthAfrica.pdf#page=101). The 34 differences comprise five repeated group descriptions, one turn label, three uncertainty entries, two note positions and 23 range separators. Original uncertainty text remains in the comparisons and resolutions.

- **19.5** uses the Allied, German and Italian headings at rows 1, 11 and 18 for their respective sections. The first Armor Division label prints `GT-1-67`. The Tank Brigade label prints `GT 1-67`. The Infantry definition reads `Machinegune`. Compare the [September clarification](september-scan.md) at item 046 separately.
- **39.5** is a list with headings at rows 1 and 13. The printed spellings `Commonweath` and `Flak Suppresiion` differ from both captures. Rows 18–25 are indented beneath Strafing. The night, port and tank markers have distinct notes. The last unmarked sentence cites Aircraft Characteristics Charts 4.6. Compare [§4.44](../data/rules/land.md#rule-4-44) and [§4.6](../data/rules/land.md#rule-4-6).
- **29.61** uses three dots for each printed range. Game-Turn spans columns 2–4 with no individual labels. Those cells return a null `heading`, a numbered `lookup_heading` and a shared `group_heading`. The turn intervals cover 1–110 once and each season covers all 36 sequential rolls once. Both storm headings point to Table 29.62. [§29.1](../data/rules/land.md#rule-29-1) instead cites 29.7. September items 063 and 064 disagree on the spring boundaries. Neither changes this transcription.

## Page 102

The [assessment](../data/chart-readings/p102/assessment.json) checks [reader A](../data/chart-readings/p102/a.json) and [reader B](../data/chart-readings/p102/b.json) against the [scan](../source/CampaignNorthAfrica.pdf#page=102) rotated clockwise. All 120 body positions agree. Eleven raw note addresses differ.

- **20.3** places `Requires` between the two headings. A included it as the first note, shifting the entire key. The seven raised letters correspond to lower-case key labels. The scan reads `ratings` and `Autobelinda 41’s`. Row 20 retains the printed SGSU cost. [September item 047](../data/external/sep1979-crosswalk.json) directs readers to ignore that row and refers to [§34.82](../data/rules/air.md#rule-34-82).
- **21.38** prints the percentage result on the right. Both readers moved it to the left. The nine bands each cover all 36 sequential pairs once. The sandstorm threshold uses accumulated Breakdown Points here and movement CP in [§21.37d](../data/rules/land.md#rule-21-37). The distinction remains open. See also the [HQ exemption](../data/rules/land.md#addendum-21-11).
- **22.15** prints `None` for the first cost and bars unlisted repairs. Both destroyed-tank rows cost `2 Stores and 2 Fuel`. Only the field row carries the star. The scan shows a period after Squadron. Compare the [field exceptions](../data/rules/land.md#rule-22-21) and the use of Temporary in [§22.31](../data/rules/land.md#rule-22-31) where the key says Minor.

## Page 103

The [assessment](../data/chart-readings/p103/assessment.json) compares [reader A](../data/chart-readings/p103/a.json) and [reader B](../data/chart-readings/p103/b.json) with the [scan](../source/CampaignNorthAfrica.pdf#page=103). All 136 body positions agree. Joining A’s first two repair key entries reproduces B’s first paragraph exactly.

- **22.44** gives Field its own column. Axis spans the three nationalities and CW covers All Nationalities. The `6,7` line has a field dash and four `J` results. The key names a Mobile Tank Recovery Squadron. [§22.7](../data/rules/land.md#rule-22-7) names a Mobile Tank Repair Squad.
- **22.8** distinguishes `0`, `0%`, `na` and seven starred percentages. The final Major result is an unstarred `10%`. [September item 054](../data/external/sep1979-crosswalk.json) replaces the last two die modification instructions with a reference to [§22.34](../data/rules/land.md#rule-22-34). See p. 2, column 1 of the scan and column 2 of the retyping.
- **29.7** puts the Delta sandstorm exception on `D,E*` at die 3. The note also limits how far north a sandstorm extends.
- **27.91** has seven targets. The Rommel and guarded dump blocks have notes alone, leaving die and result blank. Each other block covers 1 through 6 once. The general note links the two starred air targets and specifies airfield first. Target, Die and Result appear only as lookup labels.

## Page 104

The [construction assessment](../data/chart-readings/p104/assessment.json) keeps the shared cells where [reader A](../data/chart-readings/p104/a.json) and [reader B](../data/chart-readings/p104/b.json) found them in the [scan](../source/CampaignNorthAfrica.pdf#page=104). In **24.17**, columns 3–6 for the pairs of rows 11–12 and 14–15 appear on rows 12 and 14 respectively. The other positions remain blank. Query `shared_cells` to see the spans. Both Port alternatives occupy row 16, column 4. The final two durations use CPs.

The note markers occur together after one printed `Notes:` label. B separated them and omitted the label. The restriction in row 1 reads `Salt Barsh`, while row 2 reads `Salt Marsh`. The query lists six open conflicts in `rule_conflicts`, including the different costs and times for [repair facilities](../data/rules/land.md#rule-24-83) and [supply dumps](../data/rules/land.md#rule-24-9).

## Page 105

The [assessment](../data/chart-readings/p105/assessment.json) compares [reader A](../data/chart-readings/p105/a.json) and [reader B](../data/chart-readings/p105/b.json) with the [scan](../source/CampaignNorthAfrica.pdf#page=105). The 19 differences include one comparison of the full captured heading array per refit panel. The original addresses appear in `capture_paths` and the resolutions.

- **24.18** retains three blanks, the Road entry with both `Not allowed` and `1`, and the different port costs. The HQ E definition continues across the break in the two-column key.
- **35.23** gives four totals equal to Ready plus Reserve. [September item 072](../data/external/sep1979-crosswalk.json) confirms the initial Commonwealth 12 and 4. The printed date bands differ from the July 1941 change in [§35.23](../data/rules/air.md#rule-35-23).
- **38.37 A** and **38.37 B** share a single printed title. Quote the full panel ID in the shell. A’s combined capture has four empty padding cells after the three nationality ranges. Lookup verifies and excludes that padding, then returns separate headings, rows and modifiers for individual planes and squadrons. [§38.37](../data/rules/air.md#rule-38-37) covers sandstorms. [§38.38](../data/rules/air.md#rule-38-38) points to the table.
- **45.6** distinguishes plane-only results from combined plane and pilot results. The scan reads `comabt`, `permenently` and `performedon`. Compare the pilot timing with [§45.66](../data/rules/air.md#rule-45-66).

## Page 106

The [assessment](../data/chart-readings/p106/assessment.json) checks [reader A](../data/chart-readings/p106/a.json) at `9bd6a11` and [reader B](../data/chart-readings/p106/b.json) at `4d338a9` against the [original scan](../source/CampaignNorthAfrica.pdf#page=106). Both agree on every body position. All five differences concern the spelling `Manuever` in print.

- **49.19** groups rates 1–7 over columns 2–8. The stub lists 1, 2, 3, 4, then 5 through 50 by fives. Exact fractions verify all 98 amounts against CP × rate ÷ 5. The first 28 retain one decimal place, including `1.0`. The remaining 70 are printed as integers. Query `49.19 1 5` for the printed `0.8` at 1 CP and rate 4.
- **The fuel conflict remains open.** The chart key counts Fuel Points per vehicle. [§49.13](../data/rules/logistics.md#rule-49-13) charges a TOE Strength Point for every five movement CP or fraction and gives 12 Fuel Points for 12 CP at rate 4. The chart has no 12 CP row. Lookup neither interpolates nor decides precedence. [Body §49.19](../data/rules/logistics.md#rule-49-19) covers use of fuel by either player. [September items 096 and 097](../data/external/sep1979-crosswalk.json) set the truck and Recce/AC rate and limit the §49.13 Note to land units. Neither resolves rounding.
- **40.4**, **42.27** and **41.39** retain separate distance, reconnaissance and average Bombload headings. The reconnaissance result at `13+` is `All`. The mining threshold at `0...5` is zero.
- **45.4** prints `MANUEVER` in the title and `Manuever` in the heading and both notes. **45.5** repeats that spelling in its single note. Its first header is blank (`""`). Adj TacAir Diff spans columns 2–18, including `-5...-12` and `-2...-4` in that order. The first result is `na`.
- **46.4** retains the four printed shifts. [September item 095](../data/external/sep1979-crosswalk.json) marks the chart wrong and directs readers to the notes beneath [§46.3 on p. 108](../source/CampaignNorthAfrica.pdf#page=108). The query flags this correction.

## Pages 107–108

The [page 107 assessment](../data/chart-readings/p107/assessment.json) and [page 108 assessment](../data/chart-readings/p108/assessment.json) compare all frozen fields. Detailed scan checks cover discrepancies, shared uncertainties and missing headings. The matching body values were checked for agreement and internal coverage. A separate cell-by-cell scan audit remains open. Each query includes this scope in `source_coverage`.

- **41.5** has three weapon scales across eleven bands followed by Result. [Reader A](../data/chart-readings/p107/a.json) groups twelve targets in seven blocks. [Reader B](../data/chart-readings/p107/b.json) lists each target separately. All row ranges agree after grouping. A band query returns the three labels in `weapon_headings`. Barrage columns 4, 10 and 11 print `7,89,10`, `1+` and a blank. [September item 082](../data/external/sep1979-crosswalk.json) gives two values per column ending with `21+` and changes Flak Suppression to Flak Destruction. The derived `amended_barrage_columns` stay separate. All 2,772 combinations of target block, band and sequential pair occur exactly once.
- **41.5 key** has no body rows. The table query checks both packets and returns the [next page’s key](../source/CampaignNorthAfrica.pdf#page=108) under `linked_key`. The notes define the two raised letters, target results and convoy and armor modifiers. Row 18 says Destroyed for Road. The key describes reduction to a Track. The road wording remains visible in both places. See [§41.7](../data/rules/air.md#rule-41-7) for torpedo usage.
- **46.3** separates planes destroyed and aborted on other missions from planes destroyed on fighter missions. All 1,080 combinations of block, flak band and sequential pair occur once. [September item 095](../data/external/sep1979-crosswalk.json) directs readers to the note under this table in place of §46.4.
- **50.2** has seven actions each for Logistics played and abstracted. The note distinguishes expenditure per TOE Strength Point from expenditure per unit. September item 101 adds one Ammo Point per infantry TOE point used.
- **58.5** lists monthly Commonwealth/Axis pairs from October 1940 through January 1943. Its key uses Motorization Points. Compare the truck application in [§58.42](../data/rules/scenarios.md#rule-58-42) and the chart pointer at [§58.44](../data/rules/scenarios.md#rule-58-44).

Of the 99 differences on p. 108, [reader A](../data/chart-readings/p108/a.json) and [reader B](../data/chart-readings/p108/b.json) use different dash characters at 75 flak and 20 truck positions. Two key addresses and two flak note addresses account for the rest. The separate `Number of Flak Points` heading appears in the second capture as a note. Both readers placed Result at the right edge.

## Page 109

The [assessment](../data/chart-readings/p109/assessment.json) checks [reader A](../data/chart-readings/p109/a.json) and [reader B](../data/chart-readings/p109/b.json) against the [logistics charts](../source/CampaignNorthAfrica.pdf#page=109). All 93 body positions agree. Four differences concern the names given to lists of grouped columns and one concerns a comment on the demolition modifier.

- **52.7** has five starred results requiring a secret second roll. The first row says Town where [§52.13](../data/rules/logistics.md#rule-52-13) mentions village. [September item 102](../data/external/sep1979-crosswalk.json) gives the table priority and limits the major city or oasis draw to carrying capacity.
- **54.12** prints eight unlimited entries and zero Fuel and Water for a Non-Dump. The rulebook refers to the capacity chart under [§54.13](../data/rules/logistics.md#rule-54-13).
- **54.17** prints 33 under both −1 and 7. The separate `amended_cells` entries give 0 and 100 respectively under [September item 103](../data/external/sep1979-crosswalk.json). The note reads “1/3 or the unit’s Basic CPA”. Compare the [continuation of §54.14](../data/rules/logistics-continued.md) on PDF p. 74.
- **54.2** has two Inf columns. Column 2 is under CPA. Column 5 falls under MAXIMUM TRANSPORT CAPACITY and TOE Strength Points. Nested cells return both labels in `group_headings` and the inner label in `group_heading`. The double dagger on Light Truck BAR leads to a printed example totaling 18 BP. Its terms add up to 10. The query preserves both readings.

## Page 110

The [assessment](../data/chart-readings/p110/assessment.json) checks [reader A](../data/chart-readings/p110/a.json) and [reader B](../data/chart-readings/p110/b.json) against the [shipping charts](../source/CampaignNorthAfrica.pdf#page=110). Both agree at all 80 positions. One lookup label and three marker spaces differ.

- **54.5** prints four sets of headings. Select a row to see that group’s headings. The common names appear in `lookup_columns`. Rows 1–11 use tonnage and rows 12–15 use Stacking Points. The dagger qualifies the Interport 50. The double dagger on the truck row qualifies rail transport only.
- **55.3** distinguishes inbound and outbound Stacking Points. Bardia and Sollum both print `0‡` for inbound shipping. The chart lists Tobruk at level 5 and spells the ship’s name San Girogio. Compare [§55.25](../data/rules/logistics-continued.md#rule-55-25) for the initial reduction. [September items 067, 069, 104 and 105](../data/external/sep1979-crosswalk.json) appear under `amendments`. The interval conflict with [§55.16](../data/rules/logistics-continued.md#rule-55-16) remains open.

## Page 133 and the key on page 134

The [§4.46a assessment](../data/chart-readings/p133/assessment.json) compares [reader A](../data/chart-readings/p133/a.json) (`ea6b00a`) and [reader B](../data/chart-readings/p133/b.json) (`6b42484`). They agree on the title, ten headings, six groups, all 260 body positions and eight notes. Strict verification renders [the table](../source/CampaignNorthAfrica.pdf#page=133) and [the key and notes](../source/CampaignNorthAfrica.pdf#page=134) separately. The assessment records the second crop in `key_source`. The continuation rows on p. 134 and the second booklet remain outside this packet.

OCR differences prompted checks of selected IDs, ratings and maxima on p. 133 and the key on p. 134. The first CPA definition prints `Alowance` with one l. Both readers wrote `Allowance`. Only the reconciled key restores the printed spelling. Note 3 gives `r`. Note 4 prints `LDG` where [§27.88](../data/rules/land.md#rule-27-88) uses LRDG.

Each row query returns the unit type in `row_group_heading`. Nine rows carry a second line. Column 4 preserves the unit’s assignment clause after `–\n` and column 10 carries its maximum in the same format. For [C3721 in §60.41](../data/rules/scenarios.md#rule-60-41), compare the [OA key](../data/charts/text/116.txt) with the two entries.

- [1 RNF](../data/charts/text/122.txt) has code `u` and strength `N`. Row 19 gives CPA 8, assault 4/6 and maximum 3, so it starts at 3 TOE Strength Points.
- [3 RHA](../data/charts/text/117.txt) has code `aa` and six 2-pounders. Row 25 gives CPA 15 and allows up to eight anti-tank points. [§4.47 row 27](../data/chart-readings/p138/assessment.json) gives the 2-pounder CPA 15.

[Note 2 and §19.92](../data/ambiguities/commonwealth-infantry.json) leave codes `q` and `t` in question from GT75. The inclusive code range covers both, while their 1/1 assault ratings fail the rule’s test. The [organization review](organization-aids-review.md) also keeps US tank timing and the conditions for using parenthesized ratings open.

## Page 138

The [assessment](../data/chart-readings/p138/assessment.json) compares [reader A](../data/chart-readings/p138/a.json) and [reader B](../data/chart-readings/p138/b.json) with the [Commonwealth chart](../source/CampaignNorthAfrica.pdf#page=138) for [§4.47](../data/rules/land.md#rule-4-47). A row query returns `row_group_heading` for tanks, artillery, anti-tank or anti-air. The printed heading reads `Close Assasult Off/Def` while the key spells Assault correctly. The asterisk appears on BAR and three US tank names. The US tank note concerns battalion size.

The query keeps the [Scorpion addendum](../data/rules/land.md#addendum-23-15) and September items in `amendments`. The A9 Cruiser has armor protection 1 in the Commonwealth printing. [September item 017](../data/external/sep1979-crosswalk.json) addresses the omission in the separate Axis printing.

## Pescatori on page 148

Use `4.44b Pescatori` for this [2nd Libyan Infantry Division panel](../data/chart-readings/p148/assessment.json). The [Italian organization chart](../data/charts/text/147.txt) shares its printed number with other sheets and aircraft tables. The bare ID `4.44b` selects none of them. [Section 4.45](../data/rules/land.md#rule-4-45) explains the organization sheets. A leading space in the Unit column represents one level of indentation.

[Reader A](../data/chart-readings/p148/a.json) (`deb409b`) and [reader B](../data/chart-readings/p148/b.json) (`8757291`) agree on the title, headings, morale −2, attachment note and 63 body positions. The three weapon cells differ only in spacing around ×. The scan supports A’s spacing. Row 2 prints `1 × 65/17` and row 6 adds `Gun`. Both readers flagged the raised E on the division HQ. Reader A also flagged a dot to the right of row 3’s N. The [key on p. 147](../data/charts/text/147.txt) identifies engineering capability. The isolated dot leaves N and D intact.

The eleven ID cells read `b h x x x h x x x jj` followed by a blank. Checks against the [OCR](../data/charts/text/148.txt) confirm `II/3L`, artillery code `jj` and tank label `IX(L)`. Row 10 lists nine 75/27 guns and three 100/17 howitzers together. Both the division HQ and artillery use the abbreviation `2 Libyan`. This panel does not identify their physical counters.

All eleven rows show D. At [C3920](../data/rules/scenarios.md#rule-60-31), count IX(L) once as an attachment from Libyan Tank Command alongside 15 Light and 15 Medium Truck Points. Note a identifies Libyan Tank Command as the parent. Row 11 leaves the tank’s ID and weapon cells blank. The [opening fixture](../engine/fixtures/libyan-opening.md) draws tank details from the [p. 149 extract](../data/charts/text/149.txt). That sheet, the other p. 148 formations and the [Italian unit ratings](../data/charts/text/136.txt) remain outside this assessment.

## Libyan Tank Command on page 149

Use `4.44b Libyan Tank Command` for the [upper panel](../data/chart-readings/p149/assessment.json). [Reader A](../data/chart-readings/p149/a.json) (`a806ac4`) and [reader B](../data/chart-readings/p149/b.json) (`fdc650b`) agree on 60 positions, all headings, indentation, morale 0 and notes a–c. The twelve TOE cells differ only in spacing around ×. The disputed numerals and [OCR errors](../data/charts/text/149.txt) prompted a check of all 72 cells against the crop. Rows 6 and 12 use lowercase `l`. The dot before XX(L) falls outside the Notes column. Strict verification reproduces both the readers’ PNG digest and the raw RGB digest directly from the PDF.

Each indent takes two spaces here. Rows 3–6 belong to Aresca and rows 8–12 to Trivioli. Row 3 reads XXI(L) and row 9 reads XX(L), each with nine CV33 points. [Section 60.31](../data/rules/scenarios.md#rule-60-31) says “all except XX” at C3919. The [placement alternatives](../engine/fixtures/aresca-occupancy.md) remain open under [`setup/aresca-battalion`](../data/ambiguities/land-combat.json). September item 111 concerns Corps Artillery.

Note b identifies five initial attachments. Row 8 supplies `k` and `9 × CV33` for the single IX(L) with Pescatori at C3920. The [September 62 and 63 sheets](september-formations.md) separately confirm the attachments of LXII(L) and LXIII(L) in rows 4–5. Note c mentions one company of LX(L) with Maletti. It gives no strength for that company.

## Italian unit ratings for C3920 on pages 169–170

Use `4.46b C3920` for [five selected rows](../data/chart-readings/p169/assessment.json). Numbers 1–5 refer to this selection. Each row query gives its own `row_source` within the [13 clips](../data/chart-readings/p169/manifest.json). The other rows, other numbered notes and the p. 136 printing remain outside this packet.

[Reader A](../data/chart-readings/p169/a.json) (`06ec4a4`) and [reader B](../data/chart-readings/p169/b.json) (`1bc4e78`) agree on both sets of headings, four groups, all 50 body positions and the wording of the key. Three addresses differ in how the readers divided the text. Lookup uses B’s separate star and plus entries. The fourth block is printed note 2. On rows 2, 3 and 5, column 3 carries the assignment clause on a second line. Column 10 preserves the dash above the maximum.

| Row | Code | Printed CPA | Maximum TOE | [Opening use](../engine/fixtures/libyan-opening.md) |
|---|---|---|---|---|
| 1 | b | 30 | (1) | Division HQ, Close Assault 0/(1) |
| 2 | h | 20* | 1 | Each regimental HQ retains 20 with its assigned 65/17 |
| 3 | k | 30 | 9 | IX(L) equipment comes from the separate [Tank Command row 8](../data/chart-readings/p149/assessment.json) |
| 4 | x | 10 | 5 | Six full infantry battalions, each with Close Assault 1/1 per point |
| 5 | jj | 15 | 12 | Nine 75/27 guns and three 100/17 howitzers in one unit |

OCR conflicts prompted checks of the HQ maximum and both strokes of `jj`. The star protects against a slower assigned weapon. [§3.32](../data/rules/land.md#rule-3-32) and [6.15](../data/rules/land.md#rule-6-15) still govern movement with attached units. The [Italian ratings questions](../data/ambiguities/italian-ratings.json) preserve the CV 33’s weapon CPA 25 alongside unstarred `k` CPA 30, and the GT75 start in note 2 alongside §19.82’s broader wording.

## Page 172

The [Italian assessment](../data/chart-readings/p172/assessment.json) compares [reader A](../data/chart-readings/p172/a.json) and [reader B](../data/chart-readings/p172/b.json) with the [Axis printing of §4.48](../source/CampaignNorthAfrica.pdf#page=172). Both flagged the CV 33 vulnerability entry and typed a dash. The scan shows a blank at row 1, column 6. The L 6/40 directly below has a dash. The heading reads `Close Assasult Off/Def`. The key uses single quotation marks around R and 0. The Semovente note prints “proved to the one”.

Columns 2, 9 and 10 give CPA, Fuel Rate and BAR. The M 13/40 row gives 20, 2 and 1R. Compare [§21.12](../data/rules/land.md#rule-21-12), [§21.26](../data/rules/land.md#rule-21-26) and [September item 052](../data/external/sep1979-crosswalk.json) under `rule-21-26/m13-rating`. The first glyph in the September correction remains uncertain. The four-star transport note qualifies the two 0+ anti-aircraft rows and includes an exception for Tobruk.

## Page 173

The [German assessment](../data/chart-readings/p173/assessment.json) compares [reader A](../data/chart-readings/p173/a.json) and [reader B](../data/chart-readings/p173/b.json) with the [Axis printing of §4.49](../source/CampaignNorthAfrica.pdf#page=173). Only rows 1–8 are tanks. No artillery heading interrupts the printed group before row 21. The single star on BAR gives German tanks 1R until the beginning of the 1/31 Game-Turn. Two, three and four stars each identify a separate note.

Queries preserve every printed position. The 5cm Pak 38 prints `1½1` in row 23, column 8. Its Off/Def split remains unresolved. [September item 018](../data/external/sep1979-crosswalk.json) addresses three other rows, shown separately in `amended_rows`.

| Row | Scan finding | September evidence |
|---|---|---|
| 3 · Pz III E | Fuel Rate reads 4/4 and BAR reads 3. | The full replacement gives CPA 25, Fuel Rate 3 and BAR 0 before the dated tank note applies. |
| 24 · 7.62cm Pak(R) | The first dash falls under CPA and BAR is blank. | CPA is 15. Inserting it before the dash implies Fuel Rate 1 and a dash for BAR. |
| 26 · Marder III | The first dash falls under CPA and BAR is blank. | CPA is 25. The same alignment implies Fuel Rate 2 and BAR 0. |

## Libyan formation diagram on page 174

Use the [assessment](../data/chart-readings/p174/assessment.json) for **two rows and three keys only**. Column 1 returns the unit symbols and column 2 the composition in print order. Both are lists. The two row captions in `notes` and the three entries in `key` retain their own inline symbols. Bracketed numbers in captions point to those symbols, starting at 1 in each caption. The interpreted `assignment_limits` and `opening` fields are separate from the transcription.

```sh
.venv/bin/python -m campaign.chart_readings --page 174 --panel libyan
.venv/bin/python -m campaign.chart_readings 19.32 1 2
.venv/bin/python -m campaign.chart_readings 19.32 2 2
.venv/bin/python -m campaign.chart_readings --verify-source --page 174
.venv/bin/python -m unittest tests.test_formation_diagram
```

[Reader A](../data/chart-readings/p174/a.json) (`8c0ac63`) and [reader B](../data/chart-readings/p174/b.json) (`252cc72`) agree on the title and headings. Five fields per symbol give 115 comparisons. Ten differ, along with two caption strings and the reader uncertainty lists. The [manifest](../data/chart-readings/p174/manifest.json) locates the six clips. Strict verification opens the source afresh for each and hashes only the clipped RGB samples after validating the PDF. The recorded whole-page render and PNG encodings are provenance.

- **Row 1.** The disputed second regiment has a plain cross like the first. The second division symbol and the inline parachute regiment in row 2 show the contrasting canopy. The exception prints “thrid” for Gruppo Maletti. Pescatori has two infantry regiment positions.
- **Row 2 and key 1.** Compared the readers’ wheel and curve descriptions with [§4.22](../data/rulebook/rulebook.md#rule-4-22). The three battalion symbols each have value 1. The inline leg, motorized and parachute forms describe styles. The 54th Territorial and 4th of the 10th Army are single-counter exceptions.
- **Keys 2 and 3.** The triangle and chevron descriptions refer to the same anti-tank company, marked I and 0. The artillery key has three strokes above the frame, the last bent. Retain III with value 1. The text leaves out a separator before “up to three artillery battalions”. Treat the listed forms as alternatives for this reading. The [opening](../engine/fixtures/libyan-opening.md#deploying-vi3l-separately) uses the single artillery regiment and needs no substitution ruling.

The assessment records each crop trigger and the amendment cross-check. Keep the two normal maxima scoped to these rows under [§19.3](../data/rulebook/rulebook.md#rule-19-3). Other rows, singular OA structures and alternative attachments require separate checks.

## Supply and convoy panels on pages 142, 177 and 179

Reader A (`e2f8997`) and reader B (`3906501`) agree on all 111 body positions, titles and headings. Each digest covers a full page. Lookup covers only the named panel. The visual comparison was limited to the two disputed notes below.

- On [p. 142](../data/chart-readings/p142/assessment.json), the §32.47 key below die row 6 starts **Period I** on a new line. Joining A’s two blocks with a space reproduces B’s single block exactly. Keep the quantity and period definitions separate. [§32.45](../data/rules/land.md#rule-32-45) uses the arrival period. Sections 30.6, 34.86 and 42.53 remain open.
- On [p. 177](../data/chart-readings/p177/assessment.json), the §32.46 note below die row 6 prints `#Supply` without a space. [§32.44](../data/rules/land.md#rule-32-44) uses the planning month and prints the unresolved reference `(00.00)`. Sections 30.46, 32.66 and 34.85 remain open.
- On [p. 179](../data/chart-readings/p179/assessment.json), both §56.4 captures agree throughout. January through August 1940 contain dashes. The remaining 28 months give convoy level letters. The original assessment predates the separate §56.5 packet. The duplicate §4.47 remains open. A lookup for §4.47 still returns p. 138.

### Convoy capacity on page 179

The [§56.5 assessment](../data/chart-readings/p179/capacity-assessment.json) compares [reader A](../data/chart-readings/p179/capacity-a.json) (`0c35d90`) and [reader B](../data/chart-readings/p179/capacity-b.json) (`1977b2c`). They agree on the title, four headings, 28 body positions and rounding note. The digest covers the full page. Both captured only the upper-right panel. A saw fragments of adjacent panels while locating it and did not transcribe them. The comparison required no further visual inspection.

Rows A–G give fixed tonnage in column 2 and a die multiplier in column 4. Column 3 prints `+` in the heading and leaves all seven body positions blank. The note rounds fractions upwards to the nearest 1,000 tons. In the [§56.21 example](../data/rules/logistics-continued.md#rule-56-21), November 1941 selects E. A roll of 4 gives 11,000 + 2,500 × 4 = 21,000 tons. Lookup preserves the printed strings and leaves calculation to the caller.

## Recheck a packet

For a source audit, run `.venv/bin/python -m campaign.chart_readings --verify-source --page 110` with the supplied PDF and pinned PyMuPDF environment. This also verifies the original PDF and reproduces the crop hash. A successful audit reports `source_verified: true`. Python callers retain this strict default with `load(110)`. Use `load(110, verify_source=False)` to match an ordinary CLI query. The full test suite includes strict source checks.

Keep IDs and values as strings. A body blank is `""`, a printed dash is `"-"` or `"–"` as captured and zero is `"0"`. Join line wraps with spaces except within hyphenated words. Freeze two independent entries before comparison. Record uncertainties explicitly and preserve original bytes. The second packets on pp. 97 and 179 use the prefixes `lower-` and `capacity-` respectively.

Strict verification checks the archive PDF and the 3× RGB crop in addition to both reader files and the assessment digest. Crop coordinates are PyMuPDF points. Hash the RGB samples of `doc[page - 1].get_pixmap(matrix=pymupdf.Matrix(3, 3), clip=pymupdf.Rect(clip)).samples`. Record rectangular dimensions, header spans ordered within each level and marker locations using one-based coordinates. Body, header and note references are distinct. Packets on pages 100–110, 133, 138, 142, 148–149, 169, 172–174, 177 and 179 also pin the reconciled charts with `reading_sha256`, computed from the UTF-8 bytes of `json.dumps(charts, ensure_ascii=False, sort_keys=True)` before query metadata is added.

Stale inputs, malformed shapes, unresolved uncertainty and any difference outside the recorded scope block lookup. Keep the captures intact if a finding changes. Obtain a separate scan review and update the affected assessment, the narrow checks and the packet digest in [the checker](../ingestion/chart_readings.py) together.
