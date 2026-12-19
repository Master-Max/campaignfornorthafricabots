# Task router

Check the **current gate** at the top of the [work queue](backlog.md). Pick one task ID and one row below. [Setup and rebuild instructions](../README.md) are separate from the domain guides. For headless work, start with [engine boundaries](engine.md) and [evidence](evidence.md). Reserve the [architecture plan](architecture.md) for decisions about proposed components and dependencies.

For new review batches, follow the [assignment guide](review-assignments.md). For S02, start with the [first bounded scan inventory](rule-review-01.md). The [sequence index](sequence.md) distinguishes the four module combinations and three printed schedules. It records unresolved timing and phase differences for S08.

## Read one item

Run `.venv/bin/python -m campaign.lookup DOMAIN QUERY` from the repository root. The read-only command uses the Python standard library. It reads local text and records, without opening images or the PDF. Add `--json` for records, `--limit 3` to narrow the default five results, or `--offset 5` for the next group. The maximum is 20 per call. Exit codes are 0 for hits, 1 for no displayed hits and 2 for invalid input.

| Task | Domain and query | Read next |
|---|---|---|
| Find the rule about water for pasta | `rule 52.6` or `rule pasta` | [Rule guide](rules.md) and the returned text line |
| Check a clarification | `rule 12.0` | Body and addendum are separate hits. Use `rule addendum-12-0` for just the latter. |
| Inventory a section | `section 12` | Heading, amendments, primary and secondary cases. Use `--offset` to continue. |
| Find a particular table | `chart 21.38` or `chart breakdown` | [Chart directory](charts.md). Preserve case in suffixes such as `4.44B`. |
| Identify a source page | `page 102` | The corresponding OCR file and PDF page, including rotation if relevant |
| Identify a physical counter | `counter s01-r01-c01` or `counter "16 Pist"` | [Counter records](../data/semantic/counters.jsonl), guide page and addenda on pp. 45–46 |
| Resolve a sheet join or place | `hex A0134`, `hex C4807` or `hex Tobruk` | [Hex records](../data/semantic/hexes.jsonl) and [map conventions](map.md) |
| Inspect a symbol or crossing | `feature E3714`, `feature A1934/A2033`, `feature wadi` or `feature disputed` | [Points](points.md), [routes](routes.md), [relief](relief.md), [landforms](landforms.md) and [waterways](waterways.md) |
| Inspect one form or field | `log supply-dump` or `log supply-dump:dumps.01.hex` | [Field catalog](../data/logs/forms.json) and [log instructions](logs.md) |

The source number is always the one-based PDF page. A text path ending in `:N` points to line N. Excerpts are partial and may include OCR errors. Lookup does not confer review status. Use the returned evidence anchor with `.venv/bin/python -m campaign.evidence show rule-52-6` to inspect the underlying evidence record. Check all amendments before interpreting a rule.

For a `hex` result, `features` contains place-level flags. The separate `feature_records` summary counts provisional source rows at that cell and on incident sides. It lists up to five references, disputes first. Use `feature` with a hex, an unordered pair, an exact kind or a status for paginated readings. Sheet aliases work at either endpoint. Counts include candidates and may include several readings of the same mark. Missing data remains unknown. The entire original `luna-nile.jsonl` batch is excluded. Affected hexes show up to three quarantine references separately.

## Keep headless inputs separate

- **Rules and adjudication** use [evidence records](evidence.md), the [case index](../data/rules/index.json) and [chart entries](../data/charts/index.json). OCR is search material. A chart row or rule interpretation needs independent review before use.
- **Piece identity** lives in `data/semantic/counters.jsonl`. There is one line per physical ID. A null back means no reverse was supplied. A back labeled Blank is an observed face. Side, faction, kind and label confidence are recorded separately. No strengths are inferred. Rebuild with `python -m campaign.counter_records`.
- **Board identity** lives in `data/semantic/hexes.jsonl`. Resolve aliases before comparing locations. Rebuild with `python -m campaign.hex_records`. Inspect [locations](../data/locations.csv) and [terrain](../data/terrain.csv) for provisional table values.
- **Paper fields** are keyed by form and field IDs. Keep edits and notes distinct from any future authoritative state. All these records remain subject to the [review gates](backlog.md).

## Graphics and source inspection only

Read [map extraction methods](map-methods.md) for the layer-by-layer approach. Use [map review](map-review.md) for the [offline comparisons](../map-review.html), [reconstructed grid](../assets/map/reconstructed.svg), source crops and excluded observations. See [rebuild order](../README.md#rebuild-the-archive) before regenerating these checks.

For a crop or print-quality question use the [counter atlas](counters.md), [map sheets](map.md), [paper forms](logs.md) or [font provenance](fonts.md). Inspect [counter comparisons](../review.html) and [log comparisons](../review-logs.html) offline. The [PDF manifest](../data/chunks.json) maps all ranges. Open only the returned source pages or matching [raw OCR](../data/ocr/) files. Keep image coordinates and rendering choices out of headless records.
