# VI/3L at the first Retreat Before Assault

Blind cases from `f70d5ef2`. **Both hold and a one-hex retreat can be supported with certified zero receipts and zero ammo.** This establishes a possible [§64 opening](../../data/rules/scenarios.md#rule-64-2), not a unique historical allocation.

Italy has [GT1 initiative](../../data/rules/scenarios.md#rule-60-6) and chose **B** at [§48 V.A](../../data/rules/logistics.md#rule-48-0). The first V.H.3.c follows Commonwealth movement, breakdown, positions and barrage. Before that step, after it closes or with Italy A, there is no such Italian choice. Assume all preceding steps including Air resolved, normal local weather, no pin, work, training, engagement, enemy adjacency, fire or enemy control, and a legal friendly stop.

[§59.2](../../data/rules/scenarios.md#rule-59-2) permits separate deployment at [C3920](../../data/rules/scenarios.md#rule-60-31). [VI/3L](../../data/chart-readings/p148/assessment.json) is an [Italian](../../data/charts/text/147.txt) infantry battalion, [code x](../../data/chart-readings/p169/assessment.json), 5 TOE, CPA 10. Apply §52.6. No Libyan exemption appears. Assume initial cohesion 0, distinct from basic morale, no prior shortages, no CP spent, and all vehicles with other units.

## What was paid before the choice

[§48 IV and V.C](../../data/rules/logistics.md#rule-48-0) precede either action. At IV account for [6% Axis storage loss, rounded down](../../data/rules/logistics.md#rule-49-3) on fuel and [stored water](../../data/rules/logistics.md#rule-52-44) outside wells and pipelines. Record the order and actual usable amounts. V.C segments are freely ordered. These cases distribute stage water before checking attrition.

| Actual receipts | Expected result before movement |
|---|---|
| IV full [stores](../../data/rules/logistics.md#rule-51-11) 5 × 4 = 20 and [pasta water](../../data/rules/logistics.md#rule-52-6) 1, V.C.1 [ordinary water](../../data/rules/logistics.md#rule-52-41) 1 | No shortage. The second water point is per battalion each stage even if stationary. |
| IV 10 stores on authorized [half rations](../../data/rules/logistics.md#rule-51-23), both waters paid | Genuine insufficiency required. Requirement met at 2 per TOE. No voluntary CPA excess or voluntary enemy ZOC entry. |
| IV 20 and pasta 1, stage water 0 | [No voluntary CPA excess this stage](../../data/rules/logistics.md#rule-52-52), no offensive close assault, half defense. First miss costs no TOE. Each further consecutive dry stage loses 1 TOE. |
| IV 20 and pasta 0, stage water 1 | No voluntary CPA excess this turn. At −9 still mobile. At −10 or worse immediately treat as −26, preserving original cohesion for restoration upon pasta receipt. Ordinary water cannot pay both obligations. |
| No stores or water | [One DP](../../data/rules/logistics.md#rule-51-21) for any unmet stores requirement, once this turn, leaving −1 and 5 TOE. Check parent formation separately. No first-turn stores attrition. Stage water restriction applies. |

With no stores, [§52.6 issue `missing-stores`](../../data/evidence/pilot.json) leaves two readings. Missing pasta either follows automatically or requires receipt of stores first. At −1 both allow the step. Starting at −9, the stores DP reaches −10 and the readings can disagree on immobility. Preserve both. Independently, [actual −26 or worse](../../data/rules/land.md#rule-6-26) always blocks movement.

[§60.34](../../data/rules/scenarios.md#rule-60-34) grants no C3920 dump. [C3922](../../data/rules/scenarios.md#rule-60-41) is two hexes away, excluding discretionary dumps. [Available first-line trucks](../../data/rules/scenarios.md#rule-59-42) may start loaded beyond listed stocks. Require documented local access, [capacity](../../data/charts/text/109.txt) and debits for a paid case. Loaded convoy stores cannot fund IV before unloading. V.C.6 redistribution cannot backdate IV.

## Decision and replay

[§13](../../data/rules/land.md#rule-13-0) permits declining for 0 CP or voluntarily moving within the greater of 4 CP and one hex. Given a certified [track](../../data/features/routes.jsonl) into clear C3919 with no side surcharge, charge **1 CP** under both [§8.46](../../data/rules/land.md#rule-8-46) and half of [2 CP](../../data/rules/reference.md#chart-8-37). Neither action draws supplies. [Foot movement](../../data/rules/logistics.md#rule-49-12) uses no fuel or vehicle water. [Ammo](../../data/rules/logistics.md#rule-50-12) 0 or 5 carried remains unchanged. Empty units lack ZOC. Five represents one shot per TOE using [September items 100–101](../../data/external/sep1979-crosswalk.json) alongside the [printed chart](../../data/charts/text/108.txt). Neither surrender reading triggers here.

If Italy later moves under the [disputed B repeat](../../docs/logistics-sequence-review.md), [§6.14](../../data/rules/land.md#rule-6-14) leaves 10 or 9 CP before excess. With a shortage cap, reject the next voluntary CP beyond 10. Otherwise it earns [1 DP immediately](../../data/rules/land.md#rule-6-21), subject to [§8.17](../../data/rules/land.md#rule-8-17) and other eligibility. Keep own-portion spending separately for the printed 50% versus September 019’s 150% ceiling. Hold alone earns no rest credit until an entirely idle stage ends.

Retain the host checkpoint, evidence and ruling versions, phase and role history, actual allocations by source and recipient, losses, ration status, shortage streaks, TOE, cohesion and restoration value, carried ammo, eligibility, route, chosen action and CP totals. Unknown receipts cannot certify zero. Replay without recharging IV or V.C. A rejected or duplicate action changes nothing. Preserve [opponent secrecy](../../data/rules/land.md#addendum-3-61).
