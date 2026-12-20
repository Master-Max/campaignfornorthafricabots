//! §§64.3–4, 60.6, 48 V.H.2–VI.C.1. Quiet second portion only.
//! See fixtures/opening-stage-close.md. The host retains a funded Handover
//! independently of the replay inputs, supply journals and ordered commands.
//! Bind the game and authenticate principals outside this module. Only View
//! and Seat go to players. No issue or draw at C.1.

pub mod water;

use super::*;
use crate::{
    allowance::StageActivity, breakdown, full_clock::Segment, libyan_supply as italy,
    opening_move::ammunition as ammo, weather,
};

/// Original host records, never reconstructed from a desired balance.
/// Require both owners’ physical ledgers, including the exact order of seals.
#[derive(Clone, Copy)]
pub struct Archive<'a, 's> {
    pub events: &'a [ammo::Event],
    pub first_stop: &'a ammo::View,
    pub italian_order: &'a italy::Journal,
    pub closed: &'a italy::Closed<'s>,
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct Supplies {
    events: Vec<ammo::Event>,
    ammunition: Ammo,
    italian_order: italy::Journal,
    division: italy::Audit,
}

/// §50. No expenditures or redistribution. Personal points stay with
/// their TOE and Lights follow the current hex of each named parent.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ammo {
    pub personal: ammo::Issue,
    pub lights: [opening::Cargo; 2],
}

impl Archive<'_, '_> {
    pub(super) fn verify(
        self,
        r: &crate::opening_move::reply::Replay<'_, '_>,
    ) -> Result<Supplies, Error> {
        let mismatch = Error::ReplayMismatch;
        let evidence = r.facts.supply.as_ref().ok_or(mismatch)?;
        let events = self.events;
        let first = self.first_stop;
        let movement = &r.movement.movement;
        let end = r
            .history
            .iter()
            .position(|s| *s == movement.step)
            .ok_or(mismatch)?;
        let steps = events.iter().filter_map(|e| match e {
            ammo::Event::Clock(rev, input) => Some((*rev, *input)),
            _ => None,
        });
        if !steps.eq(r.history[..end].iter().copied())
            || !matches!(events.last(), Some(ammo::Event::Stop(m)) if **m == *movement)
        {
            return Err(mismatch);
        }
        let mut stop = movement.opening;
        stop.apply(movement.step.0, movement.step.1)
            .map_err(|_| mismatch)?;
        let mut live = ammo::Ammunition::replay(
            ammo::Start {
                setup: r.setup,
                ledger: r.ledger,
                strength: r.strength,
                facts: &movement.facts,
            },
            &FullClock::new(r.start.rules),
            events,
            &stop,
        )?;
        if live.seat(&stop, Commonwealth).ok_or(mismatch)?.view() != first {
            return Err(mismatch);
        }
        let division = italy::Ledger::replay(
            r.start.deployment,
            r.start.rules,
            self.closed.audit().opening,
            self.italian_order,
            &movement.opening,
            &r.history[..end],
        )
        .map_err(|_| mismatch)?;
        if division != *self.closed || division.evidence().as_ref() != Ok(evidence) {
            return Err(mismatch);
        }
        Ok(Supplies {
            events: events.to_vec(),
            ammunition: Ammo {
                personal: first.personal.ok_or(mismatch)?,
                lights: first.lights.ok_or(mismatch)?,
            },
            italian_order: self.italian_order.clone(),
            division: *division.audit(),
        })
    }
}

