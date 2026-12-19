# S07 independent source review: truck control and vehicle repair

2026-12-19. Scope: original [PDF p. 180](../../../source/CampaignNorthAfrica.pdf#page=180) panel 010 and [p. 181](../../../source/CampaignNorthAfrica.pdf#page=181) panel 111. I rendered and read both panels before comparing [forms.json](../forms.json), the corresponding [truck SVG](../../../assets/logs/truck-control.svg) and [repair SVG](../../../assets/logs/vehicle-repair.svg), and the rulebook. This is source review, not S07 or G1 acceptance. The rulebook remains subject to reconciliation.

## Print and catalog comparison

The Truck and Major End Items Control Sheet has **11 large rows**, each with Hex Nr., CP’s Expended and Truck Nr.; the middle is divided into **three lines per row** under Total Truck Pts. Light, Medium, Heavy; Ammunition, Fuel, Stores and Water each “Trucks with”; and Combat Arms & Prisoners. The three Empty Trucks columns Light, Med, Heavy span each large row. Thus 33 large-row identifier cells, 264 middle cells and 33 empty cells make **330 writable areas**. There is no printed Notes box. The catalog and SVG contain all 330 IDs:

| Print | IDs | Count |
|---|---|---:|
| 11 rows, hex, CP, truck number | `trucks.01`–`trucks.11`, each `.hex`, `.cp_expended`, `.number` | 33 |
| 33 lines, three truck types and five cargo columns | `cargo.01`–`cargo.33`, each `.light`, `.medium`, `.heavy`, `.ammo`, `.fuel`, `.stores`, `.water`, `.combat_arms_prisoners` | 264 |
| 11 rows, empty light, medium, heavy | `empty.01`–`empty.11`, each `.light`, `.medium`, `.heavy` | 33 |

Cargo lines 01–03 belong to truck row 01, continuing by threes through 31–33 in row 11. Printed capacity key by light/medium/heavy: ammunition **2/4/8**, fuel **50/120/250**, stores **6/15/30**, water **40/100/200**, infantry **½/1/2**, guns **na/1/1**. These are printed reference values, not writable fields; “na” is not zero. The SVG carries the key and headings. The catalog's `.ammo`, `.fuel`, `.stores`, `.water` names do not themselves convey the printed “Trucks with” qualification; they should not be assumed to be quantities of supplies. No omitted or extra bounded field identified. Geometry and type are approximations, not pixel certification.

The Vehicle Repair Control Sheet has **21 rows** with four columns: Vehicle Location, Vehicle Type, Nr. of Vehicles, State: **84 writable cells**. `vehicles.01`–`vehicles.21`, each `.location`, `.type`, `.count`, `.state`, cover them in order in the catalog and SVG. The horizontal line above the headers is an unlabeled line; its intended use is unknown and it has no field ID. No separate Notes box is printed. No row or label discrepancy identified. Copies may be made, so printed rows are not a game-wide limit.

## Meaning and limits of authority

§4.5 (PDF p. 10) permits copies or alternative record methods and discusses keeping vital information secret. The group assignments are presentation rather than exclusive access rules (§4.51). §4.53 assigns repair records to the rear area commander and says that commander usually has a truck sheet; §4.55 assigns truck convoy records to the logistics commander, including truck types, loads, empty trucks and exchanged items. §53.12 (p. 69) says second-line truck counters are tracked on this sheet and move in the Truck Convoy Movement Segment; §53.13 describes third-line trucks as similar. §14.54 and §§21.4–21.5 and 22.1 concern destroyed and broken-down vehicles, towing and repair; §22.11 specifies repairs in the phasing player's Repair Phase of each Operations Stage. These references support recording vehicle location, type, count and condition, but do not specify an update instant for every field.

The quantities on these forms are player-maintained records, not evidence that this particular digital file supersedes other records. The rules cited do not define precedence for inconsistent copies, a complete teammate/opponent access matrix, handoffs, or every change and correction time. Those remain unknown. Capacity key units and interactions with other truck rules require separate S03/S14 verification; do not infer gameplay resolution from this sheet alone. §4.5's general secrecy supports caution but does not settle individual field permissions.

The [source register](../../../ingestion/sources.md) distinguishes the supplied scan and at-press addenda from later September material. No later correction is adopted here; absence of a specific indexed correction would not prove none exists. Interpretations and any later-source conflicts remain open.

## Round-trip check

Using `campaign.logs` in separate temporary directories for both forms, saved `trucks.01.number` and `vehicles.01.count` as `001`, reloaded, appended corrections to `002` with separate initial and correction notes, saved and reloaded again. Both retained the corrected string, both historical values and both notes in two entries. Temporary files were removed. This verifies persistence and correction history, not visual fit, access control or gameplay authority.
