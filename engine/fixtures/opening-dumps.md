# September 1940 supply dump placements

Blind examples for the full campaign before GT1 Stage 1. [§§64.2–4](../../data/rules/scenarios.md#rule-64-2) import the §60 opening. Use detailed Logistics. The inputs below vary only placement and distribution. They spend no §24.9 construction points and draw no dice. Stocks are ordered **ammunition, fuel, stores, water**. Zero in a sum means no contribution from a dash or an absent water column. Keep the printed distinctions in the evidence.

## One deployment

Use the [§60.41](../../data/rules/scenarios.md#rule-60-41) fixed Commonwealth positions. Keep all discretionary Commonwealth units, including air support and convoy trucks, farther than four hexes from these Axis choices. Put any discretionary Commonwealth forces needed for this example well east of the frontier. The table exercises the full listed complement of movable dumps in [§60.34](../../data/rules/scenarios.md#rule-60-34) and [§60.44](../../data/rules/scenarios.md#rule-60-44).

| Side | Private assignment | Hex | Contribution | Site evidence |
| --- | --- | --- | --- | --- |
| Axis | Dump 1 | `C4807` | 1000, 1500, 1500, 200 | Tobruk, major city and landing strip, nearest fixed Commonwealth unit 19 hexes away |
| Axis | Dump 2 | `C3015` | 1000, 1500, 1000, 200 | Five hexes west of the 11th Hussars, fits even the Other Terrain row |
| Axis | Dummy | `C3111` | 0, 0, 0, 0 | El Cuasc, minimum distance 10 |
| Axis | Dummy | `C3714` | 0, 0, 0, 0 | Gabr Saleh, minimum distance 7 |
| Commonwealth | Dump I | `C3427` | 500, 750, 500, 0 | Sofafi, Egypt on C |
| Commonwealth | Dummy | `D3115` | 0, 0, 0, 0 | Minqar Qaim, Egypt on D |

The Axis movable subtotal is **2000, 3000, 2500, 400**. Keep the named packets intact. A third Axis dummy, a second Commonwealth dummy, reuse of a packet, or one point in a dummy has no source. Do not infer a right to split a named dump from permission to distribute air supplies. The wording “may be placed” does not specify a forfeiture procedure for unused markers. This example uses all of them.

[§60.5](../../data/rules/scenarios.md#rule-60-5) supplies the facility list and opening ownership. [Map points](../../data/features/points.jsonl) on pp. 190–191 identify the sites at records 85, 88, 92, 113 and 121. The p. 73 [location table](../../data/locations.csv) independently identifies Tobruk. Use the [hex records](../../data/semantic/hexes.jsonl) for adjacency. The [observed frontier](../../data/features/observations/landforms.jsonl) on p. 190 runs between `C3019` and `C3020` (record 436), `C3119` and `C3120` (438), and `C4020` and `C4021` (490). The west/east reading agrees with the Italian Fort Maddalena garrison and Commonwealth Hussars in §§60.31, 60.41. The [border interpretation](../../docs/landforms.md) and [point identifications](../../docs/points.md) remain provisional. A missing feature row alone cannot establish terrain or country.

## Distance and location changes

Count hex steps, excluding the origin and including the destination, as in the [p. 72 distance note](../../data/rulebook/rulebook.md#chart-37-42). These examples use actual adjacent cells. Neither road cost nor the suggested truck spacing in §54.16 changes the count.

- Follow `C3020 → C3019 → C3018 → C3017 → C3016 → C3015` west, [hex records](../../data/semantic/hexes.jsonl) 4024–4019. The fourth step is forbidden for either Axis real dump or dummy. The fifth clears the exclusion. For `C3015`, distances to `C4131 C3926 C3922 C3721 C3520 C3320 C3020` in that order are **21, 15, 11, 9, 7, 6, 5**. Swap Dump 2 with the dummy at `C3111` to exercise both roles at five.
- Bardia `C4321 → C4221 → C4122 → C4022 → C3922` is exactly four. Retain the fixed Bardia **100, 1000, 200, 0**. Reject an extra movable real dump there. The §60.34 asterisk qualifies only the two marked rows and two dummies.
- Move one Axis dummy to `C4017`. Its closest fixed Commonwealth positions are five away. With no nearer Commonwealth unit this passes. Now place an eligible Commonwealth air-facility truck at Sollum `C4021` (§§59.43, 60.43, 60.5). Four steps west via `C4020 C4019 C4018` reach `C4017`, so the same placement fails. [§§3.1, 3.21](../../data/rules/land.md#rule-3-1) include CP-capable trucks as units. An empty airstrip or dump marker alone is informational (§4.24).
- Axis `C3427` fails country even though the nearest fixed Commonwealth unit is five away. Axis `B4921` fails sheet even in Libya. Commonwealth `C3111` fails country and `E3613` fails sheet even in Egypt. Commonwealth Dump I at `C3020` passes despite the adjacent Italian garrison at `C3019`. The four-hex restriction belongs only to the Axis. Do not use the same sheet letter as a substitute for checking Egypt or Libya.

## Inventory, mergers and capacity

Apply [§§59.51–54](../../data/rules/scenarios.md#rule-59-51), [§§36.17, 36.2–5](../../data/rules/air.md#rule-36-17) and [§54.1](../../data/rules/logistics.md#rule-54-1). Air facilities already have a dump, even with no aircraft or allocated air points. A dummy fails at `C4507` (airfield), `C4108` (strip) or `D3323` (strip) on the corresponding side even when the facility has zero stock. No air allocation may go to an off-map facility, including a Tripoli box or Abu Seier. Keep the fixed Tripoli box supplies separate.

1. Give all Axis air supplies to El Adem `C4507`, **1200, 850, 100, 100**. At Tobruk combine its fixed **200, 2000, 500, 0** and Dump 1 in the strip's single dump, **1200, 3500, 2000, 200**. Keep `A4827` Benghazi, `B5925` Derna, `C4321` Bardia and `C0716` fixed. The finite Axis on-map sum including air is **3700, 7400, 3500, 500**. Adding Tripoli's fixed **250, 5000, 250, 0** once gives **3950, 12400, 3750, 500**.
2. Allocate all Commonwealth air supplies **200, 250, 50, 0** to the Sidi Barrani strip `C4131`. Combined with **250, 500, 100, 0**, this gives **450, 750, 150, 0**. Move Dump I here instead of Sofafi to obtain **950, 1500, 650, 0** in one dump. The finite Commonwealth sum stays **1950, 4500, 4650, 0** including the printed Matruh row. Exclude unlimited bases (§§60.44, 57.0), wells and additional starting truck loads (§59.45) from these sums.
3. As a separate variant, move Dump 1 from Tobruk to El Adem. The resulting **2200, 2350, 1600, 300** fits Village and exceeds Other Terrain in both ammunition and stores. Record 109 of the point file reads `village_bir` and §60.5 names El Adem. Use this as a conditional Village example pending classification. At a confirmed Other Terrain site Dump 2 exactly fills stores and Dump 1 exceeds stores by 500. The inferred clear fill at `C3015` alone cannot prove absence of a village.
4. A merger preserves each component once. The [§36.17](../../data/rules/air.md#rule-36-17) SGSU access and player-judged land emergency clause still matter. The text does not expressly settle ordinary land access to the ground contribution after a merger. Preserve that question separately from the arithmetic. Neither §59.52 nor §54.1 explicitly resolves stacking two discretionary markers at a non-facility. The examples avoid that choice.

The [p. 109 chart](../../data/chart-readings/p109/a.json) is printed **54.12** although §54.13 points to it. The [chart comparison](../../data/chart-readings/p109/assessment.json) records agreement. Maximums apply by commodity. Major City and Tunis/Tripoli are unlimited, Village **2500, 8000, 3000, 1000**, Other Terrain **1500, 5000, 1000, 1000**, Non-Dump **50, 0, 50, 0**. A dummy holds nothing. The Non-Dump row gives it no allowance.

**Unresolved opening conflict.** §60.44 explicitly gives `D3714` Mersa Matruh **1000, 3000, 4000, 0** and §60.5 puts an airfield there. The p. 73 major-city flag is zero. The p. 191 point at record 132 is `village_bir`. Even Village falls 1000 stores short. Preserve the printed row and report the conflict. A strict capacity check blocks the printed setup, while an exception for fixed opening stock leaves a further question about allowing additions there. No example relies on such an addition. The [scenario text check](../../data/rule-corrections/notes/076-080.md) and [September leads](../../data/external/september-1979.json) supply no replacement quantity.

## Opposing observations

Keep the numbered marker at each physical site the same between paired openings. Swap the Commonwealth real and dummy between `C3427` and `D3115`, or the Axis Dump 2 and dummy between `C3015` and `C3111`. Both assignments fit even Other Terrain. The owner's supply records must change. The opponent can inspect the same visible stacks, locations and printed marker IDs in both runs. No private packet label, dummy bit, stock, allocation history or status-dependent ordering should distinguish them. The printed scenario and visible geography may permit deductions.

The [p. 45 addendum §§3.6–3.62](../../data/rules/land.md#addendum-3-6), §§4.24, 4.54–55 and §§54.12, 54.15 separate counter inspection from private bookkeeping. Outside setup, ordinary enemy entry, bombing or strafing reveals and removes the dummy. Merely looking at a stack does neither. Handle the specific surviving-raider timing in §27.56 separately. Reject an invalid change without moving the old marker, altering its private contents or exposing a failed private proposal to the opponent. Replaying the same inputs should reconstruct both private records and the same opposing observations.