/// Each sign-off covers the indicated outside work, unchanged local
/// conditions and all mandatory decisions except the named owner's pass.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Clearance {
    Retreat,
    /// §§8.18, 20.46, 35, 53, 56. No unprocessed convoys (including
    /// forward replacements), POW/guards, SGSUs or coastal movement.
    Convoy {
        forward_replacements_accounted: bool,
    },
    Tow,
    Maintenance,
    /// §48.M and §16.21 must agree, including air and both portions.
    Patrol(Patrol),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    DeclineRetreat,
    Finish,
    DeclineConvoy,
    DeclineTow,
    DeclineMaintenance,
    DeclinePatrol,
    First,
    Second,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Order {
    pub revision: u64,
    pub action: Action,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Certification {
    /// Both H.2 seals, secret H.3 contributions, quiet resolutions,
    /// empty H.4, and the separate §54.43 Axis rail check in J if due.
    Work(Input),
    Clear(Clearance),
    /// §§6.24, 9, 55.18, 55.25–26, 64.7. No training, rail travel,
    /// other CP, damage, port change (Tobruk still 7), clearance of San
    /// Giorgio, victory or unresolved carry-over. Other effects settled.
    Close,
    /// §§29.1, 60.6. The host records Italy's ordered pair privately.
    Weather {
        reading: weather::Reading,
        dice: [u8; 2],
    },
    /// Both players' agreed permutation. Only water first is supported.
    Arrange([Segment; 7]),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Command {
    Certified(u64, Certification),
    Ordered(Side, Order),
}

#[derive(Debug, Eq, PartialEq)]
pub struct Italian<'a> {
    pub state: &'a AxisState,
    /// Last closed water receipt, dry streak and paid movement.
    pub closing: foot_supply::View,
    pub allowance: crate::allowance::Allowance,
    /// §59.2. This C3920 stock does not travel with VI.
    pub division: italy::View,
    pub water_due: Option<u16>,
}

#[derive(Debug, Eq, PartialEq)]
pub struct British<'a> {
    pub closing: &'a opening::View,
    pub current: &'a opening::View,
    pub ammunition: Ammo,
    /// RNF, RHA. Conditional on operating all vehicles in Normal.
    pub active_water_due: Option<[u16; 2]>,
}

#[derive(Debug, Eq, PartialEq)]
pub struct View<'a> {
    pub clock: full_clock::View,
    pub counters: Vec<Counter>,
    pub weather: Option<weather::Weather>,
    pub axis: Option<Italian<'a>>,
    pub commonwealth: Option<British<'a>>,
}

#[derive(Debug, Eq, PartialEq)]
struct Reset {
    allowance: crate::allowance::Allowance,
    own: opening::View,
}

fn next(a: crate::allowance::Allowance) -> Result<crate::allowance::Allowance, Error> {
    a.next_stage(2, StageActivity::Ordinary)
        .map_err(|_| Error::InvalidSetup)
}

impl Reset {
    fn new(original: &Handover<'_>) -> Result<Self, Error> {
        let mut own = original.own.clone();
        for (unit, minimum) in [(&mut own.rnf, 1), (&mut own.rha, 0)] {
            unit.allowance = next(unit.allowance)?;
            unit.water_issued = 0;
            unit.water_required = minimum;
            unit.spent_fp = 0;
            unit.eligible = false; // A new issue and fresh movement checks are required.
            for group in [&mut unit.lights, &mut unit.mediums].into_iter().flatten() {
                group.allowance = next(group.allowance)?;
                // Empty bands. Normal is the only weather this join can
                // resolve. No vehicle can operate pending B and C.1.
                group.stage = breakdown::Stage::new(
                    breakdown::Vehicle::Trucks,
                    breakdown::Weather::Normal,
                    group.stage.mobile(),
                )
                .map_err(|_| Error::InvalidSetup)?;
            }
        }
        Ok(Self {
            allowance: next(original.foot.allowance)?,
            own,
        })
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct Stage<'s> {
    original: Handover<'s>,
    clock: FullClock,
    history: Vec<Step>,
    commands: Vec<Command>,
    clearance: Option<Clearance>,
    reset: Option<Reset>,
    weather: Option<weather::Weather>,
    blocked: bool,
}

pub struct Seat<'a, 's> {
    host: &'a mut Stage<'s>,
    clock: &'a mut FullClock,
    actor: Side,
}

impl<'s> Stage<'s> {
    pub fn open(
        retained: &Handover<'_>,
        replay: &super::Replay<'_, 's>,
        archive: Archive<'_, '_>,
    ) -> Result<Self, Error> {
        // A valid archive must reproduce the binding already present at
        // handover. This also rejects an unfunded component handover.
        let original = replay.recover_funded(retained, archive)?;
        let clock = original.clock;
        let v = clock.view();
        if v.date.turn() != 1
            || v.stage != Some(full_clock::Stage::First)
            || v.first != Some(Commonwealth)
            || v.phasing != Some(Axis)
            || v.cycle != Some(1)
            || v.required != Required::Joint(Work::Breakdown)
            || original.finish.is_none()
            || original.restriction.is_some()
        {
            return Err(Error::WrongWindow);
        }
        if original.original.reply.facts.locked
            || original.facts.air_pinned
            || !original.commands.iter().any(|c| {
                matches!(
                    c,
                    super::Command::Cleared(_, super::Clearance::Patrol(Patrol::NoCombatAnywhere))
                )
            })
        {
            return Err(Error::Unconfirmed);
        }
        Ok(Self {
            history: original.history.clone(),
            original,
            clock,
            commands: vec![],
            clearance: None,
            reset: None,
            weather: None,
            blocked: false,
        })
    }

