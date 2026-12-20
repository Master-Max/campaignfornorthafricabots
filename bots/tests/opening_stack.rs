//! Private GT1 survey, §59.42 assignment and §§8.95, 59.45 transport duty.
//! None grants movement.
#[path = "../examples/opening_stack.rs"]
mod demo;

use cna_engine::{
    geography::EntryCost,
    occupancy::Error::Stacking,
    setup::{
        first_line::{Action, Error as TruckError, FirstLineLedger, Points, Share},
        strength::{Duty, Error as DutyError, OpeningStrength, Travel},
        FirstLine, Placement, Setup,
    },
    stacking::{
        Error::{DisputedTerrain, RouteBenefitDenied, TerrainLimit},
        Unit, Usage,
    },
    Side::{Axis, Commonwealth},
};
use demo::{
    assign_trucks, policy, policy::DutyGoal, practice, replay, select_duty, survey, Error, Input,
};

const RHA: &str = "s07-r04-c08";
const RNF: &str = "s07-r06-c15";

#[test]
fn opening_counts_setup_only_rnf_and_keeps_the_first_line_pool_unassigned() {
    let run = practice(Commonwealth, Input::default()).unwrap();
    let v = &run.view;
    assert_eq!(v.origin.len(), 2);
    for (id, unit) in [(RNF, Unit::Battalion), (RHA, Unit::Artillery)] {
        assert!(v
            .origin
            .iter()
            .any(|m| m.id == id && m.hex == "C3721" && m.occupant.unit == unit));
    }
    assert_eq!(
        v.trucks,
        FirstLine {
            side: Commonwealth,
            location: Placement::Hex("C3721"),
            light: 5,
            medium: 5,
            heavy: 0,
        }
    );
    assert_eq!(
        v.origin_track,
        Usage {
            points: 2,
            route_halves: Some(4),
            ..Usage::default()
        }
    );
    assert_eq!(v.origin_stop, Err(DisputedTerrain));
    assert_eq!(
        v.approach,
        EntryCost {
            half_cp: 2,
            half_bp: 4
        }
    );
    assert_eq!(
        v.destination,
        Ok(Usage {
            points: 1,
            route_halves: Some(2),
            ..Usage::default()
        })
    );
    assert_eq!(run.nomination, Some(RHA));
    assert_eq!(v.allowance.stage(), 1);
    assert_eq!(v.allowance.basic_cp(), 15);
    assert_eq!(v.allowance.spent_half_cp(), 0);
    assert_eq!(&survey(Commonwealth, run.input).unwrap(), v);
    replay(Commonwealth, &run).unwrap();
}

#[test]
fn track_and_ground_limits_deny_independently_without_changing_the_quote() {
    let initial = survey(Commonwealth, Input::default()).unwrap();
    for (on_track, off_track, expected) in [
        (
            4,
            1,
            Ok(Usage {
                points: 6,
                route_halves: Some(10),
                ..Usage::default()
            }),
        ),
        (5, 0, Err(Stacking(RouteBenefitDenied))),
        (0, 6, Err(Stacking(TerrainLimit))),
    ] {
        let input = Input {
            on_track,
            off_track,
            keep_half_cp: 0,
        };
        let run = practice(Commonwealth, input).unwrap();
        assert_eq!(run.view.destination, expected);
        assert_eq!(run.nomination, expected.is_ok().then_some(RHA));
        assert_eq!(run.view.approach, initial.approach);
        assert_eq!(run.view.allowance, initial.allowance);
        assert_eq!(run.view.origin, initial.origin);
        assert_eq!(run.view.trucks, initial.trucks);
        replay(Commonwealth, &run).unwrap();
    }
}

#[test]
fn reserve_changes_the_decision_at_one_half_cp_without_spending() {
    for (keep_half_cp, choice) in [(28, Some(RHA)), (29, None)] {
        let run = practice(
            Commonwealth,
            Input {
                keep_half_cp,
                ..Input::default()
            },
        )
        .unwrap();
        assert!(run.view.destination.is_ok());
        assert_eq!(run.view.allowance.remaining_half_cp(), 30);
        assert_eq!(run.nomination, choice);
        replay(Commonwealth, &run).unwrap();
    }
}

