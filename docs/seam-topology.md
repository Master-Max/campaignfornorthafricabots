# S04 mainland boundary topology

The 33-column offset preserves the expected neighbors at all four joins under the observed strip boundaries. **All 360 cross-panel connections have reciprocal sides.** The check found no skipped center, duplicate, extra crossing, dangling target or unexpected near neighbor. It includes numbered water. It establishes no terrain, movement or playability ruling.

| Join | Shared centers | Centers checked | Odd E | Even E | Even NE | Even SE | Odd SE | Total crossings | Open sides |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| AB | 28 | 142 | 28 | 28 | 28 | 28 | 0 | 112 | 11 |
| BC | 25 | 127 | 25 | 25 | 24 | 25 | 1 | 100 | 11 |
| CD | 21 | 105 | 21 | 21 | 20 | 21 | 0 | 83 | 12 |
| DE | 17 | 82 | 17 | 16 | 16 | 16 | 0 | 65 | 13 |
| Total | 91 | 456 | 91 | 90 | 88 | 90 | 1 | 360 | 47 |

Crossings are counted once from the western canonical address, by its row and direction. No odd-row NE crosses an ownership boundary. The [audit record](../data/map/seam-topology.json) lists every crossing and every missing side. Of 2,736 side positions, 2,689 lead to a neighbor. The bottom edge at row 01 accounts for 24 openings. The upper limits of numbered water account for the remaining 23.

## Source observations and exceptions

I inspected the full-height edge strips from [pp. 188–192](../source/CampaignNorthAfrica.pdf#page=188) and enlarged their northern ends. The following are the last rows in each column from row 01 northward. Column 34 has odd rows only. Column rows are inferred by position where ink is covered. The [address review](seam-review.md) at `090d58a` preserves the 20 pairs with at least one incomplete label.

| Join | West 32 / 33 / 34 | East 01 / 02 / 03 | Northern limit |
|---|---|---|---|
| [AB](../source/CampaignNorthAfrica.pdf#page=188) | 56 / 56 / 55 | 57 / 58 / 58 | B5701 has an incomplete western outline. A5633 reaches it NE. No separate A5734 or western neighbor of B5701 is supported. |
| [BC](../source/CampaignNorthAfrica.pdf#page=189) | 53 / 51 / 51 | 50 / 50 / 50 | B5134 is present on B alone. Its SE side meets C5001, which reaches back NW. B5033 reaches B5134 NE within B. There is no second center C5101. |
| [CD](../source/CampaignNorthAfrica.pdf#page=190) | 42 / 42 / 41 | 42 / 41 / 41 | C4233 and D4201 meet east–west. Water above them has no numbered row 43 here. D4201 lacks D4202 to its east. |
| [DE](../source/CampaignNorthAfrica.pdf#page=191) | 34 / 33 / 33 | 33 / 31 / 31 | D3432 is present but D3433 is absent. D3334 and E3301 share a center. E3201 and E3301 have no eastern neighbor in column 02. |

The open sides follow the end of printed runs. An unnumbered area of water does not supply a center, even where [p. 72](../source/CampaignNorthAfrica.pdf#page=72) permits hypothetical sea hexes for distance. The differing [p. 7](../source/CampaignNorthAfrica.pdf#page=7) overlay instruction remains open. The adjacency at each join is a geometric inference from the two strips.

## Independent check

The [checker](../ingestion/seam_topology.py) builds a staggered row grid using the six observed column runs above. It uses neither the atlas coastline table nor axial coordinates to construct the expected links. One horizontal cell spans two half-widths. Western 34 and eastern 01 share horizontal position zero on odd rows. Even rows shift one half-width east, putting western 33 at −1 and eastern 01 at +1. Neighbors lie two half-widths away in the same row or one half-width away in either adjacent row.

The checker tests all six sides within one cell width of zero. Outer columns provide context for those tests. It compares stored neighbors and the axial lookup for every core address and alias, checks returning sides and unexpected incoming links, then compares all cross-panel links across the atlas with this prediction. The eastern canonical address is the existing convention for shared centers.

A second check compares each core center with every other canonical center on the two panels using only the nominal [registration offset](../data/map/stitch.json). All expected neighbors fall in their predicted 60° sectors. The longest neighbor separation is 198.09 pixels and the shortest separation to any other center is 317.53 pixels. This diagnostic uses fitted scan centers, so it cannot independently validate their original placement.

## Reproduce

```sh
.venv/bin/python -m campaign.seam_topology
.venv/bin/python -m unittest tests.test_seam_topology
.venv/bin/python -m campaign.seam_topology --strips build/seam-topology-inspection
```

The last command saves the eight source strips and their northern details in a new directory. The report gives one-based PDF pages and zero-based half-open boxes in the rotated native images, with SHA-256 over row-major RGB bytes. Use `--write` to refresh the derived record after inspecting any changed inputs. This assisted boundary review awaits independent verification.
