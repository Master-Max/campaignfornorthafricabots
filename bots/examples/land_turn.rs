//! Trusted Land schedule practice. Default runs use seeded host dice and
//! observation-driven policies. --paper preserves engine/fixtures/land-turn.md.
//! The audit, scenario configuration and replay tape stay with the host.
#[path = "route_patch.rs"]
#[allow(dead_code)] // Reuse the patch adapter without its standalone demo.
mod patch;
use cna_bots::commander::{decide, Action, Conditions, Intent, Observation, Prompt, Task};
use cna_bots::Intent as Route;
use cna_engine::{
    clock::{ClockError, Decision, LandClock, Required, Stage, Work},
    initiative::{self, Choice, GermanCombat, Initiative, MapFacts, Rommel, Scenario},
    protocol::StopView,
    referee::{StopRecord, StopReferee, TankProfile},
    weather::{self, Area, Month, Section, StageWeather, Weather, Week},
    Side,
};
use std::rc::Rc;

#[derive(Debug, Eq, PartialEq)]
pub struct Host {
    pub clock: LandClock,
    pub contest: Initiative,
    pub weather: Option<StageWeather>,
    continuing: Option<Side>,
    tank_task: Task,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Input {
    Pair(u8, u8),
    Forecast(Vec<u8>),
    Seat(Side, Intent),
    Tank {
        clock_revision: u64,
        order: Rc<Route<'static>>,
    },
    Breakdown([u8; 2]),
}

#[derive(Debug, Eq, PartialEq)]
pub enum Event {
    Roll(Input, initiative::Decision),
    Announcement(Side, Input, StageWeather),
    Player(Observation, Input),
    ScriptedAcknowledgment(Work, Option<Box<TankWindow>>),
    ScheduleEnd,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Trace(pub Vec<(LandClock, Event)>);

impl Trace {
    pub fn inputs(&self) -> Vec<Input> {
        self.0
            .iter()
            .flat_map(|(_, event)| match event {
                Event::Roll(i, _) | Event::Announcement(_, i, _) | Event::Player(_, i) => {
                    vec![i.clone()]
                }
                Event::ScriptedAcknowledgment(_, Some(window)) => {
                    let mut inputs = vec![window.input.clone()];
                    if let Some(stop) = &window.stop {
                        inputs.push(Input::Breakdown(stop.dice));
                    }
                    inputs
                }
                _ => vec![],
            })
            .collect()
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct TankWindow {
    pub local: Weather,
    pub before: StopView,
    pub input: Input,
    pub stop: Option<StopRecord>,
    pub after: StopView,
}

// §§29.2, 29.33, 29.44–45, 29.55–58. This practice referee supports
// Normal only. Passing is a policy limitation, not a ban on foul-weather moves.
fn tank_policy(
    local: Weather,
    view: &StopView,
    map: &patch::PublicPatch,
    goal: &str,
) -> Route<'static> {
    if local != Weather::Normal || view.movement.segment_closed {
        return Route::Abstain;
    }
    map.plan(&view.movement, goal)
}

impl Host {
    // §5.2 G1. The fixture binds one eligible non-reserve tank to the
    // Commonwealth. No Axis order or reaction window is offered here.
    fn tank_window(
        &self,
        game: &mut StopReferee,
        map: &patch::PublicPatch,
        goal: &str,
        recorded: &mut impl FnMut() -> Option<Input>,
    ) -> Option<Box<TankWindow>> {
        if self.clock.required() != Required::Host(Work::Movement)
            || self.clock.phasing() != Some(Side::Commonwealth)
        {
            return None;
        }
        let local = self
            .weather
            .unwrap()
            .at(Area::Ordinary(Section::B))
            .unwrap();
        let before = game.view(patch::OWNER).unwrap();
        let input = recorded().unwrap_or_else(|| Input::Tank {
            clock_revision: self.clock.revision(),
            order: Rc::new(tank_policy(local, &before, map, goal)),
        });
        let Input::Tank {
            clock_revision,
            order,
        } = &input
        else {
            panic!("expected tank decision")
        };
        assert_eq!(*clock_revision, self.clock.revision());
        assert!(
            local == Weather::Normal || **order == Route::Abstain,
            "unsupported local weather"
        );
        // The one-stop referee settles breakdown at cessation. The following
        // scheduled G2 slot is scripted and never rolls a second time.
        let stop = patch::submit(game, patch::OWNER, order).unwrap().map(|_| {
            let record = game.history()[0].clone();
            if let Some(draw) = recorded() {
                assert_eq!(draw, Input::Breakdown(record.dice));
            }
            record
        });
        Some(Box::new(TankWindow {
            local,
            before,
            input,
            stop,
            after: game.view(patch::OWNER).unwrap(),
        }))
    }
}

fn number(stage: Stage) -> u8 {
    match stage {
        Stage::First => 1,
        Stage::Second => 2,
        Stage::Third => 3,
    }
}

impl Host {
    pub fn fixture() -> Self {
        // Supplied turn 3 and October I 1940. No calendar conversion.
        let contest = Initiative::begin(
            Scenario::FullCampaign,
            3,
            MapFacts {
                rommel: Rommel::Absent,
                on_map: GermanCombat::None,
                tripoli_tunisia_boxes: GermanCombat::None,
            },
        )
        .unwrap();
        Self {
            clock: LandClock::default(),
            contest,
            weather: None,
            continuing: Some(Side::Axis),
            tank_task: Task::None,
        }
    }

