//! §§48, 50, 53, 59.45. engine/fixtures/frontier-ammo.md through C3821 only.
use super::*;
use cna_engine::opening_move::{
    ammunition::{Choice, Event, Issue, Order},
    Cargo, Parent,
};
use demo::ammo::{
    first_stop,
    Goal::{self as AmmoGoal, *},
};

pub(super) fn expected(goal: AmmoGoal) -> (u32, [u32; 2], Issue) {
    let mut issue = Issue::default();
    let (initial, left) = match goal {
        Empty => (0, [0, 0]),
        Retain => (2, [2, 2]),
        BothClose => {
            issue.rnf[0] = [2, 0];
            issue.rha[0] = [0, 2];
            (2, [0, 0])
        }
        AntiArmor => {
            issue.rha[0] = [2, 1];
            (2, [0, 1])
        }
    };
    (initial, left, issue)
}

fn check_history(saved: &Saved, goal: AmmoGoal, carrier: Parent, first: Side) {
    let record = saved.ammunition.as_ref().unwrap();
    let view = &record.first_stop;
    let (initial, left, issue) = expected(goal);
    let cargo = |points| Cargo {
        parent: carrier,
        points,
    };
    assert_eq!(view.lights, Some(left.map(cargo)));
    assert_eq!(view.personal, Some(issue));
    assert_eq!(view.clock.required, Required::Joint(Work::Breakdown));
    for parent in [Rnf, Rha] {
        assert_eq!(
            Some(view.hex(parent)),
            saved.journal.movement.receipt.after.hex(parent)
        );
    }
    let mut events = vec![Event::Owner(
        Commonwealth,
        Order {
            revision: 0,
            choice: Choice::Load([cargo(initial); 2]),
        },
    )];
    let mut seals = Vec::new();
    for &(revision, input) in &saved.prefix.steps {
        if let Input::Seal(side, Work::Supply) = input {
            seals.push(side);
            if side == Commonwealth {
                events.push(Event::Owner(
                    side,
                    Order {
                        revision,
                        choice: Choice::Distribute(issue),
                    },
                ));
            }
        }
        events.push(Event::Clock(revision, input));
    }
    assert_eq!(seals, [first, first.other()]);
    events.push(Event::Stop(Box::new(saved.journal.movement.clone())));
    assert_eq!(record.events, events);
}

#[test]
fn both_seal_orders_keep_each_load_with_its_actual_parent_and_charge_only_movement() {
    let all = deploy(SPLIT);
    let split = Opening::prepare(
        points(0, 3),
        DutyGoal::Lift {
            keep_empty: points(0, 0),
        },
        SPLIT,
        Reading::RetainXxi,
        Continuity::UNCHANGED,
    )
    .unwrap();
    for (opening, carrier, loads) in [
        (&all, Rnf, facts(Rnf, 11, 6)),
        (&split, Rha, facts(Rha, 4, 13)),
    ] {
        for movement in [BOTH, GUNS, INFANTRY] {
            let paid = practice(opening, loads.clone(), movement).unwrap();
            for first in [Axis, Commonwealth] {
                let (_, mut baseline_clock, mut baseline) =
                    settle(opening, loads.clone(), movement, first);
                let baseline_axis = baseline.observe(&mut baseline_clock, Axis).unwrap();
                for goal in [Empty, Retain, BothClose, AntiArmor] {
                    let mut run = opening
                        .open_with_ammo(&loads, Provision::DivisionFirstLine, goal, first)
                        .unwrap();
                    let mut clock = run.initial_clock();
                    assert!(run
                        .observe(&mut clock, Commonwealth)
                        .unwrap()
                        .first_stop_ammo
                        .is_none());
                    assert!(run.seat(&mut clock, Axis).is_none());
                    let receipt =
                        policy::act(run.seat(&mut clock, Commonwealth).unwrap(), movement)
                            .unwrap()
                            .unwrap();
                    assert_eq!(receipt, paid.receipt);
                    assert_eq!(run.record(), Some(&paid));
                    let revision = clock.view().revision;
                    for pending in [Some(first), Some(first.other()), None] {
                        let saved = run.save(&clock).unwrap();
                        check_history(&saved, goal, carrier, first);
                        let (mut copy, mut end) = run.restore(&saved, &clock).unwrap();
                        assert_eq!(copy.save(&end).unwrap(), saved);
                        let axis = copy.observe(&mut end, Axis).unwrap();
                        assert!(axis.first_stop_ammo.is_none());
                        for parent in [Rnf, Rha] {
                            assert!(first_stop(&axis, parent).is_none());
                        }
                        if pending.is_none() {
                            assert_eq!(axis, baseline_axis);
                        }
                        let own = copy.observe(&mut end, Commonwealth).unwrap();
                        assert_eq!(
                            own.first_stop_ammo,
                            Some(&saved.ammunition.as_ref().unwrap().first_stop)
                        );
                        assert_eq!(own.receipt, Some(&receipt));
                        let (_, left, _) = expected(goal);
                        for parent in [Rnf, Rha] {
                            let stock = first_stop(&own, parent).unwrap();
                            assert_eq!(
                                stock.lights,
                                left.map(|n| (parent == carrier).then_some(n))
                            );
                            let mut toes = vec![0; if parent == Rnf { 3 } else { 6 }];
                            toes[0] = match (goal, parent) {
                                (BothClose, _) => 2,
                                (AntiArmor, Rha) => 3,
                                _ => 0,
                            };
                            assert_eq!(stock.personal, toes);
                            assert_eq!(Some(stock.hex), receipt.after.hex(parent));
                        }
                        if let Some(side) = pending {
                            copy.confirm_breakdown(&mut end, side, revision, true)
                                .unwrap();
                        }
                        (run, clock) = (copy, end);
                    }
                }
            }
        }
    }
}

