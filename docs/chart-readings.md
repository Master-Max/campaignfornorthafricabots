# Rectangular charts · S03

Run from the repository root with the supplied PDF and the pinned PyMuPDF environment. All commands work offline and leave the packet untouched.

```sh
.venv/bin/python -m campaign.chart_readings --page 97
.venv/bin/python -m campaign.chart_readings 7.2 4
.venv/bin/python -m campaign.chart_readings 9.4 6 3
.venv/bin/python -m unittest tests.test_chart_readings
```

The default packet covers only the two upper panels of [PDF p. 97](../source/CampaignNorthAfrica.pdf#page=97). A check counts **13 rows, 39 body cells, 3 notes and 0 reader differences**. Every column counts, including labels. Supply the exact chart ID, then optionally a one-based body row and column. The last query returns the full convoy row, its header context, the literal rate and both chart notes. Line wraps become spaces except within hyphenated words. No rate, dash or situation is evaluated.

## What was checked

I inspected the original crop before comparing [A](../data/chart-readings/p097/a.json) and [B](../data/chart-readings/p097/b.json). The [assessment](../data/chart-readings/p097/assessment.json) records the extra layout evidence. The two readers entered the group name only. Its inclusive span over Full and Shell comes from this scan check. The asterisks are local to their respective panels.

- **7.2** has 18 cells. [7.13–7.15 and 7.2](../data/rules/land.md#rule-7-13) on p. 13 describe date dependence, the roll and the scenario exception. The chart gives dates for Commonwealth and map conditions for Axis. Keep both wordings and the Tripoli/Tunisia exclusion. No priority ruling follows.
- **9.4** has 21 cells. Compare [9.22](../data/rules/land.md#rule-9-22), [9.25–9.29](../data/rules/land.md#rule-9-25), [9.33](../data/rules/land.md#rule-9-33) and [9.4](../data/rules/land.md#rule-9-4) on p. 17 for unit equivalents, HQ, shells and road space. The Shell lines in rows 4 and 5 remain joined without invented separators. Row 6 alone carries †. Row 7 has a whole point per five or fraction. No expansion of the Shell lists or rounding procedure is adopted.
- The [at-press addenda](../data/rules/land.md#addendum-3-62) on pp. 45–46 have no direct 7.2 or 9.4 entry. The 3.62 information restriction mentions trucks and replacement points. On [September 1979 scan](../ingestion/sources.md) p. 1, middle column, 9.16 corrects a paragraph letter. Compare [sep1979-027](../data/external/september-1979.json), whose retyping uses a different column. Neither changes a recorded cell here.

## Adding a packet

Use one directory per one-based page, such as `data/chart-readings/p097`. Freeze two independent entries under distinct reader IDs `a` and `b` before comparison. Use the same JSON layout as the linked entries. A body blank is `""`, a printed dash is `"-"`, zero is `"0"`. Record uncertain readings explicitly in the uncertainties list. Keep IDs and values as strings.

After checking print, record the SHA-256 of each original JSON file and the crop in the assessment. Crop coordinates are PyMuPDF points. Hash the RGB samples of `doc[page - 1].get_pixmap(matrix=pymupdf.Matrix(3, 3), clip=pymupdf.Rect(clip)).samples`. The checker verifies the original PDF against the archive digest first. Record row and column counts, ordered nonoverlapping header spans, and marker locations as one-based row/column pairs in reading order. Marker keys follow note order. This format covers rectangular bodies with a single group tier and body-linked notes.

The assessment pins reader bytes. Never refresh hashes to hide an edit. On a valid rectangular disagreement the command exits with an error showing both strings and the field address. Missing optional list elements appear as JSON null. Structural failures, stale digests and outstanding uncertainties also block queries. Preserve both readings and obtain a separate source review before changing any disposition. An agreement cannot detect a shared omission. Duplicate booklets, other panels, interpretations and gate acceptance remain open.
