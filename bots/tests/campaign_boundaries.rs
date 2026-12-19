//! engine/fixtures/campaign-boundaries.md, §§29.1, 64.2 and 64.71–76.
#[path = "../examples/campaign_boundaries.rs"]
mod demo;

use cna_engine::{
    calendar::{DateBasis, Month::*, Week::*},
    victory::{
        Arm, AxisUnit, Formation, Level, Origin, Start::*, UnitKind, Verdict, WithdrawalError,
    },
    weather::{Reading::*, Season::*, SeasonBasis, Weather::*},
    Side::{Axis, Commonwealth},
};
use demo::{Decision::*, Status::*, *};

fn final_status(half_points: i128) -> Status {
    Final {
        axis_half: 400,
        cw_half: 2 * (35 - 18) + half_points,
        verdict: Verdict::Victory(Axis, Level::Smashing),
    }
}

#[test]
fn starts_and_stops_use_campaign_dates_not_shorter_scenario_limits() {
    for (start, first, date) in [
        (ItalianOffensive, opening(1, 1), (1940, September, III)),
        (DesertFox, opening(26, 3), (1941, March, IV)),
    ] {
        let mut marks = vec![Snapshot {
            own: Unit { toe: 74, ..CAIRO },
            ..first
        }];
        if start == ItalianOffensive {
            marks.extend([closing(6, 3), closing(20, 3)]);
        }
        marks.extend([closing(111, 2), opening(111, 3), closing(111, 3)]);
        let trace = run(start, None, &marks, &[5, 6, 3, 1, 1], decide);
        assert_eq!(trace.steps.len(), marks.len());
        let begin = &trace.steps[0];
        assert_eq!(begin.view.date.date(), date);
        assert_eq!(begin.view.date.basis(), DateBasis::Scenario);
        assert_eq!(begin.view.stage, first.stage);
        assert!(matches!(
            begin.view.status,
            Open {
                local_e: Sandstorm,
                ..
            }
        ));
        match start {
            ItalianOffensive => assert!(matches!(
                begin.season,
                SeasonBasis::Boundary {
                    clarification: Fall,
                    correction: Summer,
                    correction_inferred: true,
                    reading: None
                }
            )),
            DesertFox => assert_eq!(begin.season, SeasonBasis::Agreed(Spring)),
        }
        let (end, prior) = trace.steps.split_last().unwrap();
        assert!(prior.iter().all(|s| s.decision == Wait));
        assert_eq!(prior[prior.len() - 2].view.status, Completed);
        assert!(matches!(
            prior.last().unwrap().view.status,
            Open {
                present: Some(CAIRO),
                ..
            }
        ));
        assert_eq!(end.view.date.basis(), DateBasis::Extrapolated);
        assert_eq!(end.view.status, final_status(0));
        assert_eq!(end.decision, Stop);
        replay(&trace);
    }
}

#[test]
fn weather_disagreement_stops_before_location_or_proposal() {
    for (turn, pair, old, new) in [
        (1, [5, 5], Sandstorm, Hot),
        (25, [5, 3], Hot, Rainstorm),
        (37, [2, 4], Hot, Normal),
    ] {
        let marks = [opening(turn, 1), closing(turn, 1)];
        let dice = [pair[0], pair[1], 3];
        let paused = run(ItalianOffensive, None, &marks, &dice, decide);
        assert_eq!(paused.steps.len(), 1);
        let step = &paused.steps[0];
        assert_eq!(step.draws, pair);
        assert_eq!((step.view.status, step.decision), (DisputedWeather, Stop));
        assert!(paused.ledger.records().is_empty());
        replay(&paused);
        for (reading, expected) in [(Clarification063, old), (Correction064, new)] {
            let pinned = run(ItalianOffensive, Some(reading), &marks, &dice, decide);
            assert_eq!(pinned.steps.len(), 2);
            assert_eq!(
                pinned.steps[0].view.status,
                Open {
                    local_e: expected,
                    present: Some(CAIRO)
                }
            );
            assert_eq!(
                pinned.steps[0].draws.len(),
                if matches!(expected, Sandstorm | Rainstorm) {
                    3
                } else {
                    2
                }
            );
            replay(&pinned);
        }
    }
}

