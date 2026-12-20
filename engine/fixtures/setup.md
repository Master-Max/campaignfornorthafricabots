# September III 1940 opening

The full §64.2–4 campaign begins on GT 1, OpStage 1 with Italian initiative through GT 1. This is a bounded opening for the full logistics rules. It excludes March 1941 and the §60.9 abstraction. No review or gate status changes.

| Owner | Land records | One front | Multiple fronts | Unexpanded group | Deferred (included) |
|---|---:|---:|---:|---:|---:|
| Axis | 106 | 87 | 15 | 4 | 14 |
| Commonwealth | 55 | 52 | 3 | 0 | 12 |
| Total | 161 | 139 | 18 | 4 | 26 |

Of 135 opening records, 89 have a fixed hex, 11 a box, 10 a city choice, 24 an area restriction and one a disputed location. Of the 139 sole matches, 74 have a fixed hex, including attached units. Ten matches have paired guide and front readings at C3920. The remaining 129 are provisional. No count establishes independent movement or stacking strength.

## C3920 at GT1 Stage 1

The Axis seat can look up the [ten Pescatori fronts](../../data/counters/readings/s02-libyan/assessment.json) and one extra attachment in the [opening roster](libyan-opening.md). The division HQ `s02-r03-c05` and artillery regiment `s02-r04-c04` both read `2 Libyan`. The other regiment with that label, `s02-r02-c06`, belongs to Sibille at C4020 and is outside this expansion.

For the ten [p. 148 entries](../../data/chart-readings/p148/assessment.json), `formation` names the immediate assigned parent under §4.45. The independent division HQ has none. Before any §59.2 regrouping, §4.25 attaches the six battalions to their respective regimental HQs and both HQs and artillery to the division. The separate `attached_to` field follows these links under §19.14. IX(L) retains `Trvli/LTC` as its assignment and attaches directly to the division. Its `catalog` front remains provisional. The [p. 149 extract, line 11](../../data/charts/text/149.txt) supplies the nine CV33s missing from the attachment row. The Bardia detachment adds no second tank unit.

All eleven records start under **one** division counter. One unassigned pool at C3920 holds 15 Light and 15 Medium points. The two appended columns `code` and `deployed_toe` record the [checked unit codes and strengths on pp. 169–170](../../data/chart-readings/p169/assessment.json) while preserving literal N and the printed weapon lists. Each infantry battalion has five points. Each regimental HQ has one 65/17 and the artillery regiment holds nine 75/27 and three 100/17 together. The division HQ has one point. Other rows retain dashes in both new columns. This setup grants no separate deployment, movement, truck duty, tank CPA or augmentation.

## Reproduce

Run from the repository root.

```sh
.venv/bin/python -m campaign.campaign_setup
.venv/bin/python -m unittest tests.test_campaign_setup
cargo test --manifest-path engine/Cargo.toml --locked --offline --lib setup::
```

The [generator](../../ingestion/campaign_setup.py) joins [scenario text](../../data/rules/scenarios.txt), [locations](../../data/locations.csv), [fronts](../../data/semantic/counters.jsonl), the [September tables](../../docs/september-formations.md), [p114](../../data/charts/text/114.txt) and selected OA readings. The tests check byte regeneration and all ten [prior candidates](roster.tsv). The trusted host constructs `Setup::opening()` and binds the authenticated side to each read or proposal. Give the policy only its `setup.seat(authenticated_side)` view. `owned()` includes unresolved records. `find()` looks up a sole candidate, with identical errors for ambiguous, absent and opposing IDs. `choose_city()` validates an owner's proposed address only. The host submits the chosen front and address through `setup.city_planner(authenticated_side).propose(front, hex)`. The owner can inspect or revise a selection through `proposed_city(front)` and a new proposal. A rejected proposal leaves the earlier choice intact. Replay accepted proposals in order on a fresh opening. This never finalizes deployment or bypasses §59.2 stacking and organization checks.

The §60.41 matrix has 36 allowed and 44 disallowed pairs across ten sole provisional fronts and eight city hexes. Five Alexandria records can each choose E3613 or E3714. Four Cairo records use the five Cairo hexes. The 6th Australian Division may also choose Helwan E1430 and remains in training. The proposals leave all printed alternatives and truck pools unchanged.

- [Land](setup.tsv) uses source names as logical keys. Physical IDs remain strings. Catalog faction denotes the counter group, including the Indian-colored Welch counter. The 2NZ Cv front retains its p46 §5A correction in the catalog. No mark or capability is assigned here. A dash for TOE means no supported value in this slice. Literal N is preserved.
- D denotes initial availability. §4.45 uses OpStage/GT, the reverse of p114. Polish Brigade at 3/1 is deferred even though it arrives in the opening week. The 14 Sirte rows at 3/10 agree with [p145](../../data/charts/text/145.txt), GT 10 OpStage 3, November IV 1940. §§20.14–15 give Cairo and Tripoli as normal entries. No future Benghazi diversion, withdrawal or arrival execution is decided here.
- [First-line trucks](setup-trucks.tsv) are 25 unassigned §59.42 pools. Axis totals in light, medium and heavy order are 55, 260 and 45, Commonwealth 30, 125 and 22. The [loader](../src/setup.rs) also gives each side its §60.34 or §60.44 supplies, including unplaced and air pools, and exposes §60.7 construction. Supply dashes and absent water figures are not inferred quantities.

## Resolve before extending play

1. Compare same-label pieces against guide parent, symbol and stripe evidence. Keep the nine September duplicate-label rows open, including the 102 Trn conflicts. Check the 1st Libyan division HQ, IX(L), both 203s, the two British 7s, 16 Brigade and the Saharan, Soluch and Giaribub groups. Expand the latter groups from pp154 and 157 before assigning their individual counters. [P160](../../data/charts/text/160.txt) denies a divisional HQ for 3 CCNN, so its seven constituent records appear instead.
2. Expand the four remaining garrison groups from [p155](../../data/charts/text/155.txt) and [p156](../../data/charts/text/156.txt). Resolve B4827 in §60.31 versus A4827 in p155 and the register before placing Benghazi or its dump. Reconcile Aresca's “except XX” with [p149](../../data/charts/text/149.txt) before assigning additional tank battalions. The “Anywhere in Libya” line repeats XXI Cp and 4/1AR. One of each is retained pending comparison with p159 and September item 111, which mentions only XXI Cp.
3. Check additional OA and reinforcement rows against both tracks. Current pages are extracted readings, including OCR. Formation membership is partial. The 7th Armored group at D3612 excludes the six named detachments under §60.41 and the later 7 Mtr redesignation. At D3714, §60.41 lists the Selby HQ with three attachments. [September 010](../../data/external/sep1979-crosswalk.json) assigns 1st Buffs and 1st Hampshire to the Matruh Garrison at setup despite the [p121](../../data/charts/text/121.txt) prohibition on assignments. [P122](../../data/charts/text/122.txt) lists both as unassigned with D and N. The two amendments use the formation field only. Neither attachment nor movement permission follows from this assignment. The HQ movement restriction remains for downstream rules. The 6th Australian Division starts in training with the three listed exclusions deferred.
4. Integrate area geography, stacking, regrouping, truck assignment, second/third lines, loaded supplies, mobile and dummy dump restrictions, repairs, broken vehicles and Autoblinda options. Air, fleet, shipping, convoy planning, subsequent schedules and victory require separate work. Preserve September items 109–113 and settle the fleet text before using it.
