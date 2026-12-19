//! Seeded policy exercises and the independent paper sequence from engine/fixtures/land-turn.md.
#[path = "../examples/land_turn.rs"]
mod demo;
use cna_bots::commander::{decide, Action::*, Conditions, Intent, Observation, Prompt};
use cna_engine::{
    clock::{ClockError, Required, Stage, Work::*},
    initiative::{Choice, Decision},
    weather::{Section, Weather},
    Side::{Axis, Commonwealth as Cw},
};
use demo::{paper, practice, Case, Event, Host, Input, CASES};

fn at_order() -> Host {
    let mut host = Host::fixture();
    assert_eq!(host.roll(5, 3), Decision::NeedPair);
    assert_eq!(host.clock.revision(), 0);
    assert_eq!(host.observe(Axis), None);
    assert_eq!(host.roll(4, 1), Decision::Holder(Axis));
    for work in [ConvoySchedule, TacticalShipping] {
        host.clock.complete(host.clock.revision(), work).unwrap();
    }
    host
}

#[test]
fn rejected_orders_leave_both_machines_unchanged() {
    let mut host = at_order();
    let good = decide(host.observe(Axis).unwrap());
    assert_eq!(host.observe(Cw), None);
    for (seat, intent, error) in [
        (Cw, good, ClockError::WrongSide),
        (
            Axis,
            Intent {
                expected_revision: 2,
                ..good
            },
            ClockError::StaleRevision,
        ),
        (
            Axis,
            Intent {
                action: Finish,
                ..good
            },
            ClockError::UnexpectedAction,
        ),
    ] {
        assert_eq!(host.submit(seat, intent), Err(error));
        assert_eq!(host, at_order());
    }
    host.submit(Axis, good).unwrap();
    assert_eq!(host.submit(Axis, good), Err(ClockError::StaleRevision));
    let mut reference = at_order();
    reference.submit(Axis, good).unwrap();
    assert_eq!(host, reference);
    // Force a late initiative failure after the clock candidate succeeds.
    let mut skew = at_order();
    skew.contest.declare(1, Axis, Choice::Second).unwrap();
    let before = skew.clock;
    assert_eq!(skew.submit(Axis, good), Err(ClockError::UnexpectedAction));
    assert_eq!(skew.clock, before);
    assert_eq!(
        skew.contest
            .declare(2, Axis, Choice::First)
            .unwrap()
            .player_a,
        Axis
    );
}

#[test]
fn trace_matches_paper_schedule_and_replays() {
    let trace = paper(None);
    let mut tape = trace.inputs();
    assert_eq!(paper(Some(&tape)), trace);
    assert_eq!(trace.0.len(), 129); // one tie, 127 transitions, end
    assert_eq!(
        trace.0[0].1,
        Event::Roll(Input::Pair(5, 3), Decision::NeedPair)
    );
    assert_eq!(
        trace.0[1].1,
        Event::Roll(Input::Pair(4, 1), Decision::Holder(Axis))
    );
    let mut slots = vec![
        (None, None, None, ConvoySchedule),
        (None, None, None, TacticalShipping),
    ];
    for (stage, first) in [
        (Stage::First, Axis),
        (Stage::Second, Cw),
        (Stage::Third, Axis),
    ] {
        for work in [Organization, ConvoyArrival, FleetAssignment, FleetRepair] {
            slots.push((Some(stage), None, None, work));
        }
        for side in [first, first.other()] {
            let mut add = |cycle, work| slots.push((Some(stage), Some(side), cycle, work));
            add(None, ReserveDesignation);
            let cycles = if stage == Stage::First && side == Axis {
                2
            } else {
                1
            };
            for n in 1..=cycles {
                for work in [
                    Movement,
                    Breakdown,
                    Position,
                    Barrage,
                    RetreatBeforeAssault,
                    ForceAssignment,
                    AntiArmor,
                    CloseAssault,
                    ReserveRelease,
                ] {
                    add(Some(n), work);
                }
            }
            add(None, TruckConvoy);
            if side == Cw {
                add(None, CommonwealthRail);
            }
            for work in [Towing, Maintenance, PatrolEligibilityAndPatrol] {
                add(None, work);
            }
        }
        slots.push((Some(stage), None, None, StageEnd));
    }
    let mut actual = Vec::new();
    let mut choices = Vec::new();
    let mut weather = Vec::new();
    for (i, (clock, event)) in trace.0.iter().enumerate() {
        assert_eq!(clock.revision(), i.saturating_sub(1) as u64);
        match *event {
            Event::ScriptedAcknowledgment(work, ref window) => {
                assert_eq!(
                    window.is_some(),
                    work == Movement && clock.phasing() == Some(Cw)
                );
                actual.push((clock.stage(), clock.phasing(), clock.cycle(), work))
            }
            Event::Player(view, Input::Seat(side, intent)) => {
                assert_eq!(view.revision, clock.revision());

                choices.push((side, intent.action));
                if let Prompt::Cycle {
                    moving_first,
                    weather,
                    ..
                } = view.prompt
                {
                    assert_eq!(intent, decide(view));
                    assert_eq!(moving_first, clock.first() == Some(side));
                    assert_eq!(
                        weather,
                        match clock.stage().unwrap() {
                            Stage::First => Conditions::Hot,
                            Stage::Second => Conditions::Sandstorm,
                            Stage::Third => Conditions::Rainstorm,
                        }
                    );
                }
            }
            Event::Announcement(Axis, Input::Forecast(ref dice), result) => {
                assert_eq!(clock.required(), Required::Host(Weather));
                weather.push((
                    dice.as_slice(),
                    result.rolled(),
                    result.storm_sections().to_vec(),
                ));
            }
            Event::Roll(..) => {}
            Event::ScheduleEnd => assert_eq!(clock.required(), Required::TurnEnd),
            _ => panic!("unexpected audit entry"),
        }
    }
    assert_eq!(actual, slots);
    assert_eq!(
        choices,
        [
            (Axis, First),
            (Axis, Repeat),
            (Axis, Finish),
            (Cw, Finish),
            (Axis, Second),
            (Cw, Finish),
            (Axis, Finish),
            (Axis, First),
            (Axis, Finish),
            (Cw, Finish)
        ]
    );
    assert_eq!(
        weather,
        [
            (&[5, 4][..], Weather::Hot, vec![]),
            (&[5, 5, 3], Weather::Sandstorm, vec![Section::D, Section::E]),
            (&[6, 2, 5], Weather::Rainstorm, vec![Section::B, Section::D]),
        ]
    );
    // Change the official weather. Replay must still consume the recorded repeat,
    // even though the live policy would now finish.
    tape[3] = Input::Forecast(vec![5, 5, 3]);
    let alternate = paper(Some(&tape));
    assert_ne!(trace, alternate);
    assert_eq!(alternate.inputs(), tape);
}

