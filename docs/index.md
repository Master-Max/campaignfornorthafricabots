# Task router

**Paused campaign.** Start with the [handoff and restart checklist](handoff.md) before dispatching any engine work.

Check the **current gate** at the top of the [work queue](backlog.md). Choose a mechanic or a source packet below. See [checkout](../README.md#verify-a-checkout), [rebuild order](../ingestion/README.md#rebuild-the-archive) or [source lineage](../ingestion/sources.md) as needed. For headless work, start with [engine boundaries](../engine/engine.md) and [evidence](evidence.md). Reserve the [architecture plan](../engine/architecture.md) for decisions about proposed components and dependencies.

Dispatch only work needed by the [full campaign](backlog.md#campaign-scope). Start with [§64.2–4](../data/rulebook/rulebook.md#rule-64-2) for the Italian opening at GT1 Stage 1, including the §60 setup and initiative imports. Follow [§48](../data/rulebook/rulebook.md#rule-48-0) with Land, Air and detailed Logistics together through GT111 Stage 3 or [earlier victory](../data/rulebook/rulebook.md#rule-64-7). Preserve every relevant cross-reference, even on a page shared with a different scenario. Other starts, standalone scenarios and abstract modes remain archival and regression material.

## Choose evidence first

Every agent starts with [extracted rules](rulebook.md), [chart readings](chart-readings.md), [corrections](../ingestion/source-followup.md) and relevant data. This includes blind expected-result designers and independent reviewers. Give blind designers the extracted evidence and neutral inputs while withholding the proposed answers, implementation and tests. Use raw scans only for a concrete omission, suspected transcription error, unresolved interpretation, or primary chart, map or asset capture or its explicit fidelity verification. Inspect only the affected region and cite the reason, page and region.

## Dispatch engine work

Start with the [engine dependency table](engine-work.md). Run `python3 tools/engine_work.py --ready` from the repository root for parallel assignments. Use `--ready build` for independent mechanics, `--ready join` for integration, `--active` to avoid duplicate dispatch and `--why campaign` for blockers. The [work queue](backlog.md) retains gate decisions.

Follow the [engine guide](../engine/README.md) and [independent review procedure](review-assignments.md#review-a-rust-mechanic). After each bounded pass, exercise its decision through a [practice bot](../bots/README.md) or check the automatic result through a downstream bot. Protect seat boundaries and replay across joins. Competitive agents still require G4 acceptance.

Direct new structured extraction to [charts and tables](charts.md). For prose, cite the extracted rule and applicable amendments in the mechanic and tests. Consult existing annotations where useful. Record unresolved choices affecting play in the ambiguity register (`docs/ambiguities.md`). No annotation count controls when a mechanic can start.

## What the checks establish

- **Text checked** means a reader compared the specified passage or [flagged marker](rule-inventory.md#review-of-the-130-marker-signals) with the scan. The rest of the page can still contain errors.
- **Rule reviewed** means a separate reader accepted that revision after checking amendments and resolving issues. **Disputed** means an issue remains open or the reviewer requested changes. See the [status definitions](evidence.md) and [current coverage](../data/evidence/coverage.json).
- **Build passed** means the [archive checks](../README.md#verify-a-checkout) succeeded for the tested inputs. A build cannot settle a disputed reading.
- **Whole-game conformance** requires independent review of the supported rules, data and interactions, including privacy, recovery and replay. [G1](backlog.md#g1--reviewed-rules-and-semantic-game-definition) remains open for source review. [G4](backlog.md#g4--complete-simulation-and-conformance) covers the complete simulation before competitive bots.

## Read the combined rulebook

Open [Markdown](../data/rulebook/rulebook.md), search [TXT](../data/rulebook/rulebook.txt) or process [JSONL](../data/rulebook/blocks.jsonl). Run `.venv/bin/python -m campaign.rulebook --rule 12.0` for the full case and its addendum. The [rulebook guide](rulebook.md) explains page spans, sections and unnumbered blocks.

For S02 reconciliation, compare the [page notes](../data/rule-corrections/notes/), [continuation checks](../data/rule-corrections/joins/), [supplements](../data/rule-corrections/supplements/) and [brief reviews](../data/rule-briefs/reviews/) against the combined reading. Check [formal evidence status](evidence-index.md) separately and use [review impact](review-impact.md) to trace changed citations.

For new review batches, follow the [assignment guide](review-assignments.md). For S08 use the [§48 extraction](../data/evidence/annotations/logistics-sequence.json) and [independent review](logistics-sequence-review.md), including every Air Game Only step. Check convoy and replacement timing, Reaction references and the missing Player B repeat after Patrol. Use the [sequence index](../game/sequence.md) and the [Land](land-sequence-review.md) and [Land/Air](air-sequence-review.md) reviews as comparison evidence where §48 is unclear. Preserve the [§5](../data/evidence/annotations/land-sequence.json) and [§33](../data/evidence/annotations/air-sequence.json) readings and flag any proposed interpretation of a gap in §48 for review.

## Choose a review packet

| Task | Read first | Compare after independent capture |
|---|---|---|
| S02 rule coverage | [Rulebook](rulebook.md) and [region inventory](scan-inventory.md) | [Text spans](rule-inventory.md), [first scan packet](rule-review-01.md), [§§1–2 and 7](initiative-sources.md), [§8 foundations](foundations-review.md), [continual movement](continual-movement-review.md), [terrain costs](terrain-movement-review.md), [Reaction and Breaking Off](reaction-review.md), [rail and off-map movement](rail-offmap-review.md) and [motorization](motorized-review.md) |
| S03 charts | [Chart directory](charts.md) | [Movement chart review](movement-charts-review.md), [terrain cells on p. 70](terrain-review.md), [movement clauses](terrain-movement-review.md) and [13 charts on pp. 96–99](chart-readings.md) |
| S06 pieces | [Pieces](../visualization/counters.md) | [September formation tables](september-formations.md), [source comparisons](../visualization/README.md) and [amendments](../ingestion/sources.md) |
| S07 forms | [Field counts and panels](../visualization/logs.md#field-layout) | [Field lookup review](../data/logs/reviews/field-sources.md), [six reports and open questions](../visualization/logs.md#s07-review-scope) and [§4.5](../data/rulebook/rulebook.md#rule-4-5) |
| S04–S05 map | [Blind packet protocol](../visualization/map-benchmark.md) | [p02 recheck](map-recheck.md), [external differences](living-map.md) and [coverage](../visualization/map-review.md) |
| Later corrections | [Registry](../ingestion/external-sources.md) | [September scan comparison](september-scan.md), [locators](../ingestion/source-followup.md), [retyping index](../ingestion/september-1979.md) and each local target |

These are coordinator references. Apply the [evidence policy](#choose-evidence-first) to each packet.

## Read one item

Run `.venv/bin/python -m campaign.lookup DOMAIN QUERY` from the repository root. The read-only command uses the Python standard library. It reads local text and records, without opening images or the PDF. Add `--json` for records, `--limit 3` to narrow the default five results, or `--offset 5` for the next group. The maximum is 20 per call. Exit codes are 0 for hits, 1 for no displayed hits and 2 for invalid input.

| Task | Domain and query | Read next |
|---|---|---|
| Find the rule about water for pasta | `rule 52.6` or `rule pasta` | [Rule guide](../game/rules.md) and the returned text line |
| Check a clarification | `rule 12.0` | Body and addendum are separate hits. Use `rule addendum-12-0` for just the latter. |
| Inventory a section | `section 12` | Heading, amendments, primary and secondary cases. Use `--offset` to continue. |
| Find a particular table | `chart 21.38` or `chart breakdown` | [Chart directory](charts.md). Preserve case in suffixes such as `4.44B`. |
| Identify a source page | `page 102` | The corresponding OCR file and PDF page, including rotation if relevant |
| Identify a physical counter | `counter s01-r01-c01` or `counter "16 Pist"` | [Counter records](../data/semantic/counters.jsonl), guide page and addenda on pp. 45–46 |
| Resolve a sheet join or place | `hex A0134`, `hex C4807` or `hex Tobruk` | [Hex records](../data/semantic/hexes.jsonl) and [map conventions](../game/map.md) |
| Inspect a symbol or crossing | `feature E3714`, `feature A1934/A2033`, `feature wadi` or `feature disputed` | [Points](points.md), [routes](routes.md), [relief](relief.md), [landforms](landforms.md) and [waterways](waterways.md) |
| Inspect one form or field | `log supply-dump` or `log supply-dump:dumps.01.hex` | [Field catalog](../data/logs/forms.json) and [log instructions](../visualization/logs.md) |

The source number is always the one-based PDF page. A text path ending in `:N` points to line N. Excerpts are partial and may include OCR errors. Lookup does not confer review status. Use the returned evidence anchor with `.venv/bin/python -m campaign.evidence show rule-52-6` to inspect the underlying evidence record. Check all amendments before interpreting a rule.

For a `hex` result, `features` contains place-level flags. The separate `feature_records` summary counts provisional source rows at that cell and on incident sides. It lists up to five references, disputes first. Use `feature` with a hex, an unordered pair, an exact kind or a status for paginated readings. Sheet aliases work at either endpoint. Counts include candidates and may include several readings of the same mark. Missing data remains unknown. The entire original `luna-nile.jsonl` batch is excluded. Affected hexes show up to three quarantine references separately.

## Keep headless inputs separate

- **Rules and adjudication** start with the [case index](../data/rules/index.json), [chart entries](../data/charts/index.json) and extracted readings. OCR and [prior evidence records](evidence.md) help locate questions. A fresh reader checks the source and expected result before accepting a mechanic.
- **Piece identity** lives in `data/semantic/counters.jsonl`. There is one line per physical ID. A null back means no reverse was supplied. A back labeled Blank is an observed face. Side, faction, kind and label confidence are recorded separately. No strengths are inferred. Rebuild with `python -m campaign.counter_records`.
- **Board identity** lives in `data/semantic/hexes.jsonl`. Resolve aliases before comparing [locations](../data/locations.csv). Rebuild with `python -m campaign.hex_records`. For §8.37 cell inspection the [terrain evidence packet](terrain-review.md) supersedes the [archive CSV](../data/terrain.csv). Gameplay interpretations remain open.
- **Paper fields** are keyed by form and field IDs. Keep edits and notes distinct from authoritative engine state. All these records remain subject to the [review gates](backlog.md).

## Graphics and source inspection only

Read [map extraction methods](../ingestion/map-methods.md) for the layer-by-layer approach. Use [map review](../visualization/map-review.md) for the [offline comparisons](../visualization/map-review.html), [reconstructed grid](../assets/map/reconstructed.svg), source crops and excluded observations. See [rebuild order](../ingestion/README.md#rebuild-the-archive) before regenerating these checks.

For a crop or print-quality question use the [counter atlas](../visualization/counters.md), [map sheets](../game/map.md), [paper forms](../visualization/logs.md) or [font provenance](../visualization/fonts.md). Inspect [counter comparisons](../visualization/review.html) and [vehicle repair comparison](../visualization/review-logs.html) offline. The [PDF manifest](../data/chunks.json) maps all ranges. Consult matching [OCR](../data/ocr/) before invoking a [scan exception](#choose-evidence-first). Keep image coordinates and rendering choices out of headless records.
