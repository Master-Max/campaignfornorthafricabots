# Assigning source checks

Use **Terra** by default for high-volume manual inspection, transcription, comparison and labelling across rules, charts, maps, counters and forms. Split the work into small, independent source packets using the table below. A packet from a larger batch stays with Terra even when it covers just one row or crop.

Use **Luna** for small, bounded checks. Reserve **Astra** at high reasoning effort for small method studies and difficult adjudication when needed. Model agreement alone never establishes correctness. Every batch still needs a separate reader.

## Blind source capture

The coordinator uses [focused queries](index.md) to locate one page, row or cluster. Assign two independent readers fresh contexts and unique output paths. Record source revision, crop hash, task ID, reader, question, scope and expected denominator. Send only source pixels, essential printed context and an empty response format. Withhold candidate values, OCR, prior votes, conclusions, reconstructions, detectors and outside interpretations. Preserve both originals before revealing any comparisons.

| Batch | Source packet | Record |
|---|---|---|
| Map | Untouched crop and p188 key first. Then reveal registration labels and empty address template. Check both original views at a seam. | Printed IDs, fills, symbols, endpoints, along versus across, orientation, clipped edges and explicit unknowns. |
| Rules | One case or column with its continuation and illustrations | Exact text, region, hierarchy, signs, digits, units, exceptions and footnotes. Account for unnumbered material. |
| Chart | One panel or row range with printed headers, units, key and notes | Row and column keys, literal values and notation. Keep blank, dash, unknown and zero distinct. |
| Counters | One printed row, sheet key and physical positions | Per-face labels, affiliation, symbols, color, size, uncertain strokes and reverse alignment. |
| Forms | One original panel | Printed labels, bounds, capacity, row and column relationships. |

## Assisted comparison

After freezing source notes, compare with the proposed records in both directions. Reveal [map reconstructions](../visualization/map-review.md), [benchmark scores](../visualization/map-benchmark.md), indexed headings, chart OCR, corresponding guides, form templates and example edits as needed. Record differences and test form save and reload. An assisted pass cannot replace a blind reading. Check at-press amendments and [later leads](../ingestion/sources.md) separately.

For direct map observations write a separate file per batch under `data/features/observations/` with canonical hex, neighboring hex or null, visual kind, status, one-based PDF page and a short evidence note. Retain aliases. Keep detector candidates, direct observations and independently reviewed facts distinct.

## Acceptance procedure

1. Record the source revision, batch boundaries, reader and output. Assign non-overlapping writes. Inspect overlaps deliberately at seams and at the boundaries of chart or rule continuations.
2. Read source first. Check both directions, from print to records for omissions and from records to print for invented or misplaced details. Include weak candidates and samples from apparently empty areas.
3. Record what was examined, including the denominator. Distinguish unchecked, illegible, observed, disputed and independently checked. An empty list of findings is not a declaration that the entire region is empty.
4. A different reader compares the same evidence. Preserve both readings on disagreement. Check all numerical thresholds, modifiers, scope changes and direction-sensitive features against the scan before acceptance. Route interpretation to its own task.
5. Rebuild affected indexes and tests. The orchestrator records acceptance or reopens the batch. Source edits invalidate dependent approvals. Never expand sample coverage to an entire sheet by inference.

For gate status and the authoritative order of work see [the backlog](backlog.md).