    pub fn original(&self) -> &Handover<'s> {
        &self.original
    }
    pub fn commands(&self) -> &[Command] {
        &self.commands
    }
    pub fn history(&self) -> &[Step] {
        &self.history
    }
    /// The ordered weather pair is frozen. Unresolved effects need a
    /// different adjudication, never another roll at this revision.
    pub fn blocked(&self) -> bool {
        self.blocked
    }

    pub fn view(&self, clock: &FullClock, actor: Side) -> Option<View<'_>> {
        if *clock != self.clock {
            return None;
        }
        let old = &self.original;
        let supplies = old.supplies.as_deref()?;
        let counters = old.view(&old.clock, actor)?.counters;
        let due = clock.view().required == Required::Joint(Work::Water);
        let axis = if actor == Axis {
            Some(Italian {
                state: &old.axis,
                closing: old.foot,
                allowance: self
                    .reset
                    .as_ref()
                    .map_or(old.foot.allowance, |r| r.allowance),
                division: supplies.division.after,
                water_due: due.then_some(1),
            })
        } else {
            None
        };
        let commonwealth = (actor == Commonwealth).then(|| British {
            closing: &old.own,
            current: self.reset.as_ref().map_or(&old.own, |r| &r.own),
            ammunition: supplies.ammunition,
            active_water_due: due
                .then_some([old.own.rnf.water_required, old.own.rha.water_required]),
        });
        Some(View {
            clock: clock.view(),
            counters,
            weather: self.weather,
            axis,
            commonwealth,
        })
    }

    fn advance(&mut self, clock: &mut FullClock, revision: u64, input: Input) -> Result<(), Error> {
        clock
            .apply(revision, input)
            .map_err(|_| Error::WrongWindow)?;
        self.history.push((revision, input));
        self.clock = *clock;
        self.clearance = None;
        Ok(())
    }

    pub fn certify(
        &mut self,
        clock: &mut FullClock,
        revision: u64,
        certification: Certification,
        complete: bool,
    ) -> Result<(), Error> {
        if !complete {
            return Err(Error::Unconfirmed);
        }
        let v = clock.view();
        if self.clock != *clock
            || revision != v.revision
            || self.clearance.is_some()
            || self.blocked
        {
            return Err(Error::WrongWindow);
        }
        use Work::*;
        match certification {
            Certification::Work(
                input @ (Input::Seal(
                    _,
                    Breakdown | Position | BarragePlot | ForceAssignment | AntiArmorFire,
                )
                | Input::Complete(
                    BarrageResolution | AntiArmorLosses | CloseAssault | ReserveRelease | AxisRail,
                )),
            ) => {
                self.advance(clock, revision, input)?;
            }
            Certification::Clear(c) => {
                let work = match c {
                    Clearance::Retreat => RetreatBeforeAssault,
                    Clearance::Convoy {
                        forward_replacements_accounted: true,
                    } => TruckConvoy,
                    Clearance::Tow => Towing,
                    Clearance::Maintenance => Maintenance,
                    Clearance::Patrol(Patrol::NoCombatAnywhere) => PatrolEligibilityAndPatrol,
                    _ => return Err(Error::Unconfirmed),
                };
                if v.required != Required::Host(work) {
                    return Err(Error::WrongWindow);
                }
                self.clearance = Some(c);
            }
            Certification::Close if v.required == Required::Host(StageEnd) => {
                let reset = Reset::new(&self.original)?;
                self.advance(clock, revision, Input::Complete(StageEnd))?;
                self.reset = Some(reset);
            }
            Certification::Weather { reading, dice }
                if v.required == Required::Host(Weather) && v.initiative == Some(Axis) =>
            {
                match v.date.weather(Some(reading), &dice) {
                    Ok(w) if w.rolled() == weather::Weather::Normal => {
                        self.advance(clock, revision, Input::Complete(Weather))?;
                        self.weather = Some(w.rolled());
                    }
                    Ok(_) | Err(weather::Error::MissingLocationDie) => self.blocked = true,
                    Err(_) => return Err(Error::Unconfirmed),
                }
            }
            Certification::Arrange(order) if order[0] == Segment::Water => {
                self.advance(clock, revision, Input::Arrange(order))?;
            }
            _ => return Err(Error::WrongWindow),
        }
        self.commands
            .push(Command::Certified(revision, certification));
        Ok(())
    }

    pub fn seat<'a>(&'a mut self, clock: &'a mut FullClock, actor: Side) -> Option<Seat<'a, 's>> {
        let v = clock.view();
        if self.clock != *clock
            || v.actor() != Some(actor)
            || (self.clearance.is_none()
                && !matches!(
                    v.required,
                    Required::ChooseCycle(Axis) | Required::ChooseOrder(Axis)
                ))
        {
            return None;
        }
        Some(Seat {
            host: self,
            clock,
            actor,
        })
    }
}

