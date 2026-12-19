# Halfaya mixed movement at one stop

Use the [September 1940 assessment](../../data/map/halfaya-readings/assessment.json) for geography only. The host authorizes one synthetic full tank battalion of one working, non-HQ [A10 Cruiser TOE](../../data/chart-readings/p138/a.json) (§4.47 row 2, CPA 15, rate 2, BAR 1R). No claim about historical deployment. Start each row fresh in normal weather with zero CP spent, zero BP, no previous check, no traffic, enemies, forced stops or other effects. One uninterrupted movement order, one stop.

## A half step changes two results

From `C4018` enter **`C4119` → `C4019` → `C4120` → `C4020`**. Stop at the selected prefix. The first row instead starts at `C4120` for the road alone. CP left is before any breakdown. Fuel columns show **spent / left** in separate games. Supply and dice are host inputs.

| Stop | Last crossing | CP spent / left | BP total | §32 | §49 grouped | Adjusted band | Ordered 56 → % / broken |
|---|---|---:|---:|---:|---:|---|---|
| C4020 road alone | road | ½ / 14½ | ½ | 2 / 2 | 2 / 4 | no check | no draw |
| C4119 | unmarked | 2 / 13 | 4 | 2 / 2 | 2 / 4 | 11–20 | 10 / 0 |
| C4019 | track | 3 / 12 | 6 | 2 / 2 | 2 / 4 | 11–20 | 10 / 0 |
| C4120 | unmarked | 5 / 10 | 10 | 2 / 2 | 2 / 4 | 11–20 | 10 / 0 |
| C4020 full route | road | 5½ / 9½ | 10½ | 2 / 2 | 4 / 2 | 21–30 | 25 / 1 |

- **Crossings.** [§§8.0, 8.13, 8.33–34, 8.46–47](../../data/rulebook/rulebook.md#rule-8-33), [§8.37](../../data/terrain-review/chart.json) rows 01, 11, 13–14 and [September 021](../../data/external/sep1979-crosswalk.json). Clear costs 2 CP and 4 BP. The connecting track halves both. Ignore the unfinished railway. Only the connected road gives ½ CP and ½ BP. The village at C4020 uses underlying Clear. Reverse the full route for identical totals and a stop at C4018. In half units the full bill is 11 CP ticks and 21 BP ticks.
- **Land.** [§§32.15–16, 32.23–24](../../data/rulebook/rulebook.md#rule-32-23). One friendly Supply Unit at origin with 4 Fuel. Charge 2 on first movement by the battalion, covering further authorized moves through CPA this Operations Stage. A separately certified tank company equivalent would pay 1. TOE count alone does not select the size.
- **Logistics.** [§§49.13–16](../../data/rulebook/rulebook.md#rule-49-13), September 097–098. Onboard only, capacity 15 × 2 / 5 = 6. Prepay 2 × ceil(segment movement CP / 5) at origin. This follows the worked example. Proportionally extending [§49.19](../../data/chart-readings/p106/a.json) to half CP would cost 0.2 for the road alone and 2.2 for the full route. Keep this alternative separate.
- **Breakdown.** [§§21.21–27, 21.31–37, 21.41–44](../../data/rulebook/rulebook.md#rule-21-21), [§21.38](../../data/chart-readings/p102/a.json). Test cumulative stage BP above 3 before shifts. Round up only for lookup, then move one column right. A singleton ignores 10%. At C4120 reverse the dice to 65 for 33%, one broken instead of zero. On breakdown mark one at the stop, zero usable CP, no refund. As a separate threshold probe shuttle over C4120/C4020 without pausing. Six crossings give 3 CP and 3 BP, no draw. Seven give 3½ of each, 11–20 after 1R, and 63 breaks the tank (25%).

## Reject the whole requested order

With only 1 Land Fuel the battalion cannot start. With 2 onboard Logistics Fuel the first three entries fit exactly but the fourth exceeds the balance. Under a host limit of 5 movement CP the same three fit and the fourth does not (§8.16 allows overexertion outside this exercise). Append `C4019` after the full route to encounter the unresolved C4020/C4019 track and rail crossing. Its price is unknown, with no ruling on passability. Never substitute Clear or take a cheaper route.

For each failed order preserve origin, CP, supply, stage BP, prior check, markers and draw position. This is an atomic order convention. A separately submitted shorter route settles normally. Retry of a settled order must not charge or draw twice. Replay the recorded path and private inputs to reproduce the stop and balances.
