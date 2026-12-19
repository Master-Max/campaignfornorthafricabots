//! Full opening and three §5.2 arrival slots per week. Expected counts
//! from engine/fixtures/supply-plan.md, §§32.42–47 and §60.92C.
#[path = "../examples/land_arrivals.rs"]
mod demo;

use cna_engine::{
    clock::{Required, Stage, Work},
    supply_plan::{
        arrivals::{Error, HostAction, Pending, Totals, View},
        Error as ScheduleError, Receipt,
    },
    Side::Axis,
};
use demo::{choose, opening, practice, Goal, Input, Practice, Record};

const FORWARD: Goal = Goal { keep_in_cairo: 3 };

fn windows(host: &Practice, t: u8) -> Vec<View> {
    host.records
        .iter()
        .filter_map(|record| {
            let view = record.observed;
            (view.turn.turn() == t
                && matches!(
                    record.input,
                    Input::Host(_, HostAction::Complete(Work::ConvoyArrival))
                ))
            .then_some(view)
        })
        .collect()
}

#[test]
fn opening_and_every_week_credit_the_owner_once_and_preserve_receipts() {
    let mut host = practice(FORWARD, 6).unwrap();
    let mut totals = Totals::default();
    let mut rolled = [0, 0];
    let mut decisions = 0;
    for record in &host.records {
        let view = record.observed;
        let t = view.turn.turn();
        match record.input {
            Input::Host(
                _,
                HostAction::Plan {
                    axis, commonwealth, ..
                },
            ) => {
                assert_eq!(axis.is_some(), t <= 109);
                assert_eq!(commonwealth.is_some(), t <= 107);
                rolled[0] += usize::from(axis.is_some());
                rolled[1] += usize::from(commonwealth.is_some());
            }
            Input::Host(_, HostAction::Open { .. }) => {
                let offered = view.arrival.unwrap();
                assert_eq!(offered.turn, view.turn);
                assert_eq!(offered.received.is_some(), t <= 30);
                assert_eq!(choose(FORWARD, view).is_some(), t > 30);
            }
            Input::Owner(order) => {
                decisions += 1;
                assert_eq!(order.turn, view.turn);
                assert_eq!(order.revision + 1, view.revision);
                assert!(view.arrival.unwrap().received.is_some());
                assert_eq!(choose(FORWARD, view), None);
            }
            _ => {}
        }
    }
    assert_eq!(rolled, [109, 107]);
    assert_eq!(decisions, 81);
    for t in 1..=111 {
        let slots = windows(&host, t);
        assert_eq!(slots.len(), 3);
        let available = match t {
            1 => 0,
            2 | 5..=30 => 3,
            3 => 1,
            4 => 2,
            31..=82 => 4,
            83 => 6,
            _ => 7,
        };
        let alexandria = match t {
            1..=30 => 0,
            31..=82 | 85 => 1,
            _ => 2,
        };
        for (i, stage) in [Stage::First, Stage::Second, Stage::Third]
            .into_iter()
            .enumerate()
        {
            let view = slots[i];
            assert_eq!(view.stage, Some(stage));
            assert_eq!(
                view.opening,
                Receipt {
                    cairo: 3,
                    alexandria: 3
                }
            );
            let arrival_index = usize::from((t - 1) % 3);
            if t == 1 || i < arrival_index {
                assert!(view.arrival.is_none());
            } else {
                let receipt = Receipt {
                    cairo: available - alexandria,
                    alexandria,
                };
                assert_eq!(view.arrival.unwrap().received, Some(receipt));
                if i == arrival_index {
                    totals.cairo += u16::from(receipt.cairo);
                    totals.alexandria += u16::from(receipt.alexandria);
                }
            }
            assert_eq!(view.receipts, totals);
            assert_eq!(choose(FORWARD, view), None);
        }
        if t < 111 {
            let next = host
                .records
                .iter()
                .find(|record| record.observed.turn.turn() == t + 1)
                .unwrap();
            assert!(matches!(next.input, Input::Host(_, HostAction::Advance)));
            assert_eq!(next.observed.receipts, totals);
            assert_eq!(next.observed.arrival, None);
        }
    }
    assert_eq!(host.game.clock().required(), Required::TurnEnd);
    assert_eq!(host.game.turn().turn(), 111);
    let rev = host.game.revision();
    assert_eq!(
        host.record(Input::Host(rev, HostAction::Advance)),
        Err(Error::Schedule(ScheduleError::OutsideCampaign))
    );
    assert!(host.replay_matches());
}