impl Seat<'_, '_> {
    pub fn view(&self) -> View<'_> {
        self.host
            .view(self.clock, self.actor)
            .expect("exclusive authenticated seat")
    }

    pub fn submit(&mut self, order: Order) -> Result<(), Reject> {
        use self::Action::*;
        use full_clock::Decision as D;
        let v = self.clock.view();
        if v.actor() != Some(self.actor) || v.revision != order.revision {
            return Err(Reject);
        }
        let input = match (self.host.clearance, order.action) {
            (Some(Clearance::Retreat), DeclineRetreat) => {
                Input::Complete(Work::RetreatBeforeAssault)
            }
            (Some(Clearance::Convoy { .. }), DeclineConvoy) => Input::Complete(Work::TruckConvoy),
            (Some(Clearance::Tow), DeclineTow) => Input::Complete(Work::Towing),
            (Some(Clearance::Maintenance), DeclineMaintenance) => {
                Input::Complete(Work::Maintenance)
            }
            (Some(Clearance::Patrol(_)), DeclinePatrol) => {
                Input::Complete(Work::PatrolEligibilityAndPatrol)
            }
            (None, Finish) => Input::Decide(self.actor, D::Finish),
            (None, First) => Input::Decide(self.actor, D::First),
            (None, Second) => Input::Decide(self.actor, D::Second),
            _ => return Err(Reject),
        };
        self.host
            .advance(self.clock, order.revision, input)
            .map_err(|_| Reject)?;
        self.host.commands.push(Command::Ordered(self.actor, order));
        Ok(())
    }
}

pub struct Replay<'a, 's> {
    pub handover: super::Replay<'a, 's>,
    pub archive: Archive<'a, 's>,
    pub commands: &'a [Command],
    pub terminal: &'a FullClock,
}

impl<'s> Replay<'_, 's> {
    pub fn recover(&self, retained: &Stage<'_>) -> Result<Stage<'s>, Error> {
        let mut host = Stage::open(&retained.original, &self.handover, self.archive)?;
        let mut clock = host.clock;
        let mismatch = Error::ReplayMismatch;
        for &command in self.commands {
            match command {
                Command::Certified(rev, c) => host.certify(&mut clock, rev, c, true)?,
                Command::Ordered(side, order) => host
                    .seat(&mut clock, side)
                    .ok_or(mismatch)?
                    .submit(order)
                    .map_err(|_| mismatch)?,
            }
        }
        if host != *retained || clock != *self.terminal {
            return Err(mismatch);
        }
        Ok(host)
    }
}

#[cfg(test)]
mod tests;
