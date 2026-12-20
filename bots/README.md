# Headless practice bots

For the current §64 opening, see the [campaign handoff](../docs/handoff.md) for commands from the repository root and the stopping point of each run.

Run from this directory with the adjacent engine checkout.

```sh
cargo run --locked --offline --example opening_move
cargo run --locked --offline --example opening_move -- --frontier-reaction
cargo run --locked --offline --example movement
cargo run --locked --offline --example land_turn
cargo run --locked --offline --example land_cycle
cargo run --locked --offline --example assault_decision
cargo run --locked --offline --example calendar_turns
cargo run --locked --offline --example campaign_boundaries
cargo test --locked --offline
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
```

The §64 campaign begins in September 1940 at GT 1 stage 1.
[calendar_turns](examples/calendar_turns.rs) replays the dates through GT 111
with the existing Land component clock, scripted work and one A10 stop.
[campaign_boundaries](examples/campaign_boundaries.rs) checks selected
host-certified snapshots for automatic victory, withdrawals and final scores.
Neither exercise simulates the combined §48 campaign.

The [Land turn example](examples/land_turn.rs) prints a private host trace.
Two seats make schedule choices. The Commonwealth A10 policy waits for
Normal weather on sheet B, then makes one stop. The host checks replay
against recorded decisions and rolls. Other work is scripted and repeat
eligibility is assumed. See the [one-stop decision](../docs/backlog.md#one-stop-land-rehearsal)
and [current work queue](../docs/engine-work.md).

In [land_cycle](examples/land_cycle.rs), two policies use separate seat views
to move synthetic tanks and answer Reaction on Clear terrain. The quiet run
completes three stages. Changing the rally goal in the opposed runs leads to
a stop before combat or at disputed §8.53(c) eligibility. Each policy attempts
at most one voluntary segment per portion.

[assault_decision](examples/assault_decision.rs) prints a **private host audit**.
The attacker chooses whether to commit tanks alongside infantry using turn 31
ratings and available ammunition. When §15.82 applies, the defender chooses
full withdrawal or standing with extra losses. Partial retreat, movement and
casualty allocation are outside this exercise. Both examples replay recorded
choices without consulting the policies again.

## Debug transit offline

From the repository root, run the [Clear-patch exercise](examples/debug_transit.rs).
The [transit bot](examples/transit.rs) deliberately encounters a blocked proposal
in this practice test. Its retry uses the ordinary rejection and owner view.
Diagnostic explanations stay outside the policy. This exercise sets no policy
for scored play.

```sh
cargo run --locked --offline --manifest-path bots/Cargo.toml --example debug_transit
cargo run --locked --offline --manifest-path bots/Cargo.toml --example debug_transit -- --all --jsonl
```

By default only failures appear. `--all` includes accepted attempts and passes.
The final move spends 2 CP. Breakdown leaves 9 unspent and zero usable.
`--jsonl` emits one object per displayed attempt with a stable result code.

**Private referee use only.** `--host` adds the actual obstruction and die
accounting. Append `--record FILE` to create a new private file on Unix
(mode 0600). Keep it outside the checkout. Use `--replay FILE` instead to
reapply the saved setup, windows, dice and orders, including rejections,
without consulting the current policy. Replay checks the whole recording
before printing. Invalid input or a differing attempt exits nonzero.
The v1 format is limited to 64 KiB and detects accidental changes. It
provides no authentication. Keep recordings and host output away from seats.

## Single-move example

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
Points, leaving 3 CP and no fuel. The movement-only example excludes breakdown, other units, refueling, further
segments, general routing and competitive play.

## First stop and breakdown

Run `cargo run --locked --offline --example stop` from this directory.
The [host](examples/stop.rs) runs the same synthetic order twice with different
private scripts. The [adapter](examples/support/stop.rs) passes only the same
movement observation, public prices, line and goal to the policy. The referee
settles the stop after six Clear entries (24 BP). Under [the first-stop
assumptions](../engine/fixtures/movement-stop.md), §21.35 ignores a 10% result
for one tank TOE point and rounds a 25% loss up to one broken point. Both
orders reach B1225 and close the segment. The remaining 3 CP confer no further
move. The [tests](tests/stop.rs) check owner results, abstention, rejection
before and after commitment, and replay. Dice and history stay with the host.
This assumes a non-HQ tank, neutral BAR, normal weather and no §21.41 enemy
exception. No printed tank model, towing, repairs or second stop is simulated.

### Optional private paper record

Run this Bash example from the repository root in the owner's private session.
It creates a fresh sheet in a private temporary directory. The log CLI provides
no seat isolation. Keep the file and review output private.

```bash
(
  set -eu
  umask 077
  work=$(mktemp -d)
  sheet="$work/repair.json"
  ~/.cargo/bin/cargo run --manifest-path bots/Cargo.toml --locked --offline \
    --quiet --example stop -- --owner-paper > "$work/fields"
  args=()
  while IFS= read -r field; do args+=(--set "$field"); done < "$work/fields"
  .venv/bin/python -m campaign.logs new vehicle-repair "$sheet"
  .venv/bin/python -m campaign.logs append "$sheet" --actor tank-owner "${args[@]}"
  .venv/bin/python -m campaign.logs review "$sheet"
  echo "$sheet"
)
```

Only a committed breakdown produces fields from the owner's view. On the
[Vehicle Repair Control Sheet](../source/CampaignNorthAfrica.pdf#page=181),
row `vehicles.01` gets `.location` (B1225), `.type` (Tank) and `.state`
(Broken down). Leave `.count` blank because the fixture supplies TOE strength
points and the sheet asks for individual vehicles. This is a partial mapping
for [§21.42](../source/CampaignNorthAfrica.pdf#page=34). The printed sheet has
no marker-number column. The referee assigns a numbered marker on breakdown
and stores its ID in the private repair entry. The [paper export](examples/support/stop.rs)
uses row 01 of a fresh sheet and omits the marker ID, audit fields and notes.
See the [form review](../data/logs/reviews/vehicles.md) for limits on its use.
