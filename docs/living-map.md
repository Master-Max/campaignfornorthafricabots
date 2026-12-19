# Comparing the printed map with CNA Living Rules

This is a second dataset for finding review targets in S04 and S05. The two projects share scan evidence. Agreement cannot certify either reading, and a missing row leaves the feature unknown. No archive values, disputes or review statuses change.

## Inspect a comparison

Run from the repository root. All queries use the checked-in [facts](../data/comparison/living-map/facts.jsonl) offline.

```sh
.venv/bin/python -m campaign.living_map summary
.venv/bin/python -m campaign.living_map differences --layer fill --status different --limit 5
.venv/bin/python -m campaign.living_map differences --layer side --kind major_river --offset 5
.venv/bin/python -m campaign.living_map differences --layer orientation --status conflict
.venv/bin/python -m campaign.living_map lookup A1934/A2033
.venv/bin/python -m campaign.living_map lookup D2228/D2328
.venv/bin/python -m campaign.living_map lookup E3714 --limit 20
.venv/bin/python -m campaign.lookup feature C0323/C0423
```

A local address includes incident sides. An unordered pair selects that side. Both endpoints accept aliases. JSON output includes the total before pagination. Use `--limit 1` through `20` (default 5) and nonnegative `--offset`. The differences list includes all statuses except `same`, including omitted or incomparable evidence. Filter by layer and status to separate them. Use `--layer side` for counts of crossings alone. Direction and corrections have their own rows. The local [feature reader](../game/lookup.py) excludes the quarantined Nile batch and retains candidate, observed and disputed statuses with source paths. The [map guide](../game/map.md) explains the local grid and how to inspect scans.

## Source and reproducibility

