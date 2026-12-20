//! Private §64 practice after assumed §60 setup, through §48 I–IX of GT1
//! (and GT2 through C.4 if work remains). One synthetic, friendly virgin
//! site, Commonwealth crew and dedicated stock after upkeep. Legal stacking,
//! ordinary sheet B terrain and no other construction. Assume the crew
//! leaves a completed mine before §24.38 clearance could apply.
//! See engine/fixtures/{full-clock,land-costs}.md and §3.62 addendum.
//!
//! The host scripts all other certifications, including Malta, convoy and
//! land-support Air, §59.36, strategic recovery, weekly losses, legal repeat
//! opportunities and no victory. Host dice drive initiative and local
//! weather. Dedicated construction stock is net of §29.34 evaporation.
//! No air missions, movement, combat or historical deployment are simulated.
//! Crew reports include forced CP or pin. Keep the tape private.
#[path = "support/campaign_conditions.rs"]
pub mod conditions;
use cna_engine::{
    full_clock::{
        self as full, ClockError, Decision, FullClock, Input as Tick, Required, Segment, Stage,
        Work as Slot,
    },
    initiative::{GermanCombat, MapFacts, Rommel},
    weather::{self, Area, Reading, SeasonBasis, Section, StageWeather},
    works::{
        self, Marker, Project, Role, Site, StageReport, Stock, Terrain, Weather, Work, Worker,
    },
    Side::{self, Axis, Commonwealth},
};
use conditions::Conditions;

// Fixture rulings only. §48 D and the §§5.2/33 role exchange. The
// production table month is independent of the two-month horizon.
pub const RULINGS: full::Rulings = full::Rulings {
    landing: full::Landing::ScheduledStage,
    axis_planning: full::Planning::Arrival,
    production: full::Planning::Arrival,
    horizon: full::Horizon::TwoMonths,
    table: full::TableDate::PlanningMonth,
    opening_production: full::OpeningMonth::Due,
    opening_pilots: full::OpeningMonth::Due,
    axis_rail: full::AxisRail::AxisTruckConvoy,
    reaction: full::Reaction::NonPhasing,
    after_patrol: full::AfterPatrol::ExchangeRoles,
};

