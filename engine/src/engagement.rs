//! First Operations Stage of fixtures/land-engagement.md (§5.2, Land only).
//! Axis has initiative and goes first. Hexes "0" through "4" are B1219
//! through B1223. Both real Supply Units stay put, one at each end of the
//! three movement edges. No other counters, orders, weather effects or air.
//! §32 replaces detailed logistics, including §50.12 on ZOC.
//! Spending the last abstract Ammo does not switch off control (September
//! 070 warns that the abstract rules are untested).
//!
//! The host authenticates a side and binds revisions to this game. Give a
//! policy only its Seat. Events and settlements are private host records.
//! The only variable decisions are commitment order and whether to repeat
//! once. Both commit Forward and fire all surviving TOE at Gun #1. Decline
//! any Reaction (§8.53c timing immaterial), retreat and other combat.
//! No Back, split fire, other targets, assault, reserve or extra movement.

use crate::{
    allowance::{Action as Spend, Allowance, StageActivity},
    clock::{Decision, LandClock, Required, Stage, Work},
    contact::{self, Control, Exposed, Site},
    land_barrage::{Barrage, Battalion, Clearance, Force, Purpose, Settlement, Source},
    land_cycle::SupplyUnit,
    response::{departure, Marker},
    route::Board,
    secrets::{Announcement, Class, Order, Target},
    Side::{self, Axis, Commonwealth},
};

const ACTORS: [&str; 2] = ["axis", "commonwealth"];
const START: [&str; 2] = ["B1219", "B1221"];
const END: [&str; 2] = ["B1220", "B1222"];
const STORES: [&str; 2] = [START[0], END[1]];

