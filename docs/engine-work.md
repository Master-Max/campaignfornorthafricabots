# Engine work and parallel dispatch

The target is a replayable [§64 campaign](../source/CampaignNorthAfrica.pdf#page=88) with ten isolated seats. Use this table for the next assignment and the [backlog](backlog.md) for release gates and dated decisions. Each row owns one testable interface. Narrow a large row to its first observable result before dispatch. A partial pass advances only the named slice. Keep the broad row at `build`, give its verified subset a separate ID and add that ID to the broad row’s inputs. Alternatively narrow the original row and add a new `build` row for the remainder. Every consumer needing the remainder must depend on it. For example, `stop` covers one calculation while `stop-record` still needs the owner’s record and usable CP connected to the wider ledgers.

```sh
python3 tools/engine_work.py --ready build
python3 tools/engine_work.py --ready review
python3 tools/engine_work.py --ready bot
python3 tools/engine_work.py --ready join
python3 tools/engine_work.py --why stop
python3 tools/engine_work.py --active
python3 tools/engine_work.py --check
```

**Dispatch evidence.** Every agent, including a blind expected-result designer or independent reviewer, starts with [extracted documents](index.md#choose-evidence-first). Withhold the implementation, tests and answers from the blind designer. Only inspect a raw scan for concrete missing data, a suspected transcription error, an unresolved interpretation, or primary chart, map or asset capture or explicit fidelity verification. Cite the trigger and inspect only the relevant region.

**Next** is the first unfinished stage. A trailing `*` reserves it for an active assignment. The lead claims a row before dispatch, assigns disjoint files and a separate blind case designer, and clears the star on handoff. Run `--ready` for all unclaimed work, including `verify`. Run independent rows together. Serialize writes to shared state, module registration and this table. Keep unknown cases in the [register](ambiguities.md).

1. **build** needs every **Build after** input through bounded review. Use fixed fixtures for other inputs. Check extracted rules, chart cells and corrections. Add the implementation revision in backticks to the scope cell.
2. **verify** runs printed, independently derived and negative cases. Check units, timing, balances, rejections, visibility and replay. Declare the supported subset and exclusions. Link tests or case notes.
3. **review** requires [fresh completeness and validity checks](review-assignments.md#review-a-rust-mechanic), fixes and independent recheck. Only the lead advances a bounded pass to `bot` with a decision link. Reopen affected work after a changed input.
4. **bot** exercises that accepted scope through an ordinary seat view and order. **Act** means a simple deterministic choice, including a legal fallback. **Observe** means a downstream practice bot exercises an automatic effect and checks the permitted result. Use a small host fixture if the full consumer is pending. Keep hidden state, adjudication and dice outside the bot. Record the policy test and its independent check before moving to `join`.
5. **join** needs that bot check and **integrated** inputs from **both** dependency columns. Connect real producers, exercise the consuming transition and review failures, simultaneous decisions, recovery and replay again. Mark **integrated** only with linked interaction tests and lead acceptance. No row closes a [gate](backlog.md#g1--reviewed-rules-and-semantic-game-definition).

Reuse an earlier engine test result only when the implementation, dependencies, fixtures and test inputs match exactly. Always run affected tests and replay the consumers of changed behavior. Record which checks ran and which results were reused.

For scenario and interaction tests, give simple bots a goal and let them choose each action from the current authorized seat view. Vary the initial positions, balances and conditions so a different legal choice or abstention is observable. Replay recorded decisions and host inputs deterministically and compare the resulting state. Keep fixed moves for focused rule examples, regressions and deliberate rejection tests.

For [debugging and replay](backlog.md#land-practice-and-debug-replay), preserve rejected intents alongside accepted orders. Check the seat-visible reason, unchanged balances and revision, and the host draw position on replay. Keep private evidence out of seat diagnostics.

The dependency columns use space-separated IDs or `-`. A gate ID reads its checkbox from the backlog. The checker validates both columns together, including cycles and work advanced past a blocker. It cannot inspect review quality. The last column names the policy test to demonstrate at each handoff.

## First playable orders

| ID | Next | Build after | Join after | Scope and evidence | Basic bot test |
|---|---|---|---|---|---|
| move | integrated | - | - | §8.37 and §49.13 single order [accepted](backlog.md#single-order-movement-review) at `1fe09ad`. [Line policy pass](backlog.md#movement-practice-bot) `1e7df8c` with [tests](../bots/tests/movement.rs). | Act on public route and own balances, stop when closed. |
| breakdown | integrated | - | - | §21 one homogeneous unit [accepted](backlog.md#breakdown-calculation-review) at `ec9d370`. [Bot observation](../bots/tests/stop.rs) at `deb8c01`. [One-stop integration](backlog.md#one-stop-land-rehearsal) `1b670f7`. | Observe mobility after a host roll, including the singleton exception. |
| stop | integrated | move breakdown | - | §21.24 [single-stop pass](backlog.md#single-stop-review) at `646f21c` with [cases](../engine/fixtures/movement-stop.md). Downstream observation at `deb8c01`. [One-stop integration](backlog.md#one-stop-land-rehearsal) `1b670f7`. | Observe accepted movement, losses and no draw on rejection. |
| profiles | integrated | - | - | §4 and §21 [Commonwealth tanks](../engine/fixtures/commonwealth-tanks.md), [Clear first stop](backlog.md#clear-crossings-and-tank-profiles) `79a7b95`. [Policy pass](backlog.md#patch-and-schedule-policies) `51132eb`. [One-stop integration](backlog.md#one-stop-land-rehearsal) `1b670f7`. | Observe the first stop for two printed tank types. |
| patch | integrated | - | - | §8.37 sheet B [44 Clear crossings](backlog.md#clear-crossings-and-tank-profiles) `9c8c7f6`. [Policy pass](backlog.md#patch-and-schedule-policies) `51132eb`. [One-stop integration](backlog.md#one-stop-land-rehearsal) `1b670f7`. | Act on a bend or detour, reject an unsupported edge. |
| land-clock | integrated | - | - | §5 [one Land turn schedule](backlog.md#land-clock-initiative-and-weather) `855250a`. [One-stop integration](backlog.md#one-stop-land-rehearsal) `1b670f7` and [seeded choices](backlog.md#seat-and-schedule-replays) `29ab004`. | Act only in the current side’s window, then pass. |
| initiative | integrated | - | - | §7 [full campaign, Rommel absent](backlog.md#land-clock-initiative-and-weather), `2aebb00`. [Scripted schedule pass](backlog.md#patch-and-schedule-policies) `095a93e`. [One-stop integration](backlog.md#one-stop-land-rehearsal) `1b670f7`. | Act on a won choice, observe the opponent’s choice. |
| weather | integrated | - | - | §29 [44 undisputed weeks](backlog.md#land-clock-initiative-and-weather), stage roll and geography `866182d`. [One-stop integration](backlog.md#one-stop-land-rehearsal) `1b670f7`. | Observe the announced weather before choosing a route. |
| stack | integrated | - | - | §9 [friendly snapshot](backlog.md#stacking-and-seat-orders) `f0c9921`. [Seat policy and replay](backlog.md#seat-and-schedule-replays) `660e0a9` for one Clear destination. | Act on a legal destination at the limit. |
| water | integrated | - | - | §52.11–17 [post-entry draw and private discovery](backlog.md#water-and-truck-transfers) `f6e9f04`, [replay](backlog.md#supply-and-capacity-policies) `9ded68b`. [Convoy join](backlog.md#water-convoy-integration) `0a39b7a` for 1 CP per attempt, with room for 400 at a Bir. | Act at a well, withhold hidden trouble from the other side. |
| loads | integrated | - | - | §53 [same-hex transfer](backlog.md#water-and-truck-transfers) `3ebb041`, [replay](backlog.md#supply-and-capacity-policies) `9ded68b`. [Convoy join](backlog.md#water-convoy-integration) `0a39b7a` with an explicit 2 CP load of a positive draw. No dump-first ruling. | Act on a full load, reject one excess item. |
| contact | integrated | - | - | §10 [ordinary on-map control, break-off and Holding Off](backlog.md#land-costs-and-repeated-stops) `7415ef1`. Exclude post-assault contact without a ZOC. [1 CP entry integration](backlog.md#opening-and-land-practice-reviews) `2cf584f`. | Observe contact without exposing hidden strength. |
| allowance | integrated | - | - | §6 [ordinary stage CP, excess and reorganization](backlog.md#land-costs-and-repeated-stops) `d30865b`, `a858ee1`. No fractional DP ruling. [1 CP entry integration](backlog.md#opening-and-land-practice-reviews) `2cf584f`. | Act at the boundary of remaining CP. |
| occupancy | join | stack | roster allowance patch | §9 [sequential passage and stop](backlog.md#opening-and-land-practice-reviews) `c17d41f`. [Clear patch policy](backlog.md#land-practice-and-debug-replay) `03ecd6d` uses synthetic battalions. No simultaneous exchanges or retreat. | Act on passage, observe changed legal destinations. |
| stop-record | join | stop | records allowance | §21.41–44 [first stop](backlog.md#first-stop-record) `6759168`. [Owner observation](backlog.md#seat-and-schedule-replays) `660e0a9` covers numbered repair facts. Wider logs and usable CP still need a join. | Observe a stranded unit, deny a second order and protect marker contents. |
| transit | join | stop patch profiles | allowance occupancy contact weather stop-record fuel | §8 [repeated stops](backlog.md#land-costs-and-repeated-stops) `28aa216`. [Policy and privacy recheck](backlog.md#land-practice-and-debug-replay) `d84ea05`, `e36d73b`. The policy uses provisional per-segment fuel and host-authorized windows. | Act on a legal multi-hex route, then react to a blocked path. |
| halfaya | join | board | geography setup roster | §8.37 [September opening prices](backlog.md#halfaya-prices-and-land-reaction) `ea07b83` for 27 static motorized crossings. Withhold 29, including C4019–C4020. [Static planning pass](backlog.md#retreat-reaction-and-halfaya-recheck) `1fc05be` with hypothetical budgets only. | Act on a route from a printed origin and replan when an edge lacks a price. |
| routes | bot | transit board halfaya | geography | [Certified Halfaya stop](backlog.md#opening-and-combat-practice-checks) `0cfe2b5`, wired at `5dc60ba`, passed on 27 reviewed crossings. C4019–C4020 stays unpriced. | Act on a priced step or decline when the host cannot certify it. |
| wider-routes | build | routes | geography fuel | §8 terrain and route costs, §49 source combinations, [rounding disputes](ambiguities.md) and breakdown across wider routes. | Act on a detour after terrain or supplies change. |
| response | join | land-clock contact allowance patch | transit occupancy | §8.51–56 [opposing G.1 Reaction](backlog.md#opposed-land-reviews) `165b1c8` for one independent motorized combat unit on Clear terrain. [Reaction policy pass](../bots/tests/opposed.rs) `ecd811b` on a separate clock. Other ledgers stay with the host. | Act or decline during the opposing move. |
| reserve | join | land-clock allowance contact | response | §18 [designation, release and restrictions](backlog.md#land-practice-and-debug-replay) `fe77cae`. [Policy and idle segments](../bots/tests/reserve.rs) `6d2c11a` use explicit readings and trusted proximity inputs. | Act on the first eligible release window. |
| reaction-view | join | response land-clock | transit | Private Land cycle practice on the [accepted Reaction view](backlog.md#retreat-reaction-and-halfaya-recheck) `c8ff6dc`. [Two-seat policy](backlog.md#land-cycle-and-assault-decision-practice) `d2cbcd1` passed through the first reply. Stop before combat or disputed §8.53(c) eligibility on re-approach. | Act from the authorized view, replay both seats and check positions without revealing enemy contents. |
| local | review* | transit land-clock | response reserve initiative routes reaction-view | [Base Land cycle](../engine/src/land_cycle.rs) `21aa1f9`, wired at `ea837c7`, with Reaction `5d8066f`. [Dice and complete replay](backlog.md#opening-and-combat-practice-checks) `cd8cc67` passed. Recheck §10.16 start and ordered entry answers at `e7b1ab9`, including repeated visits and seat privacy. The `c8ff6dc` view and `d2cbcd1` practice passes stand separately. | Act for both sides from separate views and finish the coordinated turn. |

## Authority, map and campaign inputs

| ID | Next | Build after | Join after | Scope and evidence | Basic bot test |
|---|---|---|---|---|---|
| orders | integrated | move | - | [Authenticated single-stop retries](backlog.md#stacking-and-seat-orders) `89413af`. [Seat policy and recovery](backlog.md#seat-and-schedule-replays) `660e0a9`. | Act twice with one request ID, observe one commit. |
| contracts | build | orders | modes | [K01–04](backlog.md#g2--rust-authority-and-replay-contracts) versioned inputs, validation, cancellation, atomic commands and audited draws across windows. | Act on expired and current requests with separate revisions. |
| secrets | join | orders | - | §3.6 and p. 45 [blind barrage commitments](backlog.md#opposed-land-reviews) `996130c`. [Policy pass](../bots/tests/opposed.rs) `ecd811b` through simultaneous attack announcements only. No losses adjudicated. | Observe identical outputs when only undisclosed enemy facts change. |
| recovery | build | orders | secrets stop contracts | K06–07 durable journal including full stop and draw history, checkpoints, protocol bounds and restart. | Observe identical authorized history after reconnect. |
| records | build | secrets | - | §4.5 [paper entries](../game/logs.md), private notes and controlled handoffs. | Act on own log, deny another seat’s private notes. |
| seats | build | secrets | records recovery | §2.3 five jobs per side, ten isolated clients, audience-specific disclosures beyond barrage, budgets and communication. | Act through each seat and check substitutions, disconnects and denied access. |
| board | join* | patch | - | §3 [atlas geometry](backlog.md#campaign-inputs-and-ending) `aa005ff`. Canonical hexes, seam aliases and adjacency only. [Same-hex policy only](backlog.md#opening-and-land-practice-reviews) `10be545`. [Opening map checks](../engine/tests/roster_map.rs) `676717f`, `16035cb` and `3a4fe58` under review. | Observe a sheet crossing and reject duplicate locations. |
| geography | bot | board | - | §3 [static terrain and edge evidence](../engine/fixtures/geography.md) `9fb7785`, wired at `16035cb`. [September 001](backlog.md#opening-and-combat-practice-checks) `658d627` passed. Preserve the unknown high side and withhold both prices. | Act across a verified seam and stop at an unsupported feature. |
| roster | join* | profiles | - | §3 and §4 [ten provisional opening records](backlog.md#campaign-inputs-and-ending) `a4ba504`. Owner projection only. [Same-hex policy only](backlog.md#opening-and-land-practice-reviews) `10be545`. [Opening map checks](../engine/tests/roster_map.rs) `676717f`, `16035cb` and `3a4fe58` under review. | Observe only the controlled side’s provisional candidates. |
| equipment | join | calendar | profiles | §4 [six tank profiles](../engine/src/equipment.rs) `701f1be`, wired at `5efc784`. [Dated profile check](backlog.md#equipment-chart-and-retreat-checks) across all 111 turns. Preserve the M13 BAR dispute. [Turn 31 commitment policy](backlog.md#land-cycle-and-assault-decision-practice) `1b610ca` passed with fixed defense. | Observe a dated rating through a controlled unit without inferring availability. |
| forces | build | roster equipment | - | §3 and §4 complete counter identity, faces, TOE, attachments and nationality beyond the six tank profiles. | Observe which owned units can receive an order. |
| formation | build | roster | records forces | §19 reorganization, transfer and parent strength conservation. | Act on a detachment and rejoin it. |
| setup | bot | roster board calendar | formation secrets geography forces | §59 and §64 [September opening](../engine/fixtures/setup.md) `0e9b25e`, wired at `3a4fe58`. [Matruh assignments and private city proposals](backlog.md#opening-and-combat-practice-checks) `30a3b74`, `7d4c054` passed. Final deployment and wider forces remain open. | Act on one allowed deployment, deny an opponent’s move. |
| calendar | integrated | weather | land-clock | §29.1 and §64 [turns 1–111 and alternative seasons](backlog.md#campaign-inputs-and-ending) `7b16bce`. Turn 111 date extrapolated. [Snapshot policy](backlog.md#supply-and-campaign-practice-reviews) `49c6e34`. [Consecutive weeks](backlog.md#fuel-calendar-and-detailed-logistics-checks) `4495174` for a single A10 objective. Other work scripted, no continuous campaign state. | Observe a shared result or stop before a disputed location roll. |
| seasons | build | calendar | - | Resolve week III of March, June, September and December, including §64 turn 1. Preserve [September items 063–064](../data/external/sep1979-crosswalk.json) and the November discrepancy. | Observe the selected interpretation and replay each boundary. |
| logistics-clock | join | land-clock | initiative weather | §48 [detailed Logistics clock](../engine/src/logistics_clock.rs) without Air `3ce6571`, wired at `a66d1c1`. [Works policy check](backlog.md#fuel-calendar-and-detailed-logistics-checks) with fixed convoy and post-Patrol choices. Replay covers the fixture only. | Observe the correct expenditure window and stage order. |
| modes | build | land-clock logistics-clock | initiative weather | §1 and §2 module selection, §33, broader §48 sequences, planning horizons and simultaneous windows. | Act through each [schedule](../game/sequence.md) without an extra phase. |
| events | build | initiative | modes | §31 Rommel, other [initiative conditions](initiative-sources.md), scenario overrides and restrictions. | Observe the right decision owner when a restriction expires. |

## Transport, supply and recovery

| ID | Next | Build after | Join after | Scope and evidence | Basic bot test |
|---|---|---|---|---|---|
| fuel | integrated | move | loads profiles patch stop | §49 [F1–F4](backlog.md#supply-and-capacity-policies) `9e0f710`. [Ledger policy](backlog.md#supply-and-campaign-practice-reviews) `0270345`. [Finite delivery to first stop](backlog.md#fuel-calendar-and-detailed-logistics-checks) `11a4161` for one A10. Host supplies unload and refill windows. | Act on an eligible source, conserve the supplied bill. |
| ammo | join | - | - | §50 [A1, A2 and A4](backlog.md#supply-and-capacity-policies) `5040320`. One event or capture, without surrender. [Ledger policy pass](backlog.md#supply-and-campaign-practice-reviews) `0270345`. | Act on a shot with the last eligible round. |
| sources | build | water | board | §52 other sources, distribution, pipes, poisoning and shared depletion. | Act at a depleted source without learning hidden stocks. |
| stores | build | water | weather sources | §51 and §52 demand, shortages, losses and cohesion. | Act on scarce stores, observe downstream strength. |
| freight | build | loads allowance | transit fuel wider-routes | §53 mixed loads, relay accounting and convoy movement, §8 rail and unloading. | Act on a delivery without duplicating cargo. |
| dumps | build | loads | freight stores ammo | §54 supply coordination, dumps, routes, capture and depletion. | Act on a transfer and compare both stock balances. |
| ports | join | - | board | §55 one fixed-efficiency interval `d559251`. [Isolated cargo policy](backlog.md#supply-and-capacity-policies) `d581f27`. | Act on a berth and leave excess pending. |
| axis | build | ports | dumps modes | §56 Axis convoy planning, shipping losses, §55 port damage and discharge across intervals. | Act on a shipment before its arrival is known. |
| base | build | ports | dumps | §57 Commonwealth supply base and distribution. | Act on an allocation and verify receipt. |
| arrivals | build | roster | axis base events forces | §20 reinforcement schedules, private replacements and Commonwealth withdrawals. | Act on available replacements without exposing the private roll. |
| workshop | build | breakdown loads | formation dumps stop-record | §21 mixed breakdown, start-hex placement exception, capture and towing, §22 repairs and costs. | Act on a recovery and return only repaired points. |
| works | join | logistics-clock | board dumps | §24 [one new fort or mine project](backlog.md#land-costs-and-repeated-stops) `986f736` on undisputed terrain. [Detailed expenditure check](backlog.md#fuel-calendar-and-detailed-logistics-checks) for `8a598c9` corrected to §48 C.4 at `3ce6571`. | Act on a permitted site with sufficient resources. |
| engineers | build | works | - | §23 engineers, other §24 projects, §25 fortifications and §26 mine effects. | Act on a crossing after clearance. |
| supply-turn | build | dumps modes | arrivals workshop works | One full logistics cycle including sea losses, inland distribution and unmet demand. | Act through one delivery from origin to consumption. |

## Contact, combat and special operations

| ID | Next | Build after | Join after | Scope and evidence | Basic bot test |
|---|---|---|---|---|---|
| patrol | build | contact | secrets transit | §16 reconnaissance, eligibility and permitted reports. | Act on a patrol, observe only the allowed report. |
| fire | join | ammo logistics-clock | secrets | §11 and §12 [simultaneous barrage](../engine/src/fire.rs) `81099e1`, wired at `16035cb`. [Armor correction](backlog.md#barrage-and-morale-rechecks) `e0c25d8` passed. [§48 practice](backlog.md#opening-and-combat-practice-checks) `2b6dcd9` passed with dedicated ammunition and frozen firing strengths. | Act on hidden fire commitments, reveal results at resolution. |
| land-barrage | join | secrets land-clock allowance contact | fire local | §32 [Land-only barrage](../engine/src/land_barrage.rs) `7ef26dc`, wired at `d6424e1`. [Both roles checked](backlog.md#barrage-and-morale-rechecks). [Disclosure recovery](backlog.md#opening-and-combat-practice-checks) `2b6dcd9` passed with an intact private journal. | Act on opposing shots, then retry an invalid roll without permitting a new plot. |
| retreat | join | contact stack | response occupancy | §13 [post-barrage retreat](../engine/src/retreat.rs) `0905871`, wired at `16035cb`. [Foot practice scope](backlog.md#opening-map-and-combat-checks) on a frozen Clear patch. [Policy and replay](../bots/tests/retreat.rs) `bc004f2` passed with the [Holding Off debit](backlog.md#retreat-reaction-and-halfaya-recheck) `4805e85`. Exclude unresolved screens and out-of-ammunition projectors. | Act on a legal escape or stay when barred. |
| armor | review* | profiles ammo equipment | fire forces | §14 [opposed anti-armor](../engine/src/armor.rs) `285143e`, wired at `4a07c7f`. [Arithmetic only](backlog.md#opening-corrections-and-route-review) for one homogeneous tank unit per side on Clear. Recheck [private post-damage allocation](backlog.md#opening-and-combat-practice-checks) at `189a687`, frozen fire, exact loss counts, replay and withholding disputed strengths. | Act with both sides before applying losses. |
| morale | join | - | - | §17.2 and §17.4 [one assault or probe](backlog.md#land-costs-and-repeated-stops) `1851506`. Preserve [missing roll 56](ambiguities.md#chart-questions) at −4. [Policy and malformed draw recheck](backlog.md#barrage-and-morale-rechecks) `2a4b681`, `6e89f48`. | Observe the morale outcome or a missing result. |
| assault-chart | join | - | - | §15.79 [p. 99 lookup](chart-readings.md#page-99) `e5019c0` passed [all 1,296 readings per edition](backlog.md#equipment-chart-and-retreat-checks). Keep printed and September results separate, including gaps and overlaps. [§15.82 choice](backlog.md#land-cycle-and-assault-decision-practice) `1b610ca` passed for standing or full withdrawal only. | Observe loss alternatives, capture and retreat or engagement indicators. |
| foot-assault | review* | assault-chart morale allowance retreat | - | §15 [foot-only settlement](../engine/src/foot_assault.rs) `143236c`, wired at `f616aff`. Recheck `89ca0c3` for the 3 CP barrage charge, §17.25 cancellation stop and settled owner cohesion. Cancellation costs and turn handoff remain open. | Act on the defender’s choice and observe the settled result. |
| assault | build | armor foot-assault | engineers | §15 assault differential, losses and advance, §17 cohesion effects, ammunition surrender case A3 and p. 99 exceptions. | Act on an assault and choose a legal advance. |
| prisoners | build | assault | stores | §28 capture, guards, transfers and escape. | Act on a prisoner escort and conserve counts. |
| raids | build | patrol | events dumps | §27 desert raiders and commandos, targets and return. | Act on a permitted raid without hidden target data. |
| ground | build | local assault | prisoners raids formation land-barrage | Opposed movement and combat with §8 forced movement, §10 post-assault contact without a ZOC, reserves, losses, pursuit and both players’ portions. | Act for opposing forces through a complete Operations Stage. |

## Air, naval and module substitutions

| ID | Next | Build after | Join after | Scope and evidence | Basic bot test |
|---|---|---|---|---|---|
| airfields | join | - | board works | §34 roster, §35 support and §36 one land facility readiness window `12058b5`, `0160126`. [Isolated allocation policy](backlog.md#supply-and-capacity-policies) `d581f27`. | Act on readiness without exceeding capacity. |
| flight | build | airfields | weather | §37 range, return and diversion, §38 maintenance and §43 external bases. | Act on a sortie and recover only eligible planes. |
| plans | build | flight | modes secrets | §39 mission allocation, commitments and recovery timing. | Act on a private plan, prevent double assignment. |
| intercept | build | flight | plans | §40 fighters, §45 air combat and §46 flak. | Act on interception and observe permitted losses. |
| missions | build | plans | intercept ground dumps | §41 bombing and §42 non-combat missions, ground and transport effects. | Act on one strike and one transport mission. |
| fleet | build | ports | fire | §30 Commonwealth fleet, deployment, support and withdrawal. | Act on available support once. |
| malta | build | plans | axis missions fleet | §44 Malta air availability and convoy interdiction. | Act on resource assignment before convoy resolution. |
| simplified | build | modes | ground | §32 abstract supply and air, §47 abstract logistics, §58 abstract air. | Act in each reduced mode without double-charging detailed effects. |
| turn | build | ground modes | supply-turn malta | All modules, planning through recovery, three stages, turn rollover and next initiative. | Act through a week, compare uninterrupted and resumed results. |

## Scenarios, endings and sign-off

| ID | Next | Build after | Join after | Scope and evidence | Basic bot test |
|---|---|---|---|---|---|
| italians | build | setup | events | §60 Italian offensive, deployments, restrictions and objectives. | Act from the first legal starting window. |
| fox | build | setup | events | §61 Desert Fox, delayed start, arrivals and objectives. | Act from the printed mid-turn position. |
| crusader | build | setup | initiative | §62 Operation Crusader variants, timing and scoring. | Act at a special initiative boundary. |
| alamein | build | setup | initiative | §63 El Alamein scenarios and retreat victory tests. | Act on control of a scoring location. |
| victory | join | - | arrivals dumps | §64.7 [host snapshot scoring and endings](backlog.md#campaign-inputs-and-ending) `a0c7c22` with withdrawal validation `2e0b6b8`. [Snapshot policy pass](backlog.md#supply-and-campaign-practice-reviews) `49c6e34`. | Observe the first eligible ending and the final score. |
| scenarios | build | italians fox crusader alamein | simplified turn | §59–63 playable starts through their own endings across applicable modes. | Act to each ending with scenario-specific restrictions. |
| campaign | build | italians fox victory | turn seats calendar seasons | §64.2–6 starts at turn 1 stage 1 or turn 26 stage 3. Apply production changes through turn 111 stage 3 or an earlier victory. | Act through both starts, compare scores and histories after restart. |
| endurance | build | campaign | scenarios | E06–07 long runs, concurrency, privacy probes, fault injection and independent conformance. Classify §65 closing material. | Observe matching serial and concurrent results under repeated recovery. |
| baseline | build | G4 endurance | - | [B01–03](backlog.md#g5--ten-seat-bot-campaign) external protocol and full ten-process scripted campaign. | Act with five seats per side through completion, reconnect and independently replay. |

The headless rehearsal can progress while G1 and G2 audits continue. Gameplay visualization remains at G3. Formal G4 acceptance still requires G1–G3 and whole-game review. Only then run the G5 external baseline, followed by B04 competitive comparisons and explicit G5 sign-off. No practice policy earns competitive acceptance.
