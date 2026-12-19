//! Private §5.2/§64.2 calendar rehearsal. Each fixture has one independent
//! Commonwealth A10 objective, not a deployment. Carry its one-stop referee
//! unchanged until it acts, then retain the receipt without refreshing it.
//! As in land_turn, assume one eligible Axis follow-up in D at the opening.
//! Other movement, combat, supply, convoy work etc. are scripted acknowledgments.
//! No production, Rommel events, victory, or intervening campaign play.
#[allow(dead_code)]
#[path = "route_patch.rs"]
mod patch;

use cna_bots::{
    commander::{decide, Action, Conditions, Intent, Observation, Prompt, Task},
    Intent as Route,
};
use cna_engine::{
    calendar::CampaignDate,
    clock::{Decision, LandClock, Required, Stage, Work},
    initiative::{self, Choice, GermanCombat, Initiative, MapFacts, Rommel, Scenario},
    protocol::StopView,
    referee::{StopRecord, StopReferee, TankProfile},
    weather::{self, Area, Reading, SeasonBasis, Section, StageWeather, Weather},
    Side::{self, Axis, Commonwealth},
};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Start {
    Italian(Option<Reading>),
    DesertFox,
    FinalWeeks,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Schedule {
    pub date: CampaignDate,
    pub clock: LandClock,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Incomplete,
    Weather(weather::Error),
    Replay,
}

impl Schedule {
    fn open(start: Start) -> Self {
        let mut clock = LandClock::default();
        let turn = match start {
            Start::Italian(_) => 1,
            Start::DesertFox => {
                // §64.2 starts at III of GT26. LandClock has no mid-turn
                // constructor. Build a cursor only, discarding the prefix.
                // No policies, dice, game effects or elapsed dates in setup.
                clock.resolve_initiative(0, Axis).unwrap();
                while clock.stage() != Some(Stage::Third) {
                    let rev = clock.revision();
                    match clock.required() {
                        Required::Host(work) => clock.complete(rev, work),
                        Required::ChooseOrder(side) => clock.decide(rev, side, Decision::First),
                        Required::ChooseCycle(side) => clock.decide(rev, side, Decision::Finish),
                        _ => unreachable!(),
                    }
                    .unwrap();
                }
                26
            }
            Start::FinalWeeks => 110,
        };
        Self {
            date: CampaignDate::from_turn(turn).unwrap(),
            clock,
        }
    }

    pub fn next(self) -> Result<Option<Self>, Error> {
        if self.clock.required() != Required::TurnEnd {
            return Err(Error::Incomplete);
        }
        Ok(self.date.next_turn().map(|date| Self {
            date,
            clock: LandClock::default(),
        }))
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum Event {
    Initiative(Option<[u8; 2]>, initiative::Decision),
    Commander(Side, Observation, Intent),
    Weather(Vec<u8>, StageWeather<SeasonBasis>),
    Tank(
        Weather,
        StopView,
        Rc<Route<'static>>,
        Option<Box<StopRecord>>,
    ),
    Acknowledge(Work),
    End(StopView),
}

#[derive(Debug, Eq, PartialEq)]
pub struct Trace {
    pub start: Start,
    pub breakdown: [u8; 2],
    pub frames: Vec<(Schedule, Event)>,
}

// §§64.4, 60.6, 61.5. The normal contest implements full-campaign rules
// only. Use that same §7 procedure after the short opening restriction
// expires. Absent Rommel and German strength are supplied test facts, not
// conclusions about historical deployments or §31.
fn contest(start: Start, date: CampaignDate) -> Option<Initiative> {
    if start == Start::DesertFox && date.turn() <= 27 {
        return None; // Host supplies §61.5 Axis, no fabricated initiative roll.
    }
    let facts = MapFacts {
        rommel: Rommel::Absent,
        on_map: if date.turn() < 26 {
            GermanCombat::None
        } else {
            GermanCombat::IncludesLand
        },
        tripoli_tunisia_boxes: GermanCombat::None,
    };
    Some(Initiative::begin(Scenario::FullCampaign, date.turn(), facts).unwrap())
}

const GOAL: &str = "B1225";
struct Practice {
    game: StopReferee,
    map: patch::PublicPatch,
    follow_up: bool,
    weather: Option<StageWeather<SeasonBasis>>,
}

impl Practice {
    fn tank(&self) -> StopView {
        self.game.view(patch::OWNER).unwrap()
    }

    fn local(&self, section: Section) -> Weather {
        self.weather.unwrap().at(Area::Ordinary(section)).unwrap()
    }

    fn observe(&self, clock: LandClock, seat: Side) -> Observation {
        let prompt = match clock.required() {
            Required::ChooseOrder(Axis) => Prompt::Order {
                task: if self.follow_up {
                    Task::OtherMover
                } else {
                    Task::None
                },
            },
            Required::ChooseOrder(Commonwealth) => {
                let own = self.tank().movement;
                let cost = self.map.totals[0];
                Prompt::Order {
                    task: Task::Tank {
                        at_goal: own.hex == GOAL,
                        closed: own.segment_closed,
                        half_cp: own.remaining_half_cp,
                        fuel: own.onboard_fuel,
                        step_half_cp: cost.half_cp,
                        step_fuel: cost.fuel,
                    },
                }
            }
            Required::ChooseCycle(_) => Prompt::Cycle {
                moving_first: clock.first() == Some(seat),
                repeat_offered: seat == Axis && self.follow_up && clock.cycle() == Some(1),
                weather: match self.local(Section::D) {
                    Weather::Normal => Conditions::Normal,
                    Weather::Hot => Conditions::Hot,
                    Weather::Sandstorm => Conditions::Sandstorm,
                    Weather::Rainstorm => Conditions::Rainstorm,
                },
            },
            _ => unreachable!(),
        };
        Observation {
            revision: clock.revision(),
            prompt,
        }
    }

    fn command(
        &mut self,
        clock: &mut LandClock,
        contest: &mut Option<Initiative>,
        seat: Side,
        recorded: Option<&Event>,
    ) -> Result<Event, Error> {
        let view = self.observe(*clock, seat);
        let intent = match recorded {
            None => decide(view),
            Some(Event::Commander(owner, original, intent))
                if *owner == seat && *original == view =>
            {
                *intent
            }
            _ => return Err(Error::Replay),
        };
        let offered = matches!(
            view.prompt,
            Prompt::Cycle {
                repeat_offered: true,
                ..
            }
        );
        let decision = match intent.action {
            Action::First => Decision::First,
            Action::Second => Decision::Second,
            Action::Repeat if offered => Decision::Repeat,
            Action::Repeat => return Err(Error::Replay),
            Action::Finish => Decision::Finish,
        };
        let mut next = *clock;
        next.decide(intent.expected_revision, seat, decision)
            .map_err(|_| Error::Replay)?;
        if let (Some(contest), Prompt::Order { .. }) = (contest, view.prompt) {
            let stage = match clock.stage().unwrap() {
                Stage::First => 1,
                Stage::Second => 2,
                Stage::Third => 3,
            };
            let choice = if decision == Decision::First {
                Choice::First
            } else {
                Choice::Second
            };
            let order = contest
                .declare(stage, seat, choice)
                .map_err(|_| Error::Replay)?;
            assert_eq!(next.first(), Some(order.player_a));
        }
        if offered {
            self.follow_up = false;
        }
        *clock = next;
        Ok(Event::Commander(seat, view, intent))
    }

    fn movement(&mut self, recorded: Option<&Event>) -> Result<Event, Error> {
        let before = self.tank();
        let local = self.local(Section::B);
        // land_turn's Normal-only practice restriction, not a rule banning moves.
        let route = match recorded {
            None if local == Weather::Normal && !before.movement.segment_closed => {
                Rc::new(self.map.plan(&before.movement, GOAL))
            }
            None => Rc::new(Route::Abstain),
            Some(Event::Tank(_, _, order, _)) => Rc::clone(order),
            _ => return Err(Error::Replay),
        };
        if local != Weather::Normal && *route != Route::Abstain {
            return Err(Error::Replay);
        }
        let stop = patch::submit(&mut self.game, patch::OWNER, &route)
            .map_err(|_| Error::Replay)?
            .map(|_| Box::new(self.game.history()[0].clone()));
        Ok(Event::Tank(local, before, route, stop))
    }
}

// §29.1 and September 063–064. Ask for §29.7 only when both the
// weather result and the need for a third die are established.
pub fn draw_weather(
    date: CampaignDate,
    reading: Option<Reading>,
    pair: [u8; 2],
    location: impl FnOnce() -> u8,
) -> Result<(Vec<u8>, StageWeather<SeasonBasis>), Error> {
    let mut dice = pair.to_vec();
    let result = match date.weather(reading, &dice) {
        Err(weather::Error::MissingLocationDie) => {
            dice.push(location());
            date.weather(reading, &dice)
        }
        other => other,
    };
    Ok((dice, result.map_err(Error::Weather)?))
}

// Host inputs deliberately straddle the 55 boundary on September III,
// then leave the initial order open until the following week. Location
// 5 reaches both B and D.
fn forecast(
    at: Schedule,
    reading: Option<Reading>,
    recorded: Option<&Event>,
) -> Result<(Vec<u8>, StageWeather<SeasonBasis>), Error> {
    match recorded {
        Some(Event::Weather(dice, _)) => {
            let result = at.date.weather(reading, dice).map_err(Error::Weather)?;
            Ok((dice.clone(), result))
        }
        Some(_) => Err(Error::Replay),
        None => {
            let pair = match (at.date.turn(), at.clock.stage().unwrap()) {
                (1, Stage::First | Stage::Third) | (26, Stage::Third) => [5, 5],
                (1, Stage::Second) => [5, 4],
                (110 | 111, Stage::First) => [5, 3],
                (_, Stage::First) => [4, 2],
                (_, Stage::Second) => [1, 1],
                (_, Stage::Third) => [5, 6],
            };
            draw_weather(at.date, reading, pair, || 5)
        }
    }
}

pub fn practice(start: Start) -> Result<Trace, Error> {
    execute(start, [5, 4], None)
}

pub fn replay(trace: &Trace) -> Result<Trace, Error> {
    execute(trace.start, trace.breakdown, Some(trace.frames.iter()))
}

fn execute(
    start: Start,
    breakdown: [u8; 2],
    mut tape: Option<std::slice::Iter<'_, (Schedule, Event)>>,
) -> Result<Trace, Error> {
    if !breakdown.iter().all(|die| (1..=6).contains(die)) {
        return Err(Error::Replay);
    }
    let (setup, map) = patch::setup(TankProfile::A10Cruiser, "B1219", 30, 6, breakdown);
    let mut host = Practice {
        game: StopReferee::new(setup),
        map,
        follow_up: true,
        weather: None,
    };
    let mut trace = Trace {
        start,
        breakdown,
        frames: Vec::new(),
    };
    let mut at = Schedule::open(start);
    let reading = if let Start::Italian(pin) = start {
        pin
    } else {
        None
    };
    // Two complete turns plus the partial GT26 where applicable.
    let last = match start {
        Start::Italian(_) => 2,
        Start::DesertFox => 28,
        Start::FinalWeeks => 111,
    };
    loop {
        let mut contest = contest(start, at.date);
        loop {
            let before = at;
            let rev = at.clock.revision();
            let recorded = match &mut tape {
                None => None,
                Some(inputs) => {
                    let (when, event) = inputs.next().ok_or(Error::Replay)?;
                    if *when != at {
                        return Err(Error::Replay);
                    }
                    Some(event)
                }
            };
            let event = match at.clock.required() {
                Required::DetermineInitiative => {
                    let mut result = contest
                        .as_ref()
                        .map_or(initiative::Decision::Holder(Axis), Initiative::decision);
                    let mut dice = None;
                    if result == initiative::Decision::NeedPair {
                        let pair = match recorded {
                            None => [1, 6],
                            Some(Event::Initiative(Some(pair), _)) => *pair,
                            _ => return Err(Error::Replay),
                        };
                        result = contest
                            .as_mut()
                            .unwrap()
                            .roll(pair[0], pair[1])
                            .map_err(|_| Error::Replay)?;
                        dice = Some(pair);
                    }
                    if let initiative::Decision::Holder(holder) = result {
                        at.clock.resolve_initiative(rev, holder).unwrap();
                    }
                    Event::Initiative(dice, result)
                }
                Required::ChooseOrder(side) | Required::ChooseCycle(side) => {
                    host.command(&mut at.clock, &mut contest, side, recorded)?
                }
                Required::Host(work) => {
                    let event = match work {
                        Work::Weather => {
                            let (dice, result) = forecast(at, reading, recorded)?;
                            host.weather = Some(result);
                            Event::Weather(dice, result)
                        }
                        Work::Movement if at.clock.phasing() == Some(Commonwealth) => {
                            host.movement(recorded)?
                        }
                        _ => Event::Acknowledge(work),
                    };
                    at.clock.complete(rev, work).unwrap();
                    if work == Work::StageEnd {
                        host.weather = None;
                    }
                    event
                }
                Required::TurnEnd => Event::End(host.tank()),
            };
            if recorded.is_some_and(|expected| expected != &event) {
                return Err(Error::Replay);
            }
            trace.frames.push((before, event));
            if before.clock.required() == Required::TurnEnd {
                break;
            }
        }
        let next = at.next()?;
        if at.date.turn() == last {
            break;
        }
        at = next.expect("fixture within calendar");
    }
    if tape.is_some_and(|mut rest| rest.next().is_some()) {
        return Err(Error::Replay);
    }
    Ok(trace)
}

#[cfg(not(test))]
fn main() {
    println!("Private calendar practice. One A10 stop, assumed Axis follow-up, supplied initiative facts, scripted other work. Final weeks are independent.");
    for start in [
        Start::Italian(Some(Reading::Clarification063)),
        Start::Italian(Some(Reading::Correction064)),
        Start::DesertFox,
        Start::FinalWeeks,
    ] {
        let trace = practice(start).unwrap();
        assert_eq!(replay(&trace).unwrap(), trace);
        println!("{start:?} replay matched");
        for (at, event) in trace.frames {
            match event {
                Event::Weather(_, weather) => println!(
                    "  GT {} {:?} {:?} {:?} {:?}",
                    at.date.turn(),
                    at.date.date(),
                    at.clock.stage().unwrap(),
                    weather.season(),
                    weather.rolled()
                ),
                Event::Commander(
                    side,
                    Observation {
                        prompt:
                            Prompt::Cycle {
                                repeat_offered: true,
                                ..
                            },
                        ..
                    },
                    intent,
                ) => println!("    {side:?} chose {:?}", intent.action),
                Event::Tank(_, _, _, Some(stop)) => println!("    A10 {:?}", stop.movement.path),
                _ => {}
            }
        }
    }
}
