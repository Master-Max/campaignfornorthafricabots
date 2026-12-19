# Sheet B clear terrain patch

`Board::route_patch()` covers B1119–B1125, B1219–B1225 and B1319–B1325.
`Board::example()` still covers only the [middle row](route.md). The boundary
limits the fixture. It says nothing about passability beyond these cells.

## Map reconciliation

On [PDF p. 189](../../source/CampaignNorthAfrica.pdf#page=189), rotate the
embedded sheet 90° clockwise. The native crop from (3380, 8060) to
(4935, 8670) shows the 21 printed numbers, plain Clear interiors and all
44 internal sides without crossing features. The PDF SHA-256 matches
[reading A](../../data/map/route-readings/a.json) and
[reading B](../../data/map/route-readings/b.json). Both agree on every
printed number and side after ignoring the case of “Clear” and treating
side endpoints as unordered. Neither flags features or uncertainties.

The [semantic records](../../data/semantic/hexes.jsonl) agree on all 21
identifiers, terrain and empty feature lists. Their terrain remains inferred
and unreviewed in the archive. Filtering their neighbors to these cells
gives 88 directed links, reciprocal in every case. The [atlas](../../data/map/atlas.json)
starts the three rows at (56, −10), (57, −11) and (57, −12) respectively.
Each step east increases q by one. Rows 11 and 13 lie half a cell west of
row 12. Each outer row shares 13 sides with the middle row, in addition
to the 18 east–west sides across the three rows.

## Entry costs and limits

[§§8.13 and 8.31–8.37, p. 14](../../source/CampaignNorthAfrica.pdf#page=14)
require consecutive entries and refer to the
[terrain chart on p. 70](../../source/CampaignNorthAfrica.pdf#page=70).
Clear gives 2 motorized CP and a Breakdown Value of 4 per destination,
stored separately as 4 half CP and 8 half BP. No side adds a cost.
The [addenda check](../../docs/terrain-movement-review.md) identifies no
change to these cells. The September track and Major City corrections
do not apply. Other [chart disputes](../../docs/terrain-review.md) remain open.

The [tests](../tests/route_patch.rs) check all 441 ordered pairs, including
21 self pairs, from the printed stagger. They exclude the surrounding rim
and malformed addresses. A five-entry route and its reverse each spend
10 CP. These are regression examples for an eligible unit on an otherwise
empty board without enemy control, weather effects or overlays. They do
not establish general movement legality or whole-map review.
