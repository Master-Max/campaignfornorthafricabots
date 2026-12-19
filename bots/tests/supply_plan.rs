//! §§32.42–47, engine/fixtures/supply-plan.md and the reconciled
//! p.142, p.177 and p.179 tables. All dates are ordinary campaign turns.
#[path = "../examples/supply_plan.rs"]
mod demo;

use cna_engine::{
    calendar::CampaignDate,
    supply_plan::{Column, Order, Receipt, Schedule},
    Side::{Axis, Commonwealth},
};
use demo::{policy::Goal, practice, Draws, Host, HostTurn};

const FORWARD: Goal = Goal { keep_in_cairo: 3 };

fn date(t: u8) -> CampaignDate {
    CampaignDate::from_turn(t).unwrap()
}

fn at(host: &Host, t: u8) -> &HostTurn {
    host.turns.iter().find(|r| r.draws.turn == date(t)).unwrap()
}

#[test]
fn continuous_rolls_cross_both_periods_and_stop_independently() {
    let host = practice(FORWARD, 6);
    assert_eq!(host.turns.len(), 95);
    for (t, r) in (17..=111).zip(&host.turns) {
        assert_eq!(r.draws.turn, date(t));
        assert_eq!(r.draws.axis.is_some(), t <= 109);
        assert_eq!(r.draws.commonwealth.is_some(), t <= 107);
        assert_eq!(r.axis_plan.is_some(), t <= 109);
        assert_eq!(r.commonwealth_plan.is_some(), t <= 107);
        // No earlier plans or implicit setup in this run.
        assert_eq!(r.axis_pending.is_some(), t >= 19);
        assert_eq!(r.placement.is_some(), t >= 21);
        if let Some(plan) = r.axis_pending {
            assert_eq!(Some(plan), at(&host, t - 2).axis_plan);
            assert_eq!(plan.due, date(t));
        }
        if let Some(p) = r.placement {
            let plan = at(&host, t - 4).commonwealth_plan.unwrap();
            assert_eq!((p.offered.turn, p.offered.units), (plan.due, plan.units));
            let received = p.settled.received.unwrap();
            assert_eq!(received.cairo + received.alexandria, plan.units);
            assert_eq!(p.order.is_some(), plan.units > 3);
            assert_eq!(FORWARD.choose(p.settled), None);
        }
    }
    for (t, period, units, alexandria) in [
        (30, "I", 3, 0),
        (31, "II", 4, 1),
        (82, "II", 4, 1),
        (83, "III", 6, 2),
        (111, "III", 7, 2),
    ] {
        let plan = at(&host, t - 4).commonwealth_plan.unwrap();
        assert_eq!(plan.column, Column::Commonwealth(period));
        let p = at(&host, t).placement.unwrap();
        assert_eq!(p.offered.units, units);
        assert_eq!(
            p.settled.received,
            Some(Receipt {
                cairo: units - alexandria,
                alexandria
            })
        );
    }
    assert!(host.replay_matches());
}

#[test]
fn changed_goals_choose_every_permitted_split_and_replay_original_choices() {
    let first = practice(FORWARD, 6);
    for (keep_in_cairo, four, six) in [(3, 1, 2), (5, 0, 1), (6, 0, 0)] {
        let other = practice(Goal { keep_in_cairo }, 6);
        for (t, alexandria) in [(31, four), (83, six)] {
            let p = at(&other, t).placement.unwrap();
            assert_eq!(p.offered, at(&first, t).placement.unwrap().offered);
            assert_eq!(
                p.order,
                Some(Order {
                    turn: date(t),
                    alexandria
                })
            );
            assert_eq!(p.settled.received.unwrap().alexandria, alexandria);
        }
        assert!(other.replay_matches());
    }
    assert!(first.replay_matches());
    // A legal alternative must still reproduce the original receipt.
    let mut changed = first.clone();
    let p = changed
        .turns
        .iter_mut()
        .find(|r| r.draws.turn == date(83))
        .unwrap()
        .placement
        .as_mut()
        .unwrap();
    p.order.as_mut().unwrap().alexandria = 1;
    assert!(!changed.replay_matches());
    let mut missing = first;
    missing
        .turns
        .iter_mut()
        .find(|r| r.draws.turn == date(31))
        .unwrap()
        .placement
        .as_mut()
        .unwrap()
        .order = None;
    assert!(!missing.replay_matches());
}

#[test]
fn private_convoy_differences_leave_the_complete_owner_transcript_unchanged() {
    let low = practice(FORWARD, 1);
    let high = practice(FORWARD, 6);
    for (a, b) in low.turns.iter().zip(&high.turns) {
        assert_eq!(a.placement, b.placement);
    }
    for (t, letter, minimum, maximum) in [
        (19, "B", 0, 3),
        (21, "E", 1, 4),
        (35, "D", 1, 3),
        (37, "G", 2, 6),
        (111, "C", 1, 3),
    ] {
        for (host, units) in [(&low, minimum), (&high, maximum)] {
            let pending = at(host, t).axis_pending.unwrap();
            assert_eq!(
                (pending.column, pending.units),
                (Column::Axis(letter), units)
            );
        }
    }
    assert!(low.replay_matches());
    assert!(high.replay_matches());
}

#[test]
fn missing_invalid_duplicate_and_out_of_horizon_rolls_preserve_the_host() {
    for t in [27, 108, 110] {
        let mut host = Host::new(date(t));
        let valid = Draws {
            turn: date(t),
            axis: (t <= 109).then_some(6),
            commonwealth: (t <= 107).then_some(5),
        };
        for bad in [
            Draws {
                axis: if valid.axis.is_some() { None } else { Some(6) },
                ..valid
            },
            Draws {
                commonwealth: if valid.commonwealth.is_some() {
                    None
                } else {
                    Some(5)
                },
                ..valid
            },
            Draws {
                commonwealth: Some(7),
                ..valid
            },
            Draws {
                axis: Some(0),
                ..valid
            },
            Draws {
                turn: date(t + 1),
                ..valid
            },
        ] {
            assert!(!host.play(bad, FORWARD));
            assert_eq!(host, Host::new(date(t)));
        }
        assert!(host.play(valid, FORWARD));
        let committed = host.clone();
        assert!(!host.play(valid, FORWARD));
        assert_eq!(host, committed);
    }
}

#[test]
fn only_the_authenticated_owner_can_allocate_once_on_the_due_turn() {
    let mut s = Schedule::new(date(79));
    for _ in 0..4 {
        s.plan(Axis, 6).unwrap();
        s.plan(Commonwealth, 5).unwrap();
        assert!(s.seat(Commonwealth).is_none());
        s.advance().unwrap();
    }
    assert!(s.seat(Axis).is_none());
    let mut seat = s.seat(Commonwealth).unwrap();
    let before = seat.view();
    let order = FORWARD.choose(before).unwrap();
    assert!(!seat.submit(Order {
        turn: date(82),
        ..order
    }));
    assert!(!seat.submit(Order {
        alexandria: 3,
        ..order
    }));
    assert_eq!(seat.view(), before);
    assert!(seat.submit(order));
    assert!(!seat.submit(order));
    assert_eq!(
        seat.view().received,
        Some(Receipt {
            cairo: 4,
            alexandria: 2
        })
    );
}
