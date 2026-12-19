# Six clear crossings on sheet B

Place one motorized unit at B1219. All six destinations are empty. There are no
other units, enemy zones of control, overlays or weather modifiers. These are
fixture assumptions. The board supplies terrain entry costs only.

| Hex in travel order | Atlas axial (q, r) | Native north-up pixel center (x, y) | Cumulative half CP |
|---|---|---|---|
| B1219 | (57, −11) | (3635, 8371) | 0 |
| B1220 | (58, −11) | (3823, 8374) | 4 |
| B1221 | (59, −11) | (4014, 8374) | 8 |
| B1222 | (60, −11) | (4203, 8374) | 12 |
| B1223 | (61, −11) | (4392, 8374) | 16 |
| B1224 | (62, −11) | (4579, 8374) | 20 |
| B1225 | (63, −11) | (4768, 8374) | 24 |

## Source checks

- Checked the [original PDF](../../source/CampaignNorthAfrica.pdf#page=189)
  against the [SHA-256 manifest](../../data/chunks.json). On p. 189, rotate
  the embedded sheet B image 90° clockwise without resampling. The crop from
  (3475, 8211) to (4935, 8531), measured from the upper left, shows all seven
  printed numbers and complete hexes. Each matches the plain Clear swatch in
  the p. 188 terrain key. No symbols, road, track, rail, relief, watercourse
  or other feature appears in the seven cells or on the six shared sides.
- Compared [atlas](../../data/map/atlas.json) lines 1473–1479 and
  [semantic records](../../data/semantic/hexes.jsonl) lines 1472–1478.
  Each pair links east and reciprocally west. All seven are mainland cells
  with a single scan, no alias or terrain disagreement and no incident records
  in [feature data](../../data/features/). The archive still labels terrain
  inferred and unreviewed. This visual check covers only the listed route.
- [Land rules](../../data/rules/land.md#rule-8-13), PDF p. 14, §§8.13–8.14
  require consecutive movement and stopping on entry into enemy control.
  §§8.31–8.33 and 8.37 point to terrain entry and crossing costs. On
  [p. 70](../../source/CampaignNorthAfrica.pdf#page=70), §8.37, Clear row,
  Mot column, entry costs 2 CP. No shared side adds a charge. The origin
  costs nothing, so six entries cost 12 CP or 24 half CP in either direction.
  The separate Breakdown Value column is outside this calculation.
- The [addenda review](../../docs/terrain-movement-review.md) finds no
  applicable change on pp. 45–46. The September §8.37 changes to tracks and
  the Major City note do not affect these clear crossings. Other chart
  disputes remain open.
