# Headless engine entry point

Build and test one headless Rust mechanic at a time. See the [Rust guide](README.md) for the current implementation and the [work queue](../docs/backlog.md) for sign-off. [Architecture](architecture.md) distinguishes the current scope from the eventual referee, private projections and replay contracts.

## First movement segment

Use one land movement order and the unit’s on-board fuel. The [sheet B fixture](fixtures/route.md) gives one eligible tank strength point six Clear crossings from B1219 through B1225. The route, eligibility and available movement budget are test assumptions. The printed example supplies the fuel calculation.

1. Check the route and charge movement CP from the appropriate [§8.37 row, column and notes](../docs/terrain-review.md) on [PDF p. 70](../source/CampaignNorthAfrica.pdf#page=70). Check relevant entry and crossing exceptions. Keep unknown cells and disputed Track costs explicit.
2. Apply [§49.13, PDF p. 67](../source/CampaignNorthAfrica.pdf#page=67) to movement expenditure. For one vehicle TOE Strength Point, each five movement CP or fraction costs one fuel consumption rate. The printed tank example spends 12 CP at rate 4 and consumes 12 Fuel Points. Test the five-CP boundary and exclude non-movement expenditure. Keep fuel from other sources and replenishment outside this first example. Check §§49.12–49.16 and the [September corrections](../ingestion/source-followup.md) before extending it.
3. Validate the entire order before committing position, CP and fuel together. An unsupported crossing or insufficient on-board fuel in this fixture must leave the state and event history unchanged. Replay an accepted order from the same initial state and compare every resulting balance and position.

**Unresolved fuel calculation.** The [§49.19 chart on p. 106](../source/CampaignNorthAfrica.pdf#page=106) gives 3.2 Fuel Points at 4 movement CP and rate 4. Applying §49.13’s fraction rule gives 4. The [Rust example](README.md#what-the-tests-exercise) uses the latter provisionally. A passing regression test protects that choice from accidental change without settling the conflict.

Run the tests and state the supported scope and limitations. Then [fresh reviewers](../docs/review-assignments.md#review-a-rust-mechanic) check test coverage and validity against the printed example and relevant cells. Fix and recheck findings before acceptance. Cite rule numbers and chart positions directly. Record ambiguities that change the result in `docs/ambiguities.md`. Keep unsupported interactions outside the claimed scope. This slice requires neither full prose annotations nor a display client.

## Locate supporting records

| Need | Read |
|---|---|
| One case or exception | `python -m campaign.lookup rule 8.42` and [evidence policy](../docs/evidence.md) |
| One board address | `python -m campaign.lookup hex A0134` or [semantic hex records](../data/semantic/hexes.jsonl) |
| One physical counter | `python -m campaign.lookup counter s01-r01-c01` or [semantic counter records](../data/semantic/counters.jsonl) |
| Chart, log or page | [Task router](../docs/index.md) |

Hex records contain a canonical ID, alternate printed IDs, six-direction
neighbor references where present, preliminary terrain and its method,
conflicting readings, optional location, place-level features, evidence
page numbers, and review flags. M addresses are synthetic and detached.
An absent feature is unknown. Adjacency alone does not grant permission to
move. Resolve aliases before joins. All records await independent review.

The engine should consume versioned data for each supported mechanic
with no artwork or rendering dependencies. Presentation reads authorized
events and joins display assets by stable IDs. Changes to fonts, coordinates
or scan quality must leave simulation state, hash and replay unchanged.

For a source comparison, rebuild the hex inventory with
`python -m campaign.hex_records`. The generator reads the existing archive
JSON with the Python standard library. Reading the result requires no scans,
PDF, browser, graphics libraries or network. Run
`python -m unittest tests.test_hex_records` to check the separation.
