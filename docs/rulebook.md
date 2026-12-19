# Combined rulebook

Read the [linked book](../data/rulebook/rulebook.md), search the [plain text](../data/rulebook/rulebook.txt) or use the [full records](../data/rulebook/blocks.jsonl). These combine the ten [split reading copies](../game/rules.md) for PDF pages 1–90, including both contents spreads, the 65 sections, at-press corrections, reference sheets, scenarios, notes and bibliography. All page numbers count from the [supplied PDF](../source/CampaignNorthAfrica.pdf).

The reading copies contain reflowed OCR, manual transcriptions, normalized headings and selected corrections. Symbols and figures need the original scan. The [scan inventory](scan-inventory.md) and [reconciliation queue](rule-inventory.md) track possible omissions and transcription differences. The [heading check](rule-heading-check.md) accounts for all 15 differences from a separate case list. Later [September errata](../ingestion/september-1979.md) remain separate. For chart cells use the [chart directory](charts.md) and [terrain evidence](terrain-review.md). Extraction leaves [G1](backlog.md) open.

## Find a complete case

Run from the repository root. Exact numbers return every indexed match, including amendments and reference charts. Use the full anchor for one record. The pipeline clarification is [§27.52](../data/rulebook/rulebook.md#addendum-27-52) on page 45. The earlier OCR link `addendum-27-32` still reaches it. A section query omits the contents lists. A page query returns whole blocks intersecting that page, including any text on other pages. Add `--json` to any query for JSON Lines.

```sh
.venv/bin/python -m campaign.rulebook --rule 12.0
.venv/bin/python -m campaign.rulebook --rule rule-54-14 --json
.venv/bin/python -m campaign.rulebook --page 46
.venv/bin/python -m campaign.rulebook --section 64
```

## Read a record

Each JSON line contains the full `text` of one block, including its own heading where present. Blocks follow their first appearance. A parent contains its introductory text. Each child has a separate record. Use `parent` to collect the children or select the whole `section`. Keep numbers and identifiers as strings.

- `anchor` matches the [index](../data/rules/index.json) for all 1,737 rules, 21 numbered addenda and seven reference charts. The same key opens the combined Markdown. Other blocks use page and line IDs such as `block-p001-l5`. A contents record uses `target` to point to its rule. Unnumbered matter includes the combat example, counter corrections and designer’s notes.
- `spans` gives one-based PDF pages and inclusive line ranges in the original split TXT files. A continuation’s `offset` is the zero-based Unicode character position in `text` after two separating newlines. For example, [§54.14](../data/rulebook/rulebook.md#rule-54-14) spans pages 69 and 74. Pages 70–73 remain separate. Sort spans by page and line to reconstruct print order. Both human copies already follow it.
- `related` links other indexed entries with the same number. `charts` lists matching [catalog](../data/charts/index.json) items on pages 91–179 by numeric portion, preserving each suffix and page. These are navigation aids. They do not establish applicability, reconcile numbering conflicts or include every textual cross-reference. The original label appears in `printed_number` for the four known page 65 discrepancies.
- `summary` is a separate draft from `summary_source`. Both are null when absent. `evidence_status` belongs only to the matching [evidence record](evidence.md), with its original scope. It grants no review status to the summary, the complete block or any inferred continuation.

## Page continuations

The [scan checks](../data/rule-corrections/joins/) confirm 54 numbered rule continuations and two further joins in unnumbered material. A continuation span’s `join` records the reader’s status, evidence, source file and one-based entry. A confirmed join establishes only where the text continues. It does not verify wording, arithmetic, interpretation or the draft summary. Disputed and unchecked openings remain marked `candidate`. If a source check is absent, the builder records `unchecked`.

On 2026-12-19 the lead independently checked the end of each right column and the top of the next left column in the supplied scan. Both unnumbered passages continue across the page break.

- The [combat example](../data/rulebook/rulebook.md#block-p025-l2387) runs from “42 Raw Points” on [p. 25](../source/CampaignNorthAfrica.pdf#page=25) to “from Infantry” on [p. 26](../source/CampaignNorthAfrica.pdf#page=26). The [join record](../data/rule-corrections/joins/026-049.json) retains the original split report from `8b14d9b`.
- The [designer’s notes](../data/rulebook/rulebook.md#block-p089-l31) run from “my two OB researchers —” on [p. 89](../source/CampaignNorthAfrica.pdf#page=89) to “David Ryan and, especially” on [p. 90](../source/CampaignNorthAfrica.pdf#page=90). The [join record](../data/rule-corrections/joins/066-090.json) retains the original split report from `9b9ccbd`.

Each pair keeps its original block anchors, linked by `continuation_to` and `continuation_from`. Query either anchor to read both parts. The second block carries the confirmed join and its history in its first span.

## Supplemental readings

The [123 supplements](../data/rule-corrections/supplements/) include 65 figure descriptions, 43 print notes, 14 headings and one text insertion. For example, [§41.5](../data/rulebook/rulebook.md#rule-41-5) retains the longer printed heading in a note. The corrected [§54.3](../data/rulebook/rulebook.md#rule-54-3) includes “Supplies” directly in the body heading. Restored headings and text appear in reading order. The Markdown links them to their input files. Both books explicitly label editorial figure descriptions and print notes. In JSONL, each affected record has a `supplements` array kept separate from its original `text`. Each item records its input file and one-based entry, page, absolute split TXT line, position, kind, editorial flag and text. The line locates the insertion and does not establish that a figure or heading belongs to that rule.

Each input file contains an array of objects with `page`, `line`, `position` (`before` or `after`), `kind` (`heading`, `text`, `figure` or `print-note`) and `text`. Use a line in the original page content. Ties follow filename and array order.

## Rebuild and check

After rebuilding the [split rules, inventory, chart catalog and evidence](../ingestion/README.md#rebuild-the-archive), run the following commands. The builder reads `data/rule-briefs/*.json` objects keyed by existing indexed anchors. It rejects duplicate keys across or within files, unknown anchors and blank summaries. A partial rebuild can record missing summaries as null. The final check requires a summary for every indexed anchor.

```sh
.venv/bin/python -m campaign.rulebook --write
.venv/bin/python -m campaign.rulebook --check
.venv/bin/python -m unittest tests.test_rulebook
```

The tests reconstruct every nonblank content line from the source spans exactly once, check links and boundaries, and compare all three exports against a fresh build. These checks measure coverage of the reading copies. Only an independent scan comparison can check what the copies missed.