    pub fn roll(&mut self, a: u8, b: u8) -> initiative::Decision {
        let result = self.contest.roll(a, b).unwrap();
        if let initiative::Decision::Holder(holder) = result {
            self.clock
                .resolve_initiative(self.clock.revision(), holder)
                .unwrap();
        }
        result
    }

    // One assumed eligible *other* mover in D (§8.23, September). This
    // offer never reopens the singleton B tank's completed segment.
    fn repeat_offered(&self) -> bool {
        self.clock.cycle() == Some(1) && self.clock.phasing() == self.continuing
    }

    pub fn observe(&self, seat: Side) -> Option<Observation> {
        let prompt = match self.clock.required() {
            Required::ChooseOrder(owner) if owner == seat => Prompt::Order {
                task: match seat {
                    Side::Commonwealth => self.tank_task,
                    Side::Axis if self.continuing == Some(seat) => Task::OtherMover,
                    Side::Axis => Task::None,
                },
            },
            Required::ChooseCycle(owner) if owner == seat => Prompt::Cycle {
                moving_first: self.clock.first() == Some(seat),
                repeat_offered: self.repeat_offered(),
                weather: match self.weather?.at(Area::Ordinary(Section::D))? {
                    Weather::Normal => Conditions::Normal,
                    Weather::Hot => Conditions::Hot,
                    Weather::Rainstorm => Conditions::Rainstorm,
                    Weather::Sandstorm => Conditions::Sandstorm,
                },
            },
            _ => return None,
        };
        Some(Observation {
            revision: self.clock.revision(),
            prompt,
        })
    }

