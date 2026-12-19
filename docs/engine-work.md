# Engine work and parallel dispatch

The target is a replayable [§64 campaign](../source/CampaignNorthAfrica.pdf#page=88) with ten isolated seats. Use this table for the next assignment and the [backlog](backlog.md) for release gates and dated decisions. Each row owns one testable interface. Narrow a large row to its first observable result before dispatch. A partial pass advances only the named slice. Keep the broad row at `build`, give its verified subset a separate ID and add that ID to the broad row’s inputs. Alternatively narrow the original row and add a new `build` row for the remainder. Every consumer needing the remainder must depend on it. For example, `stop` covers one calculation while `stop-record` still owns marker placement and usable CP.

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

For scenario and interaction tests, give simple bots a goal and let them choose each action from the current authorized seat view. Vary the initial positions, balances and conditions so a different legal choice or abstention is observable. Replay recorded decisions and host inputs deterministically and compare the resulting state. Keep fixed moves for focused rule examples, regressions and deliberate rejection tests.

The dependency columns use space-separated IDs or `-`. A gate ID reads its checkbox from the backlog. The checker validates both columns together, including cycles and work advanced past a blocker. It cannot inspect review quality. The last column names the policy test to demonstrate at each handoff.

## First playable orders

| ID | Next | Build after | Join after | Scope and evidence | Basic bot test |
|---|---|---|---|---|---|
| move | integrated | - | - | §8.37 and §49.13 single order [accepted](backlog.md#single-order-movement-review) at `1fe09ad`. [Line policy pass](backlog.md#movement-practice-bot) `1e7df8c` with [tests](../bots/tests/movement.rs). | Act on public route and own balances, stop when closed. |
| breakdown | integrated | - | - | §21 one homogeneous unit [accepted](backlog.md#breakdown-calculation-review) at `ec9d370`. [Bot observation](../bots/tests/stop.rs) at `deb8c01`. [One-stop integration](backlog.md#one-stop-land-rehearsal) `1b670f7`. | Observe mobility after a host roll, including the singleton exception. |
| stop | integrated | move breakdown | - | §21.24 [single-stop pass](backlog.md#single-stop-review) at `646f21c` with [cases](../engine/fixtures/movement-stop.md). Downstream observation at `deb8c01`. [One-stop integration](backlog.md#one-stop-land-rehearsal) `1b670f7`. | Observe accepted movement, losses and no draw on rejection. |
| profiles | integrated | - | - | §4 and §21 [Commonwealth tanks](../engine/fixtures/commonwealth-tanks.md), [Clear first stop](backlog.md#clear-crossings-and-tank-profiles) `79a7b95`. [Policy pass](backlog.md#patch-and-schedule-policies) `51132eb`. [One-stop integration](backlog.md#one-stop-land-rehearsal) `1b670f7`. | Observe the first stop for two printed tank types. |
| patch | integrated | - | - | §8.37 sheet B [44 Clear crossings](backlog.md#clear-crossings-and-tank-profiles) `9c8c7f6`. [Policy pass](backlog.md#patch-and-schedule-policies) `51132eb`. [One-stop integration](backlog.md#one-stop-land-rehearsal) `1b670f7`. | Act on a bend or detour, reject an unsupported edge. |
| land-clock | integrated | - | - | §5 [one Land turn schedule](backlog.md#land-clock-initiative-and-weather) and decision windows `855250a`. [Scripted schedule pass](backlog.md#patch-and-schedule-policies) `095a93e`. [One-stop integration](backlog.md#one-stop-land-rehearsal) `1b670f7`. | Act only in the current side’s window, then pass. |
| initiative | integrated | - | - | §7 [full campaign, Rommel absent](backlog.md#land-clock-initiative-and-weather), `2aebb00`. [Scripted schedule pass](backlog.md#patch-and-schedule-policies) `095a93e`. [One-stop integration](backlog.md#one-stop-land-rehearsal) `1b670f7`. | Act on a won choice, observe the opponent’s choice. |
| weather | integrated | - | - | §29 [44 undisputed weeks](backlog.md#land-clock-initiative-and-weather), stage roll and geography `866182d`. [One-stop integration](backlog.md#one-stop-land-rehearsal) `1b670f7`. | Observe the announced weather before choosing a route. |
| stack | bot* | - | - | §9 [friendly occupancy](../engine/src/stacking.rs) `8f7ae34`. [Brigade and battle-group shell correction accepted](backlog.md#stacking-and-seat-orders) at `f0c9921`. | Act on a legal destination at the limit. |
| water | bot* | - | - | §52.11–17 [one post-entry draw](../engine/src/water.rs) and private well discovery `f6e9f04`. [Isolated pass](backlog.md#water-and-truck-transfers). [Supply policy](../bots/tests/supply.rs) `99e8c3d` in review. | Act at a well, withhold hidden trouble from the other side. |
| loads | bot* | - | - | §53 single-commodity same-hex [truck transfer](../engine/src/trucks.rs) `3ebb041`. [Isolated pass](backlog.md#water-and-truck-transfers). [Supply policy](../bots/tests/supply.rs) `99e8c3d` in review. | Act on a full load, reject one excess item. |
| contact | verify* | - | - | §10 on-map control, break-off and Holding Off `7415ef1`. | Observe contact without exposing hidden strength. |
| allowance | verify* | - | - | §6 Land stage CP, excess and reorganization `d30865b`. Fractional excess correction `a858ee1`. | Act at the boundary of remaining CP. |
| occupancy | build | stack | roster | §9 moving stacks, detached units, exceptions and simultaneous occupancy. | Act on passage, observe changed legal destinations. |
| stop-record | bot* | stop | records allowance | §21.41–44 [first stop only](backlog.md#first-stop-record) `6759168`. Numbered marker, owner repair entry and usable CP. Seat policy `seat_move` in progress. | Observe a stranded unit, deny a second order and protect marker contents. |
| transit | build* | stop patch profiles | allowance occupancy contact weather stop-record fuel | §8 route, terrain, §49 source combinations, [rounding disputes](ambiguities.md) and breakdown across stops. First assignment covers repeated stops with independent outcomes. | Act on a legal multi-hex route, then react to a blocked path. |
| response | build | land-clock contact | transit | §8 Reaction, forced movement, repeated windows and §10 control exceptions. | Act or decline during the opposing move. |
| reserve | build | land-clock | response | §18 reserve status, release and restrictions. | Act on the first eligible release window. |
| local | build | transit land-clock | response reserve initiative | One opposed Land cycle with legal choices, BP carry and stage reset. | Act for both sides from separate views and finish the cycle. |

## Authority, map and campaign inputs

| ID | Next | Build after | Join after | Scope and evidence | Basic bot test |
|---|---|---|---|---|---|
| orders | bot* | move | - | [Single-stop requests](../engine/src/orders.rs), authenticated seats and recovery retries `cc08067`. [Retry and owner repair access accepted](backlog.md#stacking-and-seat-orders) at `89413af`. Seat policy `seat_move` in progress. | Act twice with one request ID, observe one commit. |
| contracts | build | orders | modes | [K01–04](backlog.md#g2--rust-authority-and-replay-contracts) versioned inputs, validation, cancellation, atomic commands and audited draws across windows. | Act on expired and current requests with separate revisions. |
| secrets | build | orders | - | §3.6 and p. 45, simultaneous commitments and audience-specific views. | Observe identical outputs when only undisclosed enemy facts change. |
| recovery | build | orders | secrets stop contracts | K06–07 durable journal including full stop and draw history, checkpoints, protocol bounds and restart. | Observe identical authorized history after reconnect. |
| records | build | secrets | - | §4.5 [paper entries](../game/logs.md), private notes and controlled handoffs. | Act on own log, deny another seat’s private notes. |
| seats | build | secrets | records recovery | §2.3 five jobs per side, ten isolated clients, budgets and communication. | Act through each seat and check substitutions, disconnects and denied access. |
| board | build* | patch | - | §3 [atlas](../game/map.md), all five sheets, seams, sea, off-map and Malta. | Act across a sheet join without duplicate location or cost. |
| roster | build* | profiles | - | §3 and §4 counter identity, TOE, attachments, nationality, equipment and dates. | Observe which owned units can receive an order. |
| formation | build | roster | records | §19 reorganization, transfer and parent strength conservation. | Act on a detachment and rejoin it. |
| setup | build | roster board | formation secrets | §59 scenario loader, deployment restrictions, forces, stock, works and hidden initial views. | Act on one allowed deployment, deny an opponent’s move. |
| calendar | build* | weather | land-clock | §29.1 resolve week III of March, June, September and December, including §64 turn 1. Compare [September items 063–064](../data/external/sep1979-crosswalk.json). | Observe each boundary or an explicit unresolved stop before drawing. |
| modes | build | land-clock | initiative weather | §1 and §2 module selection, §33 and §48 phase clocks, planning horizons and simultaneous windows. | Act through each [schedule](../game/sequence.md) without an extra phase. |
| events | build | initiative | modes | §31 Rommel, other [initiative conditions](initiative-sources.md), scenario overrides and restrictions. | Observe the right decision owner when a restriction expires. |

## Transport, supply and recovery

| ID | Next | Build after | Join after | Scope and evidence | Basic bot test |
|---|---|---|---|---|---|
| fuel | verify* | move | loads | §49 single-source refueling, payment and evaporation `9e0f710`. | Act on an eligible source, conserve fuel across segments. |
| ammo | verify* | - | - | §50 [single-event ammunition ledger](../engine/src/ammo.rs), authorized holdings by TOE `5040320`. | Act on a shot with the last eligible round. |
| sources | build | water | board | §52 other sources, distribution, pipes, poisoning and shared depletion. | Act at a depleted source without learning hidden stocks. |
| stores | build | water | weather sources | §51 and §52 demand, shortages, losses and cohesion. | Act on scarce stores, observe downstream strength. |
| freight | build | loads allowance | transit fuel | §53 mixed loads, relay accounting and convoy movement, §8 rail and unloading. | Act on a delivery without duplicating cargo. |
| dumps | build | loads | freight stores ammo | §54 supply coordination, dumps, routes, capture and depletion. | Act on a transfer and compare both stock balances. |
| ports | verify* | - | board | §55 port handling for one chart interval `d559251`. | Act on a berth and leave excess pending. |
| axis | build | ports | dumps modes | §56 Axis convoy planning, shipping losses, §55 port damage and discharge across intervals. | Act on a shipment before its arrival is known. |
| base | build | ports | dumps | §57 Commonwealth supply base and distribution. | Act on an allocation and verify receipt. |
| arrivals | build | roster | axis base events | §20 reinforcement schedules, private replacements and Commonwealth withdrawals. | Act on available replacements without exposing the private roll. |
| workshop | build | breakdown loads | formation dumps stop-record | §21 mixed breakdown, start-hex placement exception, capture and towing, §22 repairs and costs. | Act on a recovery and return only repaired points. |
| works | verify* | - | board dumps | §24 fortification and minefield construction orders `986f736`. | Act on a permitted site with sufficient resources. |
| engineers | build | works | - | §23 engineers, other §24 projects, §25 fortifications and §26 mine effects. | Act on a crossing after clearance. |
| supply-turn | build | dumps modes | arrivals workshop works | One full logistics cycle including sea losses, inland distribution and unmet demand. | Act through one delivery from origin to consumption. |

## Contact, combat and special operations

| ID | Next | Build after | Join after | Scope and evidence | Basic bot test |
|---|---|---|---|---|---|
| patrol | build | contact | secrets transit | §16 reconnaissance, eligibility and permitted reports. | Act on a patrol, observe only the allowed report. |
| fire | build | ammo | secrets | §11 combat order and §12 simultaneous barrage, modifiers and expenditure. | Act on hidden fire commitments, reveal results at resolution. |
| retreat | build | contact stack | response | §13 retreat before assault, destination and failure. | Act on a legal escape or stay when barred. |
| armor | build | profiles ammo | fire | §14 simultaneous anti-armor fire, targets and casualties. | Act with both sides before applying losses. |
| morale | verify* | - | - | §17.4 ordered assault morale and [missing roll 56](ambiguities.md#chart-questions) `1851506`. | Observe a compulsory withdrawal or refusal. |
| assault | build | armor morale retreat | engineers | §15 assault differential, losses and advance, §17 cohesion effects and p. 99 exceptions. | Act on an assault and choose a legal advance. |
| prisoners | build | assault | stores | §28 capture, guards, transfers and escape. | Act on a prisoner escort and conserve counts. |
| raids | build | patrol | events dumps | §27 desert raiders and commandos, targets and return. | Act on a permitted raid without hidden target data. |
| ground | build | local assault | prisoners raids formation | Opposed movement and combat with reserves, losses, pursuit and both players’ portions. | Act for opposing forces through a complete Operations Stage. |

## Air, naval and module substitutions

| ID | Next | Build after | Join after | Scope and evidence | Basic bot test |
|---|---|---|---|---|---|
| airfields | verify* | - | board works | §34 aircraft roster, §35 support and §36 land facility readiness `12058b5`. Strip upgrade restriction `0160126`. | Act on basing without exceeding capacity. |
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
| victory | verify* | - | arrivals dumps | §64.7 [campaign ending and score](../engine/src/victory.rs) from host-supplied facts `a0c7c22`. | Observe the first eligible ending and the final score. |
| scenarios | build | italians fox crusader alamein | simplified turn | §59–63 playable starts through their own endings across applicable modes. | Act to each ending with scenario-specific restrictions. |
| campaign | build | italians fox victory | turn seats calendar | §64.2–6 starts at turn 1 stage 1 or turn 26 stage 3. Apply production changes through turn 111 stage 3 or an earlier victory. | Act through both starts, compare scores and histories after restart. |
| endurance | build | campaign | scenarios | E06–07 long runs, concurrency, privacy probes, fault injection and independent conformance. Classify §65 closing material. | Observe matching serial and concurrent results under repeated recovery. |
| baseline | build | G4 endurance | - | [B01–03](backlog.md#g5--ten-seat-bot-campaign) external protocol and full ten-process scripted campaign. | Act with five seats per side through completion, reconnect and independently replay. |

The headless rehearsal can progress while G1 and G2 audits continue. Gameplay visualization remains at G3. Formal G4 acceptance still requires G1–G3 and whole-game review. Only then run the G5 external baseline, followed by B04 competitive comparisons and explicit G5 sign-off. No practice policy earns competitive acceptance.
