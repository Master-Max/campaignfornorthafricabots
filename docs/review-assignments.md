# Assigning source checks

Use **Terra** by default for high-volume manual inspection, transcription, comparison and labelling across rules, charts, maps, counters and forms. Split the work into small, independent source packets using the table below. A packet from a larger batch stays with Terra even when it covers just one row or crop.

Use **Luna** for small, bounded checks. Reserve **Astra** at high reasoning effort for small method studies and difficult adjudication when needed. Model agreement alone never establishes correctness. Every batch still needs a separate reader.

Follow the [unattended worker guidance](../AGENTS.md). Use focused commands such as `cargo test --locked --offline --test seat_move` from `bots/` with existing build paths. Avoid cleanup traps, recursive removal and combined deletion commands. Never request approval, escalation or manual intervention, access child T3 threads or repackage a denied operation. Choose a permitted independent check or report the blocker and continue other work.

## Review a Rust mechanic

Use only [focused extracted evidence](index.md#choose-evidence-first) for routine implementation, blind expected-result design, independent review and practice bots. Supply the relevant rule and continuation, corrections, chart cells with headings and notes, and any affected map or unit records. Keep citations to the extracted locations and their original page numbers.

If specific data are missing, a transcription looks wrong or an interpretation remains unresolved, state the question before consulting a scan. Inspect only the relevant region. Cite the trigger, page, region and finding. Keep competing readings in the [ambiguity register](ambiguities.md).

1. **Scope one gameplay transition.** Name the incoming state and decisions, the order, what changes, which later steps consume the result and which interactions are excluded. Prioritize replayable integrations within one scenario over starting more isolated builds.
2. **Work in parallel.** While the implementer codes, the lead gives a blind designer neutral starting conditions, proposed actions and the focused extracts. The agent derives outcomes and uncertainties before seeing code, tests or suggested answers. Keep those results for comparison.
3. **Make a bounded claim.** Run source-derived tests. State what passed, assumptions, limitations and remaining disputes. In ordinary test names, comments or brief notes distinguish a printed example, a specific chart cell, a derived result, a provisional ruling with its [ambiguity ID](ambiguities.md), and a structural check such as atomic rejection. No separate form is needed.
4. **Critique after the claim.** The lead assigns a fresh independent reviewer to check **completeness** and **validity** together for related cases. Compare the implemented behavior and tests with the blind outcomes. Challenge missing boundaries, interactions and counterexamples as well as citations, units, calculations and assumptions. Fix findings, rerun affected tests and obtain an independent recheck.
5. **Report unresolved outcomes.** Compare the disputed result once against the focused evidence. If the difference still changes play, include both readings, their consequences and the ambiguity ID in the assignment result for the lead. Reopen only the affected cases and their dependent checks. Continue independent work.

After bounded acceptance, exercise a basic policy through the authorized seat interface. Check automatic effects through a downstream bot’s permitted observations. When mechanics share state, require interaction tests. Compare split and whole actions where legal, including differences caused by rounding or timing. Check conservation, no partial changes on rejection, replay equivalence and privacy wherever information is restricted.

## Blind source capture

The procedures below apply to separately assigned primary chart, map or asset capture and explicit checks of transcription fidelity. Record the capture or fidelity task as the trigger and limit scan access to its named region. Reuse existing readings for routine engine work and blind outcome design.

For a primary capture, the lead uses [focused queries](index.md) to locate the relevant panel, row or cluster and assigns two independent readers fresh contexts and unique output paths. Record source revision, crop hash, task ID, reader, question, scope and expected denominator. Send only source pixels, essential printed context and an empty response format. Withhold candidate values, OCR, prior votes, conclusions, reconstructions, detectors and outside interpretations. Preserve both originals before revealing any comparisons.

| Batch | Source packet | Record |
|---|---|---|
| Map | Untouched crop and p188 key first. Then reveal registration labels and empty address template. Check both original views at a seam. | Printed IDs, fills, symbols, endpoints, along versus across, orientation, clipped edges and explicit unknowns. |
| Chart | One panel or row range with printed headers, units, key and notes | Row and column keys, literal values and notation. Keep blank, dash, unknown and zero distinct. |
| Counters | One printed row, sheet key and physical positions | Per-face labels, affiliation, symbols, color, size, uncertain strokes and reverse alignment. |
| Forms | One original panel | Printed labels, bounds, capacity, row and column relationships. |

## Assisted comparison

After freezing source notes, compare with the proposed records in both directions. Reveal [map reconstructions](../visualization/map-review.md), [benchmark scores](../visualization/map-benchmark.md), indexed headings, chart OCR, corresponding guides, form templates and example edits as needed. Record differences and test form save and reload. An assisted pass cannot replace a blind reading. Check at-press amendments and [later leads](../ingestion/sources.md) separately.

For direct map observations write a separate file per batch under `data/features/observations/` with canonical hex, neighboring hex or null, visual kind, status, one-based PDF page and a short evidence note. Retain aliases. Keep detector candidates, direct observations and independently reviewed facts distinct.

## Acceptance procedure

These steps govern only the cited pixels in a primary capture or explicit fidelity check. Follow the [mechanic review](#review-a-rust-mechanic) for engine and bot work.

1. Record the source revision, batch boundaries, reader and output. Assign non-overlapping writes. Inspect overlaps deliberately at seams and at the boundaries of chart or rule continuations.
2. Read source first. Check both directions, from print to records for omissions and from records to print for invented or misplaced details. Include weak candidates and samples from apparently empty areas.
3. Record what was examined, including the denominator. Distinguish unchecked, illegible, observed, disputed and independently checked. An empty list of findings is not a declaration that the entire region is empty.
4. A different reader compares the same evidence. Preserve both readings on disagreement. Check numerical thresholds, modifiers, scope changes and directional features visible in that region. Route interpretation to its own task.
5. Rebuild affected indexes and tests. The orchestrator records acceptance or reopens the batch. Reopen only approvals affected by a source edit. Never expand sample coverage to an entire sheet by inference.

For gate status and the authoritative order of work see [the backlog](backlog.md).
