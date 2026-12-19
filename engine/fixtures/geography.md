# Geography evidence

Run `.venv/bin/python -m campaign.geography` from the repository root. The
exporter rechecks [board geometry](../../game/export_board.py), including
the seam audit and the checked-in board fixture. It reads local extracts only.
Run `.venv/bin/python -m unittest tests.test_geography tests.test_export_board`
and `cargo test --offline --manifest-path engine/Cargo.toml --lib geography::`.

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
| Checked Clear | 21 |
| Visual only | 79 |
| Inferred only | 6,977 |
| Conflicting fills | 2 |

The [semantic records](../../data/semantic/hexes.jsonl) retain the original
methods. The 21 checked cells also have inferred atlas colors. The two seam
conflicts retain both colors at A5534/B5501 and B4534/C4501. Place flags do
not fix a symbol's exact location. Of 183 point readings, 182 are provisional
visual observations and the E3714 port is disputed.

| Undirected side reading | Count |
|---|---:|
| Checked unmarked | 44 |
| Observations only | 86 |
| Observations and candidates | 28 |
| Candidates only | 4,094 |
| Unknown | 16,488 |

Each provisional mark links to its JSONL line for scan addresses, notes and
any ink direction. No high side is established. The [feature inventory](../../data/features/coverage.json)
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
