# Map packet p02: independent source recheck

This is a source recheck, not acceptance of the map or a change to the benchmark votes. The fresh reader inspected [PDF p192](../source/CampaignNorthAfrica.pdf#page=192), the [p188 key](../source/CampaignNorthAfrica.pdf#page=188), and a wider stitched scan around `E1130` before seeing the [east](../data/map-benchmark/readings/east/p02.json) and [west](../data/map-benchmark/readings/west/p02.json) votes, scorer, or Living Rules comparison. The exact [frozen blind note](../data/map-benchmark/rechecks/p02.txt) has SHA-256 `b2e4a053ba0acd93fe53ec6fe9ed6f4d6cd4ad7aa85802bac93bb26046929f8d`. It records all 11 sides, including negatives and corner uncertainty. The source crop and key used have SHA-256 `744959dfa7dce2331c76cb80243f787f670c13614f0e4e487bee80f7e8144095` and `90d96b3db063a3835d4dafb3d2e2e45b16048315fc1c2fcfea5a38bfd2b7c1bf`, respectively. Source was inspected before the labels and template; the wider view is derived from the same source, not another independent witness.

The fresh reading sees clear at `E1129`, delta at `E1130`, and no point symbol in either. The paired blue banks and blue ribbon identify the major river. Its west bank curves into `E1130` and returns near its southern vertex; its east bank runs extremely close to the `E1130/E1131` grid line, partly on the `E1131` side. The wide river fills much of both diagonal sides. Its relation to the vertical side is more complicated than a clean crossing: the water body overlaps the side, while the east bank and line nearly coincide. The road and blue cross-tied railroad run together along the west bank. The road straddles the three-cell vertex; stroke width and corner conventions matter. Do not treat visual contact as an adjudicated rule for side ownership.

| Side / layer | East vote | West vote | Detector | Wider scan: observation and uncertainty |
|---|---|---|---|---|
| `E1030/E1130` water | absent | absent | major river | Blue river spans the diagonal; banks approach its endpoints. A matching negative can miss a wide river traversing a cell rather than drawn along a grid line. |
| `E1130/E1230` water | absent | absent | major river | The diagonal passes through the blue river; banks meet it, the eastern one near a vertex. Same possible interpretation difference; side encoding needs adjudication. |
| `E1130/E1131` water | major river | absent | major river | Water overlaps the vertical edge; east bank follows very near it and partly lies just east. Endpoint intersections are unclear; whether overlap constitutes a side feature remains open. |
| `E1029/E1130` route | road + railroad | road + railroad | road | Rail crosses just east of the western vertex; the road reaches the same side at or near the corner. Road placement remains uncertain despite matching votes. |
| `E1130/E1229` route | road + railroad | road + railroad | road | Both road and railroad cross the diagonal. The detector may have lost a parallel rail crossing; the reason is a hypothesis, not a diagnosed failure. |
| `E1129/E1130` route | road | unknown | none | Road stroke touches or crosses near the southern endpoint; centerline and assignment to adjoining sides remain unresolved. |
| `E1029/E1129` route | absent | unknown | track | No definite track crossing: the dashed track joins the west-bank route farther south. The road stroke overlaps the eastern endpoint; the detector track may reflect nearby marks, but its cause is unverified. |

The [p02 scorer](../visualization/map_benchmark.py) reports 45 agreement observations, one disagreement, two unknowns and 39 detector abstentions. It counts two major-river predictions as extras against matching absent votes and two railroad predictions as missed against matching positive votes; these counts use provisional consensus and do not establish ground truth. Other matching absent observations are summarized in the frozen note, not promoted to accepted truth.

The pinned [Living Rules facts](../data/comparison/living-map/manifest.json) are revision `c8769224721feb252cef530a2099cb44efbd6f28`, with VASSAL listed as the hexside source. `living_map lookup` marks the railroad on both `E1029/E1130` and `E1130/E1229` as `living_only`, the road on each as `same`, and the three river candidates as `same`; `E1029/E1129` track is `local_only`. These statuses compare datasets, not independent source proof. Neither the shared scan nor the VASSAL-derived reconstruction is an additional independent print witness. Preserve the unresolved road corner and river-side interpretation.

[Critic §1](critic.md) gives the seven-packet denominators as layer-at-address observations, with adjacent sides and layers sharing evidence: geographic `p01–p05`, 222 both absent + 15 same nonempty + 1 disagreement + 2 either unknown = 240; challenge `p06–p07`, 73 + 19 + 2 + 2 = 96. These selected packets do not estimate board accuracy. Reopen detector conflicts and sample matching negatives and positives before calibration; retain exclusions and evaluate later against separate unseen geographic blocks.

Regenerate the packet, wider scan, score, and pinned comparison from the repository root:

```sh
.venv/bin/python -m campaign.map_benchmark export p02 build/recheck-p02
.venv/bin/python -m campaign.stitch_crop E1130 build/recheck-p02-wider.png --radius 3
.venv/bin/python -m campaign.map_benchmark score data/map-benchmark/readings/{east,west}/p02.json
.venv/bin/python -m campaign.living_map lookup E1129 --limit 20
.venv/bin/python -m campaign.living_map lookup E1130 --limit 20
sha256sum data/map-benchmark/rechecks/p02.txt
```