#[test]
fn same_clock_does_not_authenticate_alternate_load_issue_or_stop() {
    let opening = deploy(SPLIT);
    let loads = facts(Rnf, 11, 6);
    let play = |goal, movement, first| {
        let mut host = opening
            .open_with_ammo(&loads, Provision::EMPTY, goal, first)
            .unwrap();
        let mut clock = host.initial_clock();
        policy::act(host.seat(&mut clock, Commonwealth).unwrap(), movement)
            .unwrap()
            .unwrap();
        (host.save(&clock).unwrap(), clock, host)
    };
    let (saved, end, host) = play(Retain, BOTH, Axis);
    for (other, clock, _) in [
        play(Empty, BOTH, Axis),
        play(BothClose, BOTH, Axis),
        play(Retain, GUNS, Axis),
        play(Retain, BOTH, Commonwealth),
    ] {
        assert_eq!(end, clock);
        assert!(host.restore(&other, &end).is_none());
        let mut changed = saved.clone();
        changed.ammunition = other.ammunition;
        assert!(host.restore(&changed, &end).is_none());
    }
    let mut changed = saved.clone();
    changed.ammunition = None;
    assert!(host.restore(&changed, &end).is_none());
    let log = saved.ammunition.as_ref().unwrap();
    for (index, event) in log.events.iter().enumerate() {
        if let Event::Owner(..) = event {
            let mut changed = saved.clone();
            changed.ammunition.as_mut().unwrap().events.remove(index);
            assert!(host.restore(&changed, &end).is_none());
        }
    }
    assert_eq!(host.save(&end).unwrap(), saved);
}

#[test]
fn passenger_bookings_and_failed_moves_never_create_ammunition_at_a_stop() {
    let mixed = Opening::prepare(
        points(2, 2),
        DutyGoal::Lift {
            keep_empty: points(0, 0),
        },
        KEEP,
        Reading::RetainXxi,
        Continuity::UNCHANGED,
    )
    .unwrap();
    for goal in [Empty, Retain] {
        assert!(matches!(
            mixed.open_with_ammo(&facts(Rha, 5, 12), Provision::EMPTY, goal, Axis),
            Err(Error::InvalidSetup)
        ));
    }
    let opening = mounted();
    let loads = facts(Rnf, 11, 6);
    let mut run = opening
        .open_with_ammo(&loads, Provision::EMPTY, BothClose, Axis)
        .unwrap();
    let mut clock = run.initial_clock();
    let mut seat = run.seat(&mut clock, Commonwealth).unwrap();
    let mut order = policy::choose(seat.view(), BOTH).unwrap();
    order.first = Rnf;
    assert_eq!(seat.submit(order), Err(Reject));
    assert_eq!(clock, run.initial_clock());
    assert!(run.save(&clock).is_none());
    assert!(run
        .observe(&mut clock, Commonwealth)
        .unwrap()
        .first_stop_ammo
        .is_none());
    policy::act(run.seat(&mut clock, Commonwealth).unwrap(), BOTH)
        .unwrap()
        .unwrap();
    check_history(&run.save(&clock).unwrap(), BothClose, Rnf, Axis);
}
