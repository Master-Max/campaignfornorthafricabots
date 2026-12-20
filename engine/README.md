# Headless Rust engine

For the current §64 rehearsal and its limits, see the [campaign handoff](../docs/handoff.md). The examples below cover earlier component checks.

Run the dependency-free Rust crate from the repository root.

```sh
cargo run --manifest-path engine/Cargo.toml --locked --offline
cargo test --manifest-path engine/Cargo.toml --locked --offline
cargo run --manifest-path bots/Cargo.toml --locked --offline --example land_turn
```

The first command runs the original movement fixture. The last runs a
[private host rehearsal](../bots/examples/land_turn.rs) with practice bots,
initiative, weather and one Commonwealth A10 stop. The host replays the
recorded decisions and rolls. Other phases have scripted acknowledgments.
See the [accepted scope](../docs/backlog.md#one-stop-land-rehearsal) and
[current work queue](../docs/engine-work.md).

**Single-order fixture accepted at `1fe09ad`.** The example starts with one eligible tank TOE strength point,
a 15 CP basic allowance and 12 Fuel Points on board. One order moves from
B1219 through B1225, leaving 3 CP and no fuel. A duplicate order is stale.
Replay matches revision 1. This is a narrow fixture with no general movement
acceptance. See the [bounded review decision](../docs/backlog.md#single-order-movement-review).

## What the tests exercise

- **Printed regression.** [§49.13, p. 67](../source/CampaignNorthAfrica.pdf#page=67)
  gives one tank strength point at rate 4 spending 12 movement CP and consuming
  12 Fuel Points. The chosen route, eligibility and starting balances belong to
  the fixture.
- **Chart cell and derived cost.** [§8.37, p. 70](../source/CampaignNorthAfrica.pdf#page=70)
  charges 2 CP for Clear in the Mot column. Six entries on the [sheet B route](fixtures/route.md)
  therefore cost 12 CP. Only the six listed edges in either direction are supported.
- **Provisional ruling.** The [movement matrix](tests/movement_matrix.rs)
  checks hand-derived bills across starting balances for one to seven entries
  and rejection at eight entries, which exceeds both limits.
  It rounds once for one path under §49.13. For a 2 CP entry at rate 4, this
  charges 4 Fuel Points. The [§49.19 chart, p. 106](../source/CampaignNorthAfrica.pdf#page=106)
  lists 1.6 per vehicle. [`fuel/rounding`](../docs/ambiguities.md#cases-that-change-movement)
  remains open. The rejection with 2 Fuel Points protects the provisional choice.
- **Structural checks.** The [segment tests](tests/segment.rs) and matrix
  check seat access, rejection without mutation, balances, history and replay.
  These checks do not establish domain rulings.

The fixture uses the [§49.14 capacity formula](../source/CampaignNorthAfrica.pdf#page=67)
for this tank only (15 ÷ 5 × 4 = 12). It checks the full charge against onboard
fuel at the origin. One order cannot decide carry between segments or how to
combine supply sources under §§49.15–16. See [`fuel/segments` and
`fuel/partial-supply`](../docs/ambiguities.md#cases-that-change-movement)
and the [September §49.14 clarification](../ingestion/source-followup.md#september-1979-printed-addenda) on same-hex supply. The fixture excludes
refueling and movement beyond basic CPA.

## Trust and replay

The host creates a [Scenario and Referee](src/referee.rs) for an eligible unit.
It authenticates the seat outside the crate and passes that identity separately
to `view` and `submit`. The [client order](src/protocol.rs) contains only the
expected revision and a path of 2–31 string identifiers, including the origin.
Each identifier is limited to 64 bytes. These are implementation bounds.

Every rejection leaves location, balances, revision and history unchanged.
One successful order closes the segment even if CP remain. The host retains
zero or one accepted record in memory. Keep `history` private to the host.
`Referee::replay` takes the original trusted setup, recorded orders and
an independently retained terminal revision. It validates the history length,
rechecks the command and compares the full recomputed receipt. This detects
inconsistent records. Authenticating the log against a replacement with a
different valid history requires separate trusted storage.

The example isolates movement cost and onboard fuel. It assumes empty terrain
and no enemy control. Required vehicle breakdown checks (§§8.11 and 21),
weather, stacking, combat, further segments and complete scenarios remain
outside this movement-only example. The [practice bots](../bots/README.md)
use the headless seat interfaces.
See [engine boundaries](engine.md) and the [architecture plan](architecture.md)
for the wider design. G1 remains open.

## Breakdown at a stop

The lead [accepted the isolated calculation](../docs/backlog.md#breakdown-calculation-review)
at `ec9d370` for one eligible unit of trucks or one tank type, with a known
Breakdown Adjustment Rating and fixed normal or hot weather. The host supplies
BP increments in half points and ordered dice when required (61 means 6 then 1).
The [calculator](src/breakdown.rs) follows [§21.38](../source/CampaignNorthAfrica.pdf#page=102)
and §§21.31 and 21.34 despite the overview’s conflicting sum. See the
[hand cases](fixtures/breakdown-cases.md), [Rust tests](tests/breakdown.rs)
and [ambiguity register](../docs/ambiguities.md#breakdown-at-a-stop).

- **Provisional choices.** An adjusted column below 4–10 consumes no dice
  (`breakdown/below-table-roll`). The [§21.35 exception](../source/CampaignNorthAfrica.pdf#page=34)
  ignores a 10% result for a single point, provisionally including a lone
  Truck Point (`breakdown/single-truck`).
- **Unresolved results.** `AmbiguousThird` stops resolution if 33% and one third
  yield different losses after rounding up (`rule-21-34/third`).
  `AmbiguousRepeatAtCap` flags a rise in the raw BP band when both adjusted
  columns are 71+ (`breakdown/repeat-at-cap`). The previous adjusted column
  alone cannot distinguish a repeat in the same band from a rise hidden by
  the cap. Retain the raw band at the last check.

Mixed units, storms, allocation, placement and recovery are outside this scope.

## First-stop referee

The [stop referee](src/referee.rs) settles the [first movement stop](fixtures/movement-stop.md)
and records a numbered marker on breakdown. The [owner record tests](tests/stop_record.rs)
distinguish usable CP from unspent CP. The Land rehearsal covers one stop only.
Repeated stops and general campaign play remain outside that acceptance.
