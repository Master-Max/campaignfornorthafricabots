# Headless movement referee

Run the dependency-free Rust crate from the repository root.

```sh
cargo run --manifest-path engine/Cargo.toml --locked --offline
cargo test --manifest-path engine/Cargo.toml --locked --offline
```

The example sends one tank TOE strength point from B1219 through B1225.
It spends **12 CP and 12 Fuel**, leaving 3 CP and no onboard fuel. The
referee rejects a duplicate order as stale and replays the move to revision 1.
The path and basic CPA of 15 are fixture choices. The printed §49.13 example
supplies the strength, rate, CP expenditure and expected fuel bill.

## What the tests exercise

| Evidence | Implementation and limits |
|---|---|
| [§§8.0–8.13, pp. 13–14](../source/CampaignNorthAfrica.pdf#page=13) and [§8.37, p. 70](../source/CampaignNorthAfrica.pdf#page=70) | Check every consecutive crossing on the [sheet B route](fixtures/route.md). Clear terrain costs a motorized unit 2 CP per entry. The six edges work in either direction. All other edges fail. |
| [§§6.21 and 8.16, pp. 13–14](../source/CampaignNorthAfrica.pdf#page=13) | The host sets an available movement budget in half CP, at most 30 for this fixture. Spending beyond basic CPA can affect cohesion in the full game. This slice excludes that choice. |
| [§§49.13–16, p. 67](../source/CampaignNorthAfrica.pdf#page=67) | Sum movement in half CP, round up once per complete path to groups of 10 half CP, then multiply by rate 4 for one tank point. Onboard capacity is 15 ÷ 5 × 4 = 12 Fuel. Check the full bill at the origin. No external sources or refuelling. |

**Open fuel discrepancy.** The [p. 106 Fuel Consumption Chart](../source/CampaignNorthAfrica.pdf#page=106)
lists 3.2 Fuel for 4 CP at rate 4. The [arithmetic](src/movement.rs) follows
§49.13 and charges 4 Fuel for that move. The [integration tests](tests/segment.rs)
pin this provisional interpretation. No partial group carries into another
segment here. See the [September errata index](../ingestion/september-1979.md)
for the status of later corrections.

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