#[test]
fn weather_and_order_change_the_policy_only_when_offered() {
    let choose = |weather, moving_first, repeat_offered| {
        decide(Observation {
            revision: 18,
            prompt: Prompt::Cycle {
                moving_first,
                weather,
                repeat_offered,
            },
        })
        .action
    };
    assert_eq!(choose(Conditions::Hot, true, true), Repeat);
    assert_eq!(choose(Conditions::Hot, false, true), Finish);
    assert_eq!(choose(Conditions::Hot, true, false), Finish);
    assert_eq!(choose(Conditions::Sandstorm, true, true), Finish);
    assert_eq!(choose(Conditions::Rainstorm, true, true), Finish);
}

#[test]
fn second_mover_sees_the_declaration_but_cannot_repeat_without_an_offer() {
    let mut host = at_order();
    let first = decide(host.observe(Axis).unwrap());
    host.submit(Axis, first).unwrap();
    host.weather = Some(
        cna_engine::weather::determine(
            cna_engine::weather::Month::October,
            cna_engine::weather::Week::I,
            &[5, 4],
        )
        .unwrap(),
    );
    for seat in [Axis, Cw] {
        while let Required::Host(work) = host.clock.required() {
            host.clock.complete(host.clock.revision(), work).unwrap();
        }
        assert_eq!(host.observe(seat.other()), None);
        let view = host.observe(seat).unwrap();
        assert_eq!(
            view.prompt,
            Prompt::Cycle {
                moving_first: seat == Axis,
                weather: Conditions::Hot,
                repeat_offered: seat == Axis
            }
        );
        let mut intent = decide(view);
        let before = host.clock;
        assert_eq!(
            host.submit(seat.other(), intent),
            Err(ClockError::WrongSide)
        );
        if seat == Cw {
            intent.action = Repeat;
            assert_eq!(host.submit(seat, intent), Err(ClockError::UnexpectedAction));
        }
        assert_eq!(host.clock, before);
        intent.action = Finish;
        host.submit(seat, intent).unwrap();
    }
}

fn windows(trace: &demo::Trace) -> Vec<&demo::TankWindow> {
    trace
        .0
        .iter()
        .filter_map(|(clock, event)| {
            let Event::ScriptedAcknowledgment(Movement, Some(window)) = event else {
                return None;
            };
            assert_eq!(clock.required(), Required::Host(Movement));
            assert_eq!(clock.phasing(), Some(Cw));
            let Input::Tank { clock_revision, .. } = window.input else {
                panic!("expected tank order")
            };
            assert_eq!(clock_revision, clock.revision());
            Some(window.as_ref())
        })
        .collect()
}

