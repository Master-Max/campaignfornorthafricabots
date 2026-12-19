# Paper log sheets

The [form catalog](../data/logs/forms.json) describes 2,584 writable areas across the 13 forms listed on the cover. Choose the original upright scan or a native SVG reconstruction with editable labels and ruled geometry. Each [blank SVG](../assets/logs/) contains a named rectangle for every writable field. See the [source comparison](../review-logs.html), [example history](../data/logs/example.json) and [filled example](../assets/logs/example.svg). All example values are illustrative.

## Recording and reviewing entries

Run these commands from the repository root. Each file holds one physical sheet. Use another file for additional sheets.

```sh
.venv/bin/python -m campaign.logs list
.venv/bin/python -m campaign.logs fields vehicle-repair
.venv/bin/python -m campaign.logs new vehicle-repair build/workshop.json
.venv/bin/python -m campaign.logs append build/workshop.json --actor Clerk --turn 1 --stage A \
  --set 'vehicles.01.location=Workshop A' --set 'vehicles.01.type=Light truck' \
  --set vehicles.01.count=3 --set vehicles.01.state=Inspection --note 'Check the count.'
.venv/bin/python -m campaign.logs append build/workshop.json --actor Reviewer \
  --set vehicles.01.count=2 --note 'Count corrected from three to two.'
.venv/bin/python -m campaign.logs review build/workshop.json
.venv/bin/python -m campaign.logs render build/workshop.json build/workshop.svg
.venv/bin/python -m campaign.logs render build/workshop.json build/original.svg --background scan
```

`new` refuses to overwrite existing files. An entry requires an actor and at least one field change or note. A timestamp with time zone is recorded automatically. Turn and stage are optional. Use `--set key=` to clear text. Use `true` or `false` for fuel and ready checkboxes. Use a new entry for corrections so earlier readings remain visible. Review reports the full entry history and current values. The original paper Notes box, where present, is a separate field named `notes`. Timestamped notes appear beneath the sheet, along with any text too long to fit a box.

## Programmatic access

```python
from campaign import logs

sheet = logs.new("squadron")
sheet = logs.append(sheet, actor="Example clerk", turn=1, stage="A",
                    values={"sgsu_01.01.pilot": "J", "sgsu_01.01.ready": True},
                    note="Example entry for the first printed aircraft ID.")
logs.save(sheet, "build/aircraft.json")
assert logs.current(logs.load("build/aircraft.json"))["sgsu_01.01.ready"]
svg = logs.render(sheet)
```

`logs.forms()` maps form IDs to their specifications. `append` returns a new object. A change to the same field supersedes the previous value in append order. Serialized text fields preserve leading zeros. Checks are JSON booleans. A single writer should own each file. Atomic replacement prevents a partially written file, while competing writers could still overwrite one another. Validation checks shape, field names and text or checkbox types. No game rules, calculations or simulation are applied.

## Field layout

Named boxes use top-left SVG coordinates in the order x, y, width, height. Repeated groups use two-digit, one-based row IDs. The printed labels and grid lines remain authoritative. Geometry and field names were assigned manually. The printed air target strip is unruled and was divided into one entry per mission. The two infantry reserve truck spaces are identified positionally. Generic open boxes accept free text.

| Form ID | PDF | Layout |
|---|---:|---|
| armored-division | 180 | HQ, 21 maneuver/support slots, 6 augmentation slots, combat, trucks, supplies and notes |
| infantry-division | 180 | HQ, 12 maneuver, 11 support, 4 augmentation, combat, trucks, supplies and notes |
| truck-control | 180 | 11 truck rows, 33 cargo lines and 11 empty-truck rows. Lines 1–3 belong to truck 1, 4–6 to truck 2 and so on |
| supply-summary | 180 | Requirements, page and 7 availability rows |
| supply-requisition | 180 | 7 requests |
| field-commander | 181 | Stores, 15 units and 2 rows of 3 open boxes |
| brigade | 181 | 8 elements, 4 support slots, trucks, supplies, combat and notes |
| vehicle-repair | 181 | 21 vehicles or groups |
| naval-convoy | 181 | 24 convoys |
| pow | 181 | 6 camps and 14 guard/prisoner marker pairs |
| squadron | 181 | Six SGSU blocks, 24 aircraft each in the upper three and 18 each in the lower three |
| air-mission | 181 | 25 missions, each with a target, type and 25 base-of-origin cells |
| supply-dump | 181 | 12 dumps |

## Rebuilding

The default native background uses editable text, boxes and lines. Embedded Tinos, Arimo and Jost approximate the original typography. They are substitutes, and some lettering or spacing differs. The native template uses the same measured field layout as the scan option.

Use `render(sheet, background="scan")` or `--background scan` for the printed artwork. This option reads the original PDF at 240 dpi on demand, rotates the panel into reading direction and embeds a lossless PNG. It separates summary and requisition before adding entries. The scan retains the original lettering and paper imperfections. Entries and notes remain editable SVG text with either option. Rebuild the templates and sample from the repository root.

```sh
.venv/bin/python -m campaign.log_build source/CampaignNorthAfrica.pdf
.venv/bin/python -m campaign.log_review
.venv/bin/python -m unittest tests.test_logs
```
