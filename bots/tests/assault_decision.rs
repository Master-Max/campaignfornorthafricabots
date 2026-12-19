//! Decisions checked against engine/fixtures/close-assault.md and armor.md.
#[path = "../examples/assault_decision.rs"]
mod demo;

use cna_engine::{
    assault_chart::{Edition::*, Loss},
    equipment::Tank::*,
    Side::{Axis, Commonwealth},
};
use demo::{
    policy::{commit, Commitment::*, Goal::*, Response::*, Retreat},
    Halt, Host,
};

const ROW_ONE: [[u8; 2]; 4] = [[3, 3], [3, 3], [3, 4], [2, 4]];

fn axis(ammo: u32) -> Host {
    Host::new(Axis, PzIIIE, ammo, 0, September1979).unwrap()
}

#[test]
fn amended_panzer_changes_the_actual_column_only_when_committed() {
    let mut rolls = ROW_ONE;
    rolls[3] = [6, 6];
    for (ammo, goal, order, column, loss, left) in [
        (8, Press, Combined, 10, 5, 4),
        (8, SaveAmmo, Foot, 9, 10, 6),
        (3, Press, Foot, 9, 10, 1),
        (4, Press, Combined, 10, 5, 0),
    ] {
        let start = axis(ammo);
        assert_eq!(start.view(Axis).unwrap().tank_offense, 4);
        let mut host = start;
        let r = host.play(goal, 2, rolls).unwrap();
        assert_eq!((r.commitment, r.column.chart_column()), (order, column));
        assert_eq!((r.attacker.loss_percent, r.ammo_left), (loss, [left, 7]));
        assert_eq!((r.response, r.halt), (None, None));
        assert_eq!(r.combat_cp, [5, 5, 3]);
        assert_eq!(start.replay(r), Some(host));
    }
}

#[test]
fn same_budget_and_goal_different_commonwealth_ratings_and_ordered_dice() {
    // 16 + 6 still rounds to 2, 16 + 10 gives 3. Foot case matches row two.
    for (tank, rating, order) in [(A10Cruiser, 3, Foot), (ChurchillII, 5, Combined)] {
        let start = Host::new(Commonwealth, tank, 8, 0, September1979).unwrap();
        let mut host = start;
        assert_eq!(host.view(Commonwealth).unwrap().tank_offense, rating);
        let r = host
            .play(Press, 0, [[3, 3], [3, 3], [4, 3], [4, 2]])
            .unwrap();
        assert_eq!(r.commitment, order);
        assert_eq!(r.attacker.loss_percent, 5);
        assert_eq!(r.defender.loss, Loss::Percent(5));
        assert_eq!(r.response, Some(Withdraw));
        assert_eq!(start.replay(r), Some(host));
    }
}

#[test]
fn defender_uses_only_own_loss_and_goal_and_cannot_ignore_the_result() {
    for (budget, response, extra, steps) in [(1, Withdraw, 0, 1), (2, Stand, 10, 0)] {
        let mut host = axis(8);
        let r = host.play(SaveAmmo, budget, ROW_ONE).unwrap();
        assert_eq!(r.defender.loss, Loss::Percent(10));
        assert_eq!(r.response, Some(response));
        assert_eq!(
            (r.extra_loss_percent, r.retreat_order_hexes),
            (extra, steps)
        );
        assert_eq!(axis(8).replay(r), Some(host));
        let mut altered = r;
        altered.response = None;
        altered.extra_loss_percent = 0;
        altered.retreat_order_hexes = 0;
        assert_eq!(axis(8).replay(altered), None);
        let other = Host::new(Commonwealth, A10Cruiser, 8, 0, September1979).unwrap();
        assert_eq!(other.replay(r), None);
        altered = r;
        altered.ammo_left[0] += 1;
        assert_eq!(axis(8).replay(altered), None);
    }
    // Same minimum and budget of one, but 5% + 10% costs just one TOE.
    let mut rolls = ROW_ONE;
    rolls[3] = [4, 2];
    assert_eq!(
        axis(8).play(SaveAmmo, 1, rolls).unwrap().response,
        Some(Stand)
    );
}

