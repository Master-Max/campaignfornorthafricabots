# Joined map scans

[Overview](../assets/mosaic/overview.webp) · [Native SVG layout](../assets/mosaic/campaign.svg) · [Registration index](../data/map/stitch.json) · [Grid conventions](../game/map.md)

The five sheets on [PDF pp188–192](../source/CampaignNorthAfrica.pdf#page=188)
form a north-up 31,631 × 10,616 pixel mosaic. The overview is a standalone
5,272 × 1,769 WebP. The native SVG uses relative image references. Keep
`assets/tiles` and `assets/mosaic` together and use a renderer that allows
linked WebP files. For viewers that isolate SVG resources, use the overview
or a targeted crop. The scan colors, rotated text, Malta inset, charts,
turn tracks and off-map aids belong to the source. The mosaic does not
redraw symbols, repaint terrain or establish movement legality.

## Retrieve a small area

From the repository root, use the project Python environment.

```sh
.venv/bin/python -m campaign.lookup hex A0134
.venv/bin/python -m campaign.stitch_crop A0134 build/join.png --radius 2
.venv/bin/python -m campaign.stitch_crop C4807 build/tobruk.png --radius 0
```

Radius 0 returns a 220 × 240 rectangle around the center. Each additional
ring adds 189 pixels horizontally and 163 vertically on each side. The
maximum CLI radius is 12. The cropper uses the small registration index and
opens just the intersecting scan tiles. A printed alias resolves to the
same physical center as the canonical ID. To examine both printed readings
use the original sheet coordinates in [atlas.json](../data/map/atlas.json).

```python
import json
from pathlib import Path
from campaign.stitch_crop import region

index = json.loads(Path("data/map/stitch.json").read_text())
bc = next(j for j in index["joins"] if j["id"] == "BC")
region(index, bc["preview"]["box"]).save("build/bc.png")
region(index, (11000, 2000, 12000, 2700)).save("build/window.png")
```

The top-left origin is zero. Boxes use exclusive right and bottom coordinates.
Each `tiles[].rect` is instead **x, y, width, height**. Use that many pixels
from the top left of the referenced image. The sheet origins are nominal
translations, with local corrections in the join strips. Each control is
`[west_x, west_y, east_x, east_y]` in native rotated sheet pixels.
The preview's `west` and `east` give corresponding original scan boxes.

## Join evidence

| Join | Shared centers | Held-out RMS, px | Maximum, px | Native crop |
|---|---:|---:|---:|---|
| A–B | 28 | 1.369 | 3.000 | [Track at B1901](../assets/mosaic/AB.webp) |
| B–C | 25 | 2.417 | 8.062 | [Coast at C4901](../assets/mosaic/BC.webp) |
| C–D | 21 | 1.364 | 2.835 | [Track at D2101](../assets/mosaic/CD.webp) |
| D–E | 17 | 2.646 | 5.491 | [Track at E0301](../assets/mosaic/DE.webp) |

For each join, the median difference of matching centers sets the panel
origin. The displacement varies by row using linear interpolation between
measured centers and constant extension beyond them. A 1,024-pixel strip
samples the eastern sheet with that correction, tapering to the unchanged
source by its right edge. A cut following the staggered row boundaries
keeps the eastern address on repeated cells. The non-grid margins have
separate cut positions to retain printed aids and the unique B5134.
All 341 remaining tile references reuse the existing scan tiles, sometimes
clipped along the right edge. Only 44 seam tiles are resampled and WebP
compressed. Outside the paper, uneven scan margins can leave a narrow
unprinted edge at the top or bottom.

The reported errors predict each omitted center from the others, with the
same endpoint clamping. These are registration diagnostics. They cannot
detect different art on the two plates. For example A5534 and B5501
show different vegetation, B5701 lacks a western vertical rule in the
supplied scans and the coastal road near D4001 has a small step across
the join. Some ink and paper colors change visibly. Original scans and
both address readings remain available. The [grid notes](../game/map.md) describe
the conflict between p7 and the printed sheets.

Rebuild with `python -m campaign.stitch` after the source tiles and
atlas are present. Run `python -m unittest tests.test_stitch` for
registration, coverage, file references and targeted reads.