#[test]
fn facts_change_the_choice_and_host_rechecks_ineligible_orders() {
    for own in [
        Unit { toe: 74, ..CAIRO },
        Unit {
            formation: Formation::Company,
            ..CAIRO
        },
        Unit {
            arm: Arm::AntiAircraft,
            ..CAIRO
        },
        Unit {
            stage_start: Origin::Elsewhere,
            ..CAIRO
        },
        Unit {
            mandatory: true,
            ..CAIRO
        },
    ] {
        let marks = [
            Snapshot {
                own,
                ..opening(105, 1)
            },
            opening(106, 1),
            Snapshot {
                weeks: Some(6),
                ..closing(111, 3)
            },
        ];
        let practice = |policy: fn(View) -> Decision| run(DesertFox, None, &marks, &[1; 4], policy);
        let normal = practice(decide);
        assert_eq!(normal.steps[0].decision, Wait);
        assert_eq!(normal.steps[1].decision, Withdraw("01"));
        let forced = practice(|view| {
            if view.date.turn() == 105 {
                Withdraw("01")
            } else {
                decide(view)
            }
        });
        assert_eq!(
            forced.steps[0].response,
            Some(Err(WithdrawalError::InvalidDeparture))
        );
        assert_eq!(forced.steps[1].response, Some(Ok(())));
        assert_eq!(forced.ledger, normal.ledger);
        assert_eq!(forced.steps[2].view.status, final_status(6));
        // The current policy would wait. Replay must preserve the recorded rejection.
        assert_ne!(decide(forced.steps[0].view), forced.steps[0].decision);
        replay(&forced);
    }
}

#[test]
fn weekly_credit_caps_and_return_history_survive_replay() {
    for (weeks, credit) in [(1, 1), (6, 6), (7, 6)] {
        let trace = run(
            DesertFox,
            None,
            &[
                opening(112 - weeks, 1),
                Snapshot {
                    weeks: Some(weeks.into()),
                    ..closing(111, 3)
                },
            ],
            &[1, 1],
            decide,
        );
        assert_eq!(trace.steps[1].view.status, final_status(credit));
        replay(&trace);
    }
    let after_return = |months| Unit {
        stage_start: Origin::Alexandria,
        months_since_return: Some(months),
        ..CAIRO
    };
    let marks = [
        opening(70, 1),
        Snapshot {
            weeks: Some(6),
            returning: true,
            ..closing(75, 3)
        },
        Snapshot {
            own: after_return(5),
            ..opening(96, 1)
        },
        Snapshot {
            own: after_return(6),
            ..opening(100, 1)
        },
        Snapshot {
            weeks: Some(12),
            ..closing(111, 3)
        },
    ];
    let trace = run(DesertFox, None, &marks, &[1; 6], decide);
    assert_eq!(trace.steps[2].decision, Wait);
    assert_eq!(trace.steps[3].decision, Withdraw("01"));
    assert_eq!(trace.steps[3].response, Some(Ok(())));
    assert_eq!(trace.ledger.records().len(), 2);
    assert_eq!(trace.steps[4].view.status, final_status(2));
    replay(&trace);
}

