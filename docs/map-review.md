# Checking map extraction

Open the [five local comparisons](../map-review.html), [whole grid](../assets/map/reconstructed.svg) or [coverage and excluded readings](../data/features/coverage.json). These are provisional source checks for S04–S05. No completeness, absence or independent acceptance follows from a drawing or a passing test.

Run from the repository root. The command without arguments rebuilds all three deliverables after feature edits, including new batches under `data/features/observations/*.jsonl`.

```sh
.venv/bin/python -m campaign.map_review
.venv/bin/python -m unittest tests.test_map_review
.venv/bin/python -m campaign.map_review A1934
.venv/bin/python -m campaign.map_review B1901 --radius 1 --side A2033 --export build/join-review
```

Lookup accepts aliases and returns incident records in either direction. Export writes untouched registered pixels in `source.png`, a copy with canonical labels and optional opposing side pointers in `labeled.png`, a nominally aligned `reconstructed.svg`, and `records.json` with pages, source line references, excluded readings and clipped margin cells including their incident records. Radius is 0–12. Start a blind check from the untouched crop. Use the labeled copy to resolve addresses. Compare against the reconstruction afterward and retain discrepancies. At a join consult both original pages using the [registration guide](stitch.md). M identifiers are synthetic.

## What to check in the samples

- Tobruk has a curved blue rail approach and a road turning southeast. The drawing misses the rail and shows uncertain dotted connections. The coast flag cannot reproduce the shoreline or its cliffs.
- Cairo has a broad blue channel between city blocks, bridges and multiple overprinted routes. The first Nile batch contains misplaced addresses, including the central river. It is preserved in the report and withheld from the drawing until rechecked.
- At A1934/B1901 the diagonal track can be compared across the join. Adjacent green and brown edge shading is incomplete. One registered view cannot confirm both original addresses.
- In Malta check the printed airfield numerals and the nearby alighting symbol. The simplified badges omit numerals, and coast fills omit the inset’s shoreline.
- At A0106 three recorded wadi sides provide a local check. The sheet margin cuts off the surrounding area. No other side is cleared by this sample.

## Accounting

The projection reads only IDs and axial coordinates from the atlas. Semantic records supply representative fills, names and disagreement flags. Point names supplement missing names. Place-level summary flags remain in lookup because a printed symbol can be in another cell. Marks combine identical kind and unordered canonical endpoints, retaining every source reference. Disputed takes visual priority over observed, then candidate. Different kinds can share a crossing. The renderer makes no inference about escarpment direction. See the [p188 legend](../source/CampaignNorthAfrica.pdf#page=188) and [map conventions](map.md).

The denominator counts the 32 printed key headings, including one for off-map airbases. Off-map boxes are separate in [point-boxes.csv](../data/features/point-boxes.csv). Unknown transport is outside the legend. Relief ink leads are excluded. Every feature row is either represented or listed with an exclusion reason. The gap totals count cells and shared sides without marks, not verified absences. Recheck new observations against both endpoints and inspect the exclusion list on every rebuild.
