# Source register and lineage

Use the [workflow](README.md) for extraction commands and the [external registry](../data/external/sources.json) for URLs, dates, exact revisions, recorded digests, access results and reuse notes. The [discovery notes](external-sources.md) describe the files examined. An independent reading of a scan can catch a transcription error. A second copy of that same scan cannot establish that the printed rule was correct.

## Supplied evidence

The supplied [SPI scan](../source/CampaignNorthAfrica.pdf) is the local reference. A matching file at Internet Archive does not establish where the supplied copy was obtained. [Git LFS setup](../README.md#verify-a-checkout) retrieves the 134,328,922 bytes. Verify the actual PDF against the [partition manifest](../data/chunks.json) before trusting a crop. For historical revisions use the [original-to-public commit map](../docs/lfs-commit-map.csv).

```sh
git lfs ls-files
sha256sum source/CampaignNorthAfrica.pdf
.venv/bin/python -m campaign.verify
```

Expected PDF SHA-256 is `836c14949c4fef1b066043e19a570256b22598d8ae2948d26844b949f53b60a5`. A matching hash identifies bytes. It says nothing about transcription quality.

| One-based PDF pages | Use | Separate evidence |
|---|---|---|
| 1–90 | [Rules, reference sheets, scenarios and notes](../game/rules.md) | Preserve original case numbers and [at-press amendments on pp. 45–46](../source/CampaignNorthAfrica.pdf#page=45) separately, including counter corrections. |
| 91–179 | [Counter guides and charts](../docs/charts.md) | Compare related tables across booklets without silently resolving conflicting values. |
| 180–181 | [Log panels](../visualization/logs.md) | Scanned wording and ruled geometry precede editable reconstructions. |
| 182–187 | [Counter sheets](../visualization/counters.md) | Physical position and face precede inferred designations and corrected identities. |
| 188–192 | [Five sheets](../game/map.md) | Keep printed grid marks, [p188 key](../source/CampaignNorthAfrica.pdf#page=188), seam readings, inset and off-map boxes separate. |

## Outside comparisons

Keep the [September print scan and comparison leads](source-followup.md), the [retyping index](september-1979.md) and the pinned Living Rules map projection separate from the supplied scan and its records.

| Registry ID | What was checked | How to use it |
|---|---|---|
| `spi-sep1979-scan` | [Four scanned pages](https://grognard.com/scans/CNA%20Addenda%20Sep%2079.pdf) credited to Decision Games by Web Grognards. | [Find the printed columns](source-followup.md#locate-the-119-indexed-items) and the separate Italian organization tables on pp. 3–4. The scan does not identify the physical print run. |
| `spi-sep1979` | Four-page September 1979 errata transcription, PDF metadata dated 2015. [119 indexed leads](september-1979.md), [checked against the retyping](../docs/september-review.md). | Use the later PDF's own page and column. Verify against original printed errata before adopting a change. Silence leaves conflicts open. |
| `ia-cna` | Archive original matches local size and SHA-1. DjVu XML and searchable PDF share its images. | Alternate OCR, word coordinates and search. Check page scale and indexing. |
| `spigames-v10` | Land and Air booklets matched pp. 1–47 and 48–95 in low-resolution grayscale renders. | Locate pages. This comparison does not prove byte identity. |
| `tonicebrian` | AsciiDoc sections at `75a037f`, based on SPI Games PDFv2 OCR. | Compare subcase anchors. OCR errors can survive editing. |
| `vassal-cna` | Version 2.1.0 archive inspected statically, including integrated July 2021 booklets. | Redraw and corrected edition. Preserve differences from original print. |
| `cna-living-rules` | Archived project at `c876922`, drawing on Archive, AsciiDoc, September and VASSAL. | [Map comparison](../docs/living-map.md) uses a projection of six pinned JSON files. Tables, scenario data, rulings and variants remain leads. |
| `friend-or-foe` | Master and four start sheets opened as XLSX. Corrected directory inaccessible during the check. | [Compare the reference tabs](source-followup.md#five-public-workbooks) and setup entries. Matching version labels hide differences. Formulas and equivalence to the bundled booklets remain unchecked. |

The [map manifest](../data/comparison/living-map/manifest.json) pins all six inputs, provenance tags and the [facts file](../data/comparison/living-map/facts.jsonl) SHA-256. Run `.venv/bin/python -m campaign.living_map lookup D2228/D2328` offline. The later correction adds an escarpment but gives no higher side. The community dataset assigns one. Preserve that distinction. Only the optional [comparison rebuild](../docs/living-map.md#source-and-reproducibility) needs the upstream files. Convert zero-based external image indices to verified one-based PDF pages.

## Local interpretations and tooling

Manual readings, [detector studies](map-methods.md), inferred terrain, confidence scores and [proposed clauses](../docs/evidence.md) are local work. Preserve who read which region, evidence for each proposal and the independent disposition. A working hypothesis, matching votes or an attractive reconstruction cannot fill a missing source value. The [p02 recheck](../docs/map-recheck.md) shows how two matching negatives can miss a river.

The [locked tools](../uv.lock) transform evidence. Fontsource provided Tinos, Arimo and Jost Latin WOFF2 files for reconstructed forms. [Package versions, integrity values and hashes](../assets/fonts/sources.json) and [license notices and design evidence](../visualization/fonts.md) document those substitutions. Simonsen's typography account describes design practice without identifying every face on these sheets.

[Printed log sheets](../source/CampaignNorthAfrica.pdf#page=181) carry a 1979 Simulations Publications, Inc. copyright notice and grant limited photocopying for personal use only. The Living Rules CC0 designation covers its data to the extent of contributor rights. Font notices apply to those fonts. This archive makes no blanket public-domain claim for the underlying game, scan or artwork.
