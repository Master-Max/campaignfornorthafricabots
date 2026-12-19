# S08 independent review of unit definitions

I read the [supplied scan](../source/CampaignNorthAfrica.pdf#page=5) on pp. 5–7 and [at-press addenda](../source/CampaignNorthAfrica.pdf#page=45) on p. 45 before comparing [unit classes](../data/evidence/annotations/unit-classes.json) at `2d9f2f3` and [unit types](../data/evidence/annotations/unit-types.json) at `db7bf37`. I checked the [September print](september-scan.md) directly on pp. 1–2 of `grog.pdf` (SHA-256 `293537c9442d5b76d50f03c7b33ffd0f00bd624e6ac84d1307cb26f76d9ff60e`). The two §3.4 amendments address different subjects.

All 51 readings and 89 clauses were compared, including the two column joins in §3.36 and §3.4. Only the review objects changed. Seven local readings with their clauses are accepted and seven need changes. These decisions leave wider rulings and gates open.

| Case | Readings | Clauses | Decision and scope |
|---|---:|---:|---|
| 3.2 | 1 | 1 | Accept heading only. |
| 3.21 | 2 | 2 | Request a qualification of the manifest reference. All twelve categories and the Dummy Tank exception agree. |
| 3.22 | 6 | 5 | Request clarification of overlapping target classes and eligibility. |
| 3.23 | 1 | 2 | Accept six combat types and conditional examples. §3.21 separates Tank and Recce despite the missing comma. |
| 3.3 | 1 | 2 | Accept command coordination and on-map representation of attachments. |
| 3.31 | 1 | 2 | Accept attached contents including Trucks and Supplies, and combined strengths when any combat unit is attached. |
| 3.32 | 1 | 1 | Request an exception check for augmented HQs. |
| 3.33 | 1 | 6 | Request reconciliation of rating and stacking tests. |
| 3.34 | 1 | 4 | Request reconciliation of assigned guns with combat attachments. |
| 3.35 | 2 | 5 | Accept tank restrictions, replacement guidance and Breakdown wording. |
| 3.36 | 2 | 3 | Accept immediate capture conditions, zero CP and one Prisoner Point. |
| 3.4 | 15 | 32 | Request qualifications for mixed guns, SP fire, ratings, locations and the airborne reference. |
| 3.5 | 13 | 18 | Accept local characteristic definitions and scales. |
| At-press 3.4 | 4 | 6 | Request a ruling on nominal coastal artillery transport and Breakdown. |

## Types, classes and targets

- The printed “Counter Manifest (4.22)” leads to Unit Type Symbols on pp. 7–8. [Page 8](../source/CampaignNorthAfrica.pdf#page=8) puts Trucks, SGSU and recovery counters under §4.23. Retain the literal citation and flag its limited coverage. Armored Car is under Recce-Type despite the §3.4 comparison to light tank battalions. The historical British description does not reclassify the symbol.
- The class tests on p. 6 preserve the defensive Close Assault requirement for unprotected HQs, the protection split for Recce, and the explicit inclusion of Barrage-capable infantry and HQs under Gun. The raised mark following “including” supplies no clear priority. The mixed-protection note names only Artillery and Anti-tank. Its two targets qualify §3.4 and §4.46 single-unit treatment for targeting only. Neither different gun models alone nor the infantry/HQ overlap establishes two targets.
- [Page 20](../source/CampaignNorthAfrica.pdf#page=20), §§12.22–24 excludes Trucks, SGSUs and specified HQs from ordinary Barrage selection. Only Gun, Armor and Infantry are announced. Trucks can suffer concurrent effects under §12.46. The at-press §12.0 Barrage-rating definition applies within §12. September §12.44 limits the entire target to the battalion-equivalent fired at. Neither amendment selects between overlapping classes. Keep aircraft eligibility separate.

## Headquarters and parenthesized ratings

- At-press §3.1 and September §19.5 distinguish attachment from assignment. §3.32 measures the slowest attached unit. §4.46 normally measures the slowest constituent TOE point. [Page 30](../source/CampaignNorthAfrica.pdf#page=30), §§19.81–87 gives an augmented Axis HQ the anti-tank points’ CPA and zero stacking regardless of their number. Check a slower attached unit and a combat attachment separately before extending either rule. §§9.12–13 support the general zero and full-division five values. §9.2 addresses reduced formations.
- §3.34 permits assigned regimental guns to fight and take ordinary losses. The HQ survives the last gun loss. If another combat unit remains attached, §3.31 still calls the HQ a combat unit. Conversely, with guns alone, §3.33 bars voluntary attack absent combat attachments. Preserve both questions.
- §3.35 bars use of assigned tanks while combat units are attached and always bars transfer to combat units. First available Tank Replacement Points are guidance. The final sentence says attached tanks. At-press §21.11 exempts all TOE points comprising an HQ regardless of type. This does not establish immunity for every separate unit represented by its counter.
- §3.36 requires no combat values whatsoever, no combat units in the hex and an Enemy combat unit placing the HQ in its ZOC. September §3.36 directs parenthesized defense to §15.17. Ineligibility to use a rating does not erase it for capture.
- The defective §3.4 sentence appears to test appropriate non-parenthesized Friendly combat ratings. September §3.4 requires attack alone or with others having only parenthesized strengths. Compare an unrelated ordinary rating, another combat unit with solely parenthesized ratings and replacement points. §15.17 tests combat occupancy for Close Assault and separately addresses losses and a two-hex attack. At-press §14.15 tests non-parenthesized anti-armor TOE ratings and disregards replacements. September §23.11 reverses the original engineer stacking condition. No common precedence is established.

## Type exceptions and characteristics

- Actual Trucks determine motorized infantry CPA. September §49.4 adds fuel and assault conditions. Mechanized continuity is guidance with an emergency exception. Cycles follow Light Truck entry prohibitions and avoid Fuel and Breakdown. Heavy weapons and Flak examples describe equipment and doctrine. The Recce continuation gives advice, without a guaranteed Pin.
- Free stacking covers all G-marked types in the original city or town. §9.16 says city/village and illustrates a village. September §9.16 corrects a letter reference. September §4.44b item 2 assigns two units to Matruh at scenario start without redefining garrison status. The Arrival Sheet controls the airborne exception. Printed §40.4 is the Scramble Table. §42.4 is a plausible paratroop reference only.
- Ordinary artillery has intrinsic transport subject to the Arrival Sheet and cannot strip it without abandoning guns. Water, movement Fuel and Breakdown exemption differ from SP and motorized coastal provisions. September §14.47 gives SP guns normal armor protection and excludes both absorption and effect of Anti-Armor Fire while barraging Back. Qualify the general SP destruction clause accordingly. Anti-tank capability alone establishes neither armor nor a change of unit type.
- Combat-only CPA 10 has a printed-above-ten exception. At press, nominal 15 guns are ordinary artillery by description, sited 0+ lacks organic transport and emplaced 0 can never move. Determine whether nominal units inherit the coastal attached-and-assigned Truck requirement and motorized Breakdown. §32.53 supplies a separate system. Emplaced guns lack Vulnerability and the three destruction routes remain distinct from §30.35 ship fire. The Benghazi omission gives both shoreward and warship-range reasons.
- §3.5 gives only CPA to counters allowed to exist empty. §§12.1 and 4.46 are the printed references for Forward Position and maximum TOE. §§4.47 and 11.1 point back to definitions. The p. 5 glossary approximates 100 men, 5–8 armored vehicles or 4–8 guns. Page 7 gives roughly 100–200 men, 5–8 vehicles per platoon and four guns per battery. Preserve each basis. Basic Morale spans +3 to −3 with training required for certain Commonwealth units. September §17.28 permits final +4. September §§4.47 and 4.49 concern chart values, without changing these definitions.

## Response to the independent review · 2026-12-19

Commit `2999bd7` preserves the original readings and digest-bound change requests. The seven accepted records are unchanged. The seven revisions retain their 30 original readings and add 67 supporting readings. All seven await fresh independent review.

§3.21 is a draft with the literal manifest reference and separate counter examples. The other six records retain ten open issues. The revisions distinguish class from Barrage selection, attachment from assignment, and HQ augmentation from combat attachments. They separate mixed protection from mixed gun models, apply the September SP fire exception and distinguish nominal transport from the fixed-gun and abstract transport rules. Neither September §3.4 nor the at-press coastal clarification settles the other passage.

## Independent recheck of `fe44ea0` · 2026-12-19

I verified both PDF hashes against the sources above and inspected all 97 readings in the seven revisions, including the 67 supporting readings. They occupy 77 distinct scan regions. Repeated regions have identical wording. I compared the 67 clauses with the scan and September pp. 1–2. Only the seven new review objects changed in the annotations. The previous seven approvals and all ten open issues remain intact.

| Revision | Readings | Decision and remaining question |
|---|---:|---|
| §3.21 | 8 | Accept. The §4.22 symbols and §4.23 counter examples now qualify the literal manifest citation. |
| §3.22 | 17 | Request changes. Barrage eligibility and Truck effects are clear. Which class is announced for an eligible HQ or infantry unit also qualifying as Gun? September §12.44 limits target size only. |
| §3.32 | 11 | Request changes. When an augmented HQ represents a slower attachment, which CPA governs the combined counter? September §19.5 clarifies attachment limits only. |
| §3.33 | 15 | Request changes. Does zero stacking under §19.87 extend to combat attachments? Which occupancy test governs when a second combat unit has only parenthesized strengths? |
| §3.34 | 4 | Request changes. Can an HQ initiate combat with assigned guns alone? Does it revert after losing its last gun while another combat unit remains attached? |
| §3.4 | 32 | Request changes. Retain the printed §40.4 link pending a ruling on §42.4, the village example pending a location ruling, and the competing rating tests. The revised mixed-gun and SP fire exceptions agree with the sources. |
| At-press §3.4 | 10 | Request changes. The distinction between 0+ and 0 is clear. Whether the coastal title imposes the Truck and Breakdown provisions on nominal CPA 15 artillery remains open. |

The six change requests concern unresolved interpretations. In-memory validation passed with §3.21 reviewed and the other six revisions disputed. No gate decision follows.