#[test]
fn deny_opponent_before_validation_and_reject_altered_private_replay() {
    let invalid = Input {
        on_track: 6,
        ..Input::default()
    };
    assert_eq!(practice(Axis, invalid), Err(Error::WrongSeat));
    assert_eq!(practice(Commonwealth, invalid), Err(Error::Unsupported));
    let original = practice(Commonwealth, Input::default()).unwrap();
    assert_eq!(replay(Axis, &original), Err(Error::WrongSeat));
    let mut changed = original.clone();
    changed.nomination = Some(RNF);
    assert_eq!(replay(Commonwealth, &changed), Err(Error::Mismatch));
    let mut changed = original.clone();
    changed.view.trucks.light = 4;
    assert_eq!(replay(Commonwealth, &changed), Err(Error::Mismatch));
    let mut changed = original.clone();
    changed.input.on_track = 5;
    assert_eq!(replay(Commonwealth, &changed), Err(Error::Mismatch));
    replay(Commonwealth, &original).unwrap();
}

fn points(light: u16, medium: u16) -> Points {
    Points {
        light,
        medium,
        heavy: 0,
    }
}

fn credit(front: &str, points: Points) -> Action {
    Action::Assign(vec![Share {
        front: front.into(),
        points,
    }])
}

#[test]
fn either_recipient_or_a_split_closes_only_after_all_ten_and_replays_without_goals() {
    let setup = Setup::opening().unwrap();
    let survey = survey(Commonwealth, Input::default()).unwrap();
    for (rnf, rha, orders) in [
        (points(5, 5), points(0, 0), 2), // Enough Medium for a later §54.2 lift
        (points(0, 0), points(5, 5), 2),
        (points(1, 3), points(4, 2), 3),
        (points(0, 5), points(5, 0), 3),
    ] {
        let mut ledger = FirstLineLedger::opening(&setup).unwrap();
        assert!(matches!(ledger.seat(Axis), Err(TruckError::Unavailable)));
        let goals = [(RNF, rnf), (RHA, rha)];
        assign_trucks(ledger.seat(Commonwealth).unwrap(), &goals).unwrap();
        let closed = ledger.completed().unwrap();
        assert_eq!(closed.grant, survey.trucks);
        assert_eq!(closed.assigned[RNF], rnf);
        assert_eq!(closed.assigned[RHA], rha);
        assert_eq!(closed.remaining, Points::default());
        assert_eq!(policy::trucks(closed, &goals), Ok(None));

        // Replay just the accepted inputs, including the open, exhausted draft.
        let journal = ledger.journal();
        assert_eq!(journal.len(), orders);
        let ((owner, last), prefix) = journal.split_last().unwrap();
        assert_eq!((*owner, &last.action), (Commonwealth, &Action::Finalize));
        let mut draft = FirstLineLedger::replay(&setup, prefix).unwrap();
        assert!(draft.completed().is_none());
        let seat = draft.seat(Commonwealth).unwrap();
        assert_eq!(seat.view().remaining, Points::default());
        assert_eq!(seat.view().assigned, closed.assigned);
        let restored = FirstLineLedger::replay(&setup, journal).unwrap();
        assert_eq!(restored.completed(), Some(closed));
        assert_eq!(restored.journal(), journal);
        assert!(matches!(ledger.seat(Axis), Err(TruckError::Unavailable)));
    }
}

#[test]
fn changed_priorities_resume_a_private_draft_using_only_the_shortfall() {
    let setup = Setup::opening().unwrap();
    let mut ledger = FirstLineLedger::opening(&setup).unwrap();
    let initial = [(RHA, points(2, 1)), (RNF, points(3, 4))];
    let mut seat = ledger.seat(Commonwealth).unwrap();
    let first = policy::trucks(seat.view(), &initial).unwrap().unwrap();
    assert_eq!(first.action, credit(RHA, points(2, 1)));
    seat.submit(first.clone()).unwrap();
    assert_eq!(seat.view().remaining, points(3, 4));
    assert_eq!(seat.submit(first), Err(TruckError::Stale));
    assert!(matches!(ledger.seat(Axis), Err(TruckError::Unavailable)));
    assert!(ledger.completed().is_none());

    // More RNF than is still available would require undoing an RHA credit.
    let impossible = [(RNF, points(5, 5)), (RHA, points(0, 0))];
    assert_eq!(
        assign_trucks(ledger.seat(Commonwealth).unwrap(), &impossible),
        Err(TruckError::InvalidAmount)
    );
    assert_eq!(ledger.journal().len(), 1);
    let revised = [(RNF, points(1, 3)), (RHA, points(4, 2))];
    assign_trucks(ledger.seat(Commonwealth).unwrap(), &revised).unwrap();
    let journal = ledger.journal();
    assert_eq!(journal.len(), 4);
    assert_eq!(journal[1].1.action, credit(RNF, points(1, 3)));
    assert_eq!(journal[2].1.action, credit(RHA, points(2, 1)));
    assert_eq!(journal[3].1.action, Action::Finalize);
    let restored = FirstLineLedger::replay(&setup, journal).unwrap();
    assert_eq!(restored.completed(), ledger.completed());
    let mut forged = journal.to_vec();
    forged[1].0 = Axis;
    assert!(matches!(
        FirstLineLedger::replay(&setup, &forged),
        Err(TruckError::Unavailable)
    ));
}

