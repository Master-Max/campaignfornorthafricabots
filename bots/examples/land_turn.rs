//! Trusted, single-turn practice harness for engine/fixtures/land-turn.md.
//! Only policies run as players. The audit and replay tape are host-private.
#[path = "route_patch.rs"]
#[allow(dead_code)] // Reuse the patch adapter without its standalone demo.
mod patch;
use cna_bots::commander::{decide, Action, Conditions, Intent, Observation, Prompt};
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
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Input {
    Pair(u8, u8),
    Forecast(&'static [u8]),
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
fn tank_policy(local: Weather, view: &StopView, map: &patch::PublicPatch) -> Route<'static> {
    if local != Weather::Normal {
        return Route::Abstain;
    }
    map.plan(&view.movement, "B1225")
}

impl Host {
    // §5.2 G1. The fixture binds one eligible non-reserve tank to the
    // Commonwealth. No Axis order or reaction window is offered here.
    fn tank_window(
        &self,
        game: &mut StopReferee,
        map: &patch::PublicPatch,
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
            order: Rc::new(tank_policy(local, &before, map)),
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

    // Script assumes a continuing mover under September §8.23 just here.
    // This is a fixture offer, never an adjudication of movement eligibility.
    fn repeat_offered(&self) -> bool {
        self.clock.stage() == Some(Stage::First)
            && self.clock.cycle() == Some(1)
            && self.clock.phasing() == self.clock.first()
    }

    pub fn observe(&self, seat: Side) -> Option<Observation> {
        let prompt = match self.clock.required() {
            Required::ChooseOrder(owner) if owner == seat => Prompt::Order {
                stage: number(self.clock.stage()?),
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
        self.clock = next;
        Ok(())
    }
}

// Replay consumes the recorded rolls and authenticated decisions without
// invoking the policy. A malformed fixture is a test failure.
pub fn run(replay: Option<&[Input]>) -> Trace {
    run_fixture(replay, [&[5, 4], &[5, 5, 3], &[6, 2, 5]], [5, 4])
}

pub fn run_fixture(
    replay: Option<&[Input]>,
    forecasts: [&'static [u8]; 3],
    script: [u8; 2],
) -> Trace {
    let mut host = Host::fixture();
    // StopScenario preloads one pair. Only a committed stop consumes it.
    let pair = replay
        .and_then(|tape| {
            tape.iter().find_map(|i| match i {
                Input::Breakdown(pair) => Some(*pair),
                _ => None,
            })
        })
        .unwrap_or(script);
    let (scenario, map) = patch::setup(TankProfile::A10Cruiser, "B1219", 30, 6, pair);
    let mut game = StopReferee::new(scenario);
    let mut trace = Trace(Vec::new());
    let mut pairs = [(5, 3), (4, 1)].into_iter();
    let mut forecasts = forecasts.into_iter();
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
                    let (a, b) = pairs.next().unwrap();
                    Input::Pair(a, b)
                });
                let Input::Pair(a, b) = input else {
                    panic!("expected pair")
                };
                Event::Roll(input, host.roll(a, b))
            }
            Required::ChooseOrder(owner) | Required::ChooseCycle(owner) => {
                let view = host.observe(owner).unwrap();
                let input = recorded().unwrap_or_else(|| Input::Seat(owner, decide(view)));
                let Input::Seat(seat, intent) = input else {
                    panic!("expected seat")
                };
                host.submit(seat, intent).unwrap();
                Event::Player(view, input)
            }
            Required::Host(Work::Weather) => {
                let input =
                    recorded().unwrap_or_else(|| Input::Forecast(forecasts.next().unwrap()));
                let Input::Forecast(dice) = input else {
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
                let window = host.tank_window(&mut game, &map, &mut recorded);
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
fn main() {
    println!("Private host audit for turn 3, October I. Engine resolves initiative, order, weather and schedule transitions. Bots choose order and cycles.");
    println!("One Commonwealth A10 may stop on B in Normal weather only. Breakdown settles at that stop. Acknowledgments, other units and combat are scripted. Repeat eligibility is assumed. This is not a played turn.");
    let trace = run(None);
    assert_eq!(trace, run(Some(&trace.inputs())));
    for (clock, event) in trace.0 {
        print!(
            "{} {:?} {:?} cycle {:?} ",
            clock.revision(),
            clock.stage(),
            clock.phasing(),
            clock.cycle()
        );
        if let Event::ScriptedAcknowledgment(work, Some(window)) = event {
            println!(
                "B {:?} {:?} -> {:?}, then ScriptedAcknowledgment({work:?})",
                window.local, window.input, window.after
            );
        } else {
            println!("{event:?}");
        }
    }
    println!("Schedule ended. Replay matched.");
}
