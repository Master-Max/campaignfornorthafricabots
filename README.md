**VIBE REPO WARNING**

# Campaign for North Africa archive

Use the [task router](docs/index.md) to locate a small set of records. Try `.venv/bin/python -m campaign.lookup rule 52.6` or `.venv/bin/python -m campaign.lookup hex B4534 --json`. For headless work see [engine boundaries](docs/engine.md), [source evidence](docs/evidence.md) and [review coverage](docs/evidence-index.md).

Browse the [original 192-page scan](source/CampaignNorthAfrica.pdf), the [rulebook](docs/rules.md) or the [chart directory](docs/charts.md). The [counter and map comparisons](review.html) and [log sheet comparison](review-logs.html) show the source alongside the extracted assets. Both HTML files work offline.

**Verification is in progress.** This repository preserves evidence and working transcriptions. The [work queue](docs/backlog.md) records review gates, dependencies and outstanding discrepancies. The [architecture plan](docs/architecture.md) describes the intended system. Gameplay, simulation and bot work remain on hold until the core rules and data have been independently verified.

## Find the evidence

| PDF pages | Contents | Files |
|---|---|---|
| 1–90 | Rules, addenda, reference tables, scenarios and notes | [Reading guide](docs/rules.md) · [Case index](data/rules/index.json) · [Terrain](data/terrain.csv) · [Locations](data/locations.csv) |
| 91–179 | Counter guides, common charts, Commonwealth and Axis charts | [Chart directory](docs/charts.md) · [Page index](data/charts/index.json) |
| 180–181 | 13 printable forms and field definitions | [Log instructions](docs/logs.md) · [Form catalog](data/logs/forms.json) |
| 182–187 | 1,800 counter fronts and 200 supplied reverse faces | [Counter instructions](docs/counters.md) · [Inventory](data/counters/index.json) |
| 188–192 | Five map sheets, scan tiles, hex geometry and terrain estimates | [Map conventions](docs/map.md) · [Atlas](data/map/atlas.json) · [SVG](assets/map/atlas.svg) |

All page numbers refer to the PDF, starting at 1. [The manifest](data/chunks.json) records 21 contiguous working ranges. [Raw OCR](data/ocr/) preserves the first recognition pass for pages 1–181. The reading copies correct many headings and recombine prose. They can still misread digits, omit punctuation and join neighboring columns. Check chart cells, footnotes and addenda against the source before relying on a value. The map omits some printed features and resolves overlapping sheets with a documented convention. Counter SVGs use scan-backed faces. Their semantic labels still need visual review. For graphics inspection see the [stitched overview](assets/mosaic/overview.webp), [join registration](docs/stitch.md), [log typography](docs/fonts.md) and [local asset timings](docs/asset-costs.md).

## Continue source review

Use the [assignment guide](docs/review-assignments.md) to separate transcription, independent checks and acceptance. The [sequence index](docs/sequence.md) compares three printed schedules for four module combinations and flags conflicting replacement timing.

For S04–S05, start with [map review instructions](docs/map-review.md), the [offline scan comparisons](map-review.html) and the [reconstructed grid](assets/map/reconstructed.svg). Check [routes](docs/routes.md), [point symbols](docs/points.md), [relief](docs/relief.md), [landforms](docs/landforms.md) and [waterways](docs/waterways.md) separately. Use `.venv/bin/python -m campaign.lookup feature A1934/A2033` to inspect a crossing without graphics. Missing marks remain unknown.

## Verify a checkout

The original scan is a **134,328,922-byte PDF stored with Git LFS**. Install [Git LFS](https://git-lfs.com/) and run `git lfs install` before cloning. In an existing checkout, run `git lfs pull` from the repository root to download the scan. Keep the full PDF with any offline copy. A Git archive may contain only a small pointer file.

The [commit map](docs/lfs-commit-map.csv) translates the original commit IDs in review notes to the published Git history. The scan bytes are unchanged. The expected SHA-256 is `836c14949c4fef1b066043e19a570256b22598d8ae2948d26844b949f53b60a5`.

Run from the repository root using Python 3.11 or later and uv. Only the setup step needs a package source or populated local cache.

```sh
uv sync --frozen
.venv/bin/python -m campaign.verify
.venv/bin/python -m unittest discover -s tests
```

The verifier checks the source digest, page ranges, OCR checksums, rule and chart page references, log and counter inventories, all 385 full-resolution tile dimensions, five previews, terrain rows and named locations. The tests also exercise seams, SVG coverage, counter pairing and log entry history. These checks establish file integrity and consistency. Independent source review remains necessary for semantic accuracy.

## Rebuild the archive

Use a clean working copy. These commands rewrite the generated files. The first command creates independent PDFs under `build/chunks/`. The rules and chart directories can be rebuilt from the preserved text without rerunning OCR.

```sh
pdf=source/CampaignNorthAfrica.pdf
.venv/bin/python -m campaign.split "$pdf"
.venv/bin/python -m campaign.rules
.venv/bin/python -m campaign.charts
.venv/bin/python -m campaign.evidence build
.venv/bin/python -m campaign.evidence check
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
```

Keep manual observations, point readings and off-map boxes with the archive. Rebuild the map comparisons after changes to any feature layer. Inspect [coverage and exclusions](data/features/coverage.json) before interpreting differences. The original Nile batch stays quarantined.

Native log SVGs embed the licensed fonts supplied in `assets/fonts/`. To repeat recognition, install Tesseract 5 with English data. Use a separate destination to compare with the preserved OCR before replacing it. The cache ties each page checksum to the original scan digest. A different scan requires recalibrating the page ranges, image coordinates and transcriptions.

```sh
.venv/bin/python -m campaign.ocr source/CampaignNorthAfrica.pdf --output build/ocr-check
diff -ru data/ocr build/ocr-check
.venv/bin/python -m campaign.charts --ocr
```

Recognition and raster encoding may differ across tool versions. Inspect the changes before accepting them. Keep source material and generated assets together for local review.
