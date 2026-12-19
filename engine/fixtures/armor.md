# Anti-armor fire with six tank types

Blind expected results from the extracted readings. Each named tank is **one TOE point**. Reset between cases. Use two adjacent clear on-map hexes, no hexside effect, fortifications, pinning or retreat, sufficient CP and ammunition, and one target hex. Assume valid commitments already made. This tests the anti-armor step, independent of historical availability and later assault requirements.

## Weapon evidence

One-based rows from [p. 138](../../data/chart-readings/p138/assessment.json), [p. 172](../../data/chart-readings/p172/assessment.json) and [p. 173](../../data/chart-readings/p173/assessment.json). Use columns 5 and 7 for combat. Column 3 is anti-aircraft. BAR is for breakdown only.

| Chart and row | Type | Anti-armor | Protection | BAR |
|---|---|---:|---:|---|
| 4.49 r3 with September 018 | Pz III E | 4 | 3 | 0* |
| 4.48 r1 | CV 33(L3/35) | 0 | 1 | 2R |
| 4.48 r4 | M 13/40 | 3 | 3 | 1R |
| 4.47 r2 | A10 Cruiser | 3 | 2 | 1R |
| 4.47 r4 | Churchill II | 6 | 7 | 0 |
| 4.47 r13 | Valentine Mk.II | 3 | 5 | 0 |

Review of `e44147e` against both frozen readers, without reopening scans. All 490 Axis body cells agree between readers. Loader cell queries reproduce them except for the assessed CV 33 Vul blank replacing a provisional dash. The key does not define a blank. Neither vulnerability nor the AA column contributes to these tank losses. The German heading spans rows 1–20, but only 1–8 are tanks.

- [September 018](../../data/external/sep1979-crosswalk.json) replaces the entire Pz III E rating sequence with `25 1 – 4 – 3 4/4 3 0`. The ordinary printed query still gives `4/4` under protection. Use the separate amended row. For Pak(R) and Marder III only CPA 15 and 25 are explicit. The remaining alignment is inferred. The Pak 38 assault split remains unresolved. None of those guns enters these cases. September 017 concerns A9, not A10.
- The p. 173 single star gives **1R before the beginning of the printed “1/31 Game-Turn”**, then the amended Pz III E uses 0. Preserve this exception alongside the general zero in §21.36. The double stars on pp. 172–173 defer the Italian 75/27 and German 7.5 cm light infantry gun anti-armor ratings until the first Operations Stage of January 1942 (turn 63). No such delay applies to these tanks.
- M 13/40 uses chart 1R in agreement with §21.26. Preserve §21.12’s 2R example and September 052’s uncertain apparent 1R (retyped IR). Combat itself causes no breakdown (§21.22). Movement to, from or among Tripoli/Tunisia boxes requires fuel but no breakdown check. Commonwealth land units cannot enter them (§§8.82–83, 21.15). These are never two-sided tank battle locations.

## Resolution conventions

Use [§§11 and 14 and p. 45 addenda](../../data/rules/land.txt), [p. 98 §14.6](../../data/chart-readings/p098/assessment.json) and [the September crosswalk](../../data/external/sep1979-crosswalk.json).

1. Sum the firing ratings times committed TOE across all origins per side and target, then divide by ten and round halves up (§§11.3, 11.33–35, 14.22). Keep protection unscaled. This follows the worked arithmetic despite §11.32’s printed plus and September 029’s multiplication correction. Raw 1–4 uses `0*`, 5–14 uses 1, 15 uses 2. Raw zero alone supplies no shot. Never treat CV 33 as one raw point.
2. Use ordered dice labels. Only the phasing side moves up one **paired row** toward 11,12, staying there at the floor. A dash earns zero damage. In the logistics game each firing TOE expends 3 ammo immediately, even on a miss or if destroyed (§§14.24, 50.13–15, [p. 108 §50.2](../../data/chart-readings/p108/assessment.json)). No assault ammo is counted here.
3. Both attacks use the commitments before losses. The owner chooses eligible losses covering at least the damage, ignoring excess beyond all eligible protection. Record destroyed tanks by type and TOE under markers before close assault (§§14.41–46). Do not carry fractional damage forward. The p. 25 example removes a protection-4 tank for 3 damage and two stated protection-3 tanks for 4 damage. Use it for the absorption principle only. Its rolls and ratings disagree with the charts.
4. Use the broad reading of §§11.0, 14.11 and 14.44 for mutual fire below. Both anti-armor and close-assault commitments are exposed. No TOE fires and assaults together. A withheld tank neither fires nor absorbs. Keep dice, counts, origins, owner allocations and marker contents private. The §3.62 addendum permits disclosure of participating tank types within its stated scope.

## Independent rolls

