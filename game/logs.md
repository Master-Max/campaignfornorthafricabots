# Reading a paper log field

Use the form ID and exact field ID from the [catalog](../data/logs/forms.json). Preserve leading zeros in row numbers. Omit the field to see the whole form grouped by purpose. The [original panels](../source/CampaignNorthAfrica.pdf#page=180) and [six independent comparisons](../visualization/logs.md#s07-review-scope) cover 13 forms with 2,332 text areas and 252 checkboxes.

```sh
.venv/bin/python -m campaign.logs source truck-control cargo.03.fuel
.venv/bin/python -m campaign.logs source squadron sgsu_06.18.ready
.venv/bin/python -m campaign.logs source supply-summary
```

For example, `cargo.03.fuel` is the third line of truck row 01 under “Trucks with” fuel. The entry convention is unclear. The `supply-dump` field `dumps.01.fuel` holds Fuel Points. [§49.0](../data/rulebook/rulebook.md#rule-49-0) recommends recording level changes immediately and refers to a Truck Convoy Sheet. The exact place for that quantity on the printed truck panel remains open.

## Reading the result

`campaign.logs.source(form, field=None)` returns the same JSON structure. It reads the [requested form](../data/logs/field-sources/), common guidance and any shared TOE families. It opens no player records, other forms, images, rules or catalog. Use `campaign.logs fields FORM` for catalog labels and coordinates.

- `scan`, `panel` and `review` locate the paper evidence. Read `scope.rules`, the form’s `rules` and any extra field `rules` together as anchors in the [rulebook](../data/rulebook/rulebook.md). Compare the [§4.5 readings](../data/evidence/annotations/record-keeping.json) and [independent review](../docs/record-keeping-review.md). The `september` IDs point separately to the [later print comparison](../docs/september-scan.md). Its corrections have not been merged into the original text.
- `field.id` names one catalog entry. A form query returns `families` and `field_count`. Each family lists exact IDs or inclusive ranges such as `missions.{01-25}.base_{01-25}`. Repeated ranges vary independently. Row counts describe one copy.
- `basis` distinguishes a printed heading, symbol, positional subdivision, inferred label, unlabelled area or conflict. Read `issue`, form `issues` and `unmapped` for limitations and material without its own field. A printed heading alone cannot establish every detail of an entry.
- `unit` describes a supported measure. A null unit covers nonquantities and cases without an established measure. `timing` identifies the activity or interval. A null value leaves timing open at that level. A phase reference alone creates no editing deadline.

## What the sheets leave open

| Paper comparison | Keep separate |
|---|---|
| [Field Commander](../data/logs/reviews/field-commander.md) | The print says Breakdown Points. [§4.52](../data/rulebook/rulebook.md#rule-4-52) describes Barrage with no matching column. The left Stores space and six bottom boxes lack individual labels. |
| [Land units](../data/logs/reviews/land-units.md) | Brigade group names and truck row order are interpretations. Every fourth infantry maneuver box is an equation result. The two bottom truck positions share a heading. A detached assigned unit retains its place. |
| [Vehicles](../data/logs/reviews/vehicles.md) | The repair sheet’s upper line has no ID or known use. [§22.11](../data/rulebook/rulebook.md#rule-22-11) covers eligibility and [§22.12](../data/rulebook/rulebook.md#rule-22-12) supplies the timing cited under §22.11 in the review. [Partial towing](../data/rulebook/rulebook.md#addendum-21-63) calls for an additional marker and a sheet adjustment. |
| [Air](../data/logs/reviews/air.md) | The lower three blocks stop at 18 rows. Actual capacity varies. The mission target strip has no printed row lines and the base grid gives no convention for linking a contributing squadron. |
| [Convoys and POWs](../data/logs/reviews/convoy-pow.md) | Arrival, cargo plan and unloading are distinct. Infantry and Other are Replacement Points. Origin refers to guards. September item 062 changes the moving guard ratio in [§28.17](../data/rulebook/rulebook.md#rule-28-17) separately from the camp requirement. |
| [Supplies](../data/logs/reviews/supplies.md) | Keep requests, stock and forecasts distinct. Weekly Stores differ from stage needs. The Forces Supply Summary has no incoming column to establish equivalence to [§4.55](../data/rulebook/rulebook.md#rule-4-55)’s General Supply Net Sheet. |

[§4.51](../data/rulebook/rulebook.md#rule-4-51) groups customary users for presentation. [Limited intelligence](../data/rulebook/rulebook.md#addendum-3-6) and `visibility_evidence` identify specific limits and exceptions. Full per-field permissions, which copy prevails, handoffs, a general update deadline and retention remain unknown. These mappings grant no access and certify no gameplay quantities.

## Entries and history

The three TOE sheets have a paper `notes` field. Other open boxes retain their own IDs. The digital `--note` belongs to an entry and may contain private information. **Review and rendered output include these notes.** Files provide no access controls. [Entry history](../visualization/logs.md#recording-and-reviewing-entries) preserves corrections in append order. Empty text and false checks disappear from `current()`. Check the history to distinguish a cleared value from an untouched field. Neither implies zero.

Run `.venv/bin/python -m unittest tests.test_log_sources tests.test_logs` after edits. `campaign.logs.validate_sources()` compares all IDs, field types, titles, panels and pages with the independent catalog. Duplicate matches and missing or extra fields fail validation. This checks coverage. Interpretation and the S07 gate remain open.
