# Local scan loading and reuse

Run `.venv/bin/python -m campaign.benchmark` from the repository root. This is a bounded CPU measurement of the current image pipeline. It needs only the archive dependencies and local files. The following is one example run.

x86_64 · Python 3.13.18 · Pillow 13.0.0 · PyMuPDF 2.3 · 5 samples

| Operation | Encoded bytes | Calls per sample | Median ms per call |
|---|---:|---:|---:|
| PDF p. 182 embedded image | 1,913,984 | 1 | 113.6565 |
| Section 1 atlas | 1,420,726 | 1 | 151.8406 |
| Tobruk source tile | 274,388 | 1 | 19.0991 |
| B/C join, 1100 × 700 | — | 1 | 100.8885 |
| Crop one decoded atlas face | — | 200 | 0.0110 |
| Copy a cached 192 × 192 face | — | 500 | 0.0064 |

Each operation gets one warm-up call. The script measures elapsed wall time with a monotonic nanosecond clock, divides each sample by the batch size and reports the median. Change the number of samples with `--samples 1` through `--samples 15`. The file cache is warm. There is no network, UI, GPU upload or frame scheduling in this test.

- PDF timing opens the document outside the loop, extracts the embedded JPEG on each call and decodes all 4,400 × 6,800 pixels. The byte count is the JPEG stream. This page contains two sections.
- The counter WebP holds one 200-face section at 3,840 × 1,920. Its timing includes opening and decoding. Decode cost depends on codec and content. Smaller files can take longer to decode.
- The source map tile is 1,024 × 1,024. The B/C crop reads the intersecting full-resolution tiles and combines them with the registration index already in memory.
- Cached operations copy a face from an already decoded atlas or place a previously cropped face onto a preallocated RGB image. They omit the cost of acquiring the source pixels.

For repeated inspection, reuse the decoded atlas and crop only the requested region of the map. Measurements are machine-specific. The different image extents and codecs preclude a direct comparison of equivalent rendering work.