fn assert_pass(window: &demo::TankWindow) {
    assert!(
        matches!(&window.input, Input::Tank { order, .. } if **order == cna_bots::Intent::Abstain)
    );
    assert_eq!(window.before, window.after);
    assert!(window.stop.is_none());
}

#[test]
fn local_b_weather_and_one_committed_stop_across_the_schedule() {
    let trace = paper(None);
    let turns = windows(&trace);
    let [hot, normal, rain] = turns.as_slice() else {
        panic!("expected three windows")
    };
    assert_eq!(
        [hot.local, normal.local, rain.local],
        [Weather::Hot, Weather::Normal, Weather::Rainstorm]
    );
    assert_pass(hot);
    assert_pass(rain);
    assert_eq!(hot.after, normal.before);
    assert_eq!(normal.after, rain.before);
    let stop = normal.stop.as_ref().unwrap();
    assert_eq!(stop.movement.seat, "tank-owner");
    assert_eq!(stop.movement.expected_revision, 0);
    assert_eq!(
        stop.movement.path,
        ["B1219", "B1220", "B1221", "B1222", "B1223", "B1224", "B1225"]
    );
    let receipt = &stop.movement.receipt;
    assert_eq!((receipt.spent_half_cp, receipt.spent_fuel), (24, 6));
    let after = &normal.after.movement;
    assert_eq!(after, &receipt.after);
    assert_eq!(after.hex, "B1225");
    assert_eq!(
        (after.remaining_half_cp, after.onboard_fuel, after.revision),
        (6, 0, 1)
    );
    assert!(after.segment_closed);
    assert_eq!((stop.draw_count, stop.dice), (1, [5, 4]));
    assert_eq!(normal.after.tank, stop.tank);
    assert_eq!(
        (
            stop.tank.cumulative_half_bp,
            stop.tank.mobile,
            stop.tank.broken
        ),
        (48, 0, 1)
    );
    assert_eq!(stop.repair.as_ref().unwrap().location, "B1225");
    assert_eq!(
        trace
            .inputs()
            .iter()
            .filter(|i| matches!(i, Input::Breakdown(_)))
            .count(),
        1
    );
}

#[test]
fn moving_the_same_sandstorm_to_b_leaves_all_three_windows_unspent() {
    // D still has sand, but die 5 puts B in the storm too (§29.41).
    let trace = demo::run_fixture(None, [&[5, 4], &[5, 5, 5], &[6, 2, 5]], [5, 4]);
    let turns = windows(&trace);
    assert_eq!(turns[1].local, Weather::Sandstorm);
    for window in &turns {
        assert_pass(window);
        assert_eq!(window.before, turns[0].before);
        assert_eq!(window.after.movement.revision, 0);
    }
    let tape = trace.inputs();
    assert!(!tape.iter().any(|i| matches!(i, Input::Breakdown(_))));
    assert_eq!(paper(Some(&tape)), trace);
}

#[test]
fn private_pair_changes_damage_only_after_the_order_and_normal_does_not_reopen_the_stop() {
    let forecasts: [&[u8]; 3] = [&[5, 4], &[5, 5, 3], &[1, 1]];
    let broken = demo::run_fixture(None, forecasts, [5, 4]);
    let mobile = demo::run_fixture(None, forecasts, [4, 5]);
    let a = windows(&broken);
    let b = windows(&mobile);
    assert_eq!(a[1].before, b[1].before);
    assert_eq!(a[1].input, b[1].input);
    assert_eq!(a[1].after.movement, b[1].after.movement);
    assert_eq!(a[1].after.tank.broken, 1);
    assert_eq!(b[1].after.tank.mobile, 1);
    for turns in [a, b] {
        assert_eq!(turns[2].local, Weather::Normal);
        assert_eq!(turns[1].after, turns[2].before);
        assert_pass(turns[2]);
    }
    assert_eq!(paper(Some(&mobile.inputs())), mobile);
}

#[test]
#[should_panic(expected = "unsupported local weather")]
fn replay_cannot_force_normal_prices_in_a_storm() {
    let mut tape = paper(None).inputs();
    let second = tape
        .iter_mut()
        .filter(|i| matches!(i, Input::Forecast(_)))
        .nth(1)
        .unwrap();
    *second = Input::Forecast(vec![5, 5, 5]);
    paper(Some(&tape));
}

fn declarations(trace: &demo::Trace) -> Vec<(cna_engine::Side, Intent)> {
    trace
        .0
        .iter()
        .filter_map(|(_, event)| match event {
            Event::Player(
                Observation {
                    prompt: Prompt::Order { .. },
                    ..
                },
                Input::Seat(side, choice),
            ) => Some((*side, *choice)),
            _ => None,
        })
        .collect()
}

