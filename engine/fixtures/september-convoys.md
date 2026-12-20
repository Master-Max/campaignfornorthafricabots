# September 1940 convoy plans

Blind cases for the full campaign. References use the [combined rules](../../data/rulebook/rulebook.txt), PDF page numbers and the [September 1979 print crosswalk](../../data/external/sep1979-crosswalk.json). The examples use the printed monthly levels, without the optional rearrangement in item `sep1979-107`. Assume friendly ports, no other traffic, no additional damage or repair, no attacks and no previously designated replacement cargo unless a case changes that input.

## Which turn gets the plan?

| When the Axis plans | Arrival turn | Level | Example die |
| --- | --- | --- | --- |
| Before play | GT1, September III | B | 1 |
| Before play | GT2, September IV | B | 2 |
| GT2, §48 III.A | GT3, October I | B | 3 |

Begin at GT1 Operations Stage 1 with Italian initiative. A setup containing only the first run is incomplete. §60.37 requires the rest of September to be planned before play. The opening skips GT1's earlier strategic phases. At GT2 determine initiative normally and include strategic air planning. The first ordinary schedule roll determines **GT3** capacity. Preserve GT2's committed cargo and routes for GT2 reconnaissance, air assignment and bombing in III.B. Do not draw another GT2 capacity or give GT3 cargo to a GT2 port.

This uses one die per target turn, applying the normal determination to each setup plan. §60.37 gives no special roll count. See §§64.2–64.52 (p. 88), 60.37 and 60.6 (pp. 78–79), 48 III–V (p. 66), 56.21 (p. 75) and [§56.4, 1940 September and October](../../data/chart-readings/p179/a.json). The [§34.85 date headings](../../data/charts/text/177.txt) corroborate GT2 and GT3. No aircraft quantities are assumed.

## Cargo and routes

The examples below test route and port legality given sufficient turn capacity. Record each cargo in points. [§54.5 and §55.3, p. 110](../../data/chart-readings/p110/a.json) give tons per point and port limits. §§56.11–17, 56.21–28 and the §56.18 lane table (pp. 75 and 72) fix the unit of account and endpoints. Item `sep1979-106` allows the Axis to distribute arrivals across the target turn's stages unless already designated.

| Arrival | Lane and route | Cargo in points | Expected tons |
| --- | --- | --- | ---: |
| GT1 stage 1 | `3` Italy to Benghazi | 500 ammunition, 3,200 fuel, 100 stores | 2,500 |
| GT2 stage 1 | `2` West Sicily to Tripoli | 8,000 fuel | 1,000 |
| GT2 stage 2 | `6` Italy to Tobruk | 100 stores | 100 |
| GT3 stage 1 | `2` West Sicily to Tripoli | 250 ammunition | 1,000 |
| GT3 stage 3 | `2` West Sicily to Tripoli | 1,000 stores | 1,000 |

- **At the limit.** Benghazi at full level 3 accepts exactly `500 × 4 + 3,200 ÷ 8 + 100 = 2,500` tons. Change only stores to 101. Reject 2,501 tons in that stage even if turn capacity remains. Splitting that same stage into two entries cannot evade the port limit. Keep the prior valid plan intact. On unopposed arrival the original cargo adds exactly 500 ammunition, 3,200 fuel and 100 stores to the dump. Planning alone adds nothing.
- **Route choice.** GT2 has two convoys sharing one 1,100-ton charge. Reject substituting lane `1`, `4` or `5` during setup, or assigning lane `2` to Tobruk. Bizerta is closed and the Greek routes are unavailable even at GT3 (§§55.17, 56.14). Once committed, lane `6` cannot be shifted to `3`. If the Commonwealth captures Tobruk before sailing, cancel that 100-ton convoy. Only the 1,000 tons for Tripoli sail. Do not reassign the cargo.
- **One lane over several stages.** GT3 has one 2,000-ton convoy. If attacked it supplies 2 Flak/AA Points under §56.16. The two arrival entries retain their stages. No extra die, lane or ship is needed for the second entry.
- **Separate ships and stocks.** All Axis coastal counters start empty at Tripoli (§§59.54, 60.35). A strategic plan neither loads nor consumes those boats or the initial §60.34 dumps. The one-cargo-type limit in §56.34 applies to an individual coastal boat. The mixed GT1 cargo is legal. San Giorgio is immobile at Tobruk (§30.17).
- **Separate replacements.** Reinforcement Track arrivals, including scheduled replacements, add zero convoy tons. A previously planned pool shipment takes priority over supplies. As a weight check only, ten Italian infantry replacement points consume 300 tons (§§20.62–64, 56.24 and item `sep1979-048` correcting 350). This does not grant the opening ten points. The §20.63 addendum (p. 45) requires at least two weeks' notice. A new GT2 order cannot take GT3 space.

