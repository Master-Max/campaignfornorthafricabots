# Campaign handoff

**Paused with no active assignments.** The shutdown snapshot on `main` is `4c207fd`. The public branch [wip/campaign-stage-two-851135a](https://github.com/Will-Morr/campaignfornorthafricabots/tree/wip/campaign-stage-two-851135a) preserves six unfinished files at `ddaa288`, directly on that snapshot. Keep the drafts separate from `main`. G0 covers archive integrity. [G1 remains open](backlog.md#g1--reviewed-rules-and-semantic-game-definition).

## Replay the opening on main

Run from the repository root with Cargo on PATH. With a default rustup install, use `export PATH="$HOME/.cargo/bin:$PATH"` if needed.

```sh
cargo run --manifest-path bots/Cargo.toml --locked --offline --example opening_move
cargo run --manifest-path bots/Cargo.toml --locked --offline --example opening_move -- --frontier-reaction
```

- **Quiet opening** reaches GT1 Stage 2 §48 VI.C.3 after water distribution and attrition. Vehicle water stays reserved aboard. No Stage 2 CP expenditure is authorized.
- **Paid frontier alternative** sends RNF to C3820 in GT1 Stage 1. After the Commonwealth declaration and Italian IX(L) Reaction, play returns to the **same V.H.1**. The follower has yet to act. This run assumes border access and a detachment charge of 1 CP each for IX(L) and its parent division. The [other readings](../engine/fixtures/frontier-reaction.md) remain open.
- **Earlier frontier stops** — Replace `--frontier-reaction` with `--frontier` to record an attempt without moving or `--frontier-paid` to move RHA to C3820 and pause for Reaction.

All traces are **private referee output**. One trusted host supplies dice, retains the journals and certifies outside effects such as Air. Policies see only authorized views. Checkpoint replay here provides neither durable recovery nor isolation for untrusted clients. The [combined clock](../engine/fixtures/full-clock.md) schedules 333 stages. Calendar runs and victory snapshots test separate components. A complete campaign simulation is still ahead.

## Verify the baseline

```sh
python3 tools/engine_work.py --check
python3 tools/engine_work.py --active
python3 tools/engine_work.py --ready
python3 tools/engine_work.py --why campaign
cargo test --manifest-path engine/Cargo.toml --locked --offline
cargo test --manifest-path bots/Cargo.toml --locked --offline
```

At shutdown the table had 108 rows, 48 integrated within their stated scope and zero reserved. See [checkout verification](../README.md#verify-a-checkout) for the separate LFS archive and Python checks.

## Restart only on explicit instruction

1. **Confirm the starting point.** Read the [gate](backlog.md) and [dependency table](engine-work.md#first-playable-orders), then run the checks above. Fetch the public WIP branch if needed. Inspect `git diff --name-status 4c207fd ddaa288`. Use the restore commands below only on a **clean development branch** created from current `main` with `git switch -c resume-campaign main`. Before each restore, check `git status --short` and compare the listed paths against `4c207fd`. Reconcile any newer edits manually. Never merge or cherry-pick the whole draft. The lead reserves each row with `*` before dispatch.

2. **Finish the `split-opening` bot first.** Restore only the four bot files. The draft `--split` diagnostic remains unverified.

   ```sh
   git restore --source=ddaa288 --worktree -- \
     bots/examples/opening_move.rs bots/examples/opening_move/split.rs \
     bots/tests/opening_move/repeat.rs bots/tests/opening_move/split.rs
   cargo test --manifest-path bots/Cargo.toml --locked --offline --test opening_move
   cargo run --manifest-path bots/Cargo.toml --locked --offline --example opening_move -- --split
   ```

   Vary [RNF and RHA as first movers, carrier assignments and starting fuel](../engine/fixtures/split-opening.md). Bind both original ordered setup journals before opening. Reject reversed grants even with equal balances. Exercise a paid repeat and legal finish fallback through Italian G, stopping before Italy acts. Keep stationary §8.23 eligibility, local sharing and per-segment billing provisional. Review and commit separately.

3. **Build `stage-two-move` from the quiet run.** The [blind cases](../engine/fixtures/stage-two-move.md) at `a7f8d77` need independent review against scarce and ample [actual C.3 accounts](../bots/tests/opening_move/water.rs). The two engine files alone cannot build. The declared `orders` and `tests` modules are missing.

   ```sh
   git restore --source=ddaa288 --worktree -- \
     engine/src/opening_move/reply/continuation/handover/stage/water.rs \
     engine/src/opening_move/reply/continuation/handover/stage/water/movement.rs
   ```

   Record remaining Organization, arrivals, Fleet, all Air steps and reserves before the declared first side moves or holds. Test both declarations. Use surviving strength, shortages, loads, local fuel and current CP. Settle only applicable reserved water at first CP use and pay fuel once. Recheck capacity, track passage versus a stop with a five-point division, and fresh eligibility. Stage 1 repeat rights expire.

4. **Start `frontier-follower` separately.** There is no draft. Before implementation, derive fresh blind cases after [IX(L) reacts or declines](../engine/fixtures/frontier-reaction.md). Preserve the original declaration, positions, control and remaining cargo. Offer the Commonwealth a follower or finish without reactivating the leader. Reassess entry, control, permitted responses and obligations on the actual second arrival.

Start every row with [extracted evidence](index.md#choose-evidence-first). Withhold answers, code and tests during blind design. Require [fresh independent review](review-assignments.md#review-a-rust-mechanic) and recheck fixes before acceptance. Verify privacy, conserved balances, atomic rejection and deterministic replay. After bounded acceptance exercise authorized seat policies and replay downstream joins. The lead alone records checked revisions and acceptance. Check both dependency columns. `response` and `formation` still block the Reaction join. `works` blocks the Stage 2 join. Preserve [unresolved readings](ambiguities.md).

## Longer-term work

Develop only the [full §64 campaign](backlog.md#campaign-scope), from GT1 Stage 1 through GT111 Stage 3 or earlier victory. Import only §60 setup and initiative. Include every §48 Air Game Only step alongside Land and detailed Logistics.

- [G1](backlog.md#g1--reviewed-rules-and-semantic-game-definition) — Complete independent source, chart, map, force and record review. Resolve gameplay disputes and audit coverage.
- [G2](backlog.md#g2--rust-authority-and-replay-contracts) — Finish authority, private projections, durable replay and recovery, including stale sibling histories.
- [G3](backlog.md#g3--first-visual-slice) — After G1 and G2, verify seat-safe playback. Keep the viewer draft dormant until then.
- [G4](backlog.md#g4--complete-simulation-and-conformance) — Join the full opening, turns, supply, combat, Air, naval effects and victory. Independently verify both early endings, final scoring, privacy and endurance.
- [G5](backlog.md#g5--ten-seat-bot-campaign) — After G4, run and independently replay a ten-process baseline with reconnects before competitive comparisons.
