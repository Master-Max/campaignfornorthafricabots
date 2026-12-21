# Campaign work queue

**The run is paused.** See the [campaign handoff](handoff.md) for the last playable steps, saved drafts and restart order. Gate decisions below remain in force.

**Current gate — G0 accepted for the archive snapshot. G1 remains open. Headless Rust development and mechanic tests may proceed after restart.** The [superseding decision](#superseding-workflow-decision) allows implementation and independent source review to run in parallel. No new gate has passed. The [Land review animations](../review/README.md) are separate from the G3 gameplay viewer. Keep the viewer snapshot in `7d075d0` dormant. Competitive bots require whole-game conformance, privacy and reliability.

See the [architecture plan](../engine/architecture.md), [rulebook](../game/rules.md), [map](../game/map.md) and [counter inventory](../visualization/counters.md). The goal is ten independently controlled seats, five on each side, with paper-equivalent records. Correct rulings, privacy and recovery come before throughput.

## Campaign scope

Build only the [full §64 campaign](../data/rulebook/rulebook.md#rule-64-2). Begin with the Italian opening in September 1940 at Game-Turn 1, Operations Stage 1. Run Land, Air and detailed Logistics together under [§48](../data/rulebook/rulebook.md#rule-48-0), including every Air Game Only step. Continue through Game-Turn 111, Operations Stage 3 unless [§64.71 or §64.72](../data/rulebook/rulebook.md#rule-64-71) ends play earlier.

Follow all applicable cross-references, corrections and data wherever printed. §§64.3–4 import §60 for the initial land, sea and air forces, supplies, construction and initiative. Italy holds initiative for GT1, then normal determination starts in GT2. Apply §§64.51–52 to normal actions and Malta air availability. Use §64.7 for victory.

Retain the complete archive, disputes, review history and existing component regressions. Exclude the shorter campaign, standalone scenarios, alternate openings and simplified module combinations from new implementation, bot work and release requirements. These exclusions cover the shorter campaign’s production adjustments in §§64.53–54 and the substitutions in §64.6 and §§32, 47 and 58. An archival discrepancy blocks gameplay acceptance only if it can affect this campaign. Check shared rules, tables and setup dependencies before excluding it.

### Active work

Use the [engine dependency table](engine-work.md) as the single dispatch list. Run `python3 tools/engine_work.py --ready` for independent work or `--ready join` for integration. This queue retains formal acceptance criteria and the decision history. A row can pass for one fixture while a broader gate remains open.

Use [extracted documents](index.md#choose-evidence-first) for all agents, including blind expected-result designers and independent reviewers. Consult a raw scan only to investigate specific missing data, a suspected transcription error or an unresolved interpretation, or to capture a primary chart, map or asset or explicitly verify its fidelity. Cite the trigger and inspect only the relevant region.

Assign a blind case designer in parallel with implementation. Verify the claim, arrange [fresh independent review](review-assignments.md#review-a-rust-mechanic), fix and recheck findings. After bounded acceptance, exercise a basic policy through an authorized seat. Check automatic effects through a downstream policy. Recheck joined state, conservation, atomic rejection, privacy and replay. Keep chart extraction moving alongside the engine and track disputed interpretations in the [ambiguity register](ambiguities.md).

For campaign and interaction tests, use simple repeatable bots that respond to the current seat view. Vary legal deployments, decisions, host inputs and saved positions from the same opening. Check the choices and replay recorded decisions deterministically. Keep scripted moves for focused rule checks, prior regressions and negative cases. The [one-stop rehearsal](#one-stop-land-rehearsal) and [seeded schedule and seat tests](#seat-and-schedule-replays) document earlier component checks.

### Where review stands

**S02 text extraction is complete.** Read the 90-page [combined rulebook](rulebook.md) in [Markdown](../data/rulebook/rulebook.md), [TXT](../data/rulebook/rulebook.txt) or [JSONL](../data/rulebook/blocks.jsonl). The [brief reports](../data/rule-briefs/reviews/) cover summaries. The [formal evidence counts](../data/evidence/coverage.json) and [section breakdown](evidence-index.md) describe the existing annotations. They do not measure implementation readiness. The number of printed blocks remains unknown.

1. **Resolve §8 movement disputes under S09 and S03.** The [truck recheck](motorized-review.md) accepted revised §8.98. For disputed §8.96, determine who controls trucks when attachment and assignment give different parents. Reconcile the [movement charts](movement-charts-review.md) and [uncertain terrain positions](terrain-review.md) separately from interpretation disputes. Use [live coverage](../data/evidence/coverage.json) for current counts.
2. **Resolve the S08 [§48 sequence](logistics-sequence-review.md) with Air included.** Track convoy and replacement timing, Reaction references and the missing Player B repeat after Patrol. Use [§5.2 Land](land-sequence-review.md) and [§33 Land/Air](air-sequence-review.md) as comparison evidence for ambiguities. The §48 quotation recheck is complete. Keep the planning horizon separate from the month used for the production table.
3. **Continue S02 reconciliation.** The [112 flagged runs](rule-inventory.md#review-of-the-112-differences) are accounted for and both [unnumbered joins](rulebook.md#page-continuations) are confirmed. The [130 marker signals](rule-inventory.md#review-of-the-130-marker-signals) are also accounted for. The [p. 90 scale and §65 review boundary](#map-bibliography-and-review-scope) passed recheck. Compare remaining campaign-relevant [regions](scan-inventory.md), examples and figures with [page notes](../data/rule-corrections/notes/) under the [evidence policy](index.md#choose-evidence-first). Check [affected reviews](review-impact.md) after corrections.
4. **Finish S07 field mapping.** Use the [field lookup review](../data/logs/reviews/field-sources.md) and [six form reviews](../visualization/logs.md#s07-review-scope) to reconcile labels, quantities, access and handoffs against the rules and amendments.
5. **Resolve campaign [initiative questions](initiative-sources.md) under S09 and S15–S16.** Verify the transition from fixed GT1 initiative to normal GT2 rolls, Axis rating conditions and Rommel timing across §§7 and 31. Preserve the §§62.7 and 63.6 timing questions with the standalone scenario evidence.

For later corrections, use the [source locators](../ingestion/source-followup.md) and [September scan comparison](september-scan.md). The prose comparison still needs independent review. Keep the at-press addenda, September print and later retyping distinct.

See [workflow and inputs](../ingestion/README.md), [source lineage](../ingestion/sources.md) and [historical commit translation](lfs-commit-map.csv). The decision record preserves original IDs. Later entries use public history where available.

## How to run this queue

The orchestrator owns dependencies and acceptance. Assign each implementation batch to a subagent with a bounded input range, file ownership, applicable rules and exceptions, a concrete output and a test or review procedure. Run overlapping writes in sequence. Use local commits and retain the original scan. Keep working files and visual comparisons in T3.

- A check marks completion at the scope of that line only. Extraction, independent review and gate acceptance are separate decisions. Evidence attached to an extraction never certifies its correctness.
- Append a dated entry to the decision record below on each gate change. Include the input commit, produced artifacts, tests, reviewer findings, remaining issues and affected task IDs. A later source or interpretation change reopens dependent checks.
- For each dispute retain competing readings, page and region, applicable errata, proposed interpretation, effect on play and reviewer disposition. Escalate choices that need a ruling and keep unrelated work moving. Keep unknown values explicit. No inference of zero, passability or permission from missing evidence.
- A different reader derives expected behavior independently from the extracted evidence. Withhold the implementation and expected answers during blind case design. Preserve discrepancies even after resolution. Never let the agent that extracted a batch certify it.

## G0 · Reproducible source archive

- [x] A01 Preserve [all 192 source pages](../source/CampaignNorthAfrica.pdf). Git blob and original SHA-256 match [the manifest](../data/chunks.json).
- [x] A02 Split into 21 contiguous subject ranges. Compare every embedded image stream and rotation to the source. Dependency A01.
- [x] A03 Preserve raw OCR and produce page-linked text, Markdown, numbered outline and addenda. Dependency A02. See [the index](../data/rules/index.json).
- [x] A04 Extract the five scan layers, grid addresses, seam aliases and terrain estimates. Keep Malta distinct. Dependency A02. See [the atlas](../data/map/atlas.json).
- [x] A05 Inventory all 1,800 physical pieces, front and supplied reverse images, primary labels and scan-backed exports. Dependency A02. See [the counter index](../data/counters/index.json).
- [x] A06 Compare six pieces and four sheet joins [side by side](../visualization/review.html). Dependencies A04–A05.
- [x] A07 Index common, Commonwealth and Axis charts, including guides and rotated panels. Require links back to original pages and readable OCR with risks flagged. Dependency A02.
- [x] A08 Reconstruct 13 log forms and field references. Round-trip entries, corrections, player notes and a filled SVG example against the originals. Dependency A02.
- [x] A09 Review and fix false color bands, filled lettering and weak strokes seen in A06. Regenerate the comparisons. Dependencies A05–A06.
- [x] A10 Verify a fresh checkout with documented dependencies. Check source hash, page partition, all image extents, coverage and IDs, output references and deterministic rebuilds. Dependencies A03–A09, A11–A13.
- [x] A11 Fit all four sheet joins from shared hexes, inspect local registration, retain each source reading and provide a tiled mosaic with provenance. Dependency A04.
- [x] A12 Route agent tasks through bounded queries, link to exact pages and report evidence status. Dependencies A03–A08.
- [x] A13 Export separate headless records for hexes and pieces. Verify without graphics files or rendering libraries. Dependencies A04–A05.
- [x] **Accept G0** when another reader can retrieve the evidence for every output from a clean local checkout. Record any asset limitations for G1.

## G1 · Reviewed rules and semantic game definition

The dependencies below govern **final task sign-off** for the [full campaign](#campaign-scope). Review source packets in parallel with Rust implementation. Use the S08–S16 list as a conformance checklist for mechanics and their interactions. A rule citation, independently checked tests and any necessary ambiguity record can document a mechanic without a separate structured prose record.

Track four decisions within each G1 task using the [assignment guide](review-assignments.md) and [critic’s checks](critic.md).

1. **Capture.** Account for the print by page and region, including seams, figures, examples and continuations. Reuse verified readings with their exact scope and source revision. Use rectangles to locate gaps. There is no need to transcribe every rectangle twice.
2. **Independent source review.** A fresh reader checks the extracted rules, corrections and gameplay data for omissions and errors. Preserve independent readings of uncertain material. Apply the [scan exceptions](index.md#choose-evidence-first) when a precise source question remains.
3. **Disputed interpretations.** Separate uncertainty about the print from conflicts about meaning, timing or precedence. Keep alternatives and effects on play open until adjudicated.
4. **Explicit acceptance.** The orchestrator records exactly which source readings or interpretations passed. Leave the task open until all its requirements and dependencies pass. A decision about one mechanic covers only its tested scope.

- [x] S01 Define a versioned evidence schema with stable source anchors, verbatim readings, normalized clauses, scope, actor, timing, preconditions, legal choices, costs, effects, visibility, exceptions, cross-references, addenda, confidence and review status. Include a complete coverage report. Dependency A03.
- [x] S02 initial extraction · Combine the ten reading copies for pp. 1–90 and supply full text and summaries for all indexed anchors.
- [ ] S02 reconciliation · Reconcile the contents lists and all sections, subcases, worked examples, notes, diagrams, addenda and printing discrepancies that can affect the full campaign. Identify omissions and duplicate clauses by page and column. Preserve the full 65-section extraction. Dependencies S01, A03.
- [ ] S03 Catalog all campaign charts by rule, row, column and units. Use existing independent readings. For missing charts, compare independent entries for every applicable cell including ditto marks, dashes, fractions, footnotes, modifiers, limits, overflow and rounding. Reconcile duplicates across booklets. Dependencies S01, A07.
- [ ] S04 Verify all map addresses against printed hexes, including sea, boundaries, sheet joins, off-map areas and Malta. Resolve p7 against p72 and the actual panels. Dependencies S01, A04.
- [ ] S05 Verify every terrain fill, place, facility, garrison, victory location, boundary and initial construction state. Record both ends of roads, tracks, rail, water, slopes, ridges and directional escarpments. Check topology reciprocally and keep scenario overlays separate. Dependencies S04, S03.
- [ ] S06 Reconcile pieces with the replacement guides, corrections, organization and arrival charts, parent formations, strength points, equipment, ratings, nationality, side, dates, reverse faces and markers. Record non-unique labels and non-counter units explicitly. Dependencies S01, A05, A07.
- [ ] S07 Map the 13 log forms to §4.5, ownership, allowed knowledge, timing, notes, authoritative quantities and historical changes. The [catalog comparison and persistence checks](../visualization/logs.md#s07-review-scope) passed. Verify gameplay capacities separately. Dependencies S01, A08.
- [ ] S08 Verify responsibilities, setup and shared rules in §§1–5 and 59. Follow §48 from initiative through strategic air planning, convoy resolution, stores expenditure, all three Operations Stages, strategic air recovery and turn end. Check phase order, timing, roles, repeated actions and simultaneous commitments. Dependencies S01–S02.
- [ ] S09 Verify capability, initiative, movement, stacking and control §§6–10, with edge cases for terrain and supply. Dependencies S03, S05, S08.
- [ ] S10 Verify fire, retreat, assault, patrols, morale and reserves §§11–18. Dependencies S03, S06, S09.
- [ ] S11 Verify organization, replacements, breakdown, repair, engineers, construction, fortifications and mines §§19–26. Dependencies S03, S05–S09.
- [ ] S12 Verify raids, POWs, weather, fleet and Rommel under §§27–31. Dependencies S09–S11.
- [ ] S13 Verify aircraft, squadrons, facilities, range, missions, Malta, air combat and flak under §§34–46. Dependencies S03, S05–S08.
- [ ] S14 Verify fuel, ammunition, stores, water, transport, dumps, ports, convoys and Commonwealth supply under §§49–57. Dependencies S03, S05–S08.
- [ ] S15 Reconcile errata, timing, joint operations and circular references across S08–S14 under §48. Verify interactions between Land, Air and detailed Logistics. Preserve units, dice distributions and the order of every rounding step.
- [ ] S16 Verify the §64 full campaign and every applicable cross-reference, including the §§64.3–4 imports from §60. Check placements, formations, strengths, supplies, construction, reinforcements, dates, initiative, modifiers, special rules and all §64.7 victory tests. Distinguish non-operative material from rules affecting play. Dependencies S05–S06, S15.
- [ ] S17 Derive examples and expected results from the primary sources. Use them directly in Rust tests as each mechanic is built. Cover negative cases, timing, exceptions, hidden facts and losses. Check interactions across S15–S16 for final sign-off.
- [ ] S18 Independently audit S01–S17 against the implemented full campaign, cited sources, chart data, map features, opening and endings. Check gaps and cross-references in both directions, including material shared with excluded starts or modes. Publish results, unresolved decisions and versioned data digests.
- [ ] **Accept G1** only after G0, S18, zero unresolved gameplay-affecting issues and recorded orchestrator approval. A green test run alone cannot open this gate.

## G2 · Rust authority and replay contracts

Develop the [headless contracts](engine-work.md#authority-map-and-campaign-inputs) in small tested steps. The K dependencies describe completion of the general contracts. G1 review proceeds alongside this work. Follow [the engine plan](../engine/architecture.md) and keep implementation separate from independent conformance review.

- [ ] K01 Freeze schema compatibility, stable IDs, exact arithmetic, error vocabulary and reproducible build settings. Build and test the Rust engine with no presentation dependencies or artwork present.
- [ ] K02 Load versioned campaign data and reject mismatches, missing records, conflicting edges or invalid campaign setups. Depends on K01.
- [ ] K03 Implement deterministic clocks, phases, decision windows, ordering and audited randomness. Depends on K01–K02.
- [ ] K04 Implement isolated command validation, capability checks, revision checks, idempotence, cancellation and atomic commits. Depends on K03.
- [ ] K05 Build audience-specific queries, event projections and private notebooks. Verify indistinguishability when only hidden state differs. Depends on K04.
- [ ] K06 Implement durable events, checkpoints, recovery, version migrations and replay to any revision. Prove crash recovery and state equality. Depends on K04.
- [ ] K07 Add a bounded external test client. Check malformed, stale, duplicate, unauthorized and simultaneous commands, timeouts and resource exhaustion. Dependencies K05–K06.
- [ ] **Accept G2** with deterministic replay across worker counts, no unauthorized disclosures, and no partial writes on rejection or interruption.

## G3 · First visual slice

The gameplay client starts after G1 and G2 acceptance. The user requested review animations from [recorded Land practice traces](../review/land-traces.json) at `52aa6dd`. These offline reviews leave the G3 criteria unchanged. Source comparisons remain available throughout. The headless movement contract is developed independently of this client.

- [ ] V01 Select a vector renderer by testing local assets, licensing, accessibility, frame pacing and headless support. Reassess the dormant draft. Depends on G2.
- [ ] V02 Present one independently verified movement example using the headless command and projection contracts. No bot strategy. Depends on G2.
- [ ] V03 Display projected events with pan, zoom, selection, play, pause, stepping, speed, seek and reverse. Interpolate movement without mutating history. Depends on V01–V02.
- [ ] V04 Review the same scripted moves from authorized seats and referee view. Compare start, middle, end and rewind to golden states. Verify no hidden labels, events or notes leak. Depends on V03.
- [ ] **Accept G3** when the same revision renders identically after forward and backward seeks and playback cannot affect a live game.

## G4 · Complete simulation and conformance

Develop individual mechanics now. These dependencies govern integration and release of the whole game. No headless mechanic depends on a renderer.

- [ ] E01 Implement the §64 Italian opening at GT1 Stage 1 and the full §48 turn sequence with Land, Air and detailed Logistics, including repeated stages and turn rollover. Depends on G2.
- [ ] E02 Implement map movement, costs, contact and stacking. Integrate with E01 and the K04 order contract.
- [ ] E03 Implement organization, maintenance and logistics accounting with conservation tests. Depends on E01.
- [ ] E04 Implement ground combat, fire, retreat, morale and losses. Depends on E02–E03.
- [ ] E05 Implement air and naval operations, special units, weather and joint effects. Depends on E02–E04.
- [ ] E06 Run the full campaign to GT111 Stage 3 and exercise both early victories under §§64.71–72. Verify occupation and supply, unused replacements, withdrawals, returns and the final victory ratio under §§64.73–76. Cross-check every S17 example and map each implemented rule to a passing case. Depends on E01–E05.
- [ ] E07 Run restart, replay, concurrency, privacy and long-duration tests. Profile memory and throughput. Parallelize pure computations only where equality to the serial baseline is demonstrated. Depends on E06.
- [ ] **Accept G4** after G1–G3 and independent whole-game conformance review. Resolve all divergence, authority, privacy and reliability failures before competitive bot work.

## G5 · Ten-seat bot campaign

Earlier practice policies exercise individually accepted behavior. G5 covers formal external campaign runs and competition after G4 acceptance.

- [ ] B01 Provide external protocol examples, command budgets and per-seat persistence. Depends on G4.
- [ ] B02 Assign commander-in-chief, logistics, rear area, air and front-line seats on each side under §2.3. Verify handoffs, communication and private logs. Depends on B01.
- [ ] B03 Run a baseline ten-process §64 campaign from GT1 Stage 1 with repeatable seat policies, disconnections, reconnects and archived replays. Exercise the GT111 Stage 3 finish and earlier victory paths. Depends on B02.
- [ ] B04 Add strategy agents behind the same interface. Compare policies from the same campaign opening with paired seats and held-out seeds. Investigate apparent exploits before counting wins. Depends on B03.
- [ ] **Accept G5** after an independently replayed full campaign, no outstanding correctness defects and measured performance under sustained load.

## Decision record

- 2026-12-19 · Source retention confirmed at `fed196b`. Original digest and committed blob agree. All 21 chunks were checked against matching compressed image streams. This establishes page preservation only.
- 2026-12-19 · Extraction checkpoints `57c129f`, `3cc99bc`, `65524ec`, `53f9010`. The first 13 structural tests passed. The A/B sample exposed false ink and missing map details. G0 remains under review. Gameplay work is held at G1.
- 2026-12-19 · Chart directory and rotation checks landed in `36d48c8`. An isolated archive of `255b559` passed source verification and 23 tests. This checkpoint predates the final asset changes and does not close A10.
- 2026-12-19 · [Architecture](../engine/architecture.md) recorded in `a93487a`. The dormant prototype is on local branch `draft/inspector`, removed from main by `f8bbfd0`. New work stays within extraction, archival review and the semantic evidence system.
- 2026-12-19 · A09 resolved by using original cropped artwork for the counter atlas (`0db6d98`, `8b496c7`). A08 now supports editable SVG text and geometry or original form backgrounds with live entries (`a16b32d`). Preserve source pixels for fidelity. Benchmark redraw separately from decoding. Keep visual files and inferred gameplay facts separate.
- 2026-12-19 · G0 accepted at `d8c9e8c` for the archived source and its documented derivatives. A clean Git archive with the frozen environment passed 40 tests, then the entire documented rebuild from preserved OCR and the PDF. The before/after SHA-256 lists matched for 810 files across data, assets, documentation and comparisons. This did not rerun OCR or certify semantic readings. Ten scoped queries in an isolated Python standard-library directory with no PDF, art or third-party packages succeeded. Native map joins use 91 control pairs, with worst held-out error 8.06 pixels. The 31,631 × 10,616 joined image is evidence, separate from the 7,079-cell semantic inventory.
- 2026-12-19 · S01 inventory `6c035ee` passed structural review. Independent [pilot findings](pilot-review.md) at `6a6f496` led to wording corrections in `5e4423b`. Both interpretations still await acceptance. The two §52.6 disputes remain open. New feature candidates require separate review and do not inherit G0 acceptance.
- 2026-12-19 · S04–S05 preliminary [data-only reconstruction](../visualization/map-review.md) combines the map comparison at `079b287` with waterway and landform batches `a6d205a` and `092f22b`. All 37 readings from the misplaced Nile batch remain quarantined. Whole-board representation across 31 of 32 key categories leaves accuracy, omissions and independent sign-off open.
- 2026-12-19 · S02 and S08 remain open. The [sequence index](../game/sequence.md) at `2806ebc` identifies four module combinations and three printed schedules. §48 lacks an explicit repeat for Player B after Patrol. Replacement timing conflicts remain unresolved. Prioritize S02 scan reconciliation in the next rules pass, including worked examples and unlabeled continuations. No gate change.
- 2026-12-19 · Archive publication uses Git LFS for the supplied PDF. The [commit map](lfs-commit-map.csv) and [checkout instructions](../README.md#verify-a-checkout) at `3a000e8` preserve the correspondence with earlier review IDs. The PDF digest is unchanged.
- 2026-12-19 · S02 [machine inventory](rule-inventory.md) at `f61c8cc` tracks 6,247 nonblank lines across 90 pages. The [methods audit](critic.md) at `1275549` identified a missed fraction, agreement errors, dependent sources and the need to reopen affected reviews. Keep the scan as the denominator.
- 2026-12-19 · S04–S05 [blind pilot](../visualization/map-benchmark.md) at `a23b67d`, `0d1757b` and `85b37e6` covers five geographic pairs and two challenges. The [p02 recheck](map-recheck.md) at `454dc08` reopened river, rail and road assignments. The [Living Rules comparison](living-map.md) at `9f853ed` and `7bcbaf3` checks 7,010 common addresses against a pinned projection. Neither matching readings nor shared geometry certify terrain.
- 2026-12-19 · S02–S16 [outside leads](../ingestion/external-sources.md) at `2a7f8c7` include a later September transcription. The [119-item index](../ingestion/september-1979.md) at `b0fbef6` received an [independent retyping comparison](september-review.md) at `dcad1f1`. Seven summaries changed. Original printed errata remain unverified. No patch was adopted into game records.
- 2026-12-19 · S08–S09 [foundations](foundations-review.md) at `598c680` and `c72cd9a` restored the §8.31 road fraction and reviewed ten annotations including §2.3. Nine accepted readings and the disputed §8.31 reference leave the two earlier §52.6 questions open as well. No gate change.
- 2026-12-19 · S03 limited acceptance at `2cb9658`. After two blind readings, a third scan check and spot checks, the orchestrator accepted the literal contents and structure of the [two upper panels on p. 97](chart-readings.md) (§§7.2 and 9.4), covering 39 cells and three notes. Other panels, duplicate charts and interpretations remain open.
- 2026-12-19 · S06 limited acceptance at `c129b09`. After two independent readings and a third scan check, the orchestrator accepted the 43 printed rows (258 cells) of the [three September formation tables](september-formations.md). Candidate counter identities and interpretations remain open.
- 2026-12-19 · S02, S08–S09 checkpoint at `13da24e`. Of 1,765 indexed entries, 1,727 were indexed only, 10 draft, 11 disputed and 17 reviewed. The annotated subset contained 127 clauses and 17 open issues. This includes the [terrain movement review](terrain-movement-review.md) at `726efc2` and 14 further movement cases awaiting review or resolution. S02–S18 remain open. No gate change.
- 2026-12-19 · Accepted the initial S02 [textual rulebook](rulebook.md) at `17bb21e` with 136 tests passing. All 65 sections are present, with text and draft summaries for all 1,765 indexed anchors. The refreshed exports at `1c4642b` incorporate the subsequent brief and continuation checks. The [11 separate reports](../data/rule-briefs/reviews/) now cover all 1,765 briefs. [Scan readers](../data/rule-corrections/joins/) confirmed 54 numbered page continuations. The combat example on pp. 25–26 and designer’s notes on pp. 89–90 retain separate unnumbered blocks and disputed split findings. These checks establish neither complete scan fidelity nor clause approval.
- 2026-12-19 · Accepted bounded [§§1–2 and 7 source coverage](initiative-sources.md), including the [initiative chart](chart-readings.md) and first-turn cross-check across §§60–64. Of 15 indexed entries, 14 are reviewed and §7.2 remains disputed with five questions assigned to S09 and S15–S16. See [live coverage](../data/evidence/coverage.json) for current totals. S02 reconciliation and G1 remain open.
- 2026-12-19 · S02 accepted the [accounting of 112 flagged runs](rule-inventory.md#review-of-the-112-differences) at `c7d889a`. The four scan reports cover every page and ordinal pair exactly once. The combined exports already describe the p. 69 truck. The p. 84 heading remains uncertain. This decision covers flagged runs only. S02 and G1 remain open.
- 2026-12-19 · S09 public checkpoint `270d173` had all 82 §8 entries annotated, 53 reviewed and 29 disputed. See [foundations](foundations-review.md), [continual movement](continual-movement-review.md), [terrain costs](terrain-movement-review.md), [Reaction and Breaking Off](reaction-review.md), [rail and off-map movement](rail-offmap-review.md) and [motorization](motorized-review.md). Later revisions and [S03 chart findings](movement-charts-review.md) are tracked separately in the [live evidence](evidence-index.md).
- 2026-12-19 · S02 accepted the [continuation links](rulebook.md#page-continuations) at `f886026`. The lead independently confirmed the printed [combat example on pp. 25–26](../data/rulebook/rulebook.md#block-p025-l2387) and [designer’s notes on pp. 89–90](../data/rulebook/rulebook.md#block-p089-l31). Bidirectional links address both originally reported unnumbered splits while preserving their anchors and findings. These joins supplement the 54 confirmed numbered continuations. Acceptance covers continuity only.
- 2026-12-19 · S07 accepted the [13-form catalog comparison](../visualization/logs.md#field-layout) through `2b7d576`. [Six independent reports](../visualization/logs.md#s07-review-scope) cover pp. 180–181, all 2,584 catalog fields and their SVG IDs. Save and reload checks preserved the tested corrections and note histories on every form. Access, authoritative quantities, timing and conflicting readings remain open. S07 and G1 remain open.
- 2026-12-19 · S02 accepted [marker reconciliation](rule-inventory.md#review-of-the-130-marker-signals) through `7314ab1`. The four packets account for 35 + 50 + 22 + 23 signals with no lost numbered body case detected. The p. 90 scale attribution remains open. The [p. 84 recheck](../data/rule-corrections/notes/081-085.md) at `5cd64a9` retained `[Fuel]` as a reconstruction.
- 2026-12-19 · S07 accepted [source lookup coverage and type matching](../data/logs/reviews/field-sources.md) at `0a6d3fa`. All 2,584 fields across 13 forms matched their catalog types. Only sampled field meanings were checked. Authority, access and timing remain open.
- 2026-12-19 · S03 accepted [transcription and lookup coverage for pp. 96–99](chart-readings.md) through `59cbd66`. The 13 charts contain 1,168 positions including labels. The [p. 99 loss anomalies](chart-readings.md#page-99) remain open. This decision makes no gameplay ruling.
- 2026-12-19 · S08 closed the [§48 production quotation finding](logistics-sequence-review.md) at `e655298`. All 12 issues remain open, including phase timing, planning lead time and table selection. S02, S03, S07, S08 and G1 remain open.

### Superseding workflow decision

2026-12-19 · The user authorized incremental headless Rust mechanics and tests while G1 remains open. This supersedes the earlier implementation hold and the requirement for detailed semantic extraction of all prose. Preserve prior readings and approvals. Direct new structured extraction to charts and tables. Check each mechanic against the scan, amendments and relevant cells, with independent review and focused ambiguity tracking. Begin with one Movement Segment, on-board fuel, atomic orders and replay. After each completion claim, fresh agents critique the tests for completeness and validity. Fix and recheck findings before accepting that scope. G3 visualization remains separate. Whole-game conformance, privacy and reliability precede competitive bots. No gate status changed.

### Single-order movement review

2026-12-19 · The lead accepted the bounded Rust fixture at `1fe09ad` after independent recheck. The 21 Rust tests include the [movement matrix](../engine/tests/movement_matrix.rs) with 6,448 cases. The reviewer also checked 1,860 contiguous walks. Acceptance covers the [§49.13 printed example](../source/CampaignNorthAfrica.pdf#page=67) using whole five-CP groups or fractions for one order, structural checks and replay on the stated route. General movement, fuel rounding, carry between segments and combined sources remain open. No gate changed.

### Breakdown calculation review

2026-12-19 · The lead accepted the [isolated §21 calculation](../engine/README.md#breakdown-at-a-stop) at `ec9d370` for one eligible homogeneous truck or tank unit with a known rating, normal or hot weather and ordered dice. An independent harness checked all 32 outcomes from the [hand cases](../engine/fixtures/breakdown-cases.md) at `8b16ba9`. The lead reran all 30 Rust tests, including the [breakdown tests](../engine/tests/breakdown.rs). The [provisional choices and unresolved branches](ambiguities.md#breakdown-at-a-stop) remain open. This decision excludes referee integration, mixed units, storms and recovery. No gate changed.

### Single-stop review

2026-12-19 · The lead accepted [one trusted movement stop](../engine/tests/movement_stop.rs) at `646f21c` after independent checks of 252 combinations and 17,640 mutated rolls. Compare the [blind cases](../engine/fixtures/movement-stop.md). This covers the bounded referee calculation. Marker placement and logging under §§21.41–44, usable versus unspent CP, full audit history and downstream policy behavior remain separate work. No gate changed.

### Movement practice bot

2026-12-19 · The user authorized parallel work on independent subsystems and basic practice bots after bounded verification and review. The lead accepted the [single-move practice policy](../bots/README.md) at `1e7df8c` after 19,747 independent comparisons of orders and abstentions, plus replay. The [policy tests](../bots/tests/movement.rs) exercise the seat interface on the verified one-dimensional route. This excludes breakdown, wider routing and competitive play. G1–G5 retain their original sign-off requirements.

### Land clock, initiative and weather

2026-12-19 · The lead accepted the [Land clock](../engine/src/clock.rs) at `855250a` and [initiative](../engine/src/initiative.rs) at `2aebb00` after 24 complete turn traces and 7,920 roll pairs within the full-campaign, Rommel-absent scope. The [schedule smoke tests](../engine/tests/turn_order.rs) at `0bee5fd` exercise the handoff to three stages. Host work slots still need the underlying mechanics. The [weather calculation](../engine/src/weather.rs) at `866182d` passed 3,344 outcomes for 44 undisputed weeks only. Week III of March, June, September and December remains open. September III includes the full campaign’s first turn. No gate changed.

### Clear crossings and tank profiles

2026-12-19 · The lead accepted [Commonwealth profiles](../engine/tests/vehicle_profiles.rs) at `79a7b95` and the [sheet B patch](../engine/tests/route_patch.rs) at `9c8c7f6` for the first Clear stop. Independent checks covered 24 profile cases, all 441 cell pairs and 88 directed crossings. This leaves other terrain, subsequent stops and the combined policy test outside the pass. No gate changed.

### Default evidence for assignments

2026-12-19 · The user directed all agents to use extracted documents by default. The [current exception policy](index.md#choose-evidence-first) supersedes routine scan rereading in older instructions and decision records. Blind design remains independent of the proposed solution. No gate changed.

### Patch and schedule policies

2026-12-19 · The lead accepted the [Clear patch policy](../bots/tests/route_patch.rs) at `51132eb` across 441 ordered cell pairs for each of three profiles. The [Land schedule policy](../bots/tests/land_turn.rs) at `095a93e` passed for clock and initiative choices with other work scripted. Both policy checks leave the live joins open. Weather-dependent routing and downstream breakdown observations remain outside these approvals.

### First-stop record

2026-12-19 · The lead accepted the [first-stop calculation](../engine/tests/stop_record.rs) at `6759168` for the one-tank fixture, including the numbered marker, owner repair entry and separation of usable and unspent CP. The start-hex exception, later stops, order retries, bot observations and durable history remain outside this pass.

### Water and truck transfers

2026-12-19 · The lead accepted [post-entry water draws](../engine/src/water.rs) at `f6e9f04` and [same-hex single-commodity truck transfers](../engine/src/trucks.rs) at `3ebb041` in isolation. Same-stage reload and a combined draw-to-dump transaction remain unverified.

The ten [module exports](../engine/src/lib.rs) at `13c43d3` and allowance correction at `a858ee1` make the calculations available for testing. Wiring alone grants no acceptance. No gate changed.

### Stacking and seat orders

2026-12-19 · The lead accepted [friendly stacking](../engine/src/stacking.rs) at `f0c9921` after the brigade and battle-group shell correction. Each counts as one Stacking Point. This covers a supplied friendly occupancy snapshot. Route occupancy over time remains separate. The lead also accepted [authenticated single-stop requests](../engine/src/orders.rs) at `89413af` for retry handling, recovery and owner access to the numbered repair entry. The host supplies authentication and retains the trusted checkpoint. Durable storage remains open.

The initial public checkpoint `89413af` passed the full suite. The local policy and integration work below followed that checkpoint and has its own verification scope.

### One-stop Land rehearsal

2026-12-19 · Independent checks passed for the [Land turn example](../bots/examples/land_turn.rs) and its [interaction and replay tests](../bots/tests/land_turn.rs) at `1b670f7`, with the [schedule choices](#patch-and-schedule-policies) at `095a93e` and [owner mobility observation](../bots/tests/stop.rs) at `deb8c01`. The lead accepted the Land clock, initiative, weather, sheet B patch, tank profile, stop and breakdown together **only for this one-stop rehearsal**.

At clock revision 58 the Commonwealth A10 reaches B1225 in Normal weather after six Clear entries. It spends 12 CP and 6 Fuel Points, accumulates 24 BP and breaks on sequential roll 54. The schedule and stop replay match. Other phases use scripted acknowledgments. Repeat eligibility is assumed and a second move after the unit’s own stop remains untested.

### Seat and schedule replays

2026-12-19 · The lead accepted [seat movement](../bots/tests/seat_move.rs) at `660e0a9` for one tank on the Clear patch. The seat chooses among visible goals. Destination stacking, authenticated orders, retry and recovery produce one effective stop. The owner sees numbered repair facts after a breakdown. Logging across windows, moving stacks and durable history remain open.

The [seeded Land schedule](../bots/tests/land_turn.rs) at `29ab004` passed for a single movement stop with other work scripted. The paper trace remains a separate regression. These are bounded interactions. No complete playthrough or gate passed.

### Campaign inputs and ending

2026-12-19 · At `b76c66d` the lead accepted [atlas geometry](../engine/src/board.rs) `aa005ff` for identity and adjacency, the [calendar](../engine/src/calendar.rs) `7b16bce` for turns 1–111 with [alternative seasons and date caveats](../data/ambiguities/calendar.json), and the [owner roster](../engine/src/roster.rs) `a4ba504` for ten provisional opening records. Terrain permission, a seasonal ruling and complete setup remain open. [Campaign ending and scoring](../engine/src/victory.rs) passed for host-supplied facts including the [withdrawal correction](../engine/tests/withdrawals.rs) `2e0b6b8`. See the [independent boundary cases](../engine/fixtures/campaign-boundaries.md).

### Land costs and repeated stops

2026-12-19 · The lead accepted the [Land cases](../engine/fixtures/land-costs.md) for practice policies within four limits. Stage spending covers ordinary units and leaves fractional DP rounding open. Ordinary contact excludes post-assault contact without a ZOC. Assault or probe morale preserves the missing roll 56 at −4. Construction covers one new fort or mine project on undisputed terrain, excluding city rebuilds and simultaneous work.

[Repeated stops](../engine/src/transit.rs) at `28aa216` remain provisional. A Valentine with 6 FP taking three Clear entries twice would need 12 FP billed separately or 9 FP accumulated. Both reject the second move. Strict mode reported `UnresolvedFuelSegments` instead of insufficient fuel. The correction at `087a7bc` and the 9 FP case, where the readings disagree, received a [later privacy recheck](#land-practice-and-debug-replay). The [general fuel dispute](ambiguities.md) remains open.

### Supply and capacity policies

2026-12-19 · The lead accepted [fuel F1–F4 and ammunition A1, A2 and A4](../engine/fixtures/logistics-costs.md) for practice policies. Supply whole-point fuel bills externally. Ammunition surrender case A3 still needs combat and contact. [Isolated policies](../bots/tests/capacity.rs) at `d581f27` passed for one fixed-efficiency port interval and one land airfield readiness window. Neither has joined the campaign.

[Water and truck policies](../bots/tests/supply.rs) at `af18478` passed except for replay from recorded decisions. The lead accepted the correction at `9ded68b` after independent recheck of all nine tests, including replay of recorded goals and private well draws without disclosure to the opposing seat. Same-stage reload and draw-to-dump integration remain open. No gate changed.

### Opening and Land practice reviews

2026-12-19 · The lead accepted [opening selection and replay](../bots/tests/opening.rs) at `10be545` for private same-hex choices from ten provisional records. A board objective identifies a location to inspect. The exercise grants no movement, stacking or deployment permission.

The lead accepted [contact and allowance together](../bots/tests/land_contact.rs) at `2cf584f` for one eligible motorized unit in a single Movement Segment. Each entry costs 1 CP on the three supplied sites. Fuel, terrain and stacking are assumed legal. The seat can approach or break off, and a rejected order spends nothing. Play stops at the attack obligation before combat, Reaction or breakdown.

[Friendly occupancy](../engine/src/occupancy.rs) at `c17d41f` passed bounded review for practice. Check passage and the final stop for one stack on a complete friendly patch, using [independent examples](../engine/fixtures/occupancy-reserve.md). Separate orders finish sequentially. Simultaneous exchanges, retreat, movement permission and payment remain outside this pass.

The [repeated movement policy](../bots/tests/transit.rs) at `d84ea05` passed provisionally with per-segment billing, authorized repeat windows and recorded commands. See the [strict-mode recheck](#land-practice-and-debug-replay) for the 6 and 9 FP cases.

### Supply and campaign practice reviews

2026-12-19 · The lead accepted [resupply and replay](../bots/tests/resupply.rs) at `0270345` for F1–F4 and A1, A2 and A4. The host supplies whole fuel bills, completed offloads and capture facts. Movement, surrender, combat resolution and fractional Hot Weather losses remain open.

[Campaign decisions and replay](../bots/tests/campaign_boundaries.rs) at `49c6e34` passed for dates, weather disagreements, withdrawals, early endings and scoring from supplied snapshots. The host provides occupation, supply and other scoring facts. Intervening turns and the seasonal dispute remain open.

### Water convoy integration

2026-12-19 · The lead accepted the [water and load interaction](../bots/tests/water_convoy.rs) at `0a39b7a` for one eligible second-line medium convoy after arrival at a Major City or a Bir with a real dump. The policy reserves 3 CP before discovery. A draw costs 1 CP. Only a positive yield incurs the separate 2 CP load. The seat can then unload surplus. Only that unload credits the dump.

This pass assumes room for all 400 possible Water Points at a Bir. The [logistics questions](../data/ambiguities/land-logistics.json) retain the 100-room case, whether a draw itself puts water aboard, and whether the dump receives it first. Same-stage reload and fractional Hot Weather fuel loss remain open.

### Opposed Land reviews

2026-12-19 · The lead accepted two independent engine reviews for practice bots against the [opposed Land cases](../engine/fixtures/opposed-land.md).

- [Reaction](../engine/src/response.rs) `165b1c8`, registered at `e5add30`, covers one ordinary independent motorized combat unit on the Clear patch during the opposing G.1. The host freezes the phasing move during the offer and supplies current entry facts. Fuel, breakdown, stacking and outside changes to the unit still need coordination.
- [Private barrage plots](../engine/src/secrets.rs) `996130c`, registered at `fd3e080`, cover one seat per side with blind targets and simultaneous attack totals at settlement. The host establishes eligibility, CP and ammunition. Combat results, losses, expenditure and other audiences remain open.

### Land practice and debug replay

2026-12-19 · The published checkpoint `6d2c11a` includes the [repeated movement policy](../bots/tests/transit.rs) at `d84ea05`. The lead accepted this practice pass for host-authorized windows and provisional per-segment billing. The [strict privacy correction](../engine/src/transit.rs) at `e36d73b` passed independent recheck. For a Valentine attempting a second three-entry leg after a first leg of three entries, 6 FP at the start is insufficient under either reading. With 9 FP the readings disagree. Neither rejection discloses private route restrictions. The first stop remains spent and the next draw stays unused. The [billing dispute](ambiguities.md#cases-that-change-movement) and wider transit join remain open.

The fresh independent recheck at `6d2c11a` passed 48 checks across these bounded exercises.

- [Friendly occupancy](../bots/tests/occupancy.rs) `03ecd6d` uses synthetic battalions on the Clear patch. The seat chooses a passage and a legal stop as occupancy changes. Campaign rosters, simultaneous exchanges and retreat remain outside that pass.
- [Reserve practice](../bots/tests/reserve.rs) `6d2c11a` covers release, holding and movement restrictions across idle segments under explicit host readings. Replay trusts the host’s final idle proximity input. Different hidden proximity can produce the same visible history and different eligibility for the next move. Both reserve and occupancy still need their wider joins.
- [Offline transit debugging](../bots/tests/debug_transit.rs) `ecc31eb` replays recorded choices and [rejection explanations](../engine/tests/diagnostics.rs) `b184d6c`. Compare the owner’s view, unchanged revision and balances after rejection. Keep the recording with the host because it includes private inputs and unused dice.

The [reserve windows](../engine/src/reserve.rs) at `fe77cae` were registered at `8dc7e84`. Use the [existing reserve questions](reserves-review.md) when choosing host interpretations. `held_move` distinguishes schedule exclusion, a normally charged safe step and a free safe step (§18.22). `probe_counts_for_i` controls the first-release assault limit (§18.23). `probe_earns_ii_dp` and `dp_each_engagement` control Probe inclusion and repeat awards (§18.24). `noncombat_counts` affects the ordinary proximity test once the immediate release exception expires (§§18.25 and 8.23). None fixes a default ruling.

The [morale practice](../bots/tests/morale.rs) at `2a4b681` awaits recheck after the malformed draw correction at `6e89f48`, which follows the published checkpoint. The [missing chart result](ambiguities.md#chart-questions) remains open. No gate changed.

### Map bibliography and review scope

2026-12-19 · The lead accepted the [p. 90 bibliography correction](../data/rule-corrections/notes/090-bibliography.md) at `64962ec`. The scale 1:100,000 belongs to General Staff No. 4076. Only the bibliography block changed in the combined text. All indexed rule records, including §65, stayed byte-identical.

The independent recheck of `b156661` passed 12 tests. [Review impact](review-impact.md) ends §65 at the standalone Designer’s Notes heading on p. 89. No reviewed rule decision was affected. Keep the pre-existing §52.6 warning about unchecked addenda. It also appears when comparing the corrected revision with itself.

### Opening map and combat checks

2026-12-19 · The published checkpoint `65257f5` includes [map evidence](../engine/fixtures/geography.md) `9fb7785` and the [September setup](../engine/fixtures/setup.md) `0e9b25e`. The [opening integration checks](../engine/tests/roster_map.rs) at `676717f`, `16035cb` and `3a4fe58` link the ten provisional roster records to six occupied centers, with seven independent counters, two attachments and one deferred arrival. The larger setup includes 150 selected records, of which 26 are deferred. Further review is open for both modules.

The two Halfaya Pass hexes are distinct. The larger setup has four Commonwealth records at C3922 and one first-line pool of 15 medium and 5 heavy Truck Points there. The smaller roster represents only two of those units. The positions establish neither complete occupancy nor a movement price. C3922 has inferred coastal fill and the C3821 side has provisional slope and track marks. Check unresolved opening terrain and sides in C3718–C4122 before extending the priced patch.

The lead accepted [post-barrage retreat](../engine/src/retreat.rs) `0905871` for a foot battalion practice policy on a frozen Clear patch. Exclude passage through an unresolved friendly screen and cases requiring control projection by units without ammunition. The [barrage](../engine/src/fire.rs) at `81099e1` still required a §8.37 note 12 correction for armor in fortifications at the published checkpoint. The later fix `e0c25d8` limits that shift to Major Cities and awaits recheck. No gate changed.

### Halfaya prices and Land Reaction

2026-12-19 · The lead accepted the [Halfaya comparison](../data/map/halfaya-readings/assessment.json) at `ea07b83` for static September motorized entry and breakdown prices only. The frozen [A](../data/map/halfaya-readings/a.json) and [B](../data/map/halfaya-readings/b.json) inputs are `4a1c664` and `6dc6d21`. The [checks](../engine/src/geography.rs) cover 56 undirected crossings in C3718–C4122 both ways. Of these, 21 unmarked Clear crossings, one road and five tracks have prices. The other 29 remain unsupported, which leaves legality open. Withhold C4019–C4020 until branch review determines whether B’s uncertainty concerns only the exits from C3920. A planning exercise from actual opening positions is underway. Full route execution and deployment remain open.

The published checkpoint `5d8066f` also includes the [Land movement rehearsal](../engine/src/land_cycle.rs) `21aa1f9` with private tank Reaction added at `5d8066f`. This uses synthetic positions on Clear terrain and §32 abstract supply. The rehearsal and the separate [foot retreat policy](../bots/tests/retreat.rs) `bc004f2` await independent review. The [§15.79 lookup](../engine/src/assault_chart.rs) `e5019c0` preserves the three missing defender rolls at +2 in both editions. The September correction resolves the six printed overlaps at +4. This checkpoint does not resolve close assault.

### Equipment, chart and retreat checks

2026-12-19 · Independent checks passed for [six tank profiles](../engine/src/equipment.rs) `701f1be` over all 111 turns and the [§15.79 lookup](../engine/src/assault_chart.rs) `e5019c0` over 1,296 results per edition. Keep the M13/40 breakdown rating disputed and retain the +2 defender gaps. These checks establish neither tank availability nor assault adjudication.

The [retreat exercise](../bots/examples/retreat.rs) at `4805e85` carries the non-phasing battalion’s three-CP Holding Off charge into withdrawal. The [p. 96 chart](../data/chart-readings/p096/a.json) includes undergoing barrage generally. [§11.21(c)](../data/rules/land.md#rule-11-21) names Holding Off specifically. This example satisfies both readings and leaves other incoming fire open. With roll 41 and basic CPA 8, the policy stays instead of spending eight more CP to reach B1224 from Contact or B1123 from Engaged. It can still withdraw one Clear hex at seven CP total from Contact, or nine from Engaged with CPA 10. The basic CPA limit is a policy choice.

The [Land barrage](../engine/src/land_barrage.rs) at `7ef26dc`, wired at `d6424e1`, is a separate §32 exercise.

### Retreat, Reaction and Halfaya recheck

2026-12-19 · The published checkpoint `ae0e09a` passed 299 engine and 142 bot tests. A separate independent recheck passed 80 focused tests across three bounded changes.

- The [foot retreat policy](../bots/tests/retreat.rs) `4805e85` passed for both phasing sides, including the prior Holding Off debit, legal short withdrawals and recorded replay. Ordinary incoming fire and a surviving friendly screen remain outside this exercise.
- The [settled view](../engine/src/land_cycle/reaction.rs) `c8ff6dc` after a suspended Reaction shows both enemy counter positions to each seat, preserving duplicate positions without identifying the enemy slots. It grants no action. This recheck covers the visibility fix to `5d8066f`. Review of the base Land cycle `21aa1f9` remains separate.
- The [Halfaya planner](../bots/tests/halfaya.rs) `1fc05be` passed for owner-selected printed origins, changing objectives and hypothetical motorized budgets, abstention and replay on priced crossings. No unit moves. Motorization, occupancy, fuel, breakdown rolls and movement permission remain outside this estimate.

### Land cycle and assault decision practice

2026-12-19 · Independent review passed both [runnable examples](../bots/README.md) published at `3d3ab9e`, 13 focused tests and 15,552 independent chart and replay probes. These passes cover synthetic positions and recorded decisions. Competitive play remains gated.

- [Land cycle](../bots/tests/land_cycle.rs) `d2cbcd1` exercises movement and private Reaction with separate seat views, §32 fuel and one voluntary segment per portion. Changing the rally goal, available fuel or concealed breakdown outcome tests the point at which a seat can act. The referee stops before combat or a second approach where §8.53(c) Reaction eligibility remains disputed.
- [Assault decisions](../bots/tests/assault_decision.rs) `1b610ca` exercises turn 31 tank ratings, commitment and a defender’s §15.82 choice between standing and full withdrawal. The host retains the dice and stops on missing or overlapping losses, a prisoner check or disputed engagement. Defense is fixed. Historical availability, partial retreat, movement, casualty settlement and general combat disclosure remain outside this pass.

### Fuel, calendar and detailed Logistics checks

2026-12-19 · Independent review passed 12 focused tests and five additional probes across [finite fuel delivery](../bots/tests/fuel_delivery.rs) `11a4161` and [consecutive Land weeks](../bots/tests/calendar_turns.rs) `4495174`, including 288 fuel balance pairs. Accept only the host-authorized unload, refill and first A10 stop, and the calendar progression with one A10 objective and scripted intervening work. Neither exercise maintains continuous campaign state.

The [§48 clock without Air](../engine/src/logistics_clock.rs) `3ce6571`, wired at `a66d1c1`, and the [one-site works policy](../bots/tests/works.rs) passed 17 tests. Detailed expenditure uses V.C.4 with fixed convoy and post-Patrol choices. Replay covers only this fixture. An additional probe was denied and contributed no evidence.

### Barrage and morale rechecks

2026-12-19 · The [detailed fire correction](../engine/src/fire.rs) `e0c25d8` over `81099e1` passed 18 focused tests. The reviewer inspected how a target binds to its class. A supplementary live probe was denied. Practice one exchange through §48 with dedicated ammunition. The §8.37 note 12 exception affects armor in fortifications, with Major City protection retained.

The separate [§32 Land barrage](../engine/src/land_barrage.rs) `7ef26dc` matched both roles in both actual windows. The reviewer reported 305 engine tests passing. After disclosure, an invalid roll followed by dropping and reopening the exchange at the same revision can permit different plots. The practice host must preserve the disclosed commitments through retries and recovery before this join can pass.

The [morale policy](../bots/tests/morale.rs) `6e89f48` passed six tests and a reversed malformed-pair probe. Reject invalid dice even when the other side encounters a chart gap. A valid 56 at −4 remains unresolved.

The [base Land cycle](../engine/src/land_cycle.rs) `21aa1f9` needs changes to address default dice and truncated recordings. Preserve the separate passes for the [settled view](#retreat-reaction-and-halfaya-recheck) `c8ff6dc` and [two-seat practice](#land-cycle-and-assault-decision-practice) `d2cbcd1`. For future audits, reuse unchanged engine results only when all inputs match exactly. Always rerun affected tests and consumer replays.

### Opening corrections and route review

2026-12-19 · Recheck the [September opening](../engine/fixtures/setup.md) after `30a3b74` and `7d4c054`. September 010 adds 1st Buffs and 1st Hampshire as assignments to Matruh Garrison at D3714 despite the p. 121 restriction. Keep the three §60.41 attachments separate. The selected opening now has 152 records, including 26 deferred and 129 sole provisional matches across both groups. The ten Commonwealth city records have 36 permitted and 44 rejected alternatives across eight hexes. Owner proposals do not settle stacking, organization or deployment.

The [geography correction](../engine/fixtures/geography.md) `658d627` records the September 001 escarpment at D2228–D2328 with unknown high side and no price. The [Halfaya stop](../engine/src/halfaya.rs) `0cfe2b5`, wired at `5dc60ba`, awaits independent review. It uses a synthetic tank battalion, host-certified occupancy and route benefits, and §32 supply. Only the 27 supported crossings have prices. C4019–C4020 remains unresolved.

The [§14 exchange](../engine/src/armor.rs) `285143e`, wired at `4a07c7f`, passed arithmetic review only within the single homogeneous tank unit per side fixture. Correct the allocation of casualties between split commitments after damage and resolve disclosure before accepting a join.

### Opening and combat practice checks

2026-12-19 · Independent rechecks passed for the [Matruh corrections and private city proposals](../engine/fixtures/setup.md) `30a3b74` and `7d4c054` across all 80 city pairs, and for the separate [September escarpment](../engine/fixtures/geography.md) `658d627`. The [certified Halfaya stop](../engine/src/halfaya.rs) `0cfe2b5`, wired at `5dc60ba`, passed for all 27 priced crossings in both directions. These scopes may proceed to practice. Unpriced sides and final deployment remain open.

The [Land cycle](../engine/src/land_cycle/tests.rs) `cd8cc67` passed the repeated dice and complete replay recheck with a host-supplied attempt count. Intermediate §10.16 answers remain open. The [barrage policies](../bots/tests/barrage.rs) `2b6dcd9` passed in both §32 and §48 windows through Retreat Before Assault. Disclosed plots survive a bad roll and host reconstruction using an intact ordered private journal. Persistent storage and rollback protection remain open.

The [armor correction](../engine/src/armor.rs) `189a687` awaits recheck. Both shots freeze before each owner privately allocates the required losses between firing and assault. The supported count is the minimum sufficient loss in a homogeneous unit. Voluntary extra losses remain unresolved. Withhold numerical strengths pending resolution of §11.36 versus the §3.62 addendum. Even a disclosed zero column can identify one firing point.

### Land and combat corrections

2026-12-19 · At `aa7c20e` the lead accepted these three corrections for practice bots after an independent reviewer passed 46 focused tests. The acceptance covers only the cases below.

- [Land cycle](../engine/src/land_cycle/tests.rs) `e7b1ab9` preserves §10.16 answers in order at the start of a Movement Segment and on each accepted entry, including repeated visits. Seat privacy and replay passed. Revising a route in progress and reporting after Reaction remain open.
- [Anti-armor combat](../engine/src/armor/tests.rs) `189a687` freezes both shots before losses, preserving simultaneous return fire. Each owner can privately split two losses between firing and assault in all three legal ways, 2+0, 1+1 or 0+2. Numerical strengths stay withheld. Wider return-fire eligibility remains provisional.
- [Foot assault](../engine/src/foot_assault/tests.rs) `89ca0c3` retains the 3 CP barrage charge and shows settled cohesion only to the owner. A §17.25 cancellation has a distinct outcome and stops play pending accounting. Turn handoff remains open.

### Opening, Land and supply decisions

2026-12-19 · The lead accepted the following bounded results. G1 remains open.

- The [opening roster](../engine/tests/roster_map.rs) passed at `ed97deb` for seven selectable provisional counters at six centers, two attached tanks and one deferred arrival. [Board seat replay](../bots/tests/seam.rs) `7a63937` distinguishes neighbors A0433–B0401 and counts aliases A0334/B0301 once. It covers no traversal.
- [City proposals](../bots/tests/deployment.rs) `da92fea` and the [Halfaya detour](../bots/tests/halfaya.rs) `3da6a05` passed 13 tests before the track revision `daeae17`. The [Land repeat policy](../bots/tests/land_cycle.rs) `17b8a3c` uses the owner’s remembered §10.16 reports. It and the seam policy `7a63937` passed 13 policy tests together.
- [Armor loss splits](../bots/tests/armor.rs) `6bec928` and [foot withdrawal and owner observations](../bots/tests/foot_assault.rs) `c53dd88` passed 36 focused tests.
- The [engagement engine](../engine/src/engagement.rs) `1fb6995` passed for [Clear terrain](../engine/fixtures/land-engagement.md), fixed Forward guns firing at guns, one optional repeat and a paid departure at handover. Review covered 1,296 first roll pairs and 11,664 repeat paths.
- [Supply planning](../engine/src/supply_plan.rs) `6b7c04f` and `a38111c` passed against the [reconciled tables](../engine/fixtures/supply-plan.md#after-chart-reconciliation) `f5b0500` for ordinary rolls and authorized Commonwealth allocation between Cairo and Alexandria. Axis cargo remains pending convoy arrival. Scenario setup is excluded.

### Full campaign scheduling and opening supplies

2026-12-19 · The [lead decisions](engine-work.md) through `07bc93e` cover these bounded checks. G1 remains open.

- [Combined §48 scheduling](../engine/fixtures/full-clock.md) `a933db2` passed across 333 Operations Stages with Air included. The host still supplies combat history and handles Malta air combat and suppression before flak. Live initiative and dated weather remain separate. [Construction practice](../bots/tests/works.rs) `5094c1b` passed both C.4 commitment orders, a single debit, interruption and completion into GT2.
- [Barrage practice](../bots/tests/barrage.rs) `777ae2b` passed through Retreat Before Assault, including last-round return fire, atomic shortages, private retries and recovery from a trusted complete journal. The exchange used dedicated ammunition and took eligibility, geometry and CP as given.
- [Opening air stocks](../engine/fixtures/air-stocks.md) passed for matching named sites at `c97204d` and five additional hex-only sites on B and D at `c090922`. [Private allocation and replay](../bots/tests/air_stocks.rs) `554d7b9` covered 8 Axis and 19 Commonwealth destinations, excluding C4119, unresolved sites and off-map facilities. Matruh keeps 4,000 Stores with no further Stores provisionally. Axis strip eligibility and `rule-59-52/merged-access` remain open.
- The [§56.5 comparison](../data/chart-readings/p179/capacity-assessment.json) `7cd183d` supersedes the second-reading request in the [September convoy cases](../engine/fixtures/september-convoys.md). Both readers agreed on all seven rows and the rounding note. This establishes the printed capacity panel only.

The [campaign disputes](../data/ambiguities/campaign-opening.json) separate entry at GT1 V.A versus running I–IV first from the effect of September preplanning on III.A. They also cover Tobruk’s initial rating, port limits, air stocks and GT111 recovery. Keep the existing [register](ambiguities.md) questions on convoy availability (`rule-48-0/convoy-arrivals`), replacements (`rule-48-0/axis-planning`, `rule-48-0/planning-horizon`, `rule-48-0/production-table-date`), the second player and Patrol open.
