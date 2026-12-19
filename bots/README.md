# Single-move practice bot

Run from this directory with the adjacent engine checkout.

```sh
cargo run --locked --offline --example movement
cargo test --locked --offline
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
```

[The policy](src/movement.rs) takes the longest affordable prefix toward a goal
on a known line. It abstains for a closed segment, an unknown endpoint, an
already reached goal or an unaffordable first entry. Abstention submits nothing.
Even partial progress closes the segment once accepted.

[The trusted host](examples/support/mod.rs) authenticates through the referee's
seat API, projects the current view and supplies public hexes and cumulative
prices. It converts the intent to the engine's `Move` with the observed revision.
Only examples and tests depend on the engine. The library has no dependencies
or I/O. This separation assumes trusted code in one process and provides no
sandbox for third-party bots.

Scope follows the [single-order fixture](../engine/README.md) accepted at
`1fe09ad`. The host assumes [six identical reversible Clear crossings](../engine/fixtures/route.md)
at 2 CP each (§8.37), unique ordered hexes and one eligible rate-4 tank strength
point. The engine quotes each distance independently using provisional §49.13
whole-path rounding and onboard fuel only. The example spends 12 CP and 12 Fuel
Points, leaving 3 CP and no fuel. No breakdown, other units, refueling, further
segments, general routing or competitive play are covered.