#[test]
fn first_automatic_result_preempts_the_window_and_later_score() {
    const OUT: &[AxisUnit] = &[
        AxisUnit {
            truck_mp: Some(61),
            ..COMBAT
        },
        AxisUnit {
            kind: UnitKind::Air,
            ..COMBAT
        },
        AxisUnit {
            kind: UnitKind::CoastalShipping,
            ..COMBAT
        },
    ];
    let mut marks = [
        Snapshot {
            axis: OUT,
            ..closing(34, 3)
        },
        Snapshot {
            axis: OUT,
            ..opening(35, 1)
        },
        closing(111, 3),
    ];
    let stopped = run(DesertFox, None, &marks, &[], decide);
    assert_eq!(stopped.steps.len(), 2);
    assert_eq!(stopped.steps[0].view.status, Completed);
    let end = &stopped.steps[1];
    assert_eq!(
        (end.view.status, end.decision),
        (Automatic(Commonwealth), Stop)
    );
    assert!(end.draws.is_empty());
    assert!(stopped.ledger.records().is_empty());
    replay(&stopped);

    marks[1].axis = &[COMBAT];
    marks[2].weeks = Some(77);
    let continued = run(DesertFox, None, &marks, &[1, 1], decide);
    assert_eq!(continued.steps[1].response, Some(Ok(())));
    assert_eq!(continued.steps[2].view.status, final_status(6));
    replay(&continued);

    marks[2].axis = OUT;
    let automatic = run(DesertFox, None, &marks, &[1, 1], decide);
    assert_eq!(automatic.steps[2].view.status, Automatic(Commonwealth));
    replay(&automatic);
}

#[test]
fn certified_capital_history_is_independent_of_route_and_seat_view() {
    const AT_LIMIT: AxisUnit = AxisUnit {
        capital_occupant: true,
        truck_mp: Some(90),
        ..COMBAT
    };
    for (held_both, axis, expected) in [
        (true, &[AT_LIMIT][..], Automatic(Axis)),
        (false, &[AT_LIMIT][..], Completed),
        (
            true,
            &[AxisUnit {
                truck_mp: Some(91),
                ..AT_LIMIT
            }][..],
            Completed,
        ),
        (
            true,
            &[AxisUnit {
                truck_mp: None,
                ..AT_LIMIT
            }][..],
            Completed,
        ),
    ] {
        let mark = Snapshot {
            held_both,
            axis,
            ..closing(20, 3)
        };
        let trace = run(ItalianOffensive, None, &[mark], &[], decide);
        assert_eq!(trace.steps[0].view.status, expected);
        replay(&trace);
    }
    // Different host routes and private rolls, same authorized observation.
    let a = run(ItalianOffensive, None, &[opening(20, 1)], &[1, 1], decide);
    let b = run(
        ItalianOffensive,
        None,
        &[Snapshot {
            axis: &[AT_LIMIT],
            ..opening(20, 1)
        }],
        &[1, 2],
        decide,
    );
    assert_eq!(a.steps[0].view, b.steps[0].view);
    assert_eq!(a.steps[0].decision, b.steps[0].decision);
}

#[test]
fn absent_unit_cannot_be_resubmitted_and_conflicting_claims_pause() {
    let active = run(
        DesertFox,
        None,
        &[
            opening(106, 1),
            opening(107, 1),
            Snapshot {
                weeks: Some(6),
                ..closing(111, 3)
            },
        ],
        &[1; 4],
        |v| {
            if v.date.turn() == 107 {
                Withdraw("01")
            } else {
                decide(v)
            }
        },
    );
    let again = &active.steps[1];
    assert!(matches!(again.view.status, Open { present: None, .. }));
    assert_eq!(decide(again.view), Wait);
    assert_eq!(again.response, Some(Err(WithdrawalError::InvalidDeparture)));
    assert_eq!(active.ledger.records().len(), 1);
    assert_eq!(active.steps[2].view.status, final_status(6));
    replay(&active);

    let conflict = Snapshot {
        held_both: true,
        axis: &[AxisUnit {
            capital_occupant: true,
            truck_mp: Some(90),
            ..COMBAT
        }],
        ..opening(35, 1)
    };
    let paused = run(DesertFox, None, &[conflict, closing(111, 3)], &[], decide);
    assert_eq!(paused.steps.len(), 1);
    assert_eq!(paused.steps[0].view.status, DisputedVictory);
    assert_eq!(paused.steps[0].decision, Stop);
    replay(&paused);
}
