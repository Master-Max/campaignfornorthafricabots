//! Independent expected sequence from engine/fixtures/land-turn.md.
#[path = "../examples/land_turn.rs"]
mod demo;
use cna_bots::commander::{decide, Action::*, Conditions, Intent, Observation, Prompt};
use cna_engine::{
    clock::{ClockError, Required, Stage, Work::*},
    initiative::{Choice, Decision},
    weather::{Section, Weather},
    Side::{Axis, Commonwealth as Cw},
};
use demo::{run, Event, Host, Input};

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
    let trace = run(None);
    let mut tape = trace.inputs();
    assert_eq!(run(Some(&tape)), trace);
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
            Event::ScriptedAcknowledgment(work) => {
                actual.push((clock.stage(), clock.phasing(), clock.cycle(), work))
            }
            Event::Player(view, Input::Seat(side, intent)) => {
                assert_eq!(view.revision, clock.revision());
                assert_eq!(intent, decide(view));
                choices.push((side, intent.action));
                if let Prompt::Cycle {
                    moving_first,
                    weather,
                    ..
                } = view.prompt
                {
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
            Event::Announcement(Axis, Input::Forecast(dice), result) => {
                assert_eq!(clock.required(), Required::Host(Weather));
                weather.push((dice, result.rolled(), result.storm_sections().to_vec()));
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
    tape[3] = Input::Forecast(&[5, 5, 3]);
    let alternate = run(Some(&tape));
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
