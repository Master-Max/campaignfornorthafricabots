//! Private one-site rehearsal of engine/fixtures/land-costs.md, §§24.1–4.
//! Fixed friendly, uncontested virgin site and idle Commonwealth crew. Stock
//! excludes upkeep. Terrain and weather are fixture facts, not atlas lookups.
//! §48 V.C.4 and VI–VII, detailed Logistics without Air. Axis goes
//! first each stage. Fixture choices only: abstract convoy attack at III.B.3,
//! availability at D, G–M for both sides, one cycle each. No other activity.
//! Detailed stock is never charged under the Land-only §32.11 abstraction.
//! The referee supplies elapsed crew reports, not movement or weather rolls.
use cna_engine::{
    logistics_clock::{
        AfterPatrol, Convoy, Decision, Input as Tick, LogisticsClock, Required, Segment, Stage,
        Work as Slot,
    },
    works::{
        Error, Marker, Project, Role, Site, StageReport, Stock, Terrain, Weather, Work, Worker,
    },
    Side::{self, Axis, Commonwealth},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Setup {
    pub terrain: Terrain,
    pub weather: Weather,
    pub stock: Stock,
    pub infantry_toe: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Owner {
    pub segment: u32,
    pub site: Setup,
    pub project: Option<Project>,
    pub engineer_busy: bool,
    pub infantry_busy: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct View {
    pub marker: Option<Marker>,
    pub own: Option<Owner>,
}

pub mod policy {
    use super::Owner;
    use cna_engine::works::{
        Project::{self, *},
        Terrain, Weather,
    };

    #[derive(Clone, Copy, Debug)]
    pub enum Goal {
        Defend,
        Screen,
        Feint,
    }

    // Deadline is the segment at whose opening the work should be effective.
    // Chart §24.17 p104 and §§24.21, 24.32–35, 24.42–44. Only use mine
    // terrain common to both readings. No hot multi-stage water assumption.
    pub fn choose(view: Owner, goal: Goal, deadline: u32) -> Option<Project> {
        let site = view.site;
        let stock = site.stock;
        let time = deadline.saturating_sub(view.segment);
        if view.project.is_some() || view.engineer_busy || time == 0 {
            return None;
        }
        let mines = matches!(site.terrain, Terrain::Clear | Terrain::SandGravel)
            && (site.weather == Weather::Normal
                || (site.weather == Weather::Hot && stock.water >= 10));
        let fort = (mines || site.terrain == Terrain::Rough)
            && site.weather == Weather::Normal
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Order(Side, Option<Project>),
    Elapsed(StageReport),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Record {
    pub clock: LogisticsClock,
    pub segment: u32,
    pub input: Input,
    pub owner: View,
    pub opponent: View,
}

pub struct Host {
    clock: LogisticsClock,
    turn: u32,
    ticks: Vec<Tick>,
    site: Setup,
    work: Option<Work<'static>>,
}

const ENGINEER: &str = "ECoy";
const INFANTRY: &str = "InfBn";

fn opening() -> LogisticsClock {
    LogisticsClock::new(Convoy::AttackThenStageArrivals, AfterPatrol::ExchangeRoles)
}

impl Host {
    pub fn new(site: Setup) -> Self {
        let mut host = Self {
            clock: opening(),
            ticks: Vec::new(),
            turn: 0,
            site,
            work: None,
        };
        host.seek_construction();
        host
    }

    fn tick(&mut self, input: Tick) {
        self.clock.apply(self.clock.revision(), input).unwrap();
        self.ticks.push(input);
    }

    fn seek_construction(&mut self) {
        loop {
            match self.clock.required() {
                Required::Host(Slot::ConstructionCompletion) if self.work.is_some() => break,
                Required::Host(Slot::ConstructionStartOrContinue) => break,
                Required::DetermineInitiative => self.tick(Tick::Initiative(Axis)),
                Required::ChooseOrder(side) => self.tick(Tick::Decide(side, Decision::First)),
                Required::ChooseCycle(side) => self.tick(Tick::Decide(side, Decision::Finish)),
                Required::ArrangeOrganization => self.tick(Tick::Arrange(Segment::PRINTED)),
                // Explicitly record all other work, including C.4.a on a virgin site.
                Required::Host(slot) => self.tick(Tick::Complete(slot)),
                Required::TurnEnd => {
                    self.turn += 1;
                    self.clock = opening();
                }
            }
        }
    }

    fn segment(&self) -> u32 {
        self.turn * 3
            + match self.clock.stage().unwrap() {
                Stage::First => 1,
                Stage::Second => 2,
                Stage::Third => 3,
            }
    }

    // §3.62 addendum and §26.11. No orders, errors, crew locks, balances
    // or mine reverse in the observation delivered to Axis.
    pub fn view(&self, side: Side) -> View {
        let work = self.work.as_ref();
        let busy = |id| work.is_some_and(|w| w.blocks_voluntary_movement(id));
        View {
            marker: work.map(Work::marker),
            own: (side == Commonwealth).then(|| Owner {
                segment: self.segment(),
                site: self.site,
                project: work.map(Work::project),
                engineer_busy: busy(ENGINEER),
                infantry_busy: busy(INFANTRY),
            }),
        }
    }

    fn start(&mut self, project: Project) -> Result<(), Error> {
        let site = Site {
            hex: "practice",
            terrain: self.site.terrain,
            weather: self.site.weather,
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
        self.work = Some(Work::start(
            self.segment(),
            site,
            project,
            worker(ENGINEER, Role::EngineerCompany),
            infantry,
            &mut self.site.stock,
        )?);
        Ok(())
    }

    // Trusted dispatcher. Bind the authenticated side outside the bot and
    // keep elapsed reports host-only. Segment numbers span clock resets.
    pub fn apply(&mut self, segment: u32, input: Input) -> Result<Record, Error> {
        let clock = self.clock;
        let slot = match input {
            Input::Order(..) => Slot::ConstructionStartOrContinue,
            Input::Elapsed(_) => Slot::ConstructionCompletion,
        };
        if clock.required() != Required::Host(slot) || self.segment() != segment {
            return Err(Error::WrongSegment);
        }
        match input {
            Input::Order(Commonwealth, order) if self.work.is_none() => {
                if let Some(project) = order {
                    self.start(project)?;
                }
            }
            Input::Elapsed(report) => {
                self.work
                    .as_mut()
                    .ok_or(Error::WrongSegment)?
                    .next_segment(segment, report)?;
            }
            _ => return Err(Error::WrongSegment),
        }
        let record = Record {
            clock,
            segment,
            input,
            owner: self.view(Commonwealth),
            opponent: self.view(Axis),
        };
        self.tick(Tick::Complete(slot));
        if slot == Slot::ConstructionCompletion {
            // Same crew continues if still working. Never start a second project.
            self.tick(Tick::Complete(Slot::ConstructionStartOrContinue));
        }
        if !self.finished() {
            self.seek_construction();
        }
        Ok(record)
    }

    fn finished(&self) -> bool {
        self.work
            .as_ref()
            .is_some_and(|w| w.marker() != Marker::UnderConstruction)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tape {
    pub setup: Setup,
    pub records: Vec<Record>,
    pub ticks: Vec<Tick>,
}

impl Tape {
    // Rebuild from opening facts and recorded orders/reports only. Neither
    // goals nor policy are needed. Require a complete, single-project run.
    pub fn replay(&self) -> bool {
        let mut host = Host::new(self.setup);
        for record in &self.records {
            if host.apply(record.segment, record.input) != Ok(*record) {
                return false;
            }
        }
        host.finished() && host.ticks == self.ticks
    }
}

pub fn play(setup: Setup, goals: &[(policy::Goal, u32)], reports: &[StageReport]) -> Tape {
    let mut host = Host::new(setup);
    let mut records = Vec::new();
    for &(goal, deadline) in goals {
        let view = host.view(Commonwealth).own.unwrap();
        let order = policy::choose(view, goal, deadline);
        records.push(
            host.apply(view.segment, Input::Order(Commonwealth, order))
                .unwrap(),
        );
        if order.is_some() {
            break;
        }
    }
    for &report in reports {
        if host.work.is_none() || host.finished() {
            break;
        }
        records.push(host.apply(host.segment(), Input::Elapsed(report)).unwrap());
    }
    Tape {
        setup,
        records,
        ticks: host.ticks,
    }
}

#[cfg(not(test))]
fn main() {
    use policy::Goal::*;
    use StageReport::*;
    let setup = Setup {
        terrain: Terrain::Clear,
        weather: Weather::Normal,
        infantry_toe: 3,
        stock: Stock {
            stores: 30,
            ammo: 15,
            water: 0,
        },
    };
    let fort = play(
        setup,
        &[(Defend, 5)],
        &[
            Uninterrupted,
            StormOrPinInPlace,
            Uninterrupted,
            Uninterrupted,
        ],
    );
    let real = play(setup, &[(Defend, 1), (Screen, 3)], &[Uninterrupted]);
    let dummy = play(setup, &[(Defend, 1), (Feint, 3)], &[Uninterrupted]);
    for tape in [fort, real, dummy] {
        assert!(tape.replay());
        for r in tape.records {
            let own = r.owner.own.unwrap();
            println!("Private referee | segment {} {:?} {:?} | engineer busy {} infantry busy {} | visible {:?}",
                r.segment, r.input, own.site.stock, own.engineer_busy, own.infantry_busy, r.opponent.marker);
        }
    }
}