fn segment(window: full::View) -> Option<u32> {
    Some(
        3 * u32::from(window.date.turn() - 1)
            + match window.stage? {
                Stage::First => 1,
                Stage::Second => 2,
                Stage::Third => 3,
            },
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Setup {
    pub terrain: Terrain,
    pub stock: Stock,
    pub infantry_toe: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Owner {
    pub site: Setup,
    pub project: Option<Project>,
    pub engineer_busy: bool,
    pub infantry_busy: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct View {
    pub window: full::View,
    pub local: Option<Weather>,
    pub may_repeat: bool,
    pub marker: Option<Marker>,
    pub own: Option<Owner>,
}

pub mod policy {
    use super::{segment, Decision, Marker, Required, Slot, View};
    use cna_engine::works::{
        Project::{self, *},
        Terrain, Weather,
    };

    #[derive(Clone, Copy, Debug)]
    pub struct Tempo {
        pub wait_for_builders: bool,
        pub press: bool,
    }

    // Respond only to the public counter face and the current opportunity.
    // Waiting to go last can give two consecutive portions (§7.12).
    pub fn decide(view: View, tempo: Tempo) -> Option<Decision> {
        let building = view.marker == Some(Marker::UnderConstruction);
        Some(match view.window.required {
            Required::ChooseOrder(_) if building && tempo.wait_for_builders => Decision::Second,
            Required::ChooseOrder(_) => Decision::First,
            Required::ChooseCycle(_) if building && view.may_repeat && tempo.press => {
                Decision::Repeat
            }
            Required::ChooseCycle(_) => Decision::Finish,
            _ => return None,
        })
    }

    #[derive(Clone, Copy, Debug)]
    pub enum Goal {
        Defend,
        Screen,
        Feint,
    }

    // Deadline is the segment at whose opening the work should be effective.
    // Chart §24.17 p104 and §§24.21, 24.32–35, 24.42–44. Only use mine
    // terrain common to both readings. No hot multi-stage water assumption.
    pub fn choose(view: View, goal: Goal, deadline: u32) -> Option<Project> {
        if view.window.required != Required::Joint(Slot::ConstructionStartOrContinue) {
            return None;
        }
        let time = deadline.saturating_sub(segment(view.window)?);
        let local = view.local?;
        let view = view.own?;
        let site = view.site;
        let stock = site.stock;
        if view.project.is_some() || view.engineer_busy || time == 0 {
            return None;
        }
        let mines = matches!(site.terrain, Terrain::Clear | Terrain::SandGravel)
            && (local == Weather::Normal || (local == Weather::Hot && stock.water >= 10));
        let fort = (mines || site.terrain == Terrain::Rough)
            && local == Weather::Normal
            && !view.infantry_busy
            && site.infantry_toe >= 3
            && stock.stores >= 30
            && time >= 3;
        let real = mines && stock.stores >= 15 && stock.ammo >= 15;
        match goal {
            Goal::Defend if fort => Some(Fortification),
            Goal::Defend | Goal::Screen if real => Some(RealMinefield),
            Goal::Screen if fort => Some(Fortification),
            _ if mines && stock.stores >= 3 => Some(DummyMinefield),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Goals {
    pub project: policy::Goal,
    pub deadline: u32,
    pub axis: policy::Tempo,
    pub commonwealth: policy::Tempo,
}

impl Goals {
    pub fn new(project: policy::Goal, deadline: u32) -> Self {
        Self {
            project,
            deadline,
            axis: policy::Tempo {
                wait_for_builders: true,
                press: true,
            },
            commonwealth: policy::Tempo {
                wait_for_builders: false,
                press: false,
            },
        }
    }
}

// Private journal. Side is bound by the trusted dispatcher, never chosen by
// a policy. Elapsed is the host's report attached to the closing C.4.a seal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Input {
    Contest(MapFacts, Vec<[u8; 2]>),
    Forecast(Side, Vec<u8>),
    Clock(Tick),
    Order(Side, Option<Project>),
    Elapsed(Side, StageReport),
}

// Host-only exercise data. No German combat units or Rommel. No GT1 roll.
// GT2 uses §7.2 ratings 1 and 3. Both reroll after a 6–6 tie.
pub const FACTS: MapFacts = MapFacts {
    rommel: Rommel::Absent,
    on_map: GermanCombat::None,
    tripoli_tunisia_boxes: GermanCombat::None,
};

#[derive(Clone, Copy)]
pub struct Script<'a> {
    pub gt2_pairs: &'a [[u8; 2]],
    pub weather: &'a [&'a [u8]],
}

pub const DEFAULT_SCRIPT: Script = Script {
    gt2_pairs: &[[5, 3], [2, 4]],
    weather: &[&[1, 1], &[2, 1], &[1, 2], &[3, 5], &[2, 3], &[1, 1]],
};

fn on_site(forecast: StageWeather<SeasonBasis>) -> Weather {
    match forecast.at(Area::Ordinary(Section::B)).unwrap() {
        weather::Weather::Normal => Weather::Normal,
        weather::Weather::Hot => Weather::Hot,
        weather::Weather::Rainstorm => Weather::Rainstorm,
        weather::Weather::Sandstorm => Weather::Sandstorm,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub before: full::View,
    pub input: Input,
    pub forecast: Option<StageWeather<SeasonBasis>>,
    pub owner: View,
    pub opponent: View,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Clock(ClockError),
    Conditions(conditions::Error),
    Works(works::Error),
    InvalidContribution,
}

impl From<conditions::Error> for Error {
    fn from(error: conditions::Error) -> Self {
        match error {
            conditions::Error::Clock(e) => Self::Clock(e),
            other => Self::Conditions(other),
        }
    }
}

pub struct Host {
    conditions: Conditions,
    forecast: Option<StageWeather<SeasonBasis>>,
    clock: FullClock,
    site: Setup,
    work: Option<Work<'static>>,
    pending: Option<(Work<'static>, Stock)>,
    first_seal: Option<Side>,
    done: bool,
}

const ENGINEER: &str = "ECoy";
const INFANTRY: &str = "InfBn";

impl Host {
    pub fn new(site: Setup, reading: Reading, rulings: full::Rulings) -> Self {
        Self {
            conditions: Conditions::new(reading),
            forecast: None,
            clock: FullClock::new(rulings),
            site,
            work: None,
            pending: None,
            first_seal: None,
            done: false,
        }
    }

    // §3.62 addendum and §26.11. No orders, errors, crew locks, balances
    // or mine reverse in the observation delivered to Axis.
    pub fn view(&self, side: Side) -> View {
        let work = self.work.as_ref();
        let busy = |id| work.is_some_and(|w| w.blocks_voluntary_movement(id));
        let window = self.clock.view();
        View {
            window,
            local: self.forecast.map(on_site),
            // Assume an unrelated formation can repeat once per portion.
            may_repeat: window.required == Required::ChooseCycle(side) && window.cycle == Some(1),
            marker: work.map(Work::marker),
            own: (side == Commonwealth).then(|| Owner {
                site: self.site,
                project: work.map(Work::project),
                engineer_busy: busy(ENGINEER),
                infantry_busy: busy(INFANTRY),
            }),
        }
    }

    fn prepare(
        &self,
        stage: u32,
        project: Project,
    ) -> Result<(Work<'static>, Stock), works::Error> {
        let site = Site {
            hex: "practice",
            terrain: self.site.terrain,
            weather: self
                .forecast
                .map(on_site)
                .ok_or(works::Error::WrongSegment)?,
            major_city: false,
            enemy_controlled_or_zoc: false,
            stacking_ok: true,
            other_construction: false,
            minefield_present: false,
            fort_level: 0,
        };
        let worker = |id, role| Worker {
            id,
            role,
            hex: site.hex,
            pinned: false,
            spent_cp: false,
            committed_elsewhere: false,
        };
        let infantry = (project == Project::Fortification).then(|| {
            worker(
                INFANTRY,
                Role::InfantryBattalion {
                    toe: self.site.infantry_toe,
                },
            )
        });
        let mut stock = self.site.stock;
        let work = Work::start(
            stage,
            site,
            project,
            worker(ENGINEER, Role::EngineerCompany),
            infantry,
            &mut stock,
        )?;
        Ok((work, stock))
    }

    fn working(&self) -> bool {
        self.work
            .as_ref()
            .is_some_and(|w| w.marker() == Marker::UnderConstruction)
    }

    pub fn done(&self) -> bool {
        self.done
    }

    // Validate on a copy. Both the clock and the site remain unchanged if
    // a seal, private order or report fails. The first seal never publishes
    // the tentative debit, marker or movement locks, even to the owner.
    pub fn apply(&mut self, revision: u64, input: Input) -> Result<Record, Error> {
        use Slot::{ConstructionCompletion, ConstructionStartOrContinue};
        let before = self.clock.view();
        let mut next = self.clock;
        if revision != before.revision {
            return Err(Error::Clock(ClockError::StaleRevision));
        }
        if self.done() {
            return Err(Error::InvalidContribution);
        }
        match &input {
            Input::Contest(facts, pairs) => self
                .conditions
                .determine(&mut next, revision, *facts, pairs)?,
            Input::Forecast(actor, dice) => {
                let forecast = self
                    .conditions
                    .forecast(&mut next, revision, *actor, dice)?;
                // §§24.21–23, 29.32, 29.42, 29.54. No new storm work.
                // Fail closed before certifying B if non-normal weather
                // meets an existing job. Its continuation and completion
                // in such weather are outside this bounded exercise.
                if self.working() && on_site(forecast) != Weather::Normal {
                    return Err(Error::Works(works::Error::UnsupportedConditions));
                }
                self.forecast = Some(forecast);
            }
            Input::Clock(Tick::Decide(side, choice @ (Decision::First | Decision::Second))) => self
                .conditions
                .declare(&mut next, revision, *side, *choice)?,
            Input::Clock(
                Tick::Initiative(_) | Tick::Complete(Slot::Weather) | Tick::AutomaticVictory(_),
            ) => return Err(Error::InvalidContribution),
            Input::Clock(tick) => self.advance(&mut next, *tick, &input)?,
            Input::Order(side, _) => self.advance(
                &mut next,
                Tick::Seal(*side, ConstructionStartOrContinue),
                &input,
            )?,
            Input::Elapsed(side, _) => {
                self.advance(&mut next, Tick::Seal(*side, ConstructionCompletion), &input)?
            }
        }
        if before.stage != next.view().stage {
            self.forecast = None;
        }
        self.clock = next;
        Ok(Record {
            before,
            input,
            forecast: self.forecast,
            owner: self.view(Commonwealth),
            opponent: self.view(Axis),
        })
    }

    fn advance(&mut self, next: &mut FullClock, tick: Tick, input: &Input) -> Result<(), Error> {
        use Slot::{ConstructionCompletion, ConstructionStartOrContinue};
        let before = self.clock.view();
        match tick {
            Tick::Decide(side, decision) => next.decide(side, before.revision, decision),
            _ => next.apply(before.revision, tick),
        }
        .map_err(Error::Clock)?;
        let closed = before.revision != next.view().revision;
        match tick {
            Tick::Decide(side, Decision::Repeat) if !self.view(side).may_repeat => {
                return Err(Error::InvalidContribution)
            }
            Tick::Seal(Commonwealth, ConstructionStartOrContinue) if self.work.is_none() => {
                let Input::Order(_, order) = *input else {
                    return Err(Error::InvalidContribution);
                };
                self.pending = order
                    .map(|p| self.prepare(segment(before).unwrap(), p))
                    .transpose()
                    .map_err(Error::Works)?;
            }
            Tick::Seal(_, ConstructionCompletion) if closed && self.working() => {
                let Input::Elapsed(_, report) = *input else {
                    return Err(Error::InvalidContribution);
                };
                self.work
                    .as_mut()
                    .unwrap()
                    .next_segment(segment(before).unwrap(), report)
                    .map_err(Error::Works)?;
            }
            _ if !matches!(input, Input::Clock(_)) => return Err(Error::InvalidContribution),
            _ => {}
        }
        if closed {
            if let Some((work, stock)) = self.pending.take() {
                self.work = Some(work);
                self.site.stock = stock;
            }
            // Complete GT1 even if the project ended earlier. A carryover
            // stops after the first C.4.b with no remaining obligation.
            self.done = !self.working()
                && (tick == Tick::Complete(Slot::TurnEnd)
                    || (before.date.turn() > 1
                        && before.required == Required::Joint(ConstructionStartOrContinue)));
            self.first_seal = None;
        } else if let Tick::Seal(side, _) = tick {
            self.first_seal = Some(side);
        }
        Ok(())
    }

    // Script unrelated work. Only the actor's projection and own preference
    // cross the policy boundary. Reports certify the preceding whole stage.
    pub fn step(
        &mut self,
        goals: Goals,
        script: Script<'_>,
        reports: &mut impl Iterator<Item = StageReport>,
    ) -> Result<Record, Error> {
        let window = self.clock.view();
        let input = match window.required {
            Required::DetermineInitiative => Input::Contest(
                FACTS,
                match window.date.turn() {
                    1 => vec![],
                    2 => script.gt2_pairs.to_vec(),
                    _ => return Err(Error::InvalidContribution),
                },
            ),
            Required::Host(Slot::Weather) => {
                let index = segment(window).unwrap() as usize - 1;
                Input::Forecast(
                    window.actor().unwrap(),
                    script
                        .weather
                        .get(index)
                        .copied()
                        .unwrap_or_default()
                        .to_vec(),
                )
            }
            Required::ChooseOrder(side) | Required::ChooseCycle(side) => {
                let tempo = if side == Axis {
                    goals.axis
                } else {
                    goals.commonwealth
                };
                let decision = policy::decide(self.view(side), tempo).unwrap();
                Input::Clock(Tick::Decide(side, decision))
            }
            Required::ArrangeOrganization => Input::Clock(Tick::Arrange(Segment::PRINTED)),
            Required::Host(slot) => Input::Clock(Tick::Complete(slot)),
            Required::Joint(slot) => {
                let side = self.first_seal.map_or(Commonwealth, Side::other);
                match slot {
                    Slot::ConstructionStartOrContinue
                        if side == Commonwealth && self.work.is_none() =>
                    {
                        Input::Order(
                            side,
                            policy::choose(self.view(side), goals.project, goals.deadline),
                        )
                    }
                    Slot::ConstructionCompletion if self.first_seal.is_some() && self.working() => {
                        Input::Elapsed(side, reports.next().ok_or(Error::InvalidContribution)?)
                    }
                    _ => Input::Clock(Tick::Seal(side, slot)),
                }
            }
            _ => unreachable!("practice stops before victory"),
        };
        self.apply(window.revision, input)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tape {
    pub reading: Reading,
    pub rulings: full::Rulings,
    pub setup: Setup,
    pub records: Vec<Record>,
}

impl Tape {
    // Replay directly from the private input stream, without any policy,
    // preferences or script generator. Verify each seat after every seal.
    pub fn replay(&self) -> bool {
        let mut host = Host::new(self.setup, self.reading, self.rulings);
        for record in &self.records {
            if host
                .apply(record.before.revision, record.input.clone())
                .as_ref()
                != Ok(record)
            {
                return false;
            }
        }
        host.done()
    }
}

pub fn play(setup: Setup, goals: Goals, reports: &[StageReport]) -> Tape {
    play_with(
        setup,
        goals,
        reports,
        Reading::Clarification063,
        DEFAULT_SCRIPT,
    )
    .unwrap()
}

pub fn play_with(
    setup: Setup,
    goals: Goals,
    reports: &[StageReport],
    reading: Reading,
    script: Script<'_>,
) -> Result<Tape, Error> {
    let mut host = Host::new(setup, reading, RULINGS);
    let mut records = Vec::new();
    let mut reports = reports.iter().copied();
    while !host.done() {
        records.push(host.step(goals, script, &mut reports)?);
    }
    if reports.next().is_some() {
        return Err(Error::InvalidContribution);
    }
    Ok(Tape {
        reading,
        rulings: RULINGS,
        setup,
        records,
    })
}

#[cfg(not(test))]
fn main() {
    use policy::Goal::*;
    use StageReport::*;
    let setup = Setup {
        terrain: Terrain::Clear,
        infantry_toe: 3,
        stock: Stock {
            stores: 30,
            ammo: 15,
            water: 0,
        },
    };
    for tape in [
        play(
            setup,
            Goals::new(Defend, 5),
            &[
                Uninterrupted,
                StormOrPinInPlace,
                Uninterrupted,
                Uninterrupted,
            ],
        ),
        play(setup, Goals::new(Screen, 2), &[Uninterrupted]),
        play(
            Setup {
                stock: Stock {
                    ammo: 14,
                    ..setup.stock
                },
                ..setup
            },
            Goals::new(Screen, 2),
            &[Uninterrupted],
        ),
        play(setup, Goals::new(Feint, 2), &[SpentCpOrLeft]),
        // Under the inferred Summer reading, 35 is hot and the crew has
        // no extra water. The same screening objective waits for Normal.
        play_with(
            setup,
            Goals::new(Screen, 3),
            &[Uninterrupted],
            Reading::Correction064,
            Script {
                weather: &[&[3, 5], &[1, 1], &[1, 1]],
                ..DEFAULT_SCRIPT
            },
        )
        .unwrap(),
    ] {
        assert!(tape.replay());
        println!(
            "Private referee | §48 GT1 including scripted Air | {:?} | {} inputs replayed",
            tape.reading,
            tape.records.len()
        );
        for record in tape.records {
            let window = record.before;
            match record.input {
                Input::Contest(_, _) => println!(
                    "GT{} initiative {:?}",
                    window.date.turn(),
                    record.owner.window.initiative.unwrap()
                ),
                Input::Forecast(actor, _) => {
                    println!("{actor:?} weather on B {:?}", record.owner.local.unwrap())
                }
                Input::Clock(Tick::Decide(side, decision)) => println!(
                    "GT{} {:?} {side:?} {decision:?}",
                    window.date.turn(),
                    window.stage.unwrap()
                ),
                _ if matches!(
                    window.required,
                    Required::Joint(
                        Slot::ConstructionCompletion | Slot::ConstructionStartOrContinue
                    )
                ) && window.revision != record.owner.window.revision =>
                {
                    let slot = window.required;
                    let own = record.owner.own.unwrap();
                    println!("segment {} {slot:?} {:?} {:?} | engineer busy {} infantry busy {} | visible {:?}",
                        segment(window).unwrap(), own.project, own.site.stock, own.engineer_busy, own.infantry_busy, record.opponent.marker);
                }
                _ => {}
            }
        }
    }
}
