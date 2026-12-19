# Visual source review

Inspect the comparisons offline in a checkout with [assets](../assets/) present. These views compare source material and derivatives. Gameplay visualization remains a separate [G3 milestone](../docs/backlog.md#g3--first-visual-slice). Headless Rust tests can run independently.

| Inspect | Open | Follow up |
|---|---|---|
| Six pieces and four sheet joins | [Side by side](review.html) | [Counter crops and labels](counters.md) · [registration](../ingestion/stitch.md) |
| Five map examples | [Map comparison](map-review.html) · [reconstructed grid](../assets/map/reconstructed.svg) | [Export a crop](map-review.md) · [read coverage](../data/features/coverage.json) |
| Original and reconstructed forms | [Log comparison](review-logs.html) | [Edit a field](logs.md) · [font sources](fonts.md) |
| Local resource use | [Asset timings](asset-costs.md) | Hardware and decoding assumptions apply only to that measurement. |

For a blind review the coordinator follows the [packet instructions](map-benchmark.md) and [assignment guide](../docs/review-assignments.md). Keep this directory's comparisons, analysis and scores away from readers until their source notes are frozen. For assisted checks, compare both the source and the proposed output. Follow the [rebuild order](../ingestion/README.md#rebuild-the-archive) after any changes.
