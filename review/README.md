# Land replay review

Open a standalone HTML export and drag the timeline to scrub the recorded replay. Pause or step through individual orders or clock slots. All exports are **referee-private**. They combine information from both sides of a synthetic exercise on the Clear Sheet B patch. Keep them out of player seats.

- [Movement and Reaction](land.html) shows three runs. **Quiet advance** reaches turn end after three Operations Stages. In **Hold position**, Axis declines Reaction and enemy control remains, so play stops before required combat. In **Withdraw and return**, renewed control stops play before a second reply because §8.53(c) eligibility remains disputed.
- [Phase clock](phase-clock.html) follows the quiet run through 118 observations from initiative to turn end, including all 15 bot orders. Empty slots show schedule progression only. The replay resolves no combat, recovery or campaign outcome.
- [Opposed barrage](engagement.html) compares two bot runs through the first Operations Stage. Use **Fire 1** or **Fire 2** to inspect simultaneous shots and losses. Keeping 4 Ammo in reserve stops Axis after one exchange. With no reserve it repeats once. The [synthetic fixture](../engine/fixtures/land-engagement.md) fixes the approach, Forward positions, Gun #1 targets, dice and paid Commonwealth departure. It uses §32 abstract supply and excludes Reaction, retreat, assault and further stages.
- [One barrage or two?](turn.html) opens on the two Axis destinations in Stage V. **Play** starts both runs at the approach. Use the stage tabs or timeline to compare the second exchange, paid departure and [Stage IV recovery](../engine/fixtures/engagement-turn.md). The [exporter](../bots/examples/turn_review.rs) records [both runs](turn.json) through turn end with fixed Axis initiative, ordinary weather and no arrivals. No new contact, resupply or next week follows.

## Reproduce from the repository root

The [movement exporter](../bots/examples/land_review.rs) replays the recorded orders before emitting [the three traces](land-traces.json). The [clock exporter](../bots/examples/phase_clock_review.rs) updates the embedded quiet trace in place. The [engagement exporter](../bots/examples/engagement_review.rs) replays each recorded decision before writing [the two branches](engagement.json).

```sh
cargo run --quiet --locked --offline --manifest-path bots/Cargo.toml --example land_review > review/land-traces.json
python3 review/build_land.py
cargo run --locked --offline --manifest-path bots/Cargo.toml --example phase_clock_review
cargo run --quiet --locked --offline --manifest-path bots/Cargo.toml --example engagement_review > review/engagement.json
python3 review/build_engagement.py
cargo run --quiet --locked --offline --manifest-path bots/Cargo.toml --example turn_review > review/turn.json
python3 review/build_turn.py
```

To check the committed traces without rewriting them, run

```sh
cargo test --locked --offline --manifest-path bots/Cargo.toml --example land_review
cargo test --locked --offline --manifest-path bots/Cargo.toml --test engagement_review
cargo test --locked --offline --manifest-path bots/Cargo.toml --test turn_review
cargo run --locked --offline --manifest-path bots/Cargo.toml --example phase_clock_review -- --check
```
