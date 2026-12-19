# Land replay review

Open either standalone HTML export and drag the timeline to scrub the recorded replay. Pause or step through individual orders or clock slots. Both exports are **referee-private**. They combine information from both sides of a synthetic exercise on the Clear Sheet B patch. Keep them out of player seats.

- [Movement and Reaction](land.html) shows three runs. **Quiet advance** reaches turn end after three Operations Stages. In **Hold position**, Axis declines Reaction and enemy control remains, so play stops before required combat. In **Withdraw and return**, renewed control stops play before a second reply because §8.53(c) eligibility remains disputed.
- [Phase clock](phase-clock.html) follows the quiet run through 118 observations from initiative to turn end, including all 15 bot orders. Empty slots show schedule progression only. The replay resolves no combat, recovery or campaign outcome.

## Reproduce from the repository root

The [movement exporter](../bots/examples/land_review.rs) replays the recorded orders before emitting [the three traces](land-traces.json). The [clock exporter](../bots/examples/phase_clock_review.rs) updates the embedded quiet trace in place.

```sh
cargo run --quiet --locked --offline --manifest-path bots/Cargo.toml --example land_review > review/land-traces.json
python3 review/build_land.py
cargo run --locked --offline --manifest-path bots/Cargo.toml --example phase_clock_review
```

To check the committed traces without rewriting them, run

```sh
cargo test --locked --offline --manifest-path bots/Cargo.toml --example land_review
cargo run --locked --offline --manifest-path bots/Cargo.toml --example phase_clock_review -- --check
```