The [CNA Living Rules map](https://github.com/basmith7/cna/tree/c8769224721feb252cef530a2099cb44efbd6f28/data/map) by basmith7 and contributors is pinned at `c8769224721feb252cef530a2099cb44efbd6f28`. Its [license](https://github.com/basmith7/cna/blob/c8769224721feb252cef530a2099cb44efbd6f28/LICENSE) places the data directory under [CC0 1.0](https://github.com/basmith7/cna/blob/c8769224721feb252cef530a2099cb44efbd6f28/LICENSE-DATA) to the extent the project holds rights. That designation covers the external facts here and makes no claim about the underlying game or artwork. The [data conventions](https://github.com/basmith7/cna/blob/c8769224721feb252cef530a2099cb44efbd6f28/data/README.md) describe a VASSAL CNAv2.1.0 redraw extraction with scan-based corrections and manually entered places and frontier. Upstream scan indices are zero-based. Local page references are one-based.

The [manifest](../data/comparison/living-map/manifest.json) pins source SHA-256s, upstream source tags and the snapshot digest. Each JSONL line pairs a table name with a fact record. The [projector](../ingestion/living_map.py) keeps hex and hexside fields, seam pairs, sheet bounds and parity, place IDs, addresses, types and ports, and sheet C frontier thresholds. It omits prose, code, rules and artwork. For a rebuild fetch only the six pinned JSON inputs, or pass a local tree containing `data/map/`. Both modes verify each input before parsing and the full projection before writing. Ordinary reads verify the projection digest.

```sh
.venv/bin/python -m campaign.living_map rebuild
.venv/bin/python -m campaign.living_map rebuild --source build/living-map
.venv/bin/python -m unittest tests.test_living_map
```

The second rebuild command is an alternative for an existing local tree. Local counts below use archive revision `66b5839d9990bdc93505efb626044176c8b930dd`.

## Coverage and seams

All 7,010 external mainland and numbered sea addresses match local canonical strings. The local grid has 7,011. All 91 local duplicates resolve to shared cells. The printed odd-row western column 34 repeats eastern column 01 where both are present. The external seam table joins column 33 to the next sheet's 01. Map E column 00 is excluded. Keep the [p7 and p72 disagreement](../game/map.md) open.

The check derives directional neighbors from upstream sheet bounds, odd rows shifted west (diagonals at columns c−1 and c), even rows shifted east (c and c+1) and 359 explicit seam pairs. All 41,132 directed entries on shared cells agree, covering 20,566 unordered sides. This compares geometry independently of matching terrain. The seam check compares each union and symmetric difference against both edge records. Eight seam pairs have a feature on just one sheet, seven tracks and one road. The comparison retains the external union and its `one_side_only` flag. Nine unmatched directional edge records stay in `context`.

- **B5134** is printed in blue sea on [p189](../source/CampaignNorthAfrica.pdf#page=189) at north-up pixel (6376, 2066), next to B5133 and B5033. [Page 190](../source/CampaignNorthAfrica.pdf#page=190) has unnumbered blue northwest of C5001. No C5101 is assigned. The three local sides touching B5134 fall outside the shared grid.
- **A5534/B5501 and B4534/C4501** have conflicting local fills. Both eastern readings match the external fill. The `scan` layer preserves the western alternatives of coast and clear.
- **Malta** has 68 local synthetic IDs and 63 external cells. The `malta` layer pairs six facility names only. Five give row +4 and column −1. Hal Far gives M0106 to M0504, a different offset. Identical M strings alone cannot establish a common grid. Seven local inset symbols stay outside the comparison.

## Differences to inspect

| Evidence | Shared reading | Local only | Living only |
|---|---:|---:|---:|
| Village or bir | 129 | 1 | 4 |
| Oasis | 4 | 4 | 2 |
| Major city symbol | 11 | 0 | 0 |
| Named place cell and city/port flags | 33 | 3 | 16 |
| Route, relief, watercourse and derived border side by kind | 3,829 | 478 | 821 |

**Fills.** Of 7,010 shared cells, 6,573 have the same normalized fill and 226 differ. Hyphens become underscores and gravel maps to rock_gravel. The largest differences are 86 local delta and 52 local rough against external clear. The remaining 211 have a local coast fill or an external major-city fill. Local coast estimates mixed water ink, while the other dataset carries a separate coastal flag. Local major cities are symbols. Neither category supports a direct fill comparison.

**Places and marks.** The place layer expands Cairo's five cells and compares addresses plus p73 city and port flags, allowing different spelling. B4921 and the two Halfaya Pass cells C3821 and C3922 lack external place records. A port flag cannot confirm the faint disputed anchor at E3714 on [p192](../source/CampaignNorthAfrica.pdf#page=192). See [printed points](points.md). The context layer retains 13 mainland anchor readings, 14 training marks and 151 unresolved transport candidates. The external 21 coast side marks lack a comparable local class. Garrison, victory status, off-map boxes and scenario construction are outside this comparison.

**Sides.** A unit is one unordered boundary and one kind. A shared side may have several kinds. A major versus minor river mismatch therefore yields two one-sided entries. Tracks, roads, railways and unfinished variants retain separate labels. Of 3,829 shared readings, 3,714 local rows are candidates. External sheet C region thresholds imply 84 boundaries between non-sea cells, including all 83 local blue-bar readings and one extra C4122/C4221 at the coast. This inference compares country assignments with possible border marks.

**Correction.** The [September 1979 errata, p1, Maps](https://www.spigames.net/db_pages/ERR_CampaignforNorthAfrica.pdf#page=1) adds an escarpment at D2228/D2328 without specifying direction. On [p191](../source/CampaignNorthAfrica.pdf#page=191) a gap separates nearby dark bands. The local inventory has no side record there. The external dataset includes the escarpment with `up=D2328`. This is one of the 821 Living-only readings. The separate correction row leaves direction null.

**Direction.** A local ink face records the visible band. Upstream defines the band as downhill and `up` as the higher cell. Of 876 shared slopes and escarpments, 851 have opposite ink and up endpoints. C0323/C0423 places both at C0323. Another 22 lack a local ink face and two lack an external high endpoint. The diagnostic makes no assignment to local `high_side`. [Upstream issue 200](https://github.com/basmith7/cna/issues/200) flags this very slope, Delta river classes, double hill bands, blue railways and 424 unresolved map rows across A–E. Check the original evidence before interpreting any apparent agreement.
