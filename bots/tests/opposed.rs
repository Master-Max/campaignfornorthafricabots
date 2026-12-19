//! engine/fixtures/opposed-land.md — independent G.1 and G.3.b fixtures.
#[path = "../examples/opposed.rs"]
mod demo;

use cna_engine::{
    clock::{Required, Stage, Work},
    response::{Choice, Reject},
    secrets::{Announcement, Class::*, Error, Order, Target},
    Side::{Axis, Commonwealth},
};
use demo::{
    actor, combat, fire,
    policy::{plot, Defense::*},
    react, replay_fire, replay_response, views, Approach,
};

#[test]
fn only_the_defender_gets_a_live_choice_and_pays_for_actual_movement() {
    for first in [Axis, Commonwealth] {
        let host = Approach::new(first);
        assert_eq!(host.clock.required(), Required::Host(Work::Movement));
        assert_eq!(host.clock.phasing(), Some(first));
        assert_eq!(host.clock.stage(), Some(Stage::First));
        assert_eq!(host.view(first), None);
        let offer = host.view(first.other()).unwrap();
        assert_eq!(offer.allowance.basic_cp(), 20);
        assert_eq!(host.attacker.basic_cp(), 25);
        assert_eq!(host.attacker.spent_half_cp(), 4);
        for (goal, hex, half_cp) in [(Hold, "B1221", 0), (Withdraw, "B1222", 4)] {
            let record = react(first, goal);
            assert_eq!(record.before, offer);
            assert_eq!(record.spent_half_cp, half_cp);
            let (location, ledger) = record.after.defender.state();
            assert_eq!((location, ledger.spent_half_cp()), (hex, half_cp));
            assert_eq!(record.after.attacker, host.attacker);
            assert_eq!(
                record.after.clock.required(),
                Required::Host(Work::Breakdown)
            );
            assert!(replay_response(&record));
            let mut changed = record;
            changed.before.revision += 1;
            assert!(!replay_response(&changed));
        }
    }
}

#[test]
fn unauthorized_stale_invalid_and_consumed_responses_are_atomic() {
    let mut host = Approach::new(Axis);
    let revision = host.view(Commonwealth).unwrap().revision;
    for (actor, rev, choice, error) in [
        (Axis, revision, Choice::Decline, Reject::WrongSide),
        (Commonwealth, revision - 1, Choice::Decline, Reject::Expired),
        (
            Commonwealth,
            revision,
            Choice::React(&["B1221", "B1222", "B1223"]),
            Reject::InvalidMove,
        ),
    ] {
        let before = host.clone();
        assert_eq!(host.submit(actor, rev, choice), Err(error));
        assert_eq!(host, before);
    }
    assert_eq!(host.submit(Commonwealth, revision, Choice::Decline), Ok(0));
    assert_eq!(host.view(Commonwealth), None);
    let before = host.clone();
    assert_eq!(
        host.submit(Commonwealth, revision, Choice::Decline),
        Err(Reject::Expired)
    );
    assert_eq!(host, before);
}

#[test]
fn changing_either_hidden_plot_leaves_the_other_input_and_decision_identical() {
    for first in [Axis, Commonwealth] {
        let original = fire(first, Armor, Infantry);
        let changed = match first {
            Axis => fire(first, Gun, Infantry),
            Commonwealth => fire(first, Armor, Gun),
        };
        assert_eq!(original.plots[0].0, changed.plots[0].0);
        assert_ne!(original.plots[0].1, changed.plots[0].1);
        assert_eq!(original.plots[1], changed.plots[1]);
        assert_eq!(original.plots[1].0.side, first.other());
        assert_ne!(original.reports, changed.reports);
        assert!(replay_fire(&changed));
    }
}

#[test]
fn only_joint_announcement_releases_both_targets_and_totals_in_either_order() {
    let forward = fire(Axis, Armor, Infantry);
    let reverse = fire(Commonwealth, Armor, Infantry);
    assert_eq!(forward.published, reverse.published);
    assert_eq!(forward.sealed, reverse.sealed);
    assert_eq!(forward.plots[0], reverse.plots[1]);
    assert_eq!(forward.plots[1], reverse.plots[0]);
    for record in [forward, reverse] {
        assert_eq!(record.clock.required(), Required::Host(Work::Barrage));
        assert_eq!(record.clock.phasing(), Some(Axis));
        assert_eq!(record.clock.cycle(), Some(1));
        assert_eq!(
            record.reports,
            [
                Announcement {
                    firing_side: Axis,
                    target: Target {
                        hex: "A",
                        class: Armor,
                        number: "1"
                    },
                    actual_points: 9
                },
                Announcement {
                    firing_side: Commonwealth,
                    target: Target {
                        hex: "B",
                        class: Infantry,
                        number: "1"
                    },
                    actual_points: 5
                },
            ]
        );
        for map in &record.map {
            assert!(map.targets.is_empty() && map.enemy_firing_hexes.is_empty());
            assert_eq!(plot(map, Gun), None);
        }
        for (input, order) in &record.plots {
            assert!(input.own_plot.is_none() && input.announcements.is_none());
            let index = usize::from(input.side == Commonwealth);
            assert_eq!(input.own, record.map[index].own);
            let enemy = &record.map[1 - index];
            assert_eq!(
                input.targets,
                enemy
                    .own
                    .iter()
                    .map(|(handle, _)| *handle)
                    .collect::<Vec<_>>()
            );
            assert!(input
                .own
                .iter()
                .all(|(t, _)| !input.enemy_firing_hexes.contains(&t.hex)));
            assert!(input
                .targets
                .iter()
                .all(|t| input.enemy_firing_hexes.contains(&t.hex)));
            assert!(input.targets.contains(&order.target));
            let mut expected = input.clone();
            expected.own_plot = Some(order.target);
            assert_eq!(record.sealed[index], expected);
            assert_eq!(plot(&expected, Armor), None);
            expected.revision += 1;
            expected.announcements = Some(record.reports);
            assert_eq!(record.published[index], expected);
        }
        assert!(replay_fire(&record));
        let mut altered = record;
        altered.plots[0].1.expected_revision += 1;
        assert!(!replay_fire(&altered));
    }
}

#[test]
fn invalid_plot_duplicate_and_premature_release_preserve_both_seats() {
    for first in [Axis, Commonwealth] {
        let (_, mut host) = combat();
        host.declare_origins().unwrap();
        let before = views(&mut host);
        let mut seat = host.seat(actor(first)).unwrap();
        let view = seat.view();
        let order = plot(&view, Gun).unwrap();
        let invalid = Order {
            target: view.own[0].0,
            ..order
        };
        assert_eq!(seat.submit(invalid), Err(Error::InvalidTarget));
        assert_eq!(views(&mut host), before);
        host.seat(actor(first)).unwrap().submit(order).unwrap();
        let pending = views(&mut host);
        let other = usize::from(first == Axis);
        assert_eq!(pending[other], before[other]);
        assert_eq!(host.settle(), Err(Error::MissingPlot));
        assert_eq!(views(&mut host), pending);
        assert_eq!(
            host.seat(actor(first)).unwrap().submit(order),
            Err(Error::AlreadyPlotted)
        );
        assert_eq!(views(&mut host), pending);
        let mut second = host.seat(actor(first.other())).unwrap();
        second.submit(plot(&second.view(), Armor).unwrap()).unwrap();
        let reports = host.settle().unwrap();
        assert_eq!(reports[1 - other].target, order.target);
    }
}
