# Campaign for North Africa rulebook

Read PDF pages 1–90 in [combined Markdown](../data/rulebook/rulebook.md) or [plain text](../data/rulebook/rulebook.txt). The [JSONL records](../data/rulebook/blocks.jsonl) give full text, source spans and draft summaries for all 1,765 indexed anchors, alongside unnumbered material. See the [query and record guide](../docs/rulebook.md).

For example, `.venv/bin/python -m campaign.rulebook --rule rule-54-14` follows §54.14 from page 69 to 74 across the reference sheets. The [54 confirmed joins](../data/rule-corrections/joins/) establish where numbered cases continue. The combat example and designer’s notes each retain two linked blocks. Inspect [supplements](../data/rule-corrections/supplements/) separately from the original block text. The [brief reviews](../data/rule-briefs/reviews/) cover summaries. Check [clause status](../docs/evidence-index.md) and [page notes](../data/rule-corrections/notes/) before relying on a reading.

## Split reading copies

Find a case in the [numbered index](../data/rules/index.json), or search the text files for a bracketed number such as `[52.6]`. Every page heading in the reading copies links to the [supplied scan](../source/CampaignNorthAfrica.pdf). Page numbers count from the start of that PDF, including covers.

| PDF pages | Reading copy | Plain text | Contents |
|---|---|---|---|
| 1–3 | [Getting started](../data/rules/land-contents.md) | [TXT](../data/rules/land-contents.txt) | Case numbering, learning to play, first contents list |
| 4–46 | [Land game](../data/rules/land.md) | [TXT](../data/rules/land.txt) | 1–32, rules and counter addenda |
| 47 | [Credits](../data/rules/credits.md) | [TXT](../data/rules/credits.txt) | Design and testing |
| 48–49 | [Air and logistics contents](../data/rules/air-logistics-contents.md) | [TXT](../data/rules/air-logistics-contents.txt) | Second contents list, including scenarios |
| 50–65 | [Air game](../data/rules/air.md) | [TXT](../data/rules/air.txt) | 33–47 and the logistics introduction |
| 66–69 | [Logistics](../data/rules/logistics.md) | [TXT](../data/rules/logistics.txt) | 48 through the first part of 54.14 |
| 70–73 | [Reference tables](../data/rules/reference.md) | [TXT](../data/rules/reference.txt) | Terrain, off-map facilities, distances, shipping lanes and locations |
| 74–75 | [Logistics continued](../data/rules/logistics-continued.md) | [TXT](../data/rules/logistics-continued.txt) | Rest of 54.14 through 56.33 |
| 76–88 | [Scenarios](../data/rules/scenarios.md) | [TXT](../data/rules/scenarios.txt) | 56.34–58.44, then 59 through 64.74 |
| 89–90 | [Campaign notes](../data/rules/campaign-notes.md) | [TXT](../data/rules/campaign-notes.txt) | 64.75–64.76, 65, designer’s notes and bibliography |

## Interpreting the index

The [outline](../data/rules/outline.txt) contains 65 major section titles, all primary cases listed on the two contents spreads and the Limited Intelligence addition. The JSON index records 1,737 body headings, 21 numbered addenda and seven reference charts. The entries follow the physical order of the scan.

- Treat `number` as a string. Look up **all** matching entries. For example, 12.0 has both a rule and a clarification. See the [rules addenda](../data/rules/land.md#addendum-3-1) and [counter corrections](../source/CampaignNorthAfrica.pdf#page=45) before applying the original text.
- `kind` distinguishes `rule`, `addendum` and `chart`. For secondary cases, `title` gives the parent topic. Each `page` identifies the original PDF page on which the entry starts. Continue reading across page and file boundaries.
- `category` selects the file stem under `data/rules/`. The one-based `line` points into its TXT file. The `anchor` points into its Markdown file. For example, [52.6](../data/rules/logistics.md#rule-52-6) starts on [PDF page 69](../source/CampaignNorthAfrica.pdf#page=69).

## Source checks and limitations

The reading copies use reflowed English OCR. They normalize case markers, repair split words, align headings to the contents and remove scan noise. The contents lists use reviewed headings. Diagram labels on pages 7–9 are transcribed in reading order in [legends.txt](../data/rules/legends.txt). Consult the original images for symbols and faces. The [reference transcription](../data/rules/reference-source.txt) incorporates [terrain](../data/terrain.csv) and [locations](../data/locations.csv) from the archive.

Use the [scan regions](../docs/scan-inventory.md) to trace text across columns. For individual §8.37 cells the [p. 70 evidence packet](../docs/terrain-review.md) supersedes the terrain CSV. The original [§8.46](../data/rules/land.md#rule-8-46) gives 1 CP per hex along tracks. The [September correction](../ingestion/source-followup.md#locate-the-119-indexed-items) to §8.37 halves terrain cost. The [movement review](../docs/terrain-movement-review.md) preserves both readings and leaves the choice open.

For the five unresolved §7.2 questions see the [initiative and scenario comparison](../docs/initiative-sources.md). For §§7.2 and 9.4 use the [upper chart panels on p. 97](../docs/chart-readings.md). For §60.31 compare [p. 78](../source/CampaignNorthAfrica.pdf#page=78) with the [September formation tables](../docs/september-formations.md). Keep initial attachments distinct from parent formations.

- [Page 7](../source/CampaignNorthAfrica.pdf#page=7) prints “01xx hexrow” over “39xx hexrow”. These labels disagree with the xx01–xx34 numbering visible on the map. Rule 4.1 retains the printed instructions. Check the map sheets before using a coordinate transform.
- [Page 45](../source/CampaignNorthAfrica.pdf#page=45) prints [§27.52](../data/rules/land.md#addendum-27-52) for the [water pipeline raid](../data/rules/land.md#rule-27-52) clarification. The [raw OCR](../data/ocr/045.txt#L203) misreads the number as 27.32. The old Markdown bookmark still opens the clarification. [§27.32](../data/rules/land.md#rule-27-32) covers hidden movement.
- [Page 65](../source/CampaignNorthAfrica.pdf#page=65) prints 42.7, 42.8, 42.81 and 42.82 in section 47. The index follows [the contents](../source/CampaignNorthAfrica.pdf#page=49) and records those labels in `printed_number`.
- The numbered index checks coverage, not transcription accuracy. Verify numbers, negations, formulas, cross-references and table alignment against the scan before encoding rules. The sequence of play on pages 11–12, 50–51 and 66–67, illustrated examples and scenario deployment lists especially merit review. The reference tables were manually transcribed and can contain transcription or source errors. The distance charts retain printed values, even where sums differ.

## Rebuild

Follow the [archive rebuild order](../ingestion/README.md#rebuild-the-archive) for the combined book. For the split copies alone, run `.venv/bin/python -m campaign.rules` from the repository root. It reads the [preserved OCR](../data/ocr/) and the manual input files mentioned above. Each raw UTF-8 file corresponds to one PDF page. A form feed separates separately recognized columns. These files preserve the initial Tesseract output, including failures on rotated charts. To compare a fresh recognition pass, install Tesseract 5 with English trained data and run the following commands.

```sh
.venv/bin/python -m campaign.ocr source/CampaignNorthAfrica.pdf --output build/ocr-check
diff -ru data/ocr build/ocr-check
.venv/bin/python -m unittest tests.test_rules
```

Use a clean output directory to force recognition. Differences between Tesseract versions can affect heading detection and line numbers.
