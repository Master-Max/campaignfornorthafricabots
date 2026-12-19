# Assigning source checks

Use **Terra** by default for high-volume manual inspection, transcription, comparison and labelling across rules, charts, maps, counters and forms. Split the work into small, independent source packets using the table below. A packet from a larger batch stays with Terra even when it covers just one row or crop.

Use **Luna** for small, bounded checks. Reserve **Astra** at high reasoning effort for small method studies and difficult adjudication when needed. Model agreement alone never establishes correctness. Every batch still needs a separate reader.

## Context to send

Give each reader one ID, one tightly scoped question, a source reference, the exact record or lookup command and a unique output path. Start with a fresh context. No previous agent conclusions in a blind reading. The orchestrator compares the independent reading to the candidate afterward.

| Batch | Inputs | Output |
|---|---|---|
| Map | One cluster of adjacent hexes, a labeled crop, relevant symbols from the p188 key, and the matching reconstructed area | Addresses, symbols, paired endpoints, orientation where visible and explicit differences. Identify clipped edges. No rules or engine context. |
| Rules | One short case or column, including any continuation, and the matching heading from the [directory](evidence-index.md) | Exact printed reading, bounding region, clause differences and any sign, digit, unit, negation or footnote that needs escalation. |
| Chart | One panel or row range, its headers, units, key and footnotes from the [chart directory](charts.md) | Row and column keys, exact values and notation. Preserve blank, dash, unknown and zero as different states. |
| Counters | One printed row, sheet key, physical IDs and corresponding guide crop | Per-face readings, affiliation, symbol, size, labels, color, uncertain strokes and back alignment. |
| Forms | One original panel and matching template, with one example edit | Field IDs, bounds, row capacity, missing labels, overlap and whether the edit survives a save and reload. |

Use [focused queries](index.md) to find inputs. Do not send a full PDF, atlas, transcript or architecture document as the task context. Give a local source path and page or crop coordinates instead. For direct map observations, write a separate file per batch under `data/features/observations/` with canonical hex, neighboring hex or null, visual kind, status, one-based PDF page and a short evidence note. Retain aliases for disagreement checks. A color threshold is a candidate. A direct reading is an observation. Neither means independently verified.

## Acceptance procedure

1. Record the source revision, batch boundaries, reader and output. Assign non-overlapping writes. Inspect overlaps deliberately at seams and at the boundaries of chart or rule continuations.
2. Read source first. Check both directions, from print to records for omissions and from records to print for invented or misplaced details. Include weak candidates and samples from apparently empty areas.
3. Record what was examined, including the denominator. Distinguish unchecked, illegible, observed, disputed and independently checked. An empty list of findings is not a declaration that the entire region is empty.
4. A different reader compares the same evidence. Preserve both readings on disagreement. Check all numerical thresholds, modifiers, scope changes and direction-sensitive features against the scan before acceptance. Route interpretation to its own task.
5. Rebuild affected indexes and tests. The orchestrator records acceptance or reopens the batch. Source edits invalidate dependent approvals. Never expand sample coverage to an entire sheet by inference.

For gate status and the authoritative order of work see [the backlog](backlog.md).
