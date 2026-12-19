# Combined assault · blind expected results

Turn `31`, Axis phasing. One full assault across a plain hexside between
adjacent unfortified Clear hexes. No barrage, retreat before assault,
pinning, withholding, supporting fire, higher formation advantage or Rommel.
Each side has an ordinary infantry battalion (8/8 TOE at 3/3, all in close
assault) and a tank battalion (4/4 TOE, two firing anti-armor and two in
close assault). Assume equal basic morale 0 and cohesion 0 throughout each
force, trained troops, normal full supply and sufficient immediately usable
ammunition in each home hex under detailed logistics. These are synthetic
inputs. Roll `33` for each side's morale, then Axis `34` and Commonwealth
(CW) `66` for close assault.

Sources are the extracted [rulebook](../../data/rulebook/rulebook.md),
[September print crosswalk](../../data/external/sep1979-crosswalk.json)
and [chart readings](../../data/chart-readings/). Chart addresses below
count body rows and columns from one, including the left label column.

## Simultaneous fire

Freeze the two disjoint assignments per tank battalion before either
result. Each side exposes all four tank TOE. Both targets have armor, so
there is no §14.23 reassignment. Resolve both shots before either owner
removes losses (§§11.0, 14.0, 14.11–12, 14.21–26, 14.41–46,
`addendum-14-0`, `addendum-14-15`, `addendum-14-27`). Neither tank rating
is parenthesized. The addendum locates the exchange in the CW hex, with
the assaulting Axis tanks eligible for return fire.

| Firing side | Weapon and source | Anti-armor raw → actual | §14.6 p. 98, column 3 (strength 1) | Target loss |
| --- | --- | --- | --- | --- |
| Axis | Pz III E, §4.49 p. 173 r3 as replaced by `sep1979-018` | 2 × 4 = 8 → 1 | `63` r17 → r16 (`61,62`) by phasing note, 4 damage | 2 A10 at protection 2 |
| CW | A10 Cruiser, §4.47 p. 138 r2 c5,7,8 | 2 × 3 = 6 → 1 | `61` r16 unchanged, 4 damage | 2 Pz III E at protection 3 |

No terrain shift ([Clear row](../../data/terrain.csv), §§14.31–35).
The Axis row adjustment is mandatory even though both cells read 4.
One Pz III E absorbs only 3, so the fourth point costs another whole TOE.
Record two destroyed TOE of each named type for repair (§14.46), leaving
each battalion at 2/4. No enemy entry or capture occurs (§14.52).
Use the CW combat hex for the exchange. §14.0 says to mark the fired-on
hex, while §14.12 identifies the returning fire's targets by role. If
wrecks instead follow their units' map positions, the Axis wrecks would
be in the Axis origin. Keep that placement question separate from counts.

The unamended German row prints `4/4` under protection and `3` under
close assault. The replacement gives protection 3 and assault 4/4.
For both functions total raw points, divide by ten and round halves up
(§§11.3, 11.32–35, 15.26, `sep1979-034`). The extracted §11.32 shows
`+ 10` and `sep1979-029` says multiplication replaces a plus. Multiplying
the total by ten would contradict §11.3 and the worked §11.35 examples.

## Owner choices and surviving strength

Each owner independently chooses the row below for their own two losses.
Firing TOE that survive stay in their original role. Read §15.21 at TOE
level in light of §§11.0 and 14.26. Excluding the whole split battalion
would discard expressly permitted close-assault commitments.

| Lost firing / assault TOE | Surviving firing / assault TOE | Axis offensive raw → actual | CW defensive raw → actual | Ammo spent per side choosing this row, fire + assault |
| --- | --- | --- | --- | --- |
| 2 / 0 | 0 / 2 | 24 + 8 = 32 → 3 | 24 + 6 = 30 → 3 | 6 + 12 = 18 |
| 1 / 1 | 1 / 1 | 24 + 4 = 28 → 3 | 24 + 3 = 27 → 3 | 6 + 10 = 16 |
| 0 / 2 | 2 / 0 | 24 → 2 | 24 → 2 | 6 + 8 = 14 |

