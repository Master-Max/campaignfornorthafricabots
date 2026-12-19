//! §§5.2, 29.1, 60.6, 64.2–4. September 063 and 064 remain alternatives.
#[path = "../examples/calendar_turns.rs"]
mod demo;
use cna_bots::{
    commander::{Action, Conditions, Prompt},
    Intent as Route,
};
use cna_engine::{
    calendar::{CampaignDate, DateBasis, Month::*, Week::*},
    clock::{LandClock, Stage::*, Work},
    initiative::Decision::Holder,
    weather::{Error as WeatherError, Reading::*, Season::*, Section, Weather::*},
    Side::{Axis, Commonwealth},
};
use demo::{practice, replay, Error, Event, Trace};

fn checked(trace: Trace) -> Trace {
    assert_eq!(replay(&trace).unwrap(), trace);
    for (i, (at, event)) in trace.frames.iter().enumerate() {
        // Includes the final StageEnd acknowledgement before TurnEnd.
        if !matches!(event, Event::End(_)) {
            assert_eq!(at.next(), Err(Error::Incomplete));
        } else if let Some((next, _)) = trace.frames.get(i + 1) {
            assert_eq!(at.next(), Ok(Some(*next)));
            assert_eq!(next.clock, LandClock::default());
        }
    }
    trace
}

#[test]
fn september_opening_replays_all_three_stages_of_every_week() {
    let trace = checked(practice(Some(Clarification063)).unwrap());
    let mut frames = trace.frames.iter().peekable();
    for turn in 1..=111 {
        let date = CampaignDate::from_turn(turn).unwrap();
        let holder = if turn == 1 { Axis } else { Commonwealth };
        let season = match turn {
            1 | 2 => Fall,
            26..=28 => Spring,
            110 | 111 => Winter,
            _ => date.season(Some(Clarification063)).resolved().unwrap(),
        };
        match turn {
            1 => assert_eq!(date.date(), (1940, September, III)),
            2 => assert_eq!(date.date(), (1940, September, IV)),
            26 => assert_eq!(date.date(), (1941, March, IV)),
            27 => assert_eq!(date.date(), (1941, April, I)),
            28 => assert_eq!(date.date(), (1941, April, II)),
            _ => {}
        }
        assert_eq!(frames.peek().unwrap().0.clock, LandClock::default());
        let pair = if turn == 1 { None } else { Some([1, 6]) };
        assert_eq!(
            frames.peek().unwrap().1,
            Event::Initiative(pair, Holder(holder))
        );
        let mut declarations = Vec::new();
        let mut forecasts = Vec::new();
        let mut completed = Vec::new();
        loop {
            let (at, event) = frames.next().unwrap();
            assert_eq!(at.date, date);
            match event {
                Event::Commander(seat, view, _) if matches!(view.prompt, Prompt::Order { .. }) => {
                    assert_eq!(*seat, holder);
                    declarations.push(at.clock.stage().unwrap());
                }
                Event::Weather(dice, result) => {
                    assert_eq!(at.clock.initiative(), Some(holder));
                    assert_eq!(result.season().resolved(), Ok(season));
                    forecasts.push(at.clock.stage().unwrap());
                    if turn == 26 && at.clock.stage() == Some(Third) {
                        // 55 would have required a location on October I.
                        assert_eq!(dice, &[5, 5]);
                        assert_eq!(result.rolled(), Hot);
                    }
                }
                Event::Acknowledge(Work::StageEnd) => completed.push(at.clock.stage().unwrap()),
                Event::End(_) => break,
                _ => {}
            }
        }
        let expected = [First, Second, Third];
        assert_eq!(declarations, expected);
        assert_eq!(forecasts, expected);
        assert_eq!(completed, expected);
    }
    assert!(frames.next().is_none());
}

