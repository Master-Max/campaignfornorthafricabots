# Headless movement referee

Run the dependency-free Rust crate from the repository root.

```sh
cargo run --manifest-path engine/Cargo.toml --locked --offline
cargo test --manifest-path engine/Cargo.toml --locked --offline
```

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
outside its scope. There is no transport, durable store, UI or bot.
See [engine boundaries](engine.md) and the [architecture plan](architecture.md)
for the wider design. G1 remains open.

## Next transition

First test the [§21.38 breakdown roll](../source/CampaignNorthAfrica.pdf#page=102)
in isolation for one homogeneous group of trucks or tanks, a known Breakdown
Adjustment Rating and normal or hot weather. Use ordered dice and check the
[printed §21.34 example and §21.35 exception](../source/CampaignNorthAfrica.pdf#page=34).
Keep mixed groups and the disputed sandstorm adjustment outside this step.

Then connect the calculation to the referee when movement stops. Use [points accumulated and checks already made](../source/CampaignNorthAfrica.pdf#page=33)
within the current Operations Stage. Reset that total at stage end. For a non-HQ tank in normal weather, the same six Clear
entries add 24 Breakdown Points at 4 each. Check the [HQ exemption](../source/CampaignNorthAfrica.pdf#page=45).
Test the resulting strength and balances, rejection without a draw, and replay
with recorded dice. Follow the [review sequence](../docs/review-assignments.md#review-a-rust-mechanic)
before accepting this extension.