## Checks that need further evidence or a ruling

- **Total capacity.** The [p. 179 assessment](../../data/chart-readings/p179/assessment.json) covers §56.4 only. Check the [first available §56.5 reading](../../data/chart-readings/p179/capacity-b.json) independently for row B, the fixed tonnage and variable tonnage cells, the die multiplier, and the order and unit of rounding in the note. [Search OCR](../../data/charts/text/179.txt) alone cannot certify the three numeric allowances. Once checked, let `C` be the GT3 allowance in tons. For a distribution with spare port capacity, accept exactly `C` tons and reject one additional fuel point (`1/8` ton) across all lanes combined. No level G overflow exception applies (item `sep1979-105`).
- **Tobruk.** §60.7 (p. 79) says level 7. §55.3 lists a maximum of 5 and says Tobruk begins below that level. §§55.14 and 55.25 (pp. 74–75) give `1,700 × (5 − 3) ÷ 5 = 680` tons under the chart reading. The setup value exceeds the maximum. Keep the disagreement open and avoid using 680 as an unconditional boundary.
- **Port interval and landing.** §55.3 states per stage, while §55.16 applies capacity across the turn. Item `sep1979-067` also mixes stage and turn and qualifies the chart's independent treatment of tonnage and stacking points. The examples avoid mixed traffic and stay within each port's limit even summed across the turn. Item `sep1979-084` on §41.65G describes all shipments as landed at convoy completion. §48 V.D and item `sep1979-106` allow staged arrivals. Whether landed cargo becomes usable before its assigned stage affects stores and fuel losses. Do not credit it twice.
- **Replacement order window.** §48 V.D and §20.63 place planning in the arrival phase. The §20.63 addendum's example uses the schedule phase. Both require advance planning distinct from the one-turn convoy roll. These cases do not select a replacement order window.

## 2026-12-19 · Post-verification capacity results

The [separate §56.5 assessment](../../data/chart-readings/p179/capacity-assessment.json) at `7cd183d` resolves the total-capacity check above. Both readers agree on [row B and the rounding note](../../data/chart-readings/p179/capacity-a.json). Add 7,000 tons to 1,500 tons times the die, then round the sum upward to a multiple of 1,000 tons.

| Arrival | Die | Before rounding | Allowance | Unused after the original plan |
| --- | ---: | ---: | ---: | ---: |
| GT1 | 1 | 8,500 | 9,000 | 6,500 |
| GT2 | 2 | 10,000 | 10,000 | 8,900 |
| GT3 | 3 | 11,500 | 12,000 | 10,000 |

**Overall limit across lanes.** As an alternative GT3 plan, replace both original entries. In stage 1 send 10,000 stores points via lane `2` to Tripoli and 16,000 fuel points via lane `3` to Benghazi. Accept `10,000 + 16,000 ÷ 8 = 12,000` tons. Change only the fuel to 16,001 points. Reject the combined `12,000⅛` tons. Tripoli still handles 10,000 of 15,000 tons and Benghazi would handle 2,000⅛ of 2,500 tons. Both ports have spare capacity. Round only the allowance, preserving the fractional cargo weight.

The comparison verifies the capacity calculation for the stated dice. It leaves the setup roll-count assumption, Tobruk efficiency, port accounting interval, landing timing and replacement order window as described above.
