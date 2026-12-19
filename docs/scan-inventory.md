# S02 scan coverage and blind crops

[The ledger](../data/scan-inventory/pages.jsonl) partitions all 90 rule pages into **440 unchecked regions**. Every native pixel belongs to one region, including margins, page numbers, apparently blank areas and scanner artifacts. The number of printed blocks, clauses, figures and continuations is still unknown. This baseline grants no review status and leaves [S02](backlog.md) open.

Run from the repository root with the [archive dependencies](../ingestion/README.md).

```sh
.venv/bin/python -m campaign.scan_inventory --check
.venv/bin/python -m campaign.scan_inventory --page 12
.venv/bin/python -m unittest tests.test_scan_inventory
```

Use `--write` to regenerate the ledger. The [builder](../ingestion/scan_inventory.py) checks the [pinned source digest](../ingestion/sources.md) before reading the [original PDF](../source/CampaignNorthAfrica.pdf). It consumes no OCR, rule index or reading copy. The page query recomputes one record. Export also checks the requested record against the ledger. Run the full check for byte equality across all records. The [tests](../tests/test_scan_inventory.py) check rectangle bounds, disjointness and total area, compare exported samples against the embedded images and exercise altered records.

## Coordinates and limitations

Each JSON line holds one page in one-based PDF order. Use the string IDs such as `p012` and `p012-c2`. Pair them with the schema version, source digest, box and pixel digest when comparing revisions. The single embedded monochrome image on each page is decoded to 8-bit gray, then turned by the PDF rotation (0 or 180 degrees). This preserves all 2552 × 3300 pixels, including two columns beyond the 300 dpi page trim. Coordinates start at top left in this upright image. Boxes are `[left, top, right, bottom]`, excluding right and bottom. Each `sha256` hashes the exact row-major gray bytes inside the page or region, without dimensions or file headers.

- The header ends near y=100 at a low-ink strip, except for the large title areas on pp. 1 and 48. The footer starts at y=3200. Check print on both sides of these boundaries.
- Most bodies have three candidate strips. Pages 1–3 and 48–49 have two. The builder minimizes black pixels in a 17-pixel vertical strip within 110 pixels of each expected cut. These are assignment boundaries. They do not identify reading order or establish that a column exists throughout the strip.
- Pages 47 and 73 keep a full-width body. Page 70 separates the wide table from the key and notes. Page 71 has different upper and lower gutter positions. Page 72 keeps two wide panels. These templates come from inspection of the scans. They do not identify individual cells or note attachments.
- `across_right` and `across_bottom` count adjacent black pixel pairs straddling each internal edge. Inspect crossings for split figures, labels and text. Noise also crosses edges. A zero count can hide a split between words, panels or rows.

## Prepare a packet

Each command creates a fresh directory. A page ID exports the full page. A region ID includes 96 pixels of context on each side, clipped to the page. Use a page ID with `--box` for an exact rectangle, including context as needed. The PNG contains only source pixels. Keep `manifest.json` with the coordinator for the page, actual crop bounds, pixel hashes and encoded PNG digest. Only the ledger core counts toward coverage. Never count padded overlap twice.

```sh
.venv/bin/python -m campaign.scan_inventory --export p007 build/s02/figure --box 850 450 2450 1060
.venv/bin/python -m campaign.scan_inventory --export p012-c1 build/s02/left
.venv/bin/python -m campaign.scan_inventory --export p012-c2 build/s02/middle
.venv/bin/python -m campaign.scan_inventory --export p014 build/s02/detail --box 900 1890 1692 2350
.venv/bin/python -m campaign.scan_inventory --export p048 build/s02/contents
.venv/bin/python -m campaign.scan_inventory --export p070 build/s02/reference
```

Coordinator examples for inspection, withheld from blind readers until capture is frozen.

- On p. 7 the A–E drawing spans `c2` and `c3`. The figure box above retains both ends. Ordinary padding alone would cut it.
- For p. 12 include the previous page’s last column (`p011-c3`). Trace the outline from the left into the middle, checking nested segments, skipped letters and the repeat instruction separately against the [bounded inventory](rule-review-01.md).
- On p. 14 the detail encloses §8.31. Check the road fraction and following signed cost at native scale against the [audit](critic.md). Return to `p014-c2` for the surrounding text.
- On p. 48 compare the full title and copyright area with both lower lists and the bottom imprint. On p. 70 trace the table headings and superscripts through the key and notes with the full page available. Keep literal readings separate from interpretation.

## Independent double-entry

Follow the [assignment guide](review-assignments.md). Give two fresh readers the same source PNGs, essential printed context, a neutral question and separate empty response files. Record reader, revision, packet hashes, scope and assigned core IDs. Keep both original returns outside this generated ledger.

For each core, have each reader enumerate every block with a local ID, absolute box, verbatim marks, hierarchy, kind, continuation links and uncertainty. Include unnumbered steps, figures, marginalia, incidental numbers and possible blanks. Record illegible or partial material explicitly. Double-enter signs, fractions, negations, units and references. Trace both ends of continuations, even across intervening sheets. Request more pixels if a boundary cuts context. Link a spanning block to every affected core and count it once after reconciliation.

Freeze both returns before revealing the [text inventory](rule-inventory.md) or other candidate readings. Compare in both directions, recording unmatched blocks, differences, unknowns and an independent disposition for each. Preserve the examined denominator separately from assigned regions and reopen readings if their inputs change.