Each line gives the firing side's result against a sole exposed enemy. The target may be committed to close assault. P means phasing and N means non-phasing. For N fire the target assaults the defended hex.

| Firer | Role | Raw → column | Roll → effective row | Damage | Target and loss |
|---|---|---|---|---:|---|
| CV 33 alone | P | 0 → none | no draw | 0 | A10 survives |
| Pz III E | P | 4 → 0* | 51 → 45,46 | 0 | A10 survives |
| Pz III E | P | 4 → 0* | 53 → 51,52 | 1 | A10 lost, below protection |
| M 13/40 | N | 3 → 0* | 65 → 65,66 | 2 | A10 lost, exact |
| A10 | N | 3 → 0* | 51 → 51,52 | 1 | CV 33 lost, exact |
| Valentine | P | 3 → 0* | 66 → 63,64 | 1 | M 13/40 lost |
| Churchill | P | 6 → 1 | 11 or 12 → 11,12 | 0 | Pz III E survives |
| Churchill | P | 6 → 1 | 31 → 25,26 | 0 | Pz III E survives |
| Churchill | P | 6 → 1 | 33 → 31,32 | 1 | Pz III E lost |
| Churchill | N | 6 → 1 | 46 → 45,46 | 2 | Pz III E lost, below protection |
| Churchill | N | 6 → 1 | 51 → 51,52 | 3 | Pz III E lost, exact |
| Churchill | N | 6 → 1 | 61 → 61,62 | 4 | Pz III E lost, discard 1 |

For each sole target with protection **R** in the first table, inject damage 0, R−1, R, R+1 at allocation. Zero removes none. Every positive value removes the sole point, including 1 against Churchill. CV 33 has R−1 = 0. The last input discards one excess point. These are allocation checks, including amounts beyond what this small force can roll.

## Simultaneous exchanges and decisions

- **Mutual destruction.** Phasing Pz III E fires 53 at Churchill II for 1. Churchill fires 51 back for 3. Both are lost and each spends 3 ammo. Resolving Churchill first gives the same two losses. Changing only the Pz roll to 51 leaves Churchill alive with the Pz still lost.
- **All six.** Phasing Pz III E and M 13/40 fire, CV 33 assaults. A10, Churchill and Valentine all fire back. Axis raw 7 gives column 1, roll 63 becomes 61,62 for 4 damage. Commonwealth raw 12 gives column 1, roll 61 gives 4. Spend 6 and 9 ammo respectively. Record the Commonwealth owner choosing Valentine (5 covers 4, A10 alone fails) and Axis choosing CV 33 plus Pz III E (1 + 3). M 13/40 instead of Pz III E is equally exact. Replay must use the chosen identities. CV 33 drops out before assault. Neither destroyed firer loses its shot.
- **Withholding.** Repeat with CV 33 withheld. Axis fire is unchanged. The two protection-3 tanks must both be lost to cover 4. CV 33 survives. With only one exposed protection-3 tank, discard 1 rather than touching the withheld tank.
- **Pooling.** Phasing A10 and Valentine fire from separate eligible adjacent hexes at one M 13/40. Raw 3 + 3 gives one column-1 roll. At 33 this earns 1 damage, destroying the tank. Two separately rounded shots would miss at that roll. Reject a second attack on the same hex.

## Branches requiring an explicit ruling

See [§14 evidence issues](../../data/evidence/annotations/anti-armor.json). Do not treat these branches as interchangeable replay inputs.

- Under a narrow §14.12 reading, return fire can reach only phasing close-assault armor. The lone Pz in mutual destruction would be ineligible and survive. In the six-tank exchange only CV 33 could be lost, with 3 excess. The p. 25 example explicitly takes a phasing loss from anti-armor participants, supporting the broad reading.
- At 3 damage against CV 33 and M 13/40, M 13/40 alone exactly covers the loss. Allowing both to be sacrificed also satisfies a literal “at least” in §14.43. Requiring minimal sufficient losses rejects both together. The examples above never require voluntary additional losses.
- Put the non-phasing CV 33 in rough terrain. A phasing Churchill rolls 53. Column 1 shifts to zero and the effective row is 51,52. §§14.32–35 and the chart floor give 1 damage and a destroyed CV if shifted zero is usable. Strictly reserving `0*` for pre-terrain raw 1–4 supplies no cell for raw 6. Preserve the conflict. For an untracked, roadless ridge §14.34 bars both directions even though the chart lists a two-column shift. Keep such crossings out of unconditional roll cases.
- With only withheld armor, §14.23 leaves open whether the no-armor reassignment applies and whether to halve raw or actual points. For raw 7, halving down gives 3 raw versus 0 from 1 actual. No reassignment is needed in the exchanges above.
