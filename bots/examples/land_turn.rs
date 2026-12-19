//! Trusted, single-turn practice harness for engine/fixtures/land-turn.md.
//! Only the decision function runs as a player. The audit is host-private.
use cna_bots::commander::{decide, Action, Conditions, Intent, Observation, Prompt};
use cna_engine::{
    clock::{ClockError, Decision, LandClock, Required, Stage, Work},
    initiative::{self, Choice, GermanCombat, Initiative, MapFacts, Rommel, Scenario},
    weather::{self, Area, Month, Section, StageWeather, Weather, Week},
    Side,
};

#[derive(Debug, Eq, PartialEq)]
pub struct Host {
    pub clock: LandClock,
    pub contest: Initiative,
    pub weather: Option<StageWeather>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Input {
    Pair(u8, u8),
    Forecast(&'static [u8]),
    Seat(Side, Intent),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Event {
    Roll(Input, initiative::Decision),
    Announcement(Side, Input, StageWeather),
    Player(Observation, Input),
    ScriptedAcknowledgment(Work),
    ScheduleEnd,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Trace(pub Vec<(LandClock, Event)>);

impl Trace {
    pub fn inputs(&self) -> Vec<Input> {
        self.0
            .iter()
            .filter_map(|(_, event)| match *event {
                Event::Roll(i, _) | Event::Announcement(_, i, _) | Event::Player(_, i) => Some(i),
                _ => None,
            })
            .collect()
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
    let mut host = Host::fixture();
    let mut trace = Trace(Vec::new());
    let mut pairs = [(5, 3), (4, 1)].into_iter();
    let mut forecasts = [&[5, 4][..], &[5, 5, 3], &[6, 2, 5]].into_iter();
    let mut replay = replay.map(|inputs| inputs.iter().copied());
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
                host.clock.complete(clock.revision(), work).unwrap();
                if work == Work::StageEnd {
                    host.weather = None;
                }
                Event::ScriptedAcknowledgment(work)
            }
            Required::TurnEnd => Event::ScheduleEnd,
        };
        trace.0.push((clock, event));
        if event == Event::ScheduleEnd {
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
    println!("Every ScriptedAcknowledgment only advances the schedule. Repeat eligibility is assumed. No units moved or fought. This is not a played turn.");
    let trace = run(None);
    assert_eq!(trace, run(Some(&trace.inputs())));
    for (clock, event) in trace.0 {
        println!(
            "{} {:?} {:?} cycle {:?} {event:?}",
            clock.revision(),
            clock.stage(),
            clock.phasing(),
            clock.cycle()
        );
    }
    println!("Schedule ended. Replay matched.");
}