#[test]
fn dispute_stops_before_location_or_changes_the_authorized_cycle_choice() {
    assert_eq!(
        practice(None),
        Err(Error::Weather(WeatherError::AmbiguousSeason))
    );
    for (pin, season, dice, local, choice) in [
        (
            Clarification063,
            Fall,
            vec![5, 5, 5],
            Conditions::Sandstorm,
            Action::Finish,
        ),
        (
            Correction064,
            Summer,
            vec![5, 5],
            Conditions::Hot,
            Action::Repeat,
        ),
    ] {
        let mut trace = checked(practice(Some(pin)).unwrap());
        let (_, forecast) = trace
            .frames
            .iter_mut()
            .find(|(_, e)| matches!(e, Event::Weather(..)))
            .unwrap();
        let Event::Weather(rolls, weather) = forecast else {
            unreachable!()
        };
        assert_eq!(*rolls, dice);
        assert_eq!(weather.season().resolved(), Ok(season));
        let error = if season == Fall {
            assert_eq!(weather.storm_sections(), &[Section::B, Section::D]);
            rolls.pop();
            WeatherError::MissingLocationDie
        } else {
            assert!(weather.storm_sections().is_empty());
            rolls.push(5);
            WeatherError::UnexpectedDice
        };
        assert_eq!(replay(&trace), Err(Error::Weather(error)));
        let choices: Vec<_> = trace
            .frames
            .iter()
            .filter_map(|(at, e)| match e {
                Event::Commander(Axis, view, intent)
                    if at.date.turn() == 1 && at.clock.stage() == Some(First) =>
                {
                    Some((view.prompt, intent.action))
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            choices[1],
            (
                Prompt::Cycle {
                    moving_first: true,
                    weather: local,
                    repeat_offered: true
                },
                choice
            )
        );
        assert_eq!(choices.len(), if choice == Action::Repeat { 3 } else { 2 });
    }
}

#[test]
fn one_objective_waits_across_the_week_and_cannot_spend_twice() {
    for reading in [Clarification063, Correction064] {
        let trace = practice(Some(reading)).unwrap();
        let mut first_end = None;
        let mut stops = 0;
        for (at, event) in &trace.frames {
            match event {
                Event::End(owner) if first_end.is_none() => {
                    assert_eq!(owner.movement.hex, "B1219");
                    assert!(!owner.movement.segment_closed);
                    first_end = Some(owner);
                }
                Event::Tank(weather, before, order, Some(stop)) => {
                    assert_eq!(Some(before), first_end);
                    assert_eq!((at.date.turn(), at.clock.stage()), (2, Some(Second)));
                    assert_eq!(*weather, Normal);
                    assert!(matches!(**order, Route::Move { .. }));
                    assert_eq!(stop.dice, trace.breakdown);
                    assert_eq!(stop.movement.path.last().unwrap(), "B1225");
                    stops += 1;
                }
                Event::Tank(_, _, order, None) => assert_eq!(**order, Route::Abstain),
                Event::End(owner) => {
                    assert_eq!(owner.movement.hex, "B1225");
                    assert!(owner.movement.segment_closed);
                    assert_eq!(owner.movement.onboard_fuel, 0);
                    assert_eq!(owner.movement.revision, 1);
                }
                _ => {}
            }
        }
        assert_eq!(stops, 1);
    }
}

#[test]
fn winter_closes_after_the_extrapolated_week_without_turn_112() {
    let trace = checked(practice(Some(Correction064)).unwrap());
    let mut count = 0;
    for (at, event) in &trace.frames {
        if at.date.turn() < 110 {
            continue;
        }
        if let Event::Weather(dice, weather) = event {
            assert_eq!(weather.season().resolved(), Ok(Winter));
            if at.clock.stage() == Some(First) {
                assert_eq!(dice, &[5, 3, 5]);
                assert_eq!(weather.rolled(), Rainstorm);
            }
            count += 1;
        }
    }
    assert_eq!(count, 6);
    let (end, event) = trace.frames.last().unwrap();
    assert!(matches!(event, Event::End(_)));
    assert_eq!(end.date.turn(), 111);
    assert_eq!(end.date.date(), (1943, January, I));
    assert_eq!(end.date.basis(), DateBasis::Extrapolated);
    assert_eq!(end.next(), Ok(None));
    assert!(CampaignDate::from_turn(112).is_err());
}

#[test]
fn replay_binds_clock_revisions_to_dates_and_never_fills_missing_inputs() {
    let mut trace = practice(Some(Correction064)).unwrap();
    let last = trace.frames.pop().unwrap();
    assert_eq!(replay(&trace), Err(Error::Replay));
    trace.frames.push(last);
    let row = trace
        .frames
        .iter_mut()
        .find(|(at, _)| at.date.turn() == 27)
        .unwrap();
    row.0.date = CampaignDate::from_turn(28).unwrap();
    assert_eq!(replay(&trace), Err(Error::Replay));
    let mut trace = practice(Some(Clarification063)).unwrap();
    let index = trace
        .frames
        .iter()
        .position(|(_, e)| matches!(e, Event::Commander(..)))
        .unwrap();
    trace.frames.remove(index);
    assert_eq!(replay(&trace), Err(Error::Replay));
}

#[test]
fn later_dates_require_the_complete_september_prefix_and_initiative_rolls() {
    let mut trace = practice(Some(Clarification063)).unwrap();
    let (_, event) = trace
        .frames
        .iter_mut()
        .find(|(at, _)| at.date.turn() == 26)
        .unwrap();
    *event = Event::Initiative(None, Holder(Axis));
    assert_eq!(replay(&trace), Err(Error::Replay));

    let mut trace = practice(Some(Correction064)).unwrap();
    for turn in [26, 110] {
        trace.frames.retain(|(at, _)| at.date.turn() >= turn);
        assert_eq!(replay(&trace), Err(Error::Replay));
    }
}

#[test]
fn an_unpinned_pair_can_be_shared_without_resolving_the_season() {
    let date = CampaignDate::from_turn(1).unwrap();
    let no_location = || panic!("no location draw authorized");
    let (dice, weather) = demo::draw_weather(date, None, [5, 4], no_location).unwrap();
    assert_eq!(dice, [5, 4]);
    assert_eq!(weather.rolled(), Hot);
    assert_eq!(
        weather.season().resolved(),
        Err(WeatherError::AmbiguousSeason)
    );
    assert_eq!(
        demo::draw_weather(date, None, [5, 5], no_location),
        Err(Error::Weather(WeatherError::AmbiguousSeason))
    );
}