Charge both shots immediately, 2 × 3 per side, even if both firers die.
At assault charge 8 × 1 for plain infantry plus 2 per surviving assault
tank TOE. No charge for tanks destroyed before using their assault strength.
See §§14.24, 50.12–15, 50.17, §50.2 p. 108 r2–3 c2 and `sep1979-101`
(the printed detailed table omits ordinary infantry).

Ten of twelve TOE initially commit to assault, and at least eight of ten
survivors still assault (§15.25, `sep1979-033`). Infantry support covers
every assault tank in each hex (§15.4, `sep1979-036`). Neither side doubles
the other's raw strength, the largest organizations match, and terrain
contributes zero (§§15.27–28, 15.32–33, 15.51–53). Use cohesion as the
row per §17.22 despite the chart's “Disorganization Level” heading.
Both `33` rolls fall in `12...65`, NO change (§17.4 p. 100 r9 c6).
Adjusted morale 0 minus 0 shifts zero columns (§§15.61–63, 17.21–28).
Thus the following actual differences are also final columns.

| Axis surviving assault tanks ↓ / CW → | 2 | 1 | 0 |
| --- | --- | --- | --- |
| 2 | 0 | 0 | +1 |
| 1 | 0 | 0 | +1 |
| 0 | −1 | −1 | 0 |

## Close-assault results

Use each ordered pair once for losses and its sum for secondary effects
(§§15.71–76, `sep1979-035`). §15.79 p. 99 c8–10, r7–8 and r21 give
the following obligations before the owner chooses TOE.

| Final column | Axis `34` | Axis raw loss, rounded up | CW `66` |
| --- | --- | --- | --- |
| −1 | 10% (`31–42`) | 24 × 10% → 3 | 0% (`51–66`) |
| 0 | 10% (`25–36`) | 32 → 4, 28 → 3, 24 → 3 | 0% (`52–66`) |
| +1 | 5% (`34–46`) | 32 → 2, 28 → 2 | 0% (`52–66`) |

Axis sum 7 triggers neither capture nor engagement. CW sum 12 triggers
neither capture nor retreat (r10–11, r22–25). No prisoner die, overrun or
movement. Surviving adjacent participants are **In Contact** (§15.81).
Each Axis battalion spends 5 CP and each CW battalion 3 CP once across
both steps (§§11.21–27, §6.3 p. 96 r19,23 and star note). No column
qualifies for the −4 refund.

For a concrete §15.83 allocation, remove one Axis infantry TOE for 2 or 3
raw, or two infantry TOE for 4 raw. This leaves Axis infantry 7/8 or 6/8,
CW infantry 8/8 and both tank battalions 2/4. For 4 raw the owner could
instead remove one surviving assault Pz III E, leaving Axis infantry 8/8
and tanks 1/4. Firing-only Axis survivors cannot pay assault losses.
Count close-assault TOE losses separately under §15.87. At most 2 of
8–10 assault TOE are lost in these examples, so no three-point
disorganization penalty. Pooling earlier anti-armor losses with assault
casualties could cross 30% (e.g. 2 + 2 of 10). The separate loss steps
in §§11.0 and 14.0 favor excluding earlier wrecks. Counting surviving CW
firers as withheld under §15.16 versus limiting ordinary exposure to
§15.83b's listed participants makes no difference at 0% loss.

**Variation.** Hold CW at two surviving assault tanks and change only
the Axis CRT pair to `45`. With two Axis assault tanks the column is 0,
5% of 32 costs 2 raw and sum 9 engages both forces. With zero Axis
assault tanks the column is −1, 5% of 24 also costs 2 raw but sum 9
leaves both In Contact. Compare §15.79 r8 and r11 c9 (`41–51`,
`9–10,12`) against c8 (`43–52`, `10–12`). CW still rolls `66`, so no
retreat takes priority (§15.74).
