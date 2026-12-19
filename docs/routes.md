# Printed transport crossings

[Route leads](../data/features/routes.jsonl) · [Printed key on sheet A, PDF p188](../source/CampaignNorthAfrica.pdf#page=188) · [Native scan crops](../ingestion/stitch.md)

This is an unverified inventory of marks crossing hex boundaries on sheets
A–E. It records the visual style of a connection. It does not establish
construction dates, use restrictions, cost or legality. The detached Malta
inset and off-map boxes are outside this pass.

Of 20,569 undirected mainland grid boundaries sampled, 2,191 have one or
more leads, touching 2,147 distinct cells. There are 2,234 records, of
which 30 are direct visual readings of 25 boundaries and 2,204 are automatic
candidates. The other boundaries remain unknown. These counts describe
the output, without estimating recall or accuracy.

| Printed style | Kind | Leads |
|---|---|---:|
| Heavy black dashes | `track` | 1,733 |
| Two solid black strokes | `road` | 211 |
| Two dashed black strokes | `unfinished_road` | 35 |
| Continuous blue line with sleepers | `railroad` | 51 |
| Interrupted blue line with sleepers | `unfinished_railroad` | 53 |
| Ambiguous transport-like ink | `transport_unknown` | 151 |

## Read or review a crossing

An unordered pair is stored once per kind, with the smaller canonical ID
in `hex` and the other in `to`. Look in both fields. Multiple types may
share one boundary. The `scan_id` pair identifies original sheet addresses,
including aliases. `page` and, on joins, `other_page` are PDF page numbers.
`observed` means one direct reading pending independent review.
`candidate` carries a heuristic score. Track scores measure local contrast,
road scores measure paired-stroke coverage and rail scores measure the
fraction of the detected centerline with blue ink. Scores are neither
probabilities nor comparable across feature types.

For example, `rg 'C3821' data/features/routes.jsonl` finds adjacent leads.
Use `python -m campaign.stitch_crop C3821 build/halfaya.png --radius 1`
for a local inspection. The sample at C3821/C3921 shows a dashed blue
railway and a dark track. At D3714/D3715 a road and solid railway share
the boundary. C4508/C4509 has two broken dark strokes near El Adem.
A4130/A4229 shows the blue line with sleepers near Soluch. Among the joins,
the road at C4033/D4001 and the track and dashed railway at C3633/D3601
have small offsets between printed sheets. These examples are recorded in
`campaign.routes.READINGS`. Retain disagreements during independent review.

## Rebuild and limits

Run `python -m campaign.routes` from the project root after building the
atlas and mosaic. It reads [the native PDF](../source/CampaignNorthAfrica.pdf)
for 20,477 pairs sharing a sheet and the registered scan for the remaining
92 pairs. The program tests line orientations within 48 degrees of the
edge normal, looking for support on both sides. It re-samples the strongest
rail and road directions at native resolution, checks the spacing of railway
sleepers and tests paired road strokes for continuity. Direct readings
replace the proposals on those particular boundaries. Run
`python -m unittest tests.test_routes` to check topology, unique keys,
source references, direct readings and synthetic legend samples.

Sharp bends, vertex crossings, lettering, faint ink, gaps in dashed lines
and overlaid symbols can hide a connection or make a continuous line
look unfinished. Coastlines, borders, escarpments and place names can
resemble routes. The detector can miss a second route of the same color.
Review full chains on the source sheets, especially broken segments and
isolated leads. Missing candidates must never be interpreted as verified
absence. No link is automatically added between disconnected segments.
