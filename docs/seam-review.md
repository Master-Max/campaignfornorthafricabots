# S04 review of the four map joins

**71 of 91 proposed pairs have complete independent readings on both panels.** Four have one complete address and 16 have neither. In the [comparison record](../data/map/seam-review.json), each of the 182 sides has its own PDF page, center, crop, RGB hash, reader masks, common digits and status. Every reported digit is compatible with the [atlas](../data/map/atlas.json). The 20 incomplete pairings still depend on geometry. This review does not approve topology, terrain, ownership or playability.

| Join | PDF pages | Pairs | Both complete | One complete | Neither complete | Complete sides | Partial | Disputed | Unreadable |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| AB | 188–189 | 28 | 21 | 1 | 6 | 43 | 7 | 5 | 1 |
| BC | 189–190 | 25 | 19 | 1 | 5 | 39 | 8 | 3 | 0 |
| CD | 190–191 | 21 | 18 | 0 | 3 | 36 | 6 | 0 | 0 |
| DE | 191–192 | 17 | 13 | 2 | 2 | 28 | 3 | 3 | 0 |
| Total | | 91 | 71 | 4 | 16 | 146 | 24 | 11 | 1 |

## What the readers could see

The four [frozen readings](../data/map/seam-readings/) at `79e916f` cover both sides of every pair. The [west B file](../data/map/seam-readings/west-b.json) records a 63-character AB digest, missing the `c` at position 24. Its 28 observations remain in the comparison without a vote. The [additional west C reading](../data/map/seam-readings/west-c.json) at `2c98c2d` matches the AB-west packet digest. The primary readers are A and C there and A and B elsewhere. All 392 observations were compared, including 364 from matching packets.

Only digits supplied identically by both primary readers enter `literal`. The 24 partial sides have matching incomplete masks. The 11 disputes concern which digits are legible. No two readers supplied different numerals at the same position. A question mark preserves a gap and null means no shared digit. Keep the panel letter and full `atlas_id` separate from the ink.

I checked the address strips on all eight sheets and enlarged the 36 incomplete sides. See `assisted_rechecks` for each decision. At AB ordinal 4, both west readers returned null. On the east a leading 4 looks plausible but only one reader recorded it. At BC ordinal 3, the west masks `4?34` and `45?4` share only `4??4`. The dark dash runs across both middle positions. Combining these masks would create an unsupported full reading. The sole complete sides at AB 13, BC 2 and DE 4 and 7 are all western.

## Compare the printed instructions

[Page 7, §4.1](../source/CampaignNorthAfrica.pdf#page=7) orders A–E west to east and says the later section’s `01xx` hexrow overlays its predecessor’s `39xx`. [Page 72, chart 37.42](../source/CampaignNorthAfrica.pdf#page=72) gives **33 hexes** between matching numbers on adjacent sections. It names D4102, C4102 and E4102 and allows assumed all-sea hexes for distance. The source strips show 4102 on [C](../source/CampaignNorthAfrica.pdf#page=190) and [D](../source/CampaignNorthAfrica.pdf#page=191). The [E strip](../source/CampaignNorthAfrica.pdf#page=192) shows unnumbered water and part of a box. The example alone cannot establish a printed E4102.

All 71 complete pairs show the same odd first pair with `34` on the west and `01` on the east. That difference supports the 33-column offset. Separate assisted samples at row 14 on all four joins show staggered western 1433 and eastern 1401 between odd rows. The [stitch controls](../data/map/stitch.json) step 321–327 native pixels between successive odd-row centers. This spacing is geometric evidence. The p. 7 wording remains open for adjudication. The eastern canonical ID is an atlas convention. These checks cover the proposed aliases and eight even-row samples, without establishing that every panel boundary or feature is complete.

## Reproduce the comparison

Use the repository environment and the DejaVu Sans font at the path in [the checker](../ingestion/seam_review.py). The first command uses temporary storage. The second retains native crops in contact sheets, contextual samples and `key.json` in a new directory.

```sh
.venv/bin/python -m campaign.seam_review
.venv/bin/python -m campaign.seam_review --output build/seam-recheck
```

The checker extracts the embedded images on [pp. 188–192](../source/CampaignNorthAfrica.pdf#page=188), applies PDF rotation and compares every atlas pair and center against the alias table and controls. It reproduces the original key SHA-256 `d6bc830403e3acad498b070c1fdf46fc2f6f8c064415cde9d5e9f09f8e2ada2f` and checks each pasted crop against the source RGB bytes. It reports the retained west B digest defect.

Coordinates are zero-based, half-open boxes in rotated panel pixels. Ordinals run north to south. The 292 × 276 windows are clipped at the left image boundary on all 25 BC-east and 21 CD-east crops. The address bands remain inside the scan. For the enlarged address view, take offsets `[-80, -49, -30, 49]` from each center and rotate that strip clockwise 90°. The p. 7 and p. 72 samples use PDF points rendered at twice scale. The record includes hashes for these samples and for each original image, packet, crop and input file.
