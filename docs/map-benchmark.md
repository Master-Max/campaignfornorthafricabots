# Blind map pilot for S04–S05

The [manifest](../data/map-benchmark/manifest.json) freezes seven native 948 × 720 scan windows, source PDF and registration hashes, RGB hashes, canonical addresses, seam aliases and one-based pages. Each rectangle is left, top, right and bottom in mosaic pixels, excluding the final coordinates. Baseline archive revision `2a70d6d`. See [map methods](map-methods.md) for the intended larger experiment.

## Reader handoff

Give each reader only the four exported files in a fresh folder. Withhold this guide, the manifest, other readings and all detector output. Have two independent readers save separate copies of the template before any comparison.

```sh
.venv/bin/python -m campaign.map_benchmark export p01 build/blind/p01
.venv/bin/python -m campaign.map_benchmark validate data/map-benchmark/readings/first/p01.json
```

Read source.png and the p188 key first, then labeled.png. Red circles identify the two complete targets. Compare printed IDs to registered labels. Check fills and points at both centers and all six sides of each, counting their common side once. Record routes crossing each endpoint pair separately from water, relief and borders along it. Set reader to a unique name. Use notes for ambiguous text, displaced symbols, clipping, ink flanks, time and other caveats. Preserve every key in template.json. Replace each null with an exhaustive list of present kinds such as `["road","railroad"]`, the string `"absent"` for a checked empty layer, or `"unknown"` for unresolved evidence. Mark the layer unknown if only part can be identified and describe visible evidence in notes. The [schema](../data/map-benchmark/schema.json) and CLI check all 48 judgments and exact addresses. A join still needs both original scans for verification.

## After independent capture

```sh
.venv/bin/python -m campaign.map_benchmark score data/map-benchmark/readings/first/p01.json data/map-benchmark/readings/second/p01.json > build/p01-score.json
.venv/bin/python -m unittest tests.test_map_benchmark
```

The default comparison uses semantic terrain and the [map review](map-review.md) index, including provisional observations and disputed marks, excluding quarantined rows. Supply `--predictions PATH.jsonl` to replace it with a complete alternative set. Each row needs hex, to (null for a center) and kind. Endpoints accept aliases and either order. Frozen reading and normalized prediction hashes accompany reports.

A reader unknown or disagreement excludes that entire layer at that address. Keep both readings for separate source adjudication. Agreement is provisional. Each exact address and kind contributes once. Wrong types produce both extra and missed marks. No typed output counts as abstention, with missed positives included in recall. Untyped transport is flagged separately. Precision is TP/(TP+FP) and recall TP/(TP+FN), with null for undefined ratios. No connectivity, flank, text, spelling or placement scores are implied.

## Selection and leakage

The first five geographic frames in [the code](../campaign/map_benchmark.py) cover a coastal settlement, Nile corridor, mixed interior, A/B join and sparse interior across A–E. Within each hand-picked rectangle the minimum SHA-256 of `map-v1/` plus the western ID selects one eastward pair with complete neighborhoods. The join requires odd rows. Frame sizes document the eligible denominators. These deterministic choices have no boardwide probability interpretation. The selected centers avoid the three method-study windows and known calibration examples. Historical boardwide detector passes and manual inspection prevent guaranteeing unseen data.

Report p06 and p07 separately as candidate-enriched challenges. They were chosen after checking predicted relief, wadi and transport density. Keep whole neighborhoods, nearby windows and alternate seam scans together when withholding future evaluation blocks. Once inspected for tuning, retire a block from future blind evaluation. No pooled accuracy claim, gate acceptance or production updates follow from this pilot.
