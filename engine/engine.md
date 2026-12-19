# Headless engine entry point

**Planning only.** Check [the current gate](../docs/backlog.md). The records below
are source-review material. They cannot authorize a simulation or establish
legal actions. See [the architecture plan](architecture.md) for future Rust
boundaries, ordering, privacy and replay.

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

The future engine consumes an approved, versioned **semantic snapshot**
with no artwork or rendering dependencies. Presentation reads authorized
events and joins display assets by stable IDs. Changes to fonts, coordinates
or scan quality must leave simulation state, hash and replay unchanged.

For extraction review only, rebuild this inventory with
`python -m campaign.hex_records`. The generator reads the existing archive
JSON with the Python standard library. Reading the result requires no scans,
PDF, browser, graphics libraries or network. Run
`python -m unittest tests.test_hex_records` to check the separation.
