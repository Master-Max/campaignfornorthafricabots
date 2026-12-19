# Campaign map

[Atlas JSON](../data/map/atlas.json) stores one physical cell per line. The
[SVG](../assets/map/atlas.svg) is a schematic rendering of the same grid.
Each cell is a group with a unique XML ID, a `data-hex-id` and a title.
Run `python -m campaign.atlas source/CampaignNorthAfrica.pdf` from the project
root to rebuild both files. The builder reads original embedded JPEGs from
PDF pages 188–192 and the [important locations table](../data/locations.csv).
The runtime reader in `campaign.map` needs only the Python standard library.

## What the grid represents

There are 7,011 unique mainland and adjacent sea cells, 91 of them printed
twice, plus 68 unnumbered hexes on the Malta inset. A cell records geometry.
Its inclusion makes no claim about legal entry, deployment or movement.
Unnumbered open sea, tables, holding boxes and non-hex off-map areas are
excluded. Distances over hypothetical open water in the p72 chart need not
match path lengths in this graph.

Each mainland ID combines a sheet letter with the four-digit grid address.
These addresses are derived from the numbered grid and the traced coastline.
They have not all been read independently. With geographic north up, the first
pair increases north and the second increases east. Even rows shift half a
hex east. For row R and column C on zero-based sheet S, axial coordinates
are `q = C - 1 + floor(R/2) + 33*S` and `r = 1 - R`. Neighbors follow the
six vectors in `campaign.map.DIRECTIONS`. Missing directions leave the grid.
The M prefix is local to this project. Malta uses a detached grid at its
approximate inset position. No M address appears in print.

Page 7 says to overlap 01xx and 39xx. That conflicts with the printed sheets
and the distance note under chart 37.42 on p72, which explicitly gives
33 hexes between matching addresses on successive sheets. We use the
printed xx34 and xx01 overlap on odd rows. On even rows, xx33 and the next
sheet's xx01 are adjacent. The repeated tracks at A1934/B1901 and C2134/D2101,
coast at B4934/C4901 and sea at D3334/E3301 corroborate this geometry.
The eastern sheet supplies the canonical ID and terrain. Both observations
remain in `scans`, including differences such as A5534/B5501 and B4534/C4501.
Use `board.resolve("A0134")` to get `B0101`. Neighbor and edge lookup also
accept aliases.

## Evidence and uncertainty

* Each scan gives the panel, address, terrain reading and estimated center
  in original pixels after applying PDF rotation, with origin at top left.
  Centers use outline-template matching and smooth local corrections for
  scanner distortion. A typical hex is about 188 pixels wide by 216 high.
  The actual printed edges can depart slightly from the regular geometry.
* Terrain is a single representative fill. `terrain_method` distinguishes
  color-based inference from selected direct visual readings in
  `campaign.atlas.OBSERVED`. The legend is on p188. Mixed coast, wadis,
  rivers, edge shading, partial fills, text and overprinted symbols can
  cause errors. The SVG color key is `campaign.atlas.COLORS`. Consult the
  scan before applying a terrain-dependent rule.
* Names and city/port flags on mainland hexes come from the place-level p73
  summary. All 36 referenced hex crops were checked for alignment. Symbols
  for a place can fall in a neighboring cell. A place flag does not establish
  the exact symbol position. Malta facility names come from the p188 inset.
* Roads, tracks, rail, directional escarpments, ridges, rivers, borders and
  other hexside details remain visible in the source scans. An absent
  `edges` value means unknown. Do not interpret it as an unobstructed edge.

## Python interface

```python
from campaign.map import load_map, render_svg

board = load_map("data/map/atlas.json")
print(board.neighbors("C4807"))
print(board.tiles[board.resolve("A0134")])
```

The generic reader also accepts sparse maps containing only `hexes` with
unique string IDs and distinct integer axial coordinates. Optional `edges`
map direction names to feature arrays. Null and missing entries are unknown,
an empty list records a checked absence, and two specified sides must agree.
`render_svg` accepts trusted SVG symbols and placements with `hex_id` and
`symbol_id`. Set `labels=False` to omit cell text on large boards.
