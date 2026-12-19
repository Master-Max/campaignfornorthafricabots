# Architecture plan for an authoritative Rust campaign engine

**Status — incremental Rust implementation.** Headless mechanics and tests proceed alongside independent source review while G1 remains open. Start with [one Movement Segment](engine.md#first-movement-segment), actual §8.37 terrain costs, §49.13 on-board fuel, atomic orders and deterministic replay. The [Rust guide](README.md) describes current support. The larger workspace, services and competition model below are design targets. The [work queue](../docs/backlog.md) governs release decisions.

The design gives each campaign one authoritative writer. Ten isolated participants can plan concurrently from different views of the same decision window. The referee records decisions and outcomes in order. A reader can reconstruct what a particular player knew at a particular time without consulting the bots or rerolling dice.

## 1. Admission and source of truth

For each mechanic, identify the primary pages, applicable amendments, chart cells and supported scope. Implement the rule directly in Rust and add source-derived tests. Run the tests and declare supported behavior, assumptions and omissions. Fresh independent agents then [critique test completeness and validity](../docs/review-assignments.md#review-a-rust-mechanic). Fix and recheck findings before acceptance. Use the ambiguity register (`docs/ambiguities.md`) for choices that change behavior. Preserve competing readings and isolate unresolved cases without blocking unrelated implementation.

New structured extraction targets charts and tables. Preserve prior annotations and their review history. No detailed prose JSON, fixed annotation count or whole-game data bundle is needed to begin a mechanic. These gates describe acceptance of the larger system.

| Gate | Evidence to advance |
|---|---|
| G0 · Archive integrity | Inventory every supplied page, insert, numbered case, addendum, chart, counter face, map sheet and form. Record source digest, edition and page numbering. Keep immutable scans and a reproducible extraction history. |
| G1 · Verified semantics | Independently reconcile the supported rules and game data for whole-game sign-off. Rust implementation and tests can proceed before this review finishes. |
| G2 · Isolated deterministic kernel and replay contracts | Prove authority boundaries, durable decision handling, projection privacy, resource constraints, crash recovery and replay against fixed test inputs. No gameplay viewer yet. |
| G3 · Scripted visual slice | Run a reviewed opening through the real referee, then show only its committed, audience-filtered events. Require reproducible stepping and seeking. |
| G4 · Complete conformance | Trace every required case and data row to reviewed outcomes, including interaction and exception tests. Run the [full §64 campaign](../docs/backlog.md#campaign-scope) from GT1 Stage 1 through GT111 Stage 3. Exercise both earlier victories and rehearse recovery. |
| G5 · Bot competition | Admit isolated competitors after independent security, fairness, privacy, load and operational review. |

**G1 acceptance packet.** Trace supported behavior to printed cases, page numbers, chart positions, applicable amendments and independent checks. Tests can document the rule’s meaning, rounding, scope, exceptions and visibility. Preserve printed and corrected numbers. Reconcile table readings, including signs, superscripts, fractions, ranges, blank cells and footnotes. Document the decision and regression example for each resolved conflict. Coverage counts alone cannot establish correctness.

Require verified movement and combat tables, time tracks, terrain and **directed** hexsides, transport connections and completion states, ports and off-map locations, order of arrival, TOE composition, counter identity and reverse pairings, aircraft and pilot data, supply conversions, logs, all legal campaign setup choices, reinforcements, exceptions, termination and victory. Resolve aliases across all catalogs. Check totals, cardinalities, referential integrity, date ranges, reciprocal edges and deliberate one-way restrictions. For instance, [§8.33, PDF 14](../source/CampaignNorthAfrica.pdf#page=14) needs a connected route and [§8.42, PDF 15](../source/CampaignNorthAfrica.pdf#page=15) distinguishes uphill and downhill. A color classification cannot answer either question.

Keep transcription errors separate from interpretation conflicts, including the [sheet overlap discrepancy](../game/map.md). A disputed case limits the behavior that can be accepted. Preserve evidence, competing readings and test consequences until resolved. For a complete release, reconcile outstanding gameplay issues and pin the sources, data, decisions, expected examples and approvals by revision. Changes reopen affected checks. Preserve prior match versions for audit.

## 2. Rule decisions that shape the design

The citations below use **PDF page numbers**. They identify specific design constraints checked against the supplied scans. They do not certify the remainder of the transcription.

* [§2.3, p4](../source/CampaignNorthAfrica.pdf#page=4) describes four to five players per side and five customary jobs. [§4.51, p10](../source/CampaignNorthAfrica.pdf#page=10) treats log groupings as a presentation aid. Use the ten-seat arrangement as a configurable competition profile. Keep role permissions separate from printed rules.
* Use [§48, pp66–67](../source/CampaignNorthAfrica.pdf#page=66) for Land, Air and detailed Logistics together, including every Air Game Only step. The sequence includes initiative, strategic air planning, naval convoys, stores, three operations stages and strategic air recovery. The initiative holder chooses the first player for each operations stage. Keep side, phasing player and seat distinct. Use [§5, pp11–12](../source/CampaignNorthAfrica.pdf#page=11) and [§33, pp50–51](../source/CampaignNorthAfrica.pdf#page=50) as comparison evidence for [unresolved §48 questions](../docs/logistics-sequence-review.md), including the missing Player B repeat after Patrol.
* [§48 V.C and V.H, p66](../source/CampaignNorthAfrica.pdf#page=66) allow choice of organization order, repeat a four-segment movement/combat cycle under the continual-movement restrictions, require secret barrage and force assignments, resolve anti-armor fire simultaneously and let the phasing player order close assaults. Model each decision explicitly. Never infer priority from request arrival. Reconcile the printed non-phasing player label with the reaction rules before G1.
* [§3.61–3.62 addendum, p45](../source/CampaignNorthAfrica.pdf#page=45) permits examining map stacks while protecting underlying contents. [§16.51–16.55, p27](../source/CampaignNorthAfrica.pdf#page=27) and the [§16.51 clarification, p45](../source/CampaignNorthAfrica.pdf#page=45) constrain patrol disclosures and exclude the component strength-point types. [§20, p31](../source/CampaignNorthAfrica.pdf#page=31) allows replacement rolls to be private even within a team.
* [§49.13, p67](../source/CampaignNorthAfrica.pdf#page=67) gives a test oracle. One tank strength point at rate four spending twelve movement capability points consumes twelve fuel points. Non-movement combat expenditure is excluded. Test the five-CP boundary. Document the supported accumulation interval and keep any unresolved treatment of successive orders explicit.
* [§52.6, p69](../source/CampaignNorthAfrica.pdf#page=69) ties the extra Italian battalion water point to stores distribution, voluntary expenditure limits and a cohesion threshold. Preserve the pre-disorganization value for restoration. [§53.11–53.14, p69](../source/CampaignNorthAfrica.pdf#page=69) distinguishes attached trucks from counters and recommends a three-tier supply system. Do not enforce the recommendation as a mandatory route.

## 3. Proposed Rust workspace and trust boundaries

| Crate or executable | Owns | Boundary |
|---|---|---|
| `cna_catalog` | Reviewed immutable definitions, chart cells, rule references, campaign setup and admission manifest | Resolves typed IDs once. Rejects unknown semantics, duplicate keys and unapproved bundles. |
| `cna_protocol` | Versioned public requests, notices, projected types and error codes | Only crate shared with a bot SDK. No internal entity IDs, truth records or database types. |
| `cna_state` | Campaign clock, sides, physical pieces, formations, people, aircraft, stores, ledgers, commitments and knowledge records | Private to trusted components. Only the event applier changes canonical state. |
| `cna_rules` | Schedule, eligibility, land, air, logistics, intelligence and campaign victory conditions | Pure checks and proposed effects over immutable inputs. No files, sockets, clocks or ambient randomness. |
| `cna_referee` | One match owner, command admission, decision windows, draw requests, conflict handling and atomic commits | Sole authority to advance the game. Workers return values. |
| `cna_projection` | Per-audience views, contact handles, visible event streams, authorized log cells and query answers | Allowlisted outputs. Never serialize the full state into a client. |
| `cna_store` | Durable inbox, event batches, snapshots, notebooks, outbox, migrations and replay validation | Only the referee can write authoritative records. Readers receive restricted interfaces. |
| `cna_runner` | Isolated bot execution, transport, quotas, supervision and audited administrative controls | Brokers messages. Cannot decide legality or directly edit a match. |
| `cna_replay` and later vector client | Checkpoint verification, seek indexes, audience-specific display and source references | Read-only. Any interactive human order uses the same public protocol as a bot. |

Keep physical counter, formation, formation membership, strength point pool and map presence separate. A parent counter can represent multiple subordinate records. Moving a parent must not duplicate attached assets. Give goods explicit ownership and location, including in transit, off map, captured, consumed and lost. Account for every transfer with paired ledger entries or a rule-authorized source or sink. Use typed integer quantities or exact rational arithmetic with checked bounds and case-specific rounding. Use stable ordering for sets and maps wherever iteration can affect outcomes. Display coordinates and animation time never enter adjudication.

## 4. Seats, isolation and durable memory

Use one fresh sandbox per authenticated seat and match. The proposed default assigns the same five roles on the Axis and Commonwealth sides.

| Role | Typical decisions | Working records |
|---|---|---|
| Commander-in-Chief | Strategy, intelligence distribution, permitted dispute resolution | Contact history, orders, priorities and reports |
| Logistics Commander | Convoys, port intake, dumps, long-haul transport | Naval convoy, supply dump and truck logs |
| Rear Area Commander | Forward supply, construction, reserves, prisoners and reinforcement routing | Projects, truck assignments, guards and transfer receipts |
| Air Commander | Aircraft, pilots, bases, missions and readiness | Air facility, mission, damage and maintenance logs |
| Front-Line Commander | Movement, defense, attacks and force commitments | Field command, TOE, expenditure and cohesion records |

Allocate shared responsibilities such as second-line trucks by explicit grants keyed to asset, operation and window. A handoff revokes the old grant atomically. A commander can settle an authorized dispute without gaining access to every private roll. A team message discloses only what the sender is allowed to transmit. Document whether free-form communication, structured messages or both are permitted before competition.

Use a process sandbox with a read-only image, private scratch space, no host files, network, inherited secrets, shared memory, database handles or direct opponent channel. Constrain CPU, memory, output, process count and wall time. A broker issues a seat-scoped capability over an isolated pipe. Destroy scratch state on termination. Use stronger VM isolation for hostile third-party native binaries. A restricted WebAssembly runtime with explicitly granted imports and deterministic instruction metering is a lower-overhead alternative for compatible bots. Neither Rust ownership nor separate threads provide a security boundary for untrusted code.

A seat's only persistent strategic memory is its authorized log sheets, notes and delivered communications. Keep three kinds of cells separate.

1. **Referee facts** reflect permitted records such as own stocks, commitments and signed receipts. They are derived from committed events and read-only.
2. **Observations** retain what was reported, by whom, when and under which disclosure rule. An old report can become stale. Later knowledge cannot revise the earlier report.
3. **Player entries** hold plans, estimates, annotations and messages with owner, audience, revision, logical timestamp and size limits. They may be mistaken. A note cannot change a game quantity.

Bind each sheet instance to a verified template version and entity or mission. Patch a field using its expected revision and permitted value type. Keep the old revision, reject write conflicts, render untrusted text as plain text and prohibit executable formulas. Rehydrate a restarted seat from its projection, authorized notebook revisions and pending requests. Never restore another bot's process image. Retention, handoff and disclosure survive save, replay and role changes.

## 5. Command and query contract

Version every envelope. Bind match and seat to the authenticated channel. A request carries a client request ID, protocol version, opaque window token and expected **audience revision**. Avoid exposing global sequence gaps. A repeated ID with identical bytes returns its original receipt. Reuse with different content fails. Separate the following surfaces.

| Surface | Examples | Returned information |
|---|---|---|
| Query | `ReadView`, `ListOwnAssets`, `InspectStack`, `ReadLog`, `ReadSince` | Bounded page of authorized data at a stable audience revision. No draws, mutations or automatic reconnaissance. |
| Order | `ChooseInitiative`, `AssignConvoy`, `MoveFormation`, `CommitBarrage`, `DeclareAssaultOrder`, `Pass` | Private receipt for a pending intent, followed by permitted consequences when resolved. |
| Coordination | `PatchNote`, `SendReport`, `RequestHandoff`, `AcceptHandoff` | Revision or delivery receipt scoped to the participants. |
| Administration | Pause, verify, resume, quarantine, export audit | Separate operator identity, explicit reason and durable audit trail. Never available to a bot. |

Commands express intent with typed handles, route, allocation and legal choices. Clients cannot submit costs, dice, losses, visibility masks, arbitrary patches or post-move state. Validate framing, depth, finite lengths, numeric bounds, schema, identity, freshness, permissions, phase, duplicate references, reserves, path connectivity, capacities and applicable exceptions. Recheck combined resource use at the commit boundary. Reject malformed requests without consuming game resources or draws.

Evaluate public preconditions from the seat's view. Hidden opposition can affect an accepted action only through a permitted rule outcome. Do not answer speculative path, target or legality queries against hidden truth. Return indistinguishable failures for unknown and unauthorized handles. Bound retries, page sizes and query budgets. Avoid leaking hidden work through processing progress, IDs, packet counts, rejection detail, diagnostics or variable response schedules. Batch releases at public decision boundaries and test remaining timing exposure under load.

## 6. Deterministic resolution and concurrency

Represent the clock as campaign ID, turn, operations stage, phase, segment, step, repetition and pending decision stack. Persist the active side, eligibility set, legal continuations and return point for reactions. Any player-selected order is itself an input. Check [§§64.71–72](../data/rulebook/rulebook.md#rule-64-71) for early victory. If neither applies, score under §§64.73–76 at the end of GT111 Stage 3. A schedule that cannot advance pauses with an audit record.

1. Open a decision window from an immutable state revision. Issue only the permitted view and requests to each eligible seat.
2. Durably stage private intents before acknowledging them. Freeze submissions at the rule-defined boundary. Never expose who has submitted or permit read-after-opponent revisions. Log timeout or disconnection as an external input. Apply only an approved default, otherwise pause for adjudication.
3. Resolve competing claims by the reviewed rule, an explicit player choice or a previously agreed team allocation. Return unresolved friendly claims for an authorized choice without revealing enemy claims. Never use arrival order, seat number or worker completion to settle a substantive tie.
4. For simultaneous fire, calculate each side's contributions from the same frozen position. Combine and validate the effects before applying casualties. For ordered assaults, finish one outcome before evaluating the next. A stable sort may serialize commuting effects only.
5. Commit one complete event batch, update state and publish the permitted outbox after durability. A failed validation or write leaves no partial movement, resource debit, reveal or draw.

Run independent campaigns, seat planners, read-only projections, catalog checks, visibility calculations and independent candidate calculations in parallel. Use bounded worker pools, immutable snapshots and private return buffers. Partition by stable keys and merge in canonical order. A changed input revision invalidates stale proposals. Never parallelize a dependency such as a later assault affected by an earlier loss. Compare one-thread and many-thread traces under randomized scheduling. Optimize only after conformance and reproducibility hold.

**Chance.** The referee alone owns private match entropy, a pinned deterministic generator and a reviewed mapping to each die or table distribution. Allocate draw identities by rule, logical decision and stable occurrence. Workers request draws by identity. Allocate them in prescribed order after commitments. Persist raw outcomes, adjusted results, modifiers, chart references and audience restrictions in the protected ledger. Keep future draws and generator state out of clients, logs and normal telemetry. Retry and recovery reuse recorded outcomes. Replaying a decision never calls a bot. A post-match independent audit can verify draw consumption under the agreed disclosure policy.

## 7. Persistence, recovery and replay

Start with one local transactional store per campaign and one referee writer. Persist immutable catalog references, campaign setup choices, ruleset and engine versions, protocol and event schemas, generator version, competition policy, sandbox image references, seat assignments and notebook schema. Pin the build and data for the match lifetime. A future hosted deployment can route matches to separate workers with exclusive writer leases and fencing. A distributed consensus layer adds complexity without helping a single local referee.

A protected event envelope contains match, commit sequence, ordinal, logical clock, cause, affected entities, rule and chart references, typed payload, audience decision and pre/post state digests. Example facts include `WindowOpened`, `IntentSealed`, `SupplyTransferred`, `FuelConsumed`, `FormationMoved`, `PatrolReportIssued`, `LossApplied` and `WindowClosed`. Keep raw orders and confidential facts in the restricted journal. Generate a separate audience stream with its own contiguous numbering and redacted payloads. Re-evaluate visibility at the event's historical revision.

Store pending inputs, idempotency receipts, final batch, cursor, draw consumption, changed memory revisions and outbox in transactions appropriate to each acknowledgment. Snapshot at safe boundaries and periodically within long phases. Include outstanding commitments, reaction continuations, visibility history, pending deliveries and random state. Acknowledge only durable records. Recover from the latest verified snapshot, replay the tail, verify every digest and resume the same window. Deduplicate deliveries by audience event ID. On corruption isolate the match, preserve the journal and restore a checked backup. Never silently skip a failing event.

Support both fact replay and a stronger audit that re-adjudicates captured commands with recorded external decisions and draws. Test them against each other. Reject incompatible versions. A migration writes a new lineage with explicit mappings and reconciliation results while retaining the old reader and original bytes. A replay cursor is read-only. Any authorized experimental branch gets a distinct match ID and cannot write back to competition state.

## 8. First visual milestone after G1 and G2

Use the [Italian opening of the full campaign, §§64.2–4, PDF 88](../source/CampaignNorthAfrica.pdf#page=88) at GT1 Stage 1. Follow §60 only for the imported setup and initiative. Verify every setup dependency, including [§§60.31–60.43, PDF 78](../source/CampaignNorthAfrica.pdf#page=78) and the applicability of §60.37’s September convoy restrictions, before selecting the script. Review the exact accepted orders and expected intermediate quantities independently. Drive setup and all required earlier decisions through the public boundary. Advance to a small legal movement, its expenditure and applicable response. Do not skip required steps, invent deployments or edit a snapshot to force a demonstration.

The future vector client consumes only a permitted event stream plus a reviewed static map and counter catalog. Use stable visible IDs, world coordinates and separate layers for terrain, directed features, formations, stacks, selections and authorized annotations. Support pan, cursor-centered zoom, readable detail levels, step forward/back by atomic batch, phase and turn navigation, playback speed and direct seek. Show why a quantity changed with permitted rule and chart links. Draw intermediate motion solely for presentation. Preserve an atomic simultaneous outcome as one step.

For reverse and long jumps, restore the nearest prior audience checkpoint and fold forward to the target. Compare its resulting view with sequential playback at every checkpoint. A historical view must neither disclose a later discovery nor send an order. Keep omniscient audit playback separately authorized and unavailable to active competitors. G3 passes only when the scripted execution, independent expected ledger, redacted timeline, save/reload and forward/back checks agree.

## 9. Verification, release and open decisions

| Test family | Required evidence |
|---|---|
| Source conformance | Bidirectional case-to-test matrix with reviewed arithmetic, boundaries, exceptions, omissions, chart intersections and campaign-specific overrides. Test §49.13 fuel, §52.6 cohesion restoration, §53 truck detachment and §16.51 disclosure explicitly. |
| Conservation and legality | Generated legal sequences preserve unique ownership, attachment acyclicity, capacities, supply balance, losses and cumulative costs. Invalid or duplicated commands cannot spend twice, advance time or reroll. |
| Information boundaries | Paired worlds differing only in hidden facts produce identical permitted transcripts until a legal disclosure. Include teammate-private rolls, historical replay, contact correlation, log search, pagination, stale handles and timing observations. |
| Determinism and reliability | Identical canonical event and state digests across worker counts, scheduling, supported machines and restarts. Inject crashes before and after every acknowledgment and commit, plus disk-full, missing snapshot, interrupted import and duplicate delivery. |
| Isolation and endurance | Verify no unauthorized files, network access or sibling memory. Exercise malformed inputs, stalls, memory pressure, bot restart, operator pause, long campaigns, backup restore and pinned-version rollback. |

**Implementation order.** Begin with the headless movement tests. Extend the typed catalog, state invariants, order validation, event application and replay as mechanics require them. Add the protocol and isolation harness, durable inbox, historical projections and notebooks, chance service and schedule. Complete G1 and G2 before the G3 script and vector timeline. Expand rule coverage by dependency through organization, transport, movement, combat, intelligence, air, naval, logistics, reinforcements and victory. Finish the full interaction matrix at G4. At G5 install versioned bot images, rehearse a supervised match, then admit competition. Track projection latency, memory, storage growth and replay speed only after correctness. Profile before adding caches or concurrency.

**Operations.** Validate manifest and backups before startup. Allocate a match owner, instantiate clean sandboxes and issue scoped sessions. Monitor only authorized health metrics. Pause on integrity failure, preserve evidence and rehearse recovery before resuming. Drain at a safe checkpoint for upgrades. Keep the prior pinned build available. On completion record victory evidence, seal the journal, export separately authorized replays, revoke credentials and destroy sandboxes.

**Decisions still needed.** Agree the exact edition and treatment of optional rules within the full campaign, adjudication authority, role delegation and communication limits, private-roll defaults, permitted bot runtimes and external model access, deterministic planning budgets and timeout policy, post-match disclosure and retention, and acceptable performance targets. Record each choice separately from printed rules. Any unresolved decision affecting rule meaning, data correctness or visibility blocks the corresponding gate.

## 10. Independent headless release contract

[Headless entry point](engine.md) · [Source-review inventory](../data/semantic/hexes.jsonl)

Plan separate repositories or independently releasable workspaces for the
Rust referee and the presentation client. Publish immutable schema packages
for approved semantic catalogs and audience events. The referee's build,
lockfile, test fixtures and CI target depend only on those contracts and
headless libraries. The client builds against the public protocol and an
independently versioned display catalog. It requires no private referee
crate. The one-way data dependency runs from authorized referee output to
the client. A human command, if supported, returns through the same
untrusted request port available to bots. The referee never calls a renderer.

The semantic map version owns stable location IDs, alias equivalence,
topology, rule-defined distances, terrain, directed features, capacities and
off-map relationships. A display geometry version independently maps IDs to
vertices, pixel centers, scan transforms, artwork and colors. Keep graphical
coordinates out of adjudication and match identity. If a rule requires an
abstract metric or coordinate, approve it explicitly as semantic data with
its own units and cases. Never calculate rule distance from image pixels.
A client missing an address must report a display mismatch without affecting
the match. The current graphics-free JSONL files are unapproved review inputs.

**Headless release test.** Start CI in a checkout containing
only the referee, reviewed semantic snapshot, protocol and command fixtures.
Deny access to artwork, display catalogs, extraction tooling, fonts, browser,
GPU, network and display server. Build and run the same approved transcript
as an installation with the optional client. Compare state digests, rulings,
audience payloads and recorded draws at every commit. Repeat after replacing
all artwork and display geometry, and with no client subscribed. No rebuild
of the semantic snapshot or change in authoritative output is permitted.