fn index(side: Side) -> usize {
    usize::from(side == Commonwealth)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Move(&'static str),
    /// Also declare fire from this hex. Axis designates Holding Off.
    Forward,
    Plot(Target),
    Repeat,
    Finish,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Prompt {
    Move { destination: &'static str },
    Forward,
    Plot,
    Cycle { may_repeat: bool },
    Wait,
    Done,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View {
    pub revision: u64,
    pub side: Side,
    pub phasing: Option<Side>,
    pub cycle: Option<u64>,
    pub prompt: Prompt,
    pub own: Force,
    pub enemy_hex: &'static str,
    /// §10.16 answer for the opposing stack on entry or segment start.
    pub enemy_control: Option<bool>,
    pub forward: bool,
    /// Full §12.23 disclosure. Only the Gun is a supported plot here.
    pub targets: Vec<Target>,
    pub own_plot: Option<Target>,
    pub announcements: Option<[Announcement; 2]>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Event {
    Choice {
        side: Side,
        revision: u64,
        action: Action,
    },
    /// Axis shot first, then Commonwealth. Each pair is large die first.
    Draw { revision: u64, dice: [[u8; 2]; 2] },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reject {
    Stale,
    OutsideWindow,
    Unsupported,
    InvalidDraw,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Window {
    forward: [bool; 2],
    targets: [Vec<Target>; 2],
    plots: [Option<Target>; 2],
    announced: Option<[Announcement; 2]>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Engagement {
    clock: LandClock,
    forces: [Force; 2],
    window: Window,
    events: Vec<Event>,
    settlements: Vec<Settlement>,
}

pub struct Seat<'a> {
    game: &'a mut Engagement,
    side: Side,
}

impl Seat<'_> {
    pub fn view(&self) -> View {
        let g = &self.game;
        let i = index(self.side);
        let w = &g.window;
        let enemy = &g.forces[1 - i];
        let phasing = g.clock.phasing();
        let trigger = match g.clock.required() {
            Required::Host(Work::Movement) => contact::Trigger::PhasingSegmentStart,
            Required::Host(Work::Position) if g.clock.cycle() == Some(1) => {
                contact::Trigger::PhasingEntry
            }
            Required::Host(Work::Position) => contact::Trigger::PhasingSegmentStart,
            _ => contact::Trigger::Other,
        };
        let enemy_control = (phasing == Some(self.side))
            .then(|| {
                let hex = g.forces[i].hex;
                contact::disclosure(
                    trigger,
                    Board::route_patch().edge_cost(enemy.hex, hex).is_some(),
                    control(enemy, hex).ok()? == Control::Controlled,
                )
            })
            .flatten();
        View {
            revision: g.clock.revision(),
            side: self.side,
            phasing,
            cycle: g.clock.cycle(),
            prompt: g.prompt(self.side),
            own: g.forces[i].clone(),
            enemy_hex: enemy.hex,
            enemy_control,
            forward: w.forward[i],
            targets: w.targets[i].clone(),
            own_plot: w.plots[i],
            announcements: w.announced,
        }
    }

    pub fn submit(&mut self, revision: u64, action: Action) -> Result<(), Reject> {
        self.game.apply(Event::Choice {
            side: self.side,
            revision,
            action,
        })
    }
}

// §§10.11–15, 10.21. Each independent battalion retains one stacking
// point. The intact foot alone has 10 raw defense, so no gun contribution
// is needed for the threshold. No attack can remove all six Gun TOE here.
fn control(force: &Force, hex: &str) -> Result<Control, Reject> {
    if Board::route_patch().edge_cost(force.hex, hex).is_none() {
        return Ok(Control::Clear);
    }
    let source = |unit: &Battalion, raw_defense| {
        if unit.toe == 0 {
            return contact::Source::Never;
        }
        contact::Source::Combat {
            stacking: 1,
            raw_defense,
            cohesion: unit.allowance.cohesion() as i16,
            access: contact::Access::Enterable,
        }
    };
    contact::project(
        contact::Edge::Ordinary,
        &[source(&force.foot, 10), source(&force.gun, 0)],
    )
    .map_err(|_| Reject::Unsupported)
}

impl Engagement {
    pub fn practice() -> Self {
        let make = |i: usize| {
            let battalion = |id: &str, cp| Battalion {
                id: format!("{}-{id}", ACTORS[i]),
                toe: 6,
                allowance: Allowance::new(1, cp, 0).unwrap(),
                pinned: false,
            };
            Force {
                hex: START[i],
                foot: battalion("foot", 10),
                gun: battalion("gun", 20),
                rating: 18,
                supply: Some(Source {
                    id: format!("{}-store", ACTORS[i]),
                    unit: SupplyUnit {
                        hex: STORES[i].into(),
                        ammo: 8,
                        fuel: 4,
                    },
                }),
            }
        };
        let mut g = Self {
            clock: LandClock::default(),
            forces: [make(0), make(1)],
            window: Window::default(),
            events: vec![],
            settlements: vec![],
        };
        g.clock.resolve_initiative(0, Axis).unwrap();
        g.complete(&[Work::ConvoySchedule, Work::TacticalShipping])
            .unwrap();
        g.clock
            .decide(g.clock.revision(), Axis, Decision::First)
            .unwrap();
        g.complete(&[
            Work::Weather,
            Work::Organization,
            Work::ConvoyArrival,
            Work::FleetAssignment,
            Work::FleetRepair,
            Work::ReserveDesignation,
        ])
        .unwrap();
        g
    }

    pub fn seat(&mut self, side: Side) -> Seat<'_> {
        Seat { game: self, side }
    }
    pub fn clock(&self) -> LandClock {
        self.clock
    }
    pub fn events(&self) -> &[Event] {
        &self.events
    }
    pub fn settlements(&self) -> &[Settlement] {
        &self.settlements
    }

    pub fn replay(events: &[Event]) -> Result<Self, Reject> {
        let mut game = Self::practice();
        for &event in events {
            game.apply(event)?;
        }
        Ok(game)
    }

    /// After simultaneous disclosure only. No fresh plots on a failed draw.
    pub fn draw(&mut self, revision: u64, dice: [[u8; 2]; 2]) -> Result<(), Reject> {
        self.apply(Event::Draw { revision, dice })
    }

    fn complete(&mut self, slots: &[Work]) -> Result<(), Reject> {
        for &slot in slots {
            self.clock
                .complete(self.clock.revision(), slot)
                .map_err(|_| Reject::OutsideWindow)?;
        }
        Ok(())
    }

    fn prompt(&self, side: Side) -> Prompt {
        let i = index(side);
        match self.clock.required() {
            Required::Host(Work::Movement) if self.clock.phasing() == Some(side) => Prompt::Move {
                destination: END[i],
            },
            Required::Host(Work::Position) if !self.window.forward[i] => Prompt::Forward,
            Required::Host(Work::Barrage) if self.window.plots[i].is_none() => Prompt::Plot,
            Required::ChooseCycle(owner) if side == owner => Prompt::Cycle {
                may_repeat: owner == Axis && self.clock.cycle() == Some(1),
            },
            Required::ChooseOrder(_) if self.clock.stage() == Some(Stage::Second) => Prompt::Done,
            _ => Prompt::Wait,
        }
    }

    fn apply(&mut self, event: Event) -> Result<(), Reject> {
        let revision = match event {
            Event::Choice { revision, .. } | Event::Draw { revision, .. } => revision,
        };
        if self.clock.revision() != revision {
            return Err(Reject::Stale);
        }
        let mut next = self.clone();
        match event {
            Event::Choice { side, action, .. } => next.choose(side, action)?,
            Event::Draw { dice, .. } => next.resolve(dice)?,
        }
        next.events.push(event);
        *self = next;
        Ok(())
    }

    fn choose(&mut self, side: Side, action: Action) -> Result<(), Reject> {
        let i = index(side);
        match (self.prompt(side), action) {
            (Prompt::Move { destination }, Action::Move(to)) if to == destination => {
                self.move_stack(i)
            }
            (Prompt::Forward, Action::Forward) => {
                self.window.forward[i] = true;
                if self.window.forward == [true; 2] {
                    self.complete(&[Work::Position])?;
                    let mut barrage = self.open()?;
                    let targets = ACTORS.map(|actor| barrage.seat(actor).unwrap().view().targets);
                    self.window.targets = targets;
                }
                Ok(())
            }
            (Prompt::Plot, Action::Plot(target))
                if target.class == Class::Gun && self.window.targets[i].contains(&target) =>
            {
                self.window.plots[i] = Some(target);
                if self.window.plots.iter().all(Option::is_some) {
                    let (_, pair) = self.committed()?;
                    self.window.announced = Some(pair);
                }
                Ok(())
            }
            (Prompt::Cycle { may_repeat: true }, Action::Repeat) => {
                self.clock
                    .decide(self.clock.revision(), side, Decision::Repeat)
                    .map_err(|_| Reject::OutsideWindow)?;
                // §§8.23–25. Same contact, no new movement or Reaction.
                self.begin_combat()
            }
            (Prompt::Cycle { .. }, Action::Finish) => self.finish(side),
            _ => Err(Reject::OutsideWindow),
        }
    }

    fn move_stack(&mut self, i: usize) -> Result<(), Reject> {
        let from = self.forces[i].hex;
        let to = END[i];
        let enemy = &self.forces[1 - i];
        if from != START[i] || to == enemy.hex {
            return Err(Reject::Unsupported);
        }
        let site = |hex| -> Result<Site, Reject> {
            Ok(Site {
                enemy: control(enemy, hex)?,
                occupancy: contact::Occupancy::Empty,
            })
        };
        // §§8.14–15, 8.62–66. No remaining friendly occupants or Engaged marker.
        let step = departure(site(from)?, Marker::None, contact::Vacancy::None, site(to)?)
            .map_err(|_| Reject::Unsupported)?;
        if (i == 0) != (step.next == contact::Progress::Stopped) {
            return Err(Reject::Unsupported);
        }
        // §8.37 Clear has the same 2 CP entry for foot and motorized.
        let board = Board::route_patch();
        let terrain = board.edge_cost(from, to).ok_or(Reject::Unsupported)?;
        let bill = u32::from(terrain) + 2 * u32::from(step.break_off_cp);
        let force = &mut self.forces[i];
        for unit in [&mut force.foot, &mut force.gun] {
            unit.allowance = unit
                .allowance
                .spend(Spend::OwnVoluntaryMove, bill)
                .map_err(|_| Reject::Unsupported)?;
        }
        // §§32.15–16, 32.23–24. Sole move of each gun. Trace at origin
        // either local or one Clear edge to the uncontested destination.
        let unit = &mut force.supply.as_mut().ok_or(Reject::Unsupported)?.unit;
        if unit.hex != STORES[i]
            || !(unit.hex == from || (unit.hex == to && terrain <= force.gun.allowance.basic_cp()))
            || force.gun.allowance.excess_half_cp() != 0
        {
            return Err(Reject::Unsupported);
        }
        unit.fuel = unit.fuel.checked_sub(1).ok_or(Reject::Unsupported)?;
        force.hex = to;
        if i == 0 {
            return self.begin_combat();
        }
        // No adjacent enemy after B leaves. Both decline all optional
        // combat. No guns firing, armor, assaults, retreats or reserves.
        use Work::*;
        self.complete(&[
            Movement,
            Breakdown,
            Position,
            Barrage,
            RetreatBeforeAssault,
            ForceAssignment,
            AntiArmor,
            CloseAssault,
            ReserveRelease,
        ])
    }

    fn begin_combat(&mut self) -> Result<(), Reject> {
        // September 028. Only A owes an attack. Neither side has §21.11
        // subjects (foot and built-in transport for towed guns only).
        if control(&self.forces[1], self.forces[0].hex)? != Control::Controlled
            || !contact::attack_required(
                contact::Side::Phasing,
                &[Exposed::UnpinnedCombat, Exposed::Artillery],
            )
            .map_err(|_| Reject::Unsupported)?
        {
            return Err(Reject::Unsupported);
        }
        self.complete(&[Work::Movement, Work::Breakdown])
    }

    fn open(&mut self) -> Result<Barrage<'_>, Reject> {
        // §32.16. Each firing hex is occupied by its own stack. Neither
        // one-edge trace passes through an unoccupied enemy ZOC.
        let traces = [
            Clearance {
                eligible: true,
                trace: &[END[0], STORES[0]],
            },
            Clearance {
                eligible: true,
                trace: &[START[1], STORES[1]],
            },
        ];
        Barrage::open(
            &mut self.clock,
            ACTORS,
            &mut self.forces,
            traces,
            Purpose::HoldingOff,
        )
        .map_err(|_| Reject::Unsupported)
    }

    // Barrage borrows the live ledgers. Rehydrate only the two accepted
    // orders, never consult policy or allow a new position after disclosure.
    fn committed(&mut self) -> Result<(Barrage<'_>, [Announcement; 2]), Reject> {
        let expected_revision = self.clock.revision();
        let plots = self.window.plots;
        let mut barrage = self.open()?;
        for (actor, plot) in ACTORS.into_iter().zip(plots) {
            let target = plot.ok_or(Reject::OutsideWindow)?;
            barrage
                .seat(actor)
                .map_err(|_| Reject::Unsupported)?
                .submit(Order {
                    expected_revision,
                    target,
                })
                .map_err(|_| Reject::Unsupported)?;
        }
        let pair = barrage.settle().map_err(|_| Reject::Unsupported)?;
        Ok((barrage, pair))
    }

    fn resolve(&mut self, dice: [[u8; 2]; 2]) -> Result<(), Reject> {
        let frozen = self.window.announced.ok_or(Reject::OutsideWindow)?;
        let (mut barrage, pair) = self.committed()?;
        if pair != frozen {
            return Err(Reject::Unsupported);
        }
        let settlement = barrage.resolve(dice).map_err(|_| Reject::InvalidDraw)?;
        // §§10.33–36. Never certify an unmet assault obligation.
        if !settlement.held_off {
            return Err(Reject::Unsupported);
        }
        self.settlements.push(settlement);
        self.window = Window::default();
        use Work::*;
        self.complete(&[
            RetreatBeforeAssault,
            ForceAssignment,
            AntiArmor,
            CloseAssault,
            ReserveRelease,
        ])
    }

    fn finish(&mut self, side: Side) -> Result<(), Reject> {
        use Work::*;
        self.clock
            .decide(self.clock.revision(), side, Decision::Finish)
            .map_err(|_| Reject::OutsideWindow)?;
        self.complete(&[TruckConvoy])?;
        if side == Commonwealth {
            self.complete(&[CommonwealthRail])?;
        }
        self.complete(&[Towing, Maintenance, PatrolEligibilityAndPatrol])?;
        if side == Axis {
            return self.complete(&[ReserveDesignation]);
        }
        self.complete(&[StageEnd])?;
        for force in &mut self.forces {
            for unit in [&mut force.foot, &mut force.gun] {
                unit.allowance = unit
                    .allowance
                    .next_stage(2, StageActivity::Ordinary)
                    .map_err(|_| Reject::Unsupported)?;
            }
        }
        Ok(())
    }
}

pub mod turn;

#[cfg(test)]
mod tests;