#[test]
fn reject_duplicate_cross_hex_and_impossible_goals_before_crediting_the_first_recipient() {
    let setup = Setup::opening().unwrap();
    let mut ledger = FirstLineLedger::opening(&setup).unwrap();
    let before = ledger.seat(Commonwealth).unwrap().view().clone();
    for (second, error) in [
        ((RNF, points(4, 2)), TruckError::DuplicateRecipient),
        (("s07-r04-c03", points(4, 2)), TruckError::Unavailable), // 1 RTR at C3520
        ((RHA, points(4, 1)), TruckError::Incomplete),
        ((RHA, points(4, u16::MAX)), TruckError::InvalidAmount),
    ] {
        let goals = [(RNF, points(1, 3)), second];
        assert_eq!(
            assign_trucks(ledger.seat(Commonwealth).unwrap(), &goals),
            Err(error)
        );
        assert_eq!(ledger.seat(Commonwealth).unwrap().view(), &before);
        assert!(ledger.journal().is_empty());
        assert!(ledger.completed().is_none());
    }
}

fn grant(setup: &Setup, rnf: Points) -> FirstLineLedger {
    let mut ledger = FirstLineLedger::opening(setup).unwrap();
    let goals = [(RNF, rnf), (RHA, points(5 - rnf.light, 5 - rnf.medium))];
    assign_trucks(ledger.seat(Commonwealth).unwrap(), &goals).unwrap();
    ledger
}

fn check_replay(grant: &FirstLineLedger, duties: &OpeningStrength) {
    let setup = Setup::opening().unwrap();
    let split = FirstLineLedger::replay(&setup, grant.journal()).unwrap();
    let restored = OpeningStrength::replay(&setup, &split, duties.journal()).unwrap();
    assert_eq!(split.completed(), grant.completed());
    assert_eq!(split.journal(), grant.journal());
    assert_eq!(restored.completed(), duties.completed());
    assert_eq!(restored.journal(), duties.journal());
}

#[test]
fn protected_capacity_and_live_rnf_holdings_change_the_full_lift() {
    let setup = Setup::opening().unwrap();
    // §54.2 p109. Two Light per infantry TOE, one Medium per TOE.
    for (assigned, keep_empty, carrying) in [
        (points(5, 5), points(0, 0), points(0, 3)),
        (points(5, 5), points(3, 3), points(2, 2)),
        (points(5, 5), points(1, 4), points(4, 1)),
        (points(3, 2), points(0, 0), points(2, 2)),
        (points(4, 1), points(0, 0), points(4, 1)),
    ] {
        let ledger = grant(&setup, assigned);
        let mut duties = OpeningStrength::opening(&setup, &ledger).unwrap();
        assert!(matches!(duties.seat(Axis), Err(DutyError::Unavailable)));
        let goal = DutyGoal::Lift { keep_empty };
        let order = Duty::CarryRnf(carrying);
        assert_eq!(
            select_duty(duties.seat(Commonwealth).unwrap(), goal),
            Ok(Some(order))
        );
        let mut seat = duties.seat(Commonwealth).unwrap();
        let view = *seat.view();
        assert_eq!(
            (view.rnf.front, view.rnf.formation, view.rnf.toe),
            (RNF, None, 3)
        );
        assert_eq!(view.rnf.assigned, assigned);
        assert_eq!(
            view.rnf.travel,
            Some(Travel {
                motorized: true,
                cpa: 20,
                carrying,
                empty: points(
                    assigned.light - carrying.light,
                    assigned.medium - carrying.medium
                ),
            })
        );
        let guns = view.rha;
        assert_eq!(
            (guns.front, guns.formation, guns.toe),
            (RHA, Some("7Spt/7"), 6)
        );
        assert_eq!(guns.assigned, ledger.completed().unwrap().assigned[RHA]);
        assert_eq!(
            guns.travel,
            Some(Travel {
                motorized: true,
                cpa: 15,
                carrying: Points::default(),
                empty: guns.assigned,
            })
        );
        assert_eq!(seat.submit(Duty::Empty), Err(DutyError::Finalized));
        assert_eq!(select_duty(seat, DutyGoal::Foot), Ok(None));
        assert_eq!(duties.completed(), Some(&view));
        assert_eq!(duties.journal(), &[(Commonwealth, order)]);
        assert!(matches!(duties.seat(Axis), Err(DutyError::Unavailable)));
        check_replay(&ledger, &duties);
    }
}