    // Seat is bound by the host, never taken from the intent. Validate the
    // clock on a copy. declare is atomic and the last fallible operation.
    pub fn submit(&mut self, seat: Side, intent: Intent) -> Result<(), ClockError> {
        let mut next = self.clock;
        let decision = match intent.action {
            Action::First => Decision::First,
            Action::Second => Decision::Second,
            Action::Repeat => Decision::Repeat,
            Action::Finish => Decision::Finish,
        };
        next.decide(intent.expected_revision, seat, decision)?;
        if decision == Decision::Repeat && !self.repeat_offered() {
            return Err(ClockError::UnexpectedAction);
        }
        if let Required::ChooseOrder(_) = self.clock.required() {
            let choice = if decision == Decision::First {
                Choice::First
            } else {
                Choice::Second
            };
            let order = self
                .contest
                .declare(number(self.clock.stage().unwrap()), seat, choice)
                .map_err(|_| ClockError::UnexpectedAction)?;
            debug_assert_eq!(next.first(), Some(order.player_a));
        }
        if matches!(self.clock.required(), Required::ChooseCycle(_)) && self.repeat_offered() {
            self.continuing = None;
        }
        self.clock = next;
        Ok(())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Case {
    pub seed: u64,
    pub origin: &'static str,
    pub goal: &'static str,
    pub half_cp: u32,
    pub fuel: u32,
    pub continuing: Option<Side>,
}

// Scenario inputs only. The holder, decisions, weather, paths and outcomes
// are determined at runtime. One A10 on the reviewed Clear patch.
pub const CASES: [Case; 3] = [
    Case {
        seed: 1,
        origin: "B1119",
        goal: "B1325",
        half_cp: 30,
        fuel: 6,
        continuing: Some(Side::Commonwealth),
    },
    Case {
        seed: 3,
        origin: "B1325",
        goal: "B1220",
        half_cp: 12,
        fuel: 4,
        continuing: Some(Side::Axis),
    },
    Case {
        seed: 7,
        origin: "B1124",
        goal: "B1321",
        half_cp: 30,
        fuel: 2,
        continuing: None,
    },
];

// Small deterministic host sampler for practice, not competitive randomness.
struct Dice(u64);

impl Dice {
    fn die(&mut self) -> u8 {
        loop {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let n = (self.0 >> 32) as u32;
            if n < u32::MAX - u32::MAX % 6 {
                return (n % 6) as u8 + 1;
            }
        }
    }

    fn forecast(&mut self) -> Vec<u8> {
        let mut dice = vec![self.die(), self.die()];
        if weather::determine(Month::October, Week::I, &dice)
            == Err(weather::Error::MissingLocationDie)
        {
            dice.push(self.die());
        }
        dice
    }
}

struct Paper {
    pairs: std::array::IntoIter<(u8, u8), 2>,
    declarations: std::array::IntoIter<Action, 3>,
    forecasts: std::array::IntoIter<&'static [u8], 3>,
    breakdown: [u8; 2],
}

pub fn paper(replay: Option<&[Input]>) -> Trace {
    run_fixture(replay, [&[5, 4], &[5, 5, 3], &[6, 2, 5]], [5, 4])
}

pub fn run_fixture(
    replay: Option<&[Input]>,
    forecasts: [&'static [u8]; 3],
    breakdown: [u8; 2],
) -> Trace {
    let case = Case {
        seed: 0,
        origin: "B1219",
        goal: "B1225",
        half_cp: 30,
        fuel: 6,
        continuing: Some(Side::Axis),
    };
    execute(
        case,
        Some(Paper {
            pairs: [(5, 3), (4, 1)].into_iter(),
            declarations: [Action::First, Action::Second, Action::First].into_iter(),
            forecasts: forecasts.into_iter(),
            breakdown,
        }),
        replay,
    )
}

pub fn practice(case: Case, replay: Option<&[Input]>) -> Trace {
    execute(case, None, replay)
}

// Reconstruct from the scenario plus recorded decisions and dice. The
// referee preloads one pair. An unused pair never enters the tape.
fn execute(case: Case, mut paper: Option<Paper>, replay: Option<&[Input]>) -> Trace {
    let mut host = Host::fixture();
    host.continuing = case.continuing;
    let mut dice = Dice(case.seed);
    let pair = match replay {
        Some(tape) => tape
            .iter()
            .find_map(|i| match i {
                Input::Breakdown(pair) => Some(*pair),
                _ => None,
            })
            .unwrap_or([1, 1]),
        None => paper
            .as_ref()
            .map_or_else(|| [dice.die(), dice.die()], |p| p.breakdown),
    };
    let (scenario, map) = patch::setup(
        TankProfile::A10Cruiser,
        case.origin,
        case.half_cp,
        case.fuel,
        pair,
    );
    let mut game = StopReferee::new(scenario);
    let mut trace = Trace(Vec::new());
    let mut replay = replay.map(|inputs| inputs.iter().cloned());
    let mut recorded = || {
        replay
            .as_mut()
            .map(|inputs| inputs.next().expect("short replay"))
    };
    loop {
        let clock = host.clock;
        let event = match clock.required() {
            Required::DetermineInitiative => {
                let input = recorded().unwrap_or_else(|| {
                    let (a, b) = if let Some(script) = &mut paper {
                        script.pairs.next().unwrap()
                    } else {
                        (dice.die(), dice.die())
                    };
                    Input::Pair(a, b)
                });
                let Input::Pair(a, b) = input else {
                    panic!("expected pair")
                };
                Event::Roll(input, host.roll(a, b))
            }
            Required::ChooseOrder(owner) | Required::ChooseCycle(owner) => {
                if clock.required() == Required::ChooseOrder(Side::Commonwealth) {
                    let own = game.view(patch::OWNER).unwrap().movement;
                    let step = map.totals[0];
                    host.tank_task = Task::Tank {
                        at_goal: own.hex == case.goal,
                        closed: own.segment_closed,
                        half_cp: own.remaining_half_cp,
                        fuel: own.onboard_fuel,
                        step_half_cp: step.half_cp,
                        step_fuel: step.fuel,
                    };
                }
                let view = host.observe(owner).unwrap();
                let input = recorded().unwrap_or_else(|| {
                    let intent =
                        if let (Some(script), Prompt::Order { .. }) = (&mut paper, view.prompt) {
                            Intent {
                                expected_revision: view.revision,
                                action: script.declarations.next().unwrap(),
                            }
                        } else {
                            decide(view)
                        };
                    Input::Seat(owner, intent)
                });
                let Input::Seat(seat, intent) = input else {
                    panic!("expected seat")
                };
                host.submit(seat, intent).unwrap();
                Event::Player(view, input)
            }
            Required::Host(Work::Weather) => {
                let input = recorded().unwrap_or_else(|| {
                    Input::Forecast(match &mut paper {
                        Some(script) => script.forecasts.next().unwrap().to_vec(),
                        None => dice.forecast(),
                    })
                });
                let Input::Forecast(ref dice) = input else {
                    panic!("expected weather")
                };
                let result = weather::determine(Month::October, Week::I, dice).unwrap();
                host.clock
                    .complete(clock.revision(), Work::Weather)
                    .unwrap();
                host.weather = Some(result);
                Event::Announcement(clock.initiative().unwrap(), input, result)
            }
            Required::Host(work) => {
                let window = host.tank_window(&mut game, &map, case.goal, &mut recorded);
                host.clock.complete(clock.revision(), work).unwrap();
                if work == Work::StageEnd {
                    host.weather = None;
                }
                Event::ScriptedAcknowledgment(work, window)
            }
            Required::TurnEnd => Event::ScheduleEnd,
        };
        let done = event == Event::ScheduleEnd;
        trace.0.push((clock, event));
        if done {
            break;
        }
    }
    assert!(
        replay.is_none_or(|tape| tape.len() == 0),
        "unused replay input"
    );
    trace
}

#[cfg(not(test))]
fn report(trace: &Trace) {
    for (_, event) in &trace.0 {
        match event {
            Event::Roll(_, initiative::Decision::Holder(side)) => {
                println!("  {side:?} holds initiative")
            }
            Event::Player(_, Input::Seat(side, intent)) if intent.action != Action::Finish => {
                println!("  {side:?} chose {:?}", intent.action);
            }
            Event::ScriptedAcknowledgment(_, Some(window)) => {
                if let Some(stop) = &window.stop {
                    let end = &window.after;
                    println!(
                        "  A10 {:?}, {} half CP and {} fuel left, {} broken",
                        stop.movement.path,
                        end.movement.remaining_half_cp,
                        end.movement.onboard_fuel,
                        end.tank.broken
                    );
                } else {
                    println!(
                        "  A10 passed in {:?} at {}",
                        window.local, window.after.movement.hex
                    );
                }
            }
            _ => {}
        }
    }
    println!("  Schedule ended and replay matched.");
}

#[cfg(not(test))]
fn main() {
    println!("Private Land schedule exercise, turn 3, October I. One Commonwealth A10 can stop once on B in Normal weather. Other work and combat are scripted. Any repeat assumes another eligible mover in D.");
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["--paper"] {
        println!("Paper regression with fixed declarations and rolls.");
        let trace = paper(None);
        assert_eq!(trace, paper(Some(&trace.inputs())));
        report(&trace);
        return;
    }
    assert!(args.is_empty(), "usage: land_turn [--paper]");
    for case in CASES {
        println!(
            "Seed {}, A10 {} toward {} with {} half CP and {} fuel",
            case.seed, case.origin, case.goal, case.half_cp, case.fuel
        );
        let trace = practice(case, None);
        assert_eq!(trace, practice(case, Some(&trace.inputs())));
        report(&trace);
    }
}