#[test]
fn seeded_practice_varies_holders_routes_and_weather_and_replays() {
    let mut holders = Vec::new();
    let mut stops = Vec::new();
    for case in CASES {
        let trace = practice(case, None);
        assert_eq!(trace, practice(case, None));
        assert_eq!(trace, practice(case, Some(&trace.inputs())));
        assert_eq!(declarations(&trace).len(), 3);
        holders.push(declarations(&trace)[0].0);
        for (_, event) in &trace.0 {
            if let Event::Player(view, Input::Seat(_, choice)) = event {
                assert_eq!(decide(*view), *choice);
            }
        }
        let turns = windows(&trace);
        let committed: Vec<_> = turns
            .iter()
            .filter_map(|window| window.stop.as_ref())
            .collect();
        assert_eq!(committed.len(), 1);
        let order = &committed[0].movement;
        assert_eq!(order.path.first().unwrap(), case.origin);
        assert!(order.receipt.spent_half_cp <= case.half_cp);
        assert!(order.receipt.spent_fuel <= case.fuel);
        stops.push(order.receipt.after.hex.clone());
    }
    assert!(holders.contains(&Axis) && holders.contains(&Cw));
    assert_eq!(stops, ["B1325", "B1222", "B1122"]);
    let weather_delay = practice(CASES[2], None);
    let turns = windows(&weather_delay);
    assert_eq!(turns[0].local, Weather::Hot);
    assert_pass(turns[0]);
    assert!(turns[1].stop.is_some());
}

#[test]
fn changing_an_owned_objective_or_budget_changes_live_choices_before_any_roll_is_disclosed() {
    let case = CASES[0];
    let active = practice(case, None);
    assert_eq!(declarations(&active)[0].1.action, First);
    for changed in [
        Case {
            goal: case.origin,
            ..case
        },
        Case { half_cp: 3, ..case },
        Case { fuel: 1, ..case },
    ] {
        let waiting = practice(changed, None);
        assert_eq!(declarations(&waiting)[0].1.action, Second);
        for turn in windows(&waiting) {
            assert_pass(turn);
        }
        assert!(!waiting
            .inputs()
            .iter()
            .any(|i| matches!(i, Input::Breakdown(_))));
        assert_eq!(waiting, practice(changed, Some(&waiting.inputs())));
    }
    // Change only the destination. The same public prices and start permit a shorter route.
    let nearby = practice(
        Case {
            goal: "B1120",
            ..case
        },
        None,
    );
    assert_eq!(windows(&nearby)[0].after.movement.hex, "B1120");
    assert_ne!(windows(&active)[0].input, windows(&nearby)[0].input);
}

#[test]
fn axis_prompts_cannot_distinguish_private_commonwealth_tasks() {
    let case = CASES[1];
    let ready = practice(case, None);
    let idle = practice(
        Case {
            goal: case.origin,
            fuel: 0,
            ..case
        },
        None,
    );
    let axis = |trace: &demo::Trace| {
        trace
            .0
            .iter()
            .filter_map(|(_, event)| match event {
                Event::Player(view, Input::Seat(Axis, intent)) => Some((*view, *intent)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert!(!axis(&ready).is_empty());
    assert_eq!(axis(&ready), axis(&idle));
    assert!(windows(&ready)[0].stop.is_some());
    assert_pass(windows(&idle)[0]);
}

#[test]
fn commonwealth_repeat_for_another_mover_never_reopens_the_tank_or_redraws() {
    let trace = practice(CASES[0], None);
    let turns = windows(&trace);
    assert_eq!(turns.len(), 4);
    let first = turns[0];
    assert!(first.after.movement.segment_closed);
    assert_eq!(first.stop.as_ref().unwrap().draw_count, 1);
    assert!(trace.0.iter().any(|(clock, event)| {
        clock.stage() == Some(Stage::First)
            && matches!(
                event,
                Event::Player(_, Input::Seat(Cw, Intent { action: Repeat, .. }))
            )
    }));
    for later in &turns[1..] {
        assert_pass(later);
        assert_eq!(later.before, first.after);
    }
    assert_eq!(
        trace
            .inputs()
            .iter()
            .filter(|i| matches!(i, Input::Breakdown(_)))
            .count(),
        1
    );
    assert_eq!(declarations(&trace)[1].1.action, Second);
}

#[test]
fn replay_uses_recorded_decisions_even_if_live_preferences_would_change() {
    let case = CASES[0];
    let tape = practice(case, None).inputs();
    // Objectives are soft preferences. With the objective already reached a
    // live bot would wait and pass, but the recorded route is still legal.
    let changed = Case {
        goal: case.origin,
        ..case
    };
    let replay = practice(changed, Some(&tape));
    assert_eq!(replay.inputs(), tape);
    assert_eq!(declarations(&replay)[0].1.action, First);
    assert!(windows(&replay)[0].stop.is_some());
    let live = practice(changed, None);
    assert_eq!(declarations(&live)[0].1.action, Second);
    assert_pass(windows(&live)[0]);
}
