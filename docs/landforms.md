# Printed relief and border observations

[Observations](../data/features/observations/landforms.jsonl) cover 1,183 marks on PDF pp. 188–192. The terrain key is on p. 188. The extraction has no independent approval. A missing row leaves the side unknown.

| Printed mark | Candidate | Observed |
|---|---:|---:|
| Slope | 716 | 1 |
| Ridge | 176 | 1 |
| Escarpment | 205 | 1 |
| Border | 0 | 83 |

Rebuild from the atlas and native sheet tiles with `.venv/bin/python -m campaign.landforms`. Check against the source examples and topology with `.venv/bin/python -m unittest tests.test_landforms`. For a comparison use `.venv/bin/python -m campaign.map_review C4807 --radius 2 --export build/cliffs`. Inspect the source and labeled crops together.

Each record pairs canonical neighbors in `hex` and `to`. Their printed sheet addresses in the same order form `scan_id`. Each relief record lists the canonical cells facing the visible ink in `ink_faces`. An empty list means this was unresolved. The `high_side` field stays null. The observations do not interpret uphill or downhill.

## Reading the source

The extractor rotates each shared side into a 109 × 105 pixel strip at native scale. The left half faces the first cell. It compares ink 7–23 pixels from the grid line, away from the vertices. A charcoal band suggests an escarpment. For ochre it also checks for a lighter fringe and repeated changes of shade along the side, 20–50 pixels from the line. This reduces confusion with mountain and rough fills. Two ochre faces suggest a ridge and one suggests a slope. The calibration examples on p. 190 are C4506–C4605, C4706–C4806 and C4706–C4707 for ridge, slope and escarpment respectively.

The extractor records manual exceptions in `SKIP` for visually identified confounders and `FAINT` for additional weak bands. Dense ink, coastlines, lettering, roads, grain, registration and overlapping terrain can obscure a face or mimic one. A candidate slope can be a partly masked ridge. Confirm both faces against the source.

The p. 188 Border sample shows a plain thin edge with no visible blue bars. The chain of blue bars on p. 190 is observed. Its identification as the national border remains provisional. The `BORDER` list transcribes the individually inspected strips from C0120–C0121 to C4121–C4122. At C4020–C4021 the bars straddle the side across road and relief ink. At C2320–C2419 the wadi partly masks them. The bars can look green over desert. They are broader than the thin cross ties along the railroad. The list preserves the printed turns, including three successive sides around C3819. A continuity check only establishes that successive observations meet geometrically.