#[test]
fn preferences_yield_to_certified_city_space_and_replay_checks_the_actual_order() {
    for (keep_in_cairo, four, six, seven) in [(3, 1, 2, 1), (5, 0, 1, 1), (7, 0, 0, 0)] {
        let host = practice(Goal { keep_in_cairo }, 6).unwrap();
        for (t, min, max, chosen) in [
            (31, 0, 1, four),
            (32, 1, 1, 1),
            (83, 0, 2, six),
            (84, 2, 2, 2),
            (85, 0, 1, seven),
        ] {
            let view = windows(&host, t)[2];
            let arrival = view.arrival.unwrap();
            assert_eq!((view.min_alexandria, arrival.max_alexandria), (min, max));
            assert_eq!(arrival.received.unwrap().alexandria, chosen);
        }
        assert!(host.replay_matches());
    }
    let mut host = practice(FORWARD, 6).unwrap();
    let mut changed = host.clone();
    changed.opening.axis_gt2 = Some(("B", 1));
    assert!(!changed.replay_matches());
    let index = host
        .records
        .iter()
        .position(|r| {
            matches!(r.input,
                Input::Owner(order) if order.turn.turn() == 83
            )
        })
        .unwrap();
    let Input::Owner(order) = &mut host.records[index].input else {
        unreachable!()
    };
    order.alexandria = 1; // Legal, but differs from the observed (4, 2).
    assert!(!host.replay_matches());
    host.records.remove(index);
    assert!(!host.replay_matches());
}

#[test]
fn private_axis_variants_change_handoffs_without_changing_any_owner_observation() {
    let low = practice(FORWARD, 1).unwrap();
    let high = practice(FORWARD, 6).unwrap();
    assert_eq!(low.records.len(), high.records.len());
    for (left, right) in low.records.iter().zip(&high.records) {
        assert_eq!(left.observed, right.observed);
        if let Input::Owner(_) = left.input {
            assert_eq!(left.input, right.input);
        }
        match left.observed.turn.turn() {
            1 => assert_eq!((left.pending, right.pending), (None, None)),
            2 => {
                assert!(matches!(
                    left.pending,
                    Some(Pending::AdvanceGt2 { units: 0, .. })
                ));
                assert!(matches!(
                    right.pending,
                    Some(Pending::AdvanceGt2 { units: 3, .. })
                ));
            }
            _ => assert_ne!(left.pending, right.pending),
        }
    }
    assert!(low.replay_matches() && high.replay_matches());
}

#[test]
fn incomplete_inputs_stop_before_any_prediction_or_partial_credit() {
    let mut partial = opening(1);
    partial.commonwealth_gt2_4[2] = None;
    assert_eq!(Practice::new(partial), Err(Error::MissingAdvance));
    let source = practice(FORWARD, 1).unwrap();
    let mut host = Practice::new(source.opening).unwrap();
    assert!(host.game.seat(Axis).is_none());
    for Record { input, .. } in source.records {
        let rev = host.game.revision();
        let bad = match input {
            Input::Host(_, HostAction::Plan { axis, window, .. }) => Some((
                HostAction::Plan {
                    axis,
                    window,
                    commonwealth: None,
                },
                Error::MissingDie,
            )),
            Input::Host(_, HostAction::Open { .. }) => {
                let before = host.clone();
                assert_eq!(host.observe().arrival, None);
                assert_eq!(
                    host.record(Input::Host(rev, HostAction::Complete(Work::ConvoyArrival))),
                    Err(Error::Schedule(ScheduleError::AllocationPending))
                );
                assert_eq!(
                    host.record(Input::Host(
                        rev,
                        HostAction::Open {
                            cairo_free: 2,
                            alexandria_free: 2,
                        }
                    )),
                    Err(Error::NoRoom)
                );
                assert_eq!(host, before);
                assert!(host.game.needs_space());
                assert!(host.replay_matches());
                return;
            }
            _ => None,
        };
        if let Some((action, error)) = bad {
            let before = host.clone();
            assert_eq!(host.record(Input::Host(rev, action)), Err(error));
            assert_eq!(host, before);
        }
        host.record(input).unwrap();
    }
    panic!("never reached the GT 2 arrival");
}
