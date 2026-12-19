//! Host cases from engine/fixtures/land-costs.md and §§17.22–26.
#[path = "../examples/morale.rs"]
mod demo;

use cna_engine::{
    morale::{
        Effect, Error,
        Side::{Attacker, Defender},
    },
    Side::{Axis, Commonwealth},
};
use demo::{
    policy::{choose, Battalion::*, Goal::*},
    Host,
};

const EXAMPLE: [[u8; 2]; 2] = [[4, 2], [2, 2]];

#[test]
fn own_cp_cohesion_and_goals_change_which_full_assault_is_committed() {
    let mut start = Host::new([14, 10], [0, 0], 0);
    let view = start.view(Commonwealth).unwrap();
    assert_eq!(choose(view, PressAttack), First);
    assert_eq!(choose(view, ProtectCohesion), Second);
    let tired_second = Host::new([14, 10], [0, -5], 0);
    let reversed = Host::new([10, 14], [0, 0], 0);
    for other in [tired_second, reversed] {
        assert_eq!(
            choose(other.view(Commonwealth).unwrap(), ProtectCohesion),
            First
        );
    }
    let initial = start;
    let record = start.play(ProtectCohesion, EXAMPLE).unwrap();
    assert_eq!(record.order, Second);
    assert_eq!(start.units[0], initial.units[0]);
    assert_eq!(start.units[1].spent_half_cp(), 30);
    assert_eq!(start.units[1].cohesion(), 0);
    assert_eq!(initial.replay(record), Some(start));
}

#[test]
fn immediate_assault_dp_feeds_the_printed_example_and_neighboring_chart_cells() {
    for (starting, pair, expected) in [
        (0, [4, 2], -1),
        (0, [5, 5], -1),
        (0, [6, 1], -2),
        (1, [5, 6], -1),
        (-1, [5, 6], -2),
    ] {
        let initial = Host::new([14, 10], [starting, 0], 0);
        let mut host = initial;
        let record = host.play(PressAttack, [pair, [2, 2]]).unwrap();
        assert_eq!(record.order, First);
        assert_eq!(host.units[1], initial.units[1]);
        assert_eq!(host.units[0].spent_half_cp(), 38);
        assert_eq!(host.units[0].cohesion(), i64::from(starting - 4));
        assert_eq!(
            record.effect,
            Ok(Effect::Shift {
                attacker: expected,
                defender: 0,
                columns: expected,
            })
        );
        assert_eq!(initial.replay(record), Some(host));
    }
}

#[test]
fn missing_cell_holds_the_paid_order_without_fallback_or_second_draw() {
    let initial = Host::new([14, 10], [0, 0], 0);
    let mut host = initial;
    let record = host.play(PressAttack, [[5, 6], [2, 2]]).unwrap();
    assert_eq!(record.effect, Err(Error::MissingRoll56AtMinusFour));
    assert_eq!(host.units[0].cohesion(), -4);
    assert_eq!(initial.replay(record), Some(host));
    let held = host;
    assert_eq!(host.play(ProtectCohesion, EXAMPLE), None);
    assert_eq!(host.submit(Commonwealth, First, EXAMPLE), None);
    assert_eq!(host, held);
    let mut altered = record;
    altered.dice[0] = [6, 5];
    assert_eq!(initial.replay(altered), None);
}

#[test]
fn hidden_defender_and_draws_do_not_change_the_choice_or_offer_a_surrender_veto() {
    for (cohesion, roll, expected) in [
        (0, [2, 2], Effect::Surrender(Attacker)),
        (-7, [6, 4], Effect::BothEngagedWithoutAssault),
    ] {
        // −11 means the +1 attacker cannot substitute under §17.26.
        let initial = Host::new([14, 10], [-7, 0], cohesion);
        let mut host = initial;
        let record = host.play(PressAttack, [[6, 6], roll]).unwrap();
        assert_eq!(
            record.before,
            Host::new([14, 10], [-7, 0], 0).view(Commonwealth).unwrap()
        );
        assert_eq!(record.order, First);
        assert_eq!(record.effect, Ok(expected));
        assert_eq!(host.view(Commonwealth), None);
        assert_eq!(initial.replay(record), Some(host));
    }
    let mut host = Host::new([14, 10], [-7, 0], -7);
    let record = host.play(PressAttack, [[1, 1], [6, 4]]).unwrap();
    assert_eq!(record.order, First);
    assert_eq!(record.effect, Ok(Effect::Surrender(Defender)));
}

#[test]
fn wrong_seat_and_invalid_draw_leave_no_charge_or_decision() {
    let mut host = Host::new([14, 10], [0, 0], 0);
    let before = host;
    assert_eq!(host.view(Axis), None);
    assert_eq!(host.submit(Axis, First, EXAMPLE), None);
    assert_eq!(host.submit(Commonwealth, Second, [[2, 3], [0, 4]]), None);
    assert_eq!(host, before);
}

#[test]
fn chart_gap_cannot_hide_invalid_dice_in_play_or_replay() {
    let initial = Host::new([14, 10], [0, 0], 0);
    let mut paid = initial;
    let valid = paid.play(PressAttack, [[5, 6], [1, 4]]).unwrap();
    assert_eq!(valid.effect, Err(Error::MissingRoll56AtMinusFour));
    assert_eq!(initial.replay(valid), Some(paid));

    for (pair, die) in [(1, 0), (1, 1), (0, 0), (0, 1)] {
        for invalid in [0, 7] {
            let mut malformed = valid;
            malformed.dice[pair][die] = invalid;
            let mut host = initial;
            assert_eq!(host.play(PressAttack, malformed.dice), None);
            assert_eq!(host, initial);
            assert_eq!(initial.replay(malformed), None);
        }
    }
}
