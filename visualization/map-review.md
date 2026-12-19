# Checking map extraction

Open the [five local comparisons](map-review.html), [whole grid](../assets/map/reconstructed.svg) or [coverage and excluded readings](../data/features/coverage.json). These are provisional source checks for S04–S05. No completeness, absence or independent acceptance follows from a drawing or a passing test.

Run from the repository root. The command without arguments rebuilds all three deliverables after feature edits, including new batches under `data/features/observations/*.jsonl`.

```sh
.venv/bin/python -m campaign.map_review
.venv/bin/python -m unittest tests.test_map_review
.venv/bin/python -m campaign.map_review A1934
.venv/bin/python -m campaign.map_review B1901 --radius 1 --side A2033 --export build/join-review
```

Lookup accepts aliases and returns incident records in either direction. Export writes untouched registered pixels in `source.png`, a copy with canonical labels and optional opposing side pointers in `labeled.png`, a nominally aligned `reconstructed.svg`, and `records.json` with pages, source line references, excluded readings and clipped margin cells including their incident records. Radius is 0–12. Start a blind check from the untouched crop. Use the labeled copy to resolve addresses. Compare against the reconstruction afterward and retain discrepancies. At a join consult both original pages using the [registration guide](../ingestion/stitch.md). M identifiers are synthetic.

## Current coverage and gaps

The grid draws **31 of 32 legend categories**. A single candidate can represent a category. This count says nothing about the share of printed marks recovered or their accuracy. Off-map airbases remain in the separate [box inventory](../data/features/point-boxes.csv). Of 7,079 cells, 6,920 have no point symbol recorded. Of 20,740 shared sides, 16,532 have no mark recorded. These gaps remain unknown.

The [coverage report](../data/features/coverage.json) counts 4,641 distinct marks. Of these, 4,339 are candidates, 301 are direct observations and one is disputed (the E3714 anchor). Neither the 6,999 inferred terrain fills nor the two conflicting seam readings at B5501 and C4501 are resolved by drawing the whole grid.

- [Landforms](../docs/landforms.md) contributes 1,183 records. Use `scan_id` for printed addresses. For slopes, ridges and escarpments, `ink_faces` reports which side shows ink. Elevation remains unresolved. The sheet C border identification is provisional.
- [Waterways](../docs/waterways.md) contributes 1,038 candidates alongside the three [earlier wadi observations](../docs/relief.md). Sheet E wadi detections were withheld because rail and river margins produced misleading green marks. Inspect curved channels, overprints and joins on the original scans.
- All 37 readings in the [first Nile batch](../data/features/observations/luna-nile.jsonl) remain quarantined for misplaced features. The report preserves their references and exclusion reasons. The new waterway candidates were extracted separately.

## What to check in the samples

- Tobruk has a curved blue rail approach and a road turning southeast. The drawing misses the rail and shows uncertain dotted connections. The coast flag cannot reproduce the shoreline or its cliffs.
- Cairo has a broad blue channel between city blocks, bridges and multiple overprinted routes. Check the new major-river candidate at E1829/E1830 against both banks. The drawing omits the quarantined batch.
- At A1934/B1901 the diagonal track can be compared across the join. Adjacent green and brown edge shading is incomplete. One registered view cannot confirm both original addresses.
- In Malta check the printed airfield numerals and the nearby alighting symbol. The simplified badges omit numerals, and coast fills omit the inset’s shoreline.
- At A0106 three recorded wadi sides provide a local check. The sheet margin cuts off the surrounding area. No other side is cleared by this sample.

## Accounting

The projection reads only IDs and axial coordinates from the atlas. Semantic records supply representative fills, names and disagreement flags. Point names supplement missing names. Place-level summary flags remain in lookup because a printed symbol can be in another cell. Marks combine identical kind and unordered canonical endpoints, retaining every source reference. Disputed takes visual priority over observed, then candidate. Different kinds can share a crossing. The renderer makes no inference about escarpment direction. See the [p188 legend](../source/CampaignNorthAfrica.pdf#page=188) and [map conventions](../game/map.md).

The denominator counts the 32 printed key headings, including one for off-map airbases. Off-map boxes are separate in [point-boxes.csv](../data/features/point-boxes.csv). Unknown transport is outside the legend. Relief ink leads are excluded. Every feature row is either represented or listed with an exclusion reason. The gap totals count cells and shared sides without marks, not verified absences. Recheck new observations against both endpoints and inspect the exclusion list on every rebuild.