#[test]
fn withheld_and_committed_worlds_have_identical_defender_observations() {
    let mut first = axis(8);
    let mut second = axis(4);
    for (host, order) in [(&mut first, Foot), (&mut second, Combined)] {
        assert!(host.view(Commonwealth).is_none());
        assert!(host.retreat(Commonwealth).is_none());
        host.submit(Axis, order, ROW_ONE).unwrap();
        assert!(host.view(Axis).is_none());
        assert!(host.retreat(Axis).is_none());
        assert_eq!(
            host.retreat(Commonwealth),
            Some(Retreat {
                minimum: 1,
                loss_percent: 10,
                own_rating: 3,
            })
        );
        let paid = *host;
        assert!(host.answer(Axis, Stand).is_none());
        assert!(host.submit(Axis, order, ROW_ONE).is_none());
        assert_eq!(*host, paid);
        host.answer(Commonwealth, Withdraw).unwrap();
        let done = *host;
        assert!(host.answer(Commonwealth, Stand).is_none());
        assert_eq!(*host, done);
    }
}

#[test]
fn invalid_fixture_wrong_actor_overspend_and_bad_rolls_are_atomic() {
    assert!(Host::new(Commonwealth, PzIIIE, 8, 0, Printed).is_none());
    assert!(Host::new(Axis, PzIIIE, 1, 0, Printed).is_none());
    let mut host = axis(3);
    assert_eq!(commit(host.view(Axis).unwrap(), Press), Foot);
    assert!(host.submit(Commonwealth, Foot, ROW_ONE).is_none());
    assert!(host.submit(Axis, Combined, ROW_ONE).is_none());
    assert_eq!(host, axis(3));
    let r = axis(3).play(Press, 1, ROW_ONE).unwrap();
    for i in 0..4 {
        let mut invalid = r;
        invalid.dice[i][1] = 0;
        assert!(host.submit(Axis, Foot, invalid.dice).is_none());
        assert!(host.replay(invalid).is_none());
        assert_eq!(host, axis(3));
    }
}

#[test]
fn paid_gaps_overlap_and_prisoner_checks_do_not_generate_responses_or_rerolls() {
    for edition in [Printed, September1979] {
        for (basic, pair, loss, halt) in [
            (1, [3, 4], Loss::Missing, Some(Halt::Missing)),
            (1, [3, 5], Loss::Missing, Some(Halt::Missing)),
            (1, [3, 6], Loss::Missing, Some(Halt::Missing)),
            (
                3,
                [2, 6],
                if edition == Printed {
                    Loss::Overlap(15, 10)
                } else {
                    Loss::Percent(15)
                },
                (edition == Printed).then_some(Halt::Overlap),
            ),
            (0, [1, 1], Loss::Percent(20), Some(Halt::PrisonerCheck)),
        ] {
            let start = Host::new(Axis, PzIIIE, 8, basic, edition).unwrap();
            let mut host = start;
            let mut dice = ROW_ONE;
            dice[3] = pair;
            let r = host.play(Press, 2, dice).unwrap();
            assert_eq!((r.defender.loss, r.halt), (loss, halt));
            assert_eq!(r.ammo_left, [4, 7]);
            assert!(r.response.is_none());
            assert!(host.retreat(Commonwealth).is_none());
            assert!(host.play(Press, 2, ROW_ONE).is_none());
            assert_eq!(start.replay(r), Some(host));
        }
    }
}

#[test]
fn actual_withdrawal_avoids_the_engagement_dispute() {
    let mut rolls = ROW_ONE;
    rolls[2] = [5, 4];
    for (budget, halt) in [(1, None), (2, Some(Halt::EngagementDispute))] {
        let mut host = axis(8);
        let r = host.play(SaveAmmo, budget, rolls).unwrap();
        assert!(r.attacker.engaged_if_no_retreat);
        assert_eq!(r.halt, halt);
        assert_eq!(axis(8).replay(r), Some(host));
    }
}

#[test]
fn a_private_morale_shift_can_require_two_steps_or_twenty_extra_points() {
    // Basic +1, morale 11 vs 33 adds one more column to the Pz +1.
    for (budget, response, steps, extra) in [(1, Withdraw, 2, 0), (2, Stand, 0, 20)] {
        let start = Host::new(Axis, PzIIIE, 8, 1, September1979).unwrap();
        let mut host = start;
        let r = host
            .play(Press, budget, [[1, 1], [3, 3], [3, 4], [6, 5]])
            .unwrap();
        assert_eq!(r.column.chart_column(), 12);
        assert_eq!(r.defender.loss, Loss::Percent(0));
        assert_eq!(r.defender.minimum_retreat, Some(2));
        assert_eq!(r.response, Some(response));
        assert_eq!(
            (r.retreat_order_hexes, r.extra_loss_percent),
            (steps, extra)
        );
        assert_eq!(start.replay(r), Some(host));
    }
}
