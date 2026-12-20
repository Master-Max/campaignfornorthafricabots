# Funding the first Commonwealth move from C3721

These independent cases cover the full §64 campaign, September 1940, GT1 Stage 1. Italy holds initiative and declares itself Player B, so the Commonwealth acts first (§§64.2–4, 60.6, 7.11–16, 48.V.A). Run §48 including Air. Assume ordinary weather, unchanged stock and units after intervening steps, no earlier CP use, reserve, construction, training, contact or other restriction. Evaluate one legal edge to C3821 through H.1, before breakdown or combat. This is a funding check conditional on route eligibility.

## Choose loads at setup

[§60.41](../../data/rulebook/rulebook.md#rule-60-41) places these two counters and five Light and five Medium first-line Truck Points in C3721. Keep the units separate. Assign **every** truck to a unit there under §§59.2, 59.41–42. Each row below starts a fresh deployment. Attached trucks follow the moving parent even when empty (§§8.18, 8.91–98, 53.11, 53.21–22).

- 3 RHA (`s07-r04-c08`) fields six 2-pounder TOE points, each with intrinsic transport, CPA 15 and fuel rate 1. Use the six deployed, below the `aa` ceiling of eight. No additional Truck Points tow these guns (§3.4, [OA p. 117](../../data/charts/text/117.txt), [§4.46a p. 133](../../data/charts/text/133.txt), [§4.47 p. 138](../../data/chart-readings/p138/a.json)).
- 1 RNF (`s07-r06-c15`) is one MG infantry battalion, code `u`, deployed at `N` or three TOE. CPA is 8 on foot or 20 with three Medium points carrying one TOE each. Two Mediums alone cannot motorize it. Two Lights can replace one Medium for capacity ([OA key p. 116](../../data/charts/text/116.txt), [p. 122 note f](../../data/charts/text/122.txt), §4.46a pp. 133–134, §§6.14, 6.17, 8.95, [§54.2 p. 109](../../data/chart-readings/p109/a.json)).

Use the optional extra cargo of [§59.45](../../data/rulebook/rulebook.md#rule-59-45) and [September print item 110](../../data/external/sep1979-crosswalk.json) p. 4 col. 2. This is a player choice at setup, at no cost to listed dumps. Keep Dump I and convoys elsewhere, make no well draw and explicitly assume no usable prior tank stock. Record separate loads per point.

| Points | Initial duty | Capacity per point under §54.2 |
| --- | --- | --- |
| Light 1 | 20 fuel | 50 fuel |
| Light 2 | 20 water | 40 water |
| Light 3 | 6 stores | 6 stores |
| Lights 4–5 | Empty | Unused |
| Mediums 1–2 | 15 stores each | 15 stores |
| Mediums 3–5 | One RNF TOE each in the joint case, otherwise empty | One infantry TOE |

## Spend in sequence

1. **§48.IV.** Feed the nine TOE in the hex from first-line loads, 24 stores for 3 RHA and 12 for RNF. Stores go from 36 to 0 (§§51.11, 51.15). Truck Points are separately counted where expressly required, e.g. §52.42. Apply the Commonwealth 9% loss to each stored fuel and water balance (§§49.3, 52.44). Subtract the rounded-down **loss**, so each 20 loses 1 and leaves 19. Rounding down the remainder instead gives 18. No hot-weather adjustment at V.B.
2. **§48.V.C.** The segments may run in any order. Use C.6 before C.1 for any necessary same-hex redistribution, with free loading and unloading (§53.24). Distribute water at C.1 for the planned users and record who received it before attrition. Charge one for RNF every stage, even stationary or carried, plus one per gun TOE and Truck Point using CPA this stage (§§52.41–42). Keep excess on Light 2. Do not charge water again for H.1 or another move in the same stage.
3. **§48.V.H.1.** Deduct the segment's fuel in its starting hex before moving. Use §§49.12–16, 49.18 and §53.0, rate 1 for every gun TOE and every moving truck. September items 096–098 (p. 2 col. 3) confirm the truck rate and same-hex payment. In the joint case move the guns first while the fuel truck is still present. H.1 does not consume ammunition for ordinary travel (§50.12).

| Move and first-line assignment | C.1 water spent | Water left | H.1 fuel spent under §49.13 for 1–5 movement CP | Fuel left | Remaining cargo location |
| --- | ---: | ---: | ---: | ---: | --- |
| 3 RHA only, all ten trucks stay with RNF | 1 + 6 | 12 | 6 | 13 | C3721 |
| RNF walks, all ten stay with 3 RHA | 1 | 18 | 0 | 19 | C3721 |
| Both move, all ten with RNF including the three carriers | 1 + 6 + 10 | 2 | 6 then 10 | 13 then 3 | C3821 |

In the last row the seven non-passenger trucks also move. Splitting them off to travel with 3 RHA leaves the total unchanged. With the fuel truck on 3 RHA, move RNF's three carriers first (19 → 16), then the guns and seven trucks (16 → 3). Leaving seven trucks behind would require a different organization or detachment before H.1.

## Controls and disputed readings

- **No automatic fill.** §§49.14–15 define onboard capacity and accounting. Only planes receive an explicit free fill in §59.32. No land fill amount follows from §§59.4–5 or 60.41–44. A missing opening record is unknown. An explicitly empty force with no local fuel remains at zero and cannot move vehicles. For 3 RHA the capacity is 3 per TOE, 18 total. A host granting full tanks would have to specify that grant and how IV applies. For example 18 pooled loses 1, leaving 17, then 11 after the guns move. Six separate balances of 3 lose zero each, leaving 12 after movement. §54.2 lists Light/Medium tank capacities 8/6, whereas §49.14 using first-line CPA 25/20 gives 5/4. Neither figure creates cargo.
- **Access and order.** §49.16 permits any same-hex source except second/third-line trucks. Direct use of another parent's first-line cargo remains provisional under §§53.11, 53.14 and 53.24 ([`fuel/first-line-access`](../../data/ambiguities/fuel.json)). Drawing another unit's tank fuel instead invokes emergency siphoning (§49.17, 3 CP each). To avoid cross-parent direct use, order a C.6 transfer of 6 fuel into the six gun tanks, one each. Light 1 goes 19 → 13, guns 0 → 6 → 0 at H.1. If RNF takes the only fuel truck away first with no such transfer, its 9 remaining after paying 10 are at C3821 and cannot fund the guns at C3721.
- **Convoy control.** Place one eligible supply Medium from §60.43 at the friendly combat hex under §59.44 with 20 extra fuel instead of Light 1's fuel. IV leaves 19. Offload 6 into the gun tanks during C.6 for the same gun result, leaving 13 on the convoy. With no transfer, 19 still aboard gives the guns zero directly drawable fuel under §49.16. §53.24 waives unloading cost for fuel in Movement and Combat, but does not expressly waive the convoy offload itself. An explicit permitted offload before payment changes the result. Non-dump ground capacity for both fuel and water is zero (§24.9 and §54.13, chart printed §54.12 on p. 109).
- **Short water.** With only 6 water preloaded, IV loses zero. Giving RNF 1 leaves 5 for six gun TOE. The full gun move fails even with 19 fuel, which stays unspent (§52.51). With zero water, RNF may still walk this edge within CPA 8, subject to §52.52 restrictions. Record its first dry stage, with no immediate §52.53 TOE loss. A failed move does not undo earlier distributions.
- **Alternative sources.** §60.44 lists no fixed C3721 dump or Commonwealth water allocation. If the player places active Dump I here **and** the hex is confirmed in Egypt, it begins with 500 ammo, 750 fuel and 500 stores. Feeding both from it and losing 67 fuel at IV leaves 500/683/464. Paying from it leaves 677, 683 or 667 fuel respectively. Water still requires a source. The [p. 190 bars](../../data/features/observations/landforms.jsonl#L472) lie west of C3721, consistent with Egypt, but [their national interpretation remains provisional](../../docs/landforms.md). The [Sidi Suleiman point](../../data/features/points.jsonl#L93) is `village_bir`. No automatic balance follows. An eligible Organization draw on die 1 gives 50 if Bir or 100 if treated as Town, with neither result starred, enough to load an empty Medium. §6.3 [p. 96](../../data/chart-readings/p096/a.json) makes Organization draws free, while §52.13 says 1 CP and describes entering the hex. Confirm source class, eligibility when starting there and CP treatment before relying on it (§§52.11–14, 52.7, September item 102). §60.7 supplies no local railroad pipeline.
- **Partial five-CP groups.** §49.13 explicitly charges the whole group per TOE or truck, including a fraction. The [p. 106 chart printed §49.19](../../data/chart-readings/p106/assessment.json) instead charges 0.2 at 1 CP or 0.4 at 2 CP per rate-1 vehicle. Thus guns cost 1.2 or 2.4 and joint travel costs 3.2 or 6.4. With 5 fuel initially and after IV, guns fail under the prose but would leave 3.8 or 2.6 under the chart. No further whole-point rounding is given. The [candidate track](../../data/features/routes.jsonl#L1281) would cost 1 CP on clear terrain, ordinary clear entry 2 ([§8.37 rows 1 and 14](../../data/terrain-review/chart.json), §8.33). Neither route nor rule precedence is certified here.

Keep exact balances, assignments and any private draw data off the opponent's view (§§3.61–62 at-press addenda). These are alternative starting decisions and host records for replay, never grants inferred at movement time.
