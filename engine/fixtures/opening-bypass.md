# First Commonwealth stop at Halfaya Pass

Blind cases for [§64.3–4](../../data/rules/scenarios.md#rule-64-3), GT1 Stage 1. Italy has initiative (§60.6). At the first Commonwealth movement opportunity, use the [§60.41 force at C3721](../../data/rules/scenarios.md#rule-60-41). Each case starts afresh in normal weather with no prior movement, breakdown points (BP) or checks for these vehicles. Move one hex to C3821 and stop. Assume sufficient supplies, completed attachments and loading, and no other moving vehicles on either side.

## Route and load

Take a connected Track over Clear with no additional hexside charge as an input. The [route record](../../data/features/routes.jsonl#L1281) is a candidate and [C3821](../../data/semantic/hexes.jsonl#L4289) has inferred terrain. This calculation does not verify the map.

* **Track available.** Use the connection into an empty destination. Entry costs 1 CP and earns 4 ÷ 2 = 2 BP per eligible vehicle before Light Truck adjustments.
* **Track full.** Put five friendly stacking points on the track at entry. A motorized battalion arriving alone must go around them. Explicitly pay Clear, 2 CP and 4 BP before Light adjustments. It can stop at six ordinary stacking points. Two arriving battalions cannot stop against five ordinary points. To exercise both bypassing together, use four friendly battalion points plus ten stationary convoy Truck Points. This fills five track spaces but only four ordinary spaces, leaving two for the arrivals. Attached trucks add no space. A bypass does not occupy the track. In the control, foot infantry accompany the inherently motorized guns around the traffic.

See [§§8.33–34](../../data/rules/land.md#rule-8-33), §8.46, [§8.37 Clear and Track, notes 7–8](../../data/rules/reference.md#chart-8-37), [September correction 021](../../data/external/sep1979-crosswalk.json#L445), [§§9.29–34](../../data/rules/land.md#rule-9-29) and [§9.4, including †](../../data/chart-readings/p097/a.json#L22). The occupied destination is a conditional movement input, not an additional opening deployment.

Use [§54.2, Light and Medium rows and ‡](../../data/chart-readings/p109/a.json#L146). Neither route is a Road. Add 1 BP to each Light for the entered hex after applying the route benefit. There is no chargeable hexside here. Count each truck's BP independently of load. In the ten-truck case, three Medium carry all three TOE points of 1 RNF, one each. The other two Medium and five Light travel empty. The infantry and 3 RHA's towed anti-tank guns with inherent transport contribute no separate eligible vehicles ([§21.0–11](../../data/rules/land.md#rule-21-0), [HQ amendment](../../data/rules/land.md#addendum-21-11), [3 RHA](../../data/charts/text/117.txt#L44), [1 RNF](../../data/charts/text/122.txt#L33), [§4.46a codes u and aa](../../data/chart-readings/p133/a.json#L272)).

## Expected §48 V.H.2 results

BP below are **per moving Truck Point**, retained through the stage. In each row the moving trucks travel together in one stack. Trucks left at C3721 earn zero.

| Moving force | Track available | Clear bypass |
| --- | --- | --- |
| 3 RHA with one empty attached Light | Light 3, no check | Light 5, one check below the loss columns |
| 1 RNF with five Light and five Medium, three Medium carrying the battalion, with or without 3 RHA | Light 3, Medium 2, no check | Light 5, Medium 4, one combined ten-point truck check below the loss columns |
| 1 RNF on foot and 3 RHA with its inherent transport, no moving Truck Points | No eligible vehicles | No eligible vehicles |

[§48 V.C.2, H.1–3 and J](../../data/rules/logistics.md#rule-48-0) places the check after movement and before combat for both sides. Apply [§8.18](../../data/rules/land.md#rule-8-18), §§8.95–98 and [§§53.11–22](../../data/rules/logistics.md#rule-53-11) to distinguish attached trucks moving with their unit, even empty, from voluntary convoy movement in J. H.2 still occurs when no roll is due. Evaluate this stop once.

1. [§§21.21–29](../../data/rules/land.md#rule-21-21) require **more than 3 BP** before a check, regardless of BAR. Track stops fail that threshold. Bypass totals 4 and 5 share the same 4–10 band. Trucks are one type under §21.28. Keep the individual BP totals for subsequent movement, without summing them across the stack or splitting the check by cargo.
2. [§§21.13–14](../../data/rules/land.md#rule-21-13) and [§§21.31–37](../../data/rules/land.md#rule-21-31) give every truck a two-column left shift and normal weather no shift. From 4–10 the first shift reaches 0–3 and the second leaves the [§21.38 table](../../data/chart-readings/p102/a.json#L110). §21.33 excludes breakdown anywhere below 4–10. Do not clamp to 4–10 or request dice. The bypass counts as checked even though it suffers no breakdown. The same band later in this stage requires no repeat check (§§21.25–26).
3. **Every row has exactly one possible outcome.** Zero dice consumed, zero Light or Medium lost, no Broken Down Vehicle marker or sheet entry at either hex, no reassignment or dismount, no loss of motorization. The single-point 10% exception and proportional distribution never arise (§§21.34–36, [§§21.41–45](../../data/rules/land.md#rule-21-41)). Any optional off-road indication under §9.33 records route use only.

## Source discrepancies outside these outcomes

The [§54.2 assessment](../../data/chart-readings/p109/assessment.json) preserves a printed 18 BP for Rough across a wadi whose displayed terms total 10. Neither feature occurs here. The §21.0 overview adds dice while §§21.31 and 21.34 and the chart use sequential pairs. Neither convention produces a roll below the loss columns. [September correction 052](../../data/external/sep1979-crosswalk.json#L875) concerns the Italian M 13/40 only.
