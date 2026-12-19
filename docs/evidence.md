# Rule evidence

Start with the [65-section directory](evidence-index.md). The [coverage report](../data/evidence/coverage.json) counts entries in the [numbered rule index](../data/rules/index.json). It does not establish whether every printed case, example, diagram or amendment has been found. That reconciliation belongs to S02 in the [work queue](backlog.md).

## Use evidence in Rust

Use the combined [rulebook](rulebook.md) to locate the primary case. Verify it against the scan, amendments and actual chart cells. Cite those sources in the mechanic and its tests. After the implementer declares scope and limitations, [fresh independent reviewers](review-assignments.md#review-a-rust-mechanic) check test completeness and validity, including edge cases and assumptions. Track unresolved interpretations in the ambiguity register (`docs/ambiguities.md`). A missing annotation does not block implementation. A disputed case still needs an explicit disposition before it can be treated as settled.

New structured extraction focuses on [charts and tables](charts.md). Preserve the existing rule annotations, disagreements and review history. Their counts describe this archive only. There is no quota for prose annotations or normalized clauses. The schema and build commands below apply when maintaining these records.

## Read a small subset

Run from the repository root after `uv sync --locked`. `show` returns every match for a number, including amendments. A full anchor selects one record. `section` returns at most 20 summaries by default, with the total and offset. Set a limit between 1 and 100.

```sh
.venv/bin/python -m campaign.evidence report
.venv/bin/python -m campaign.evidence section 52 --offset 0 --limit 5
.venv/bin/python -m campaign.evidence show 12.0
.venv/bin/python -m campaign.evidence show rule-52-6
```

The [machine-readable inventory](../data/evidence/index.json) follows the original index order. Each `records[].id` is the existing Markdown anchor. Keep `number` as a string. A rule, chart and amendment can share a number. `source` points to the PDF page, original OCR, transcript file and heading line, and Markdown location. Pages and lines are one-based. A non-null `printed_number` records a known difference between the printed and indexed labels. An index line is a starting point. A clause may continue elsewhere.

Use the [scan inventory](scan-inventory.md) to check coverage independently of the numbered headings. Chart cells and formation rows have separate records. See [§8.37 terrain cells](terrain-review.md), [§§7.2 and 9.4 on p. 97](chart-readings.md) and the [September formation tables](september-formations.md). A rule’s review status applies only to its cited reading and clauses.

## Interpretation and review

| Status | Meaning |
|---|---|
| indexed | Source links only. The annotation is null. |
| draft | A reader has transcribed source regions and proposed normalized clauses. Independent review remains open. |
| disputed | At least one issue lacks a disposition, or a reviewer requested changes. |
| reviewed | A separate reader recorded acceptance of this exact revision after the addenda check and issue dispositions. This status alone cannot open a project gate. |

The [pilot file](../data/evidence/pilot.json) contains the independently reviewed §2.3 reading and the disputed §52.6 reading. The [movement foundations batch](../data/evidence/annotations/movement-foundations.json) has eight independently reviewed readings and one disputed reading. See the bounded [independent review](foundations-review.md); none of these decisions accepts a project gate.

For the [terrain movement review](terrain-movement-review.md), run `.venv/bin/python -m campaign.evidence show rule-8-46`. Compare the printed track cost with chart note 8 and [September item 021](../ingestion/source-followup.md#locate-the-119-indexed-items). The item begins in the middle column of scan p. 1 and the right column of the retyping’s p. 1. Preserve both source readings while the conflict remains open.

- **[§2.3, PDF p. 4, right column](../source/CampaignNorthAfrica.pdf#page=4)** describes a recommended team structure and examples of coordination. The nine proposed clauses record guidance. They do not grant information access or require a particular number of seats. A stray 7 after “competently.” and a colon after “all intelligence” in the [reading copy](../data/rules/land.md#rule-2-3) are absent from the scan.
- **[§52.6, PDF p. 69, left column](../source/CampaignNorthAfrica.pdf#page=69)** contains four proposed clauses. The scan supports the additional 1 Water Point, the voluntary CPA restriction for that Turn, the −10 or worse threshold, treatment as if at −26, and restoration of prior Cohesion. Two questions remain open. How broadly does “Any battalion-sized unit” apply following the Italian requirement? What happens if the battalion receives no Stores at all? Compare the [reading copy](../data/rules/logistics.md#rule-52-6), related rules and amendments before deciding either question.

## Maintain existing rule evidence

Use the [Draft 2020-12 schema](../data/evidence/schema.json). Keep one authoritative annotation per anchor in the pilot file or a new `data/evidence/annotations/*.json` object keyed by existing anchor. The build rejects duplicate keys or ownership. Never edit generated inventory rows directly.

- Each reading records verbatim wording in a displayed PDF region. `box_pt` uses PDF points measured from the upright top left, in left, top, right, bottom order. Columns are one-based. Reflow soft line endings and join words broken across lines. Preserve printed wording, signs and ambiguous marks. Record every suspected transcription discrepancy. The scan governs.
- Each normalized clause cites local reading IDs. Keep actor, timing, scope, modality, preconditions, legal choices, costs, effects, visibility and exceptions separate. Exact quantities are signed integer or fraction strings with resource, unit and basis. A null field is unknown or unassessed. An empty list means the reader found none within the stated scope. Neither supplies an implicit permission or numerical zero.
- Confidence describes a first reader’s assessment of wording or interpretation. High means clearly legible or directly supported. Medium indicates an ambiguous mark or context. Low indicates an unresolved reading. Confidence never determines review status.
- Distinguish explicit references from contextual links, incoming citations and addenda. Record uncertainty with competing readings, affected source region, applicable addenda, impact and any proposal. Keep the alternatives after a disposition. Unknown addenda remain null until checked.
- Independent readers should inspect the scan afresh, compare the wording and interpretations, record their own identity, timestamp with time zone, notes and outcome. The digest returned by `campaign.evidence.review_digest(record)` binds the record, its source hash and annotation before review. It excludes status and the review object. A changed reading invalidates that review. The tool checks identity strings and digests. It cannot establish that two people or agents actually read the source independently. The orchestrator owns that check and gate decisions.

## Rebuild and check

```sh
.venv/bin/python -m campaign.evidence build
.venv/bin/python -m campaign.evidence check
.venv/bin/python -m unittest tests.test_evidence
```

Build generates the inventory, coverage and section directory. Check regenerates in memory and compares bytes. Both verify PDF and rule-index hashes, ordered one-to-one coverage, transcript headings, Markdown targets, region bounds, reading and reference links, status and review constraints. Passing checks establish structural integrity only.
