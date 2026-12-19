//! Independent expectations from engine/fixtures/transit.md.
#[path = "../examples/transit.rs"]
mod host;

use cna_bots::Intent;
use cna_engine::{
    protocol::Reject,
    referee::{
        transit::{Error, Event, Window},
        TankProfile::{A10Cruiser, ValentineMkII},
    },
};
use host::{play, setup, window, Run, OWNER};

fn offers() -> [Window; 4] {
    [1, 2, 3, 4].map(window)
}

#[derive(Debug, PartialEq, Eq)]
struct Stop<'a>(&'a str, u32, u32, u32, Option<[u8; 2]>, u8, u32);

// Hex, CP left, onboard FP, cumulative BP, actual pair, percent, broken TOE.
fn stops(run: &Run) -> Vec<Stop<'_>> {
    run.game
        .history()
        .iter()
        .filter_map(|event| {
            let Event::Moved {
                movement,
                tank,
                dice,
                raw_percent,
                ..
            } = event
            else {
                return None;
            };
            let view = &movement.receipt.after;
            assert_eq!(view.remaining_half_cp % 2, 0);
            assert_eq!(tank.cumulative_half_bp % 2, 0);
            assert!(view.segment_closed);
            Some(Stop(
                &view.hex,
                view.remaining_half_cp / 2,
                view.onboard_fuel,
                tank.cumulative_half_bp / 2,
                *dice,
                *raw_percent,
                tank.broken,
            ))
        })
        .collect()
}

const FIRST: Option<[u8; 2]> = Some([1, 1]);

#[test]
fn split_skips_second_draw_and_unsplit_never_sees_pair_two() {
    for (profile, first, second, percent, broken) in
        [(A10Cruiser, 4, 2, 25, 1), (ValentineMkII, 6, 3, 10, 0)]
    {
        let start = setup(profile, vec![[1, 1], [6, 2]]);
        let split = play(start.clone(), "B1225", 1, &offers());
        assert_eq!(
            stops(&split),
            [
                Stop("B1220", 13, first, 4, FIRST, 0, 0),
                Stop("B1221", 11, second, 8, None, 0, 0),
                Stop("B1222", 9, 0, 12, Some([6, 2]), percent, broken),
            ]
        );
        if broken == 1 {
            assert_eq!(split.decisions.len(), 3);
            assert_eq!(split.game.view(OWNER).unwrap().usable_half_cp(), 0);
        } else {
            assert_eq!(split.decisions[3].intent, Intent::Abstain);
            assert_eq!(split.game.history().last(), Some(&Event::Closed(4)));
        }
        let direct = play(start, "B1222", 6, &offers());
        assert_eq!(stops(&direct), [Stop("B1222", 9, second, 12, FIRST, 0, 0)]);
        assert_eq!(direct.decisions[1].intent, Intent::Abstain);
    }
}

#[test]
fn five_then_one_crosses_the_next_band_for_both_profiles() {
    for (profile, fuel, percent, broken) in [(A10Cruiser, 2, 25, 1), (ValentineMkII, 3, 10, 0)] {
        let run = play(setup(profile, vec![[1, 1], [5, 4]]), "B1225", 5, &offers());
        assert_eq!(
            stops(&run),
            [
                Stop("B1224", 5, fuel, 20, FIRST, 0, 0),
                Stop("B1225", 3, 0, 24, Some([5, 4]), percent, broken),
            ]
        );
    }
}

#[test]
fn private_first_pair_changes_only_subsequent_play() {
    for (profile, fuel, percent) in [(A10Cruiser, 4, 50), (ValentineMkII, 6, 33)] {
        let broken = play(setup(profile, vec![[6, 6]]), "B1225", 1, &offers());
        let mobile = play(setup(profile, vec![[1, 1], [1, 1]]), "B1225", 1, &offers());
        assert_eq!(broken.decisions, mobile.decisions[..1]);
        assert_eq!(
            stops(&broken),
            [Stop("B1220", 13, fuel, 4, Some([6, 6]), percent, 1)]
        );
        assert_eq!(stops(&mobile).len(), 3);
        assert_eq!(broken.game.view(OWNER).unwrap().usable_half_cp(), 0);
        assert_eq!(broken.game.view("other"), Err(Reject::WrongSeat));
        assert_eq!(broken.game.history().len(), 2);
    }
}

#[test]
fn changed_origin_goal_and_balances_change_the_affordable_prefix() {
    let mut start = setup(ValentineMkII, vec![[1, 1]]);
    start.origin = "B1222".into();
    start.onboard_fuel = 3;
    let west = play(start.clone(), "B1219", 6, &offers());
    assert_eq!(stops(&west), [Stop("B1220", 11, 0, 8, FIRST, 0, 0)]);
    let east = play(start.clone(), "B1225", 6, &offers());
    assert_eq!(stops(&east), [Stop("B1224", 11, 0, 8, FIRST, 0, 0)]);
    start.remaining_half_cp = 6;
    let short = play(start, "B1225", 6, &offers());
    assert_eq!(stops(&short), [Stop("B1223", 1, 0, 4, FIRST, 0, 0)]);
}

#[test]
fn blocked_retry_uses_only_rejected_neighbor_and_same_revision() {
    let start = setup(A10Cruiser, vec![[1, 1], [6, 2]]);
    let mut windows = offers();
    windows[1].blocked.push("B1221".into());
    let clear = play(start.clone(), "B1225", 1, &offers());
    let reroute = play(start.clone(), "B1225", 1, &windows);
    assert_eq!(reroute.decisions[0], clear.decisions[0]);
    assert_eq!(reroute.decisions[1].intent, clear.decisions[1].intent);
    assert_eq!(reroute.decisions[1].result, Err(Error::Blocked));
    assert!(matches!(&reroute.decisions[2].intent,
        Intent::Move { expected_revision: 3, path } if path[0] == "B1220" && path[1] != "B1221"));
    assert_eq!(stops(&reroute).len(), 3);
    assert_eq!(stops(&reroute)[2].4, Some([6, 2]));
}

#[test]
fn ambiguous_block_on_second_route_preserves_the_first_stop() {
    // No authorized location on a rejected multi-entry order.
    let mut windows = offers();
    windows[1].blocked.push("B1223".into());
    let held = play(setup(A10Cruiser, vec![[1, 1]]), "B1225", 3, &windows);
    assert_eq!(held.decisions[1].result, Err(Error::Blocked));
    assert_eq!(held.decisions[2].intent, Intent::Abstain);
    assert_eq!(stops(&held), [Stop("B1222", 9, 2, 12, FIRST, 0, 0)]);
    assert_eq!(held.game.history().last(), Some(&Event::Closed(2)));
    let after = held.game.view(OWNER).unwrap();
    assert_eq!(after.movement.hex, "B1222");
    assert_eq!(after.movement.onboard_fuel, 2);
    assert_eq!(after.usable_half_cp(), 18);
    assert_eq!(after.tank.cumulative_half_bp, 24);
}