#[test]
fn refused_lift_leaves_duty_open_for_an_explicit_foot_goal() {
    let setup = Setup::opening().unwrap();
    for (assigned, keep_empty) in [
        (points(0, 0), points(0, 0)), // All ten with 3 RHA
        (points(5, 0), points(0, 0)), // Five Lights cannot lift three TOE
        (points(5, 5), points(4, 3)), // A Light pair would break the reserve
        (points(2, 3), points(0, 2)), // 3 RHA's empty Medium do not count
    ] {
        let ledger = grant(&setup, assigned);
        let mut duties = OpeningStrength::opening(&setup, &ledger).unwrap();
        let before = *duties.seat(Commonwealth).unwrap().view();
        let goal = DutyGoal::Lift { keep_empty };
        assert_eq!(
            select_duty(duties.seat(Commonwealth).unwrap(), goal),
            Ok(None)
        );
        assert_eq!(*duties.seat(Commonwealth).unwrap().view(), before);
        assert!(duties.completed().is_none());
        assert!(duties.journal().is_empty());
        assert_eq!(
            select_duty(duties.seat(Commonwealth).unwrap(), DutyGoal::Foot),
            Ok(Some(Duty::Empty))
        );
        let view = *duties.seat(Commonwealth).unwrap().view();
        assert_eq!(
            view.rnf.travel,
            Some(Travel {
                motorized: false,
                cpa: 8,
                carrying: Points::default(),
                empty: assigned,
            })
        );
        assert_eq!(view.rha.travel.unwrap().empty, before.rha.assigned);
        check_replay(&ledger, &duties);
    }
}

#[test]
fn duty_requires_a_closed_split_and_rejects_partial_lift_or_another_parents_points() {
    let setup = Setup::opening().unwrap();
    let ledger = grant(&setup, points(2, 2));
    let (_, prefix) = ledger.journal().split_last().unwrap();
    let draft = FirstLineLedger::replay(&setup, prefix).unwrap();
    assert!(matches!(
        OpeningStrength::opening(&setup, &draft),
        Err(DutyError::Incomplete)
    ));
    let mut duties = OpeningStrength::opening(&setup, &ledger).unwrap();
    let before = *duties.seat(Commonwealth).unwrap().view();
    for invalid in [points(0, 2), points(0, 3), points(4, 1)] {
        let mut seat = duties.seat(Commonwealth).unwrap();
        assert_eq!(
            seat.submit(Duty::CarryRnf(invalid)),
            Err(DutyError::InvalidDuty)
        );
        assert_eq!(seat.view(), &before);
        assert!(duties.journal().is_empty());
    }
    let goal = DutyGoal::Lift {
        keep_empty: Points::default(),
    };
    select_duty(duties.seat(Commonwealth).unwrap(), goal).unwrap();
    let wrong_parent = grant(&setup, points(0, 3));
    assert!(matches!(
        OpeningStrength::replay(&setup, &wrong_parent, duties.journal()),
        Err(DutyError::InvalidDuty)
    ));
    assert!(matches!(
        OpeningStrength::replay(&setup, &ledger, &[(Axis, Duty::Empty)]),
        Err(DutyError::Unavailable)
    ));
    check_replay(&ledger, &duties);
}
