# From scan to reviewable records

Start with [checkout and verification](../README.md#verify-a-checkout). Run commands from the repository root. The [source register](sources.md) identifies what was supplied, what was derived locally and which comparisons share an ancestor. For one question use [lookup](../docs/index.md) before rebuilding anything.

## How the archive was made

Page numbers count PDF pages starting at 1, including covers. Retain the original scan throughout. Each stage reads the inputs in its row plus any prior products named there. The module names below follow `campaign.` in the commands further down.

| Stage | Inputs and method | Outputs and review boundary |
|---|---|---|
| Partition | `split` checks the supplied PDF against the pinned digest and copies 21 contiguous page ranges. | [Range manifest](../data/chunks.json) and local PDFs in `build/chunks/`. Check all 192 pages, source image streams and rotations. The remaining builders read the original or preserved derivatives. |
| Recognize pp. 1–181 | `ocr` renders grayscale at 300 dpi, 150 for the two form pages. It finds gutters near expected column positions and sends strips to Tesseract. | [Raw page text and checksums](../data/ocr/). Form feeds separate strips. Preserve errors and compare new runs separately. |
| Read pp. 1–90 | `rules` uses the manifest and OCR, [outline](../data/rules/outline.txt), [legends](../data/rules/legends.txt), [reference text](../data/rules/reference-source.txt), [terrain](../data/terrain.csv), [locations](../data/locations.csv) and [page corrections](../data/rule-corrections/). It repairs selected headings and joins prose. | [TXT, Markdown and case index](../data/rules/). `rule_inventory` aligns markers and text spans for [S02](../docs/rule-inventory.md). Check unnumbered print, diagrams and continuations even when no gap is reported. |
| Index pp. 91–179 | `charts` reads the [manual catalog](../data/charts/catalog.txt). Guides use initial OCR. A separate pass rotates and segments selected chart panels on pp. 96–179. | [Page index and panel text](../data/charts/) and [catalog](../docs/charts.md). Double-enter cells, signs, units, headers and footnotes from print. |
| Bind readings | `evidence` joins rule anchors to the [pilot](../data/evidence/pilot.json) and [annotations](../data/evidence/annotations/) under the [schema](../data/evidence/schema.json). | [Inventory](../data/evidence/index.json), [coverage](../data/evidence/coverage.json) and [section directory](../docs/evidence-index.md). Check boxes, links, review identities and digests. A passing check cannot identify omissions outside the index. |
| Combine pp. 1–90 | `rulebook` reads the split copies and indexes, chart links, evidence statuses, [briefs](../data/rule-briefs/), [joins](../data/rule-corrections/joins/) and [supplements](../data/rule-corrections/supplements/). | [Markdown](../data/rulebook/rulebook.md), [TXT](../data/rulebook/rulebook.txt) and [JSONL](../data/rulebook/blocks.jsonl). See the [record guide](../docs/rulebook.md). Coverage checks compare against the reading copies. |
| Locate pp. 188–192 | `tiles` preserves north-up scan views. `atlas` uses sheet geometry, color and locations. `hex_records` exports cell identity. `stitch` fits 91 paired joins from the atlas and tiles. | [Atlas](../data/map/atlas.json), [7,079 cells](../data/semantic/hexes.jsonl), [registration](stitch.md) and [mosaic](../assets/mosaic/). Inspect both seam views and the detached Malta inset. |
| Find marks | Use the atlas, tiles and scan with [route](../docs/routes.md), [point](../docs/points.md), [relief](../docs/relief.md), [landform](../docs/landforms.md) and [water](../docs/waterways.md) methods. Preserve the manual inputs below. | [Features](../data/features/) feed [map review](../visualization/map-review.md). Check both endpoints, direction and overlap. Keep 37 misplaced Nile observations quarantined. |
| Identify pp. 182–187 | `counters_archive` fits individual die-cut strips, trims borders and pairs reverse columns in reverse order. It uses [designations](../data/counters/designations.txt) and [manual tags](counters_tags.py). | [Inventory](../data/counters/index.json), [scan-backed atlases](../assets/counters/) and [physical IDs](../data/semantic/counters.jsonl) via `counter_records`. Check 1,800 fronts, 200 supplied backs, guides and corrections separately. |
| Reconstruct pp. 180–181 | `log_build` crops and rotates panels, combines [form definitions](log_forms.py) with [bundled fonts](../visualization/fonts.md) and draws the layouts. | [13 forms and 2,584 fields](../data/logs/forms.json), [backgrounds and SVGs](../assets/logs/). Test entry history and alignment. Ownership and timing still need source review. |
| Compare | `map_review`, `log_review` and `compare` read the corresponding records and artwork. | [Offline A/B checks](../visualization/README.md). Keep these outputs out of blind packets. |

## Inspect a review packet

These read-only queries show a [scan region inventory](../docs/scan-inventory.md), a [terrain chart position](../docs/terrain-review.md), a [p. 97 chart cell](../docs/chart-readings.md) and a [September formation row](../docs/september-formations.md), respectively.

```sh
.venv/bin/python -m campaign.scan_inventory --page 12
.venv/bin/python -m campaign.terrain_review --row 'Major River' --column motorized
.venv/bin/python -m campaign.chart_readings 9.4 6 3
.venv/bin/python -m campaign.september_formations sep1979-62-14
```

Preserve [terrain.csv](../data/terrain.csv) for the archive rebuild. The p. 70 packet supersedes it for cell inspection and retains note attachments and unresolved readings. Compare the [movement clauses](../docs/terrain-movement-review.md) separately before interpreting costs. Keep the supplied rulebook and [September print scan](source-followup.md) distinct, including disagreements. No correction is applied by these queries.

## Preserve the inputs

Keep the [page correction notes](../data/rule-corrections/notes/) and [brief review reports](../data/rule-briefs/reviews/) alongside their inputs. Check line references in joins and supplements after reflow and use [review impact](../docs/review-impact.md) for evidence dependencies. Keep [September scan findings](../docs/september-scan.md) separate from the supplied book.

The PDF alone cannot recreate manual transcriptions, image calibration, classifications or review decisions. Keep the files above, [point readings](../data/features/point-readings.txt), [off-map boxes](../data/features/point-boxes.csv), [observed relief](../data/features/relief.jsonl), [observation batches](../data/features/observations/) and [blind readings](../data/map-benchmark/readings/). The landform and waterway builders regenerate their own named batches inside the observations directory. Use separate filenames for new manual work. Preserve source hashes, all competing readings and prior dispositions.

Use Python 3.11 or later with [declared dependencies](../pyproject.toml) and [locked versions](../uv.lock). PyMuPDF reads PDF images and pages, Pillow handles raster crops, NumPy and OpenCV support image analysis, and jsonschema checks structured evidence. The normal rebuild uses preserved recognition and local fonts. It needs neither an external comparison download nor a fresh OCR run.

## Rebuild the archive

Use a clean working copy. These commands rewrite the generated files. The first command creates independent PDFs under `build/chunks/`. The rules and chart directories can be rebuilt from the preserved text without rerunning OCR.

```sh
pdf=source/CampaignNorthAfrica.pdf
.venv/bin/python -m campaign.split "$pdf"
.venv/bin/python -m campaign.rules
.venv/bin/python -m campaign.rule_inventory --write
.venv/bin/python -m campaign.charts
.venv/bin/python -m campaign.evidence build
.venv/bin/python -m campaign.evidence check
.venv/bin/python -m campaign.rulebook --write
.venv/bin/python -m campaign.rulebook --check
.venv/bin/python -m campaign.tiles "$pdf"
.venv/bin/python -m campaign.atlas "$pdf"
.venv/bin/python -m campaign.hex_records
.venv/bin/python -m campaign.stitch
.venv/bin/python -m campaign.routes
.venv/bin/python -m campaign.points
.venv/bin/python -m campaign.relief
.venv/bin/python -m campaign.landforms
.venv/bin/python -m campaign.waterways
.venv/bin/python -m campaign.map_review
.venv/bin/python -m campaign.counters_archive "$pdf"
.venv/bin/python -m campaign.counter_records
.venv/bin/python -m campaign.log_build "$pdf"
.venv/bin/python -m campaign.log_review
.venv/bin/python -m campaign.compare
.venv/bin/python -m campaign.verify
.venv/bin/python -m campaign.rule_inventory --check
.venv/bin/python -m unittest discover -s tests
git diff --stat
```

Keep manual observations, point readings and off-map boxes with the archive. Rebuild the map comparisons after changes to any feature layer. Inspect [coverage and exclusions](../data/features/coverage.json) before interpreting differences. The original Nile batch stays quarantined.

## Optional recognition pass

Run the chart command only in a disposable checkout. It rewrites the tracked panel text. Use an empty output directory for raw OCR.

Native log SVGs embed the licensed fonts supplied in `assets/fonts/`. To repeat recognition, install Tesseract 5 with English data. Use a separate destination to compare with the preserved OCR before replacing it. The cache ties each page checksum to the original scan digest. A different scan requires recalibrating the page ranges, image coordinates and transcriptions.

```sh
.venv/bin/python -m campaign.ocr source/CampaignNorthAfrica.pdf --output build/ocr-check
diff -ru data/ocr build/ocr-check
.venv/bin/python -m campaign.charts --ocr
```

Recognition and raster encoding may differ across tool versions. Inspect the changes before accepting them. Keep source material and generated assets together for local review.

## Trace a discrepancy

Run `.venv/bin/python -m campaign.lookup rule 8.31` and `.venv/bin/python -m campaign.evidence show rule-8-31`. Compare [p. 14, middle column](../source/CampaignNorthAfrica.pdf#page=14) with [raw OCR](../data/ocr/014.txt#L130) and the [reading copy](../data/rules/land.md#rule-8-31). OCR lost **½ CP** as `% CP`. The corrected copy retains the printed reference to §8.9. The named terrain chart is §8.37, so [independent review](../docs/foundations-review.md) kept the reference disputed. Check [at-press amendments](../source/CampaignNorthAfrica.pdf#page=45), then [later leads](september-1979.md) separately. The [September index review](../docs/september-review.md) checked a retyping. Use the [print locators](source-followup.md#locate-the-119-indexed-items) to find the corresponding scanned columns. No chart cell was verified by that OCR correction.

For a new reading follow the [assignment procedure](../docs/review-assignments.md). Compare generated diffs with the intended scope and rerun affected tests. Recheck downstream citations manually when a referenced decision changes. The [critic](../docs/critic.md) explains why a local digest cannot do that work. Record the input commit, denominators, disagreements, outputs and independent disposition in the [queue](../docs/backlog.md). Keep G1 open until S18 and explicit acceptance.
