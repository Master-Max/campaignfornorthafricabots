# Geography evidence

Run `.venv/bin/python -m campaign.geography` from the repository root. The
exporter rechecks [board geometry](../../game/export_board.py), including
the seam audit and the checked-in board fixture. It reads local extracts only.
Run `.venv/bin/python -m unittest tests.test_geography tests.test_export_board`
and `cargo test --offline --manifest-path engine/Cargo.toml --lib geography::`.
Also run `cargo test --offline --manifest-path engine/Cargo.toml --test roster_map --test route_patch`.

The [query layer](../src/geography.rs) resolves exact canonical IDs and 91
aliases through `CampaignBoard`. Under the [atlas convention](../../game/map.md)
there are 7,011 mainland and numbered water cells and 68 synthetic Malta cells.
The seam labels are complete on both sides for 71 pairs, on one side for four
and on neither side for 16. The §4.1 overlap discrepancy remains open. The 19
[box records](../../data/features/point-boxes.csv) have no hex topology. A box
and a place can have the same name.

## Evidence in this snapshot

| Mutually exclusive cell reading | Count |
|---|---:|
| Checked Clear | 42 |
| Visual (including paired coast and sea) | 83 |
| Inferred only | 6,952 |
| Conflicting fills | 2 |

The [semantic records](../../data/semantic/hexes.jsonl) retain the original
methods. The 42 checked Clear cells also have inferred atlas colors. The two seam
conflicts retain both colors at A5534/B5501 and B4534/C4501. Place flags do
not fix a symbol's exact location. Of 183 point readings, 182 are provisional
visual observations and the E3714 port is disputed.

| Undirected side reading | Count |
|---|---:|
| Checked unmarked | 65 |
| Assessed marks (including unresolved crossings) | 35 |
| Observations only | 77 |
| Observations and candidates | 24 |
| Candidates only | 4,079 |
| September amendment only | 1 |
| Unknown | 16,459 |

[September 001](../../data/external/sep1979-crosswalk.json) adds the
D2228–D2328 escarpment. Its high side is unknown. Neither direction has a
price. The adjacent D2227–D2328 map candidate remains separate.

Each provisional mark links to its JSONL line for scan addresses, notes and
any ink direction. The [feature inventory](../../data/features/coverage.json)
excludes the 37 quarantined Nile records and the relief ink search. A mark
on a side leaves every unreported feature unknown.

## Downstream use

Call `Geography::atlas().motorized_cost(from, to)` for a single step. A
nonadjacent pair or invalid address returns an error. An adjacent pair with
insufficient evidence returns `Ok(None)`. Use `side` and `hex` to inspect why.
The checked [sheet B patch](route-patch.md) supports straight runs B1119–B1125,
B1219–B1225 and B1319–B1325, plus connecting diagonals. Each six-entry run
costs 12 CP and adds 24 BP before any other rules. B1225–B1226 is unknown.

For geometry tests, A0433/B0401, B1233/C1201 and D2033/E2001 have provisional
track readings and C4033/D4001 has a provisional road. C3633/D3601 has both
a track and an unfinished railroad. None supplies a verified movement price.
The caller still decides eligibility, occupancy, overlays and weather.

## September opening around Halfaya

The [assessment](../../data/map/halfaya-readings/assessment.json) compares
[frozen A](../../data/map/halfaya-readings/a.json) at `4a1c664` and
[frozen B](../../data/map/halfaya-readings/b.json) at `6dc6d21`. The exporter
checks both hashes, all 25 atlas slots C3718–C4122 and all 56 internal sides.
The two readers agree on fills and point symbols. B also records transport
ink within cells. The five obscured numbers retain both transcriptions.
C4021 has a coastal village and C4022 contains the anchor in water. The
underlying atlas colors and Sollum place flag remain available.

| Paired evidence on Clear | Sides | Motorized CP | BP |
|---|---:|---:|---:|
| Unmarked | 21 | 2 | 4 |
| Connecting track | 6 | 1 | 2 |
| Connecting road | 1 | ½ | ½ |

Prices work in both directions and return half units. See [§§8.33–47](../../data/rules/land.txt),
[§8.37 rows 01, 11, 13 and 14](../../data/terrain-review/chart.json) and
[September item 021](../../data/external/sep1979-crosswalk.json). Village/Bir
uses the underlying terrain. Note 8 halves Clear costs on tracks, which
agrees with §8.46 here. Ignore unfinished rail for this opening under §8.47.
At C4020/C4120 the solid double road on p. 190 overrides the automated
unfinished-road candidate. The assessment records the two disputed scan
regions inspected and the reasons for checking each.

At C4019/C4020 both readers list a track and unfinished railway. B also
records track in both Clear hexes. B’s sole doubt on this side concerns
whether the separate C3920 branch clips the vertex. Keep `uncertain = true`
for that branch. The agreed track satisfies §8.33 in either direction.
Halving 2 CP and 4 BP gives 1 CP and 2 BP. Neither C3920 exit is priced.

For example, from the [§60.31 deployment](../../data/rules/scenarios.txt)
at C3918, C3919 then C3920 cost 3 CP and 6 BP together. The next step to
C3921 has blue bars and returns `None`. From §60.41's C3721, the track to
C3821 has a price but the slope to C3922 does not. These are static queries.
Stacking, traffic under §8.34, force eligibility and actual movement orders
remain separate.

For the 35 marked sides, `Features::Assessed` exposes the combined marks,
uncertainty, any high endpoint and prior observations. The 28 unpriced
sides include the two possible track exits at the Fort Capuzzo vertex,
coastal and water readings, and all 11 blue-bar sides. The
[border identification](../../docs/landforms.md) remains provisional.
On eight relief sides both readings agree on the high endpoint opposite
the splash under §8.35. Direction alone gives no movement authorization.
In particular, the interruption in the escarpment at C4020/C4121 supplies
no plain-track price or ruling on descent. Unpriced sides retain `None`
even where a mark is certain.
