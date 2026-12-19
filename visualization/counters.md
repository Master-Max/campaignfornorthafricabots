# Counter archive

The color scans on PDF pages 182–187 supply 1,800 distinct pieces from nine sections. Pages 91–95 show the monochrome replacement guides. Ten atlases contain the nine fronts and the sole supplied reverse sheet. There are 2,000 images including 18 blank reverse faces. Blank backs are retained to preserve the pairing. Sections 1–8 have no reverse artwork in this source.

## Find and draw a piece

Look up the permanent ID in [the index](../data/counters/index.json). The first Italian piece is `s01-r01-c01`. Rows run 1–10 down a section. Columns run 1–20 across its two panels. Preserve the ID when moving or annotating a piece. Identical labels often represent distinct pieces.

Each face gives a repository-relative WebP atlas path and pixel offsets `x` and `y`. Decode that atlas once and copy a 192 × 192 tile per draw. The section 9 reverse atlas is already aligned to front coordinates. The SVG sheets are addressable scan viewports. Each sheet references one neighboring WebP atlas and clips it to 200 pieces. A group such as `s01-r01-c01` has a local origin of zero. Keep each SVG beside its WebP. Some SVG consumers disable external file references, particularly in an HTML image element. Use the WebP atlas directly or export a self-contained individual face in those environments.

Export an individual piece, or rebuild the entire archive from the repository root.

```sh
.venv/bin/python -m campaign.counters_export s01-r01-c01 build/italian.png
.venv/bin/python -m campaign.counters_export s09-r01-c11 build/contact.svg --back
.venv/bin/python -m campaign.counters_archive source/CampaignNorthAfrica.pdf
.venv/bin/python -m unittest tests.test_counters
```

The separate `campaign.counters` module retains the general rectangular-grid extractor and the editable `Unit`, `counter_svg` and `sheet_svg` constructors for custom counters.

## Evidence and accuracy

- Each `bounds_px` is a left, top, exclusive right, exclusive bottom box on the native 400 dpi PDF image. The source hash is in the index. The extractor fits each two-row strip separately, searches nearby brightness gradients for die cuts, trims five pixels per edge, then resamples. Background shadows, registration marks and some lettering close to the cut remain visible. The original page is the authority for borderline readings.
- The reverse scan runs from right to left relative to the front. For a front at row *r*, column *c*, the original reverse is at row *r*, column *21 − c*. The numbered prison guards, camps and POWs provide matching anchors. Individual images are never reflected.
- The WebP crops preserve the print and scan detail. The SVGs contain no traced glyphs or recreated symbols. Printed type and artwork remain pixels. Each piece has a searchable title drawn from the index. Standalone SVG export embeds the decoded 192 × 192 crop as a lossless PNG and needs no companion file. For repeated drawing, reuse the original atlas. Run `python -m campaign.counters_vector` to rebuild only the SVG wrappers.
- Side follows printed sheet legends. Faction tracks color and section group, so a generic group such as Commonwealth can include several nationalities. Kind is inferred from symbols and legends. Labels are manually read primary designations or short descriptions for unlabeled icons. They are searchable aids, with no claim of independently verified spelling or exact combat values. The index records methods and qualitative confidence for these fields. No OCR-derived strengths or rule effects are asserted.
- Edit ground designations in [designations.txt](../data/counters/designations.txt), other labels and ranges in [counters_tags.py](../ingestion/counters_tags.py), then rebuild. Keep corrections keyed to physical positions.

## Face readings and amendments

The [source comparison](../docs/map-counter-rules-review.md) identifies 135 physical pieces with additional `face_evidence` in the index and [semantic records](../data/semantic/counters.jsonl). Use the entry for `front` or `back` when present. The original top-level side and faction describe the front sheet group. Face-level `side` gives the applicable affiliation. Section 9A on [p. 46](../source/CampaignNorthAfrica.pdf#page=46) corrects the printed ALLIES legend to Commonwealth on 34 prisoner, guard and camp backs and both faces of 38 minefields, including nine blank backs. The 34 fronts retain Axis. The four individual unit amendments keep their printed marks separate from the corrections.

A `printed_text` reading preserves spelling with line breaks normalized to spaces. A caption identifies artwork by rule. The 23 destruction captions and SGSU 2nd retain earlier catalog wording in `archive_label`. The allowance on SGSU 2nd reads 20. Twenty Track fronts remain probable pipelines and fifteen Tap and skull backs remain unnamed. Their provisional status applies only to those faces. No whole-piece review status changed.
