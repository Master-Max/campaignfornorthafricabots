//! §64.2–4 via §§60.41, 60.6. Commonwealth C3721 through the first
//! C3821 stop. See fixtures/frontier-ammo.md and opening-funding.md.
//! Only the two spare Lights, with the original Loads and unchanged
//! passengers. No implicit innate stock, dump, convoy or tank transfer.
//!
//! Host binds the original evidence, drives the live §48 clock through
//! advance until H.1, then calls follow with the actual OpeningMove.
//! Other work (including Air and the remainder of C.6) still needs host
//! certification. Retain the authenticated journal privately. Only Seat
//! goes to the owner. Bind game identity outside this local ledger.
//!
//! §§50.0–17, 53.11, 53.24 and September 100–101. Same-hex C.6 issue
//! across parents is allowed. Direct combat access to another parent's
//! truck stock remains disputed. Neither access reading, entry, control,
//! surrender, readiness nor expenditure is adjudicated by this ledger.

use super::{
    strength, Cargo, Error, Facts, FirstLineLedger, FullClock, Input, OpeningMove, OpeningStrength,
    Parent, Record, Reject, Required, Setup, Side, Stage, Truck, Work,
};
use crate::{
    ammo::{Assault, Fire},
    full_clock,
    trucks::Supply,
    Side::{Axis, Commonwealth},
};

/// Fixed zero-based TOE slots in the deployed front, never the OA ceiling.
/// Each pair records points from L4 and L5 respectively. All zero leaves
/// the loads aboard. A carried amount belongs solely to that TOE.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Issue {
    pub rnf: [[u8; 2]; 3],
    pub rha: [[u8; 2]; 6],
}

/// §50.2 p108 detailed rates. September 101 adds ordinary infantry,
/// preserving the explicit MG row. A three-point gun load can also
/// cover close use, which would leave one point on that gun.
pub fn cost(parent: Parent, fire: Fire) -> Option<u32> {
    match (parent, fire) {
        (Parent::Rnf, Fire::CloseAssault(Assault::MachineGunInfantry))
        | (Parent::Rha, Fire::CloseAssault(Assault::Gun) | Fire::AntiArmor) => Some(fire.rate()),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Choice {
    /// September 110, §59.45. Explicit zero reserves an empty Light.
    Load([Cargo; 2]),
    Distribute(Issue),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Order {
    pub revision: u64,
    pub choice: Choice,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View {
    pub clock: full_clock::View,
    /// Spare Light counts by parent after passenger, Stores, Water and
    /// Fuel reservations at setup. No reuse even when Stores run out.
    pub spare_rnf: u16,
    pub spare_rha: u16,
    pub capacity: u32,
    /// Remaining cargo in L4, L5 order. None until explicitly loaded.
    pub lights: Option<[Cargo; 2]>,
    /// None until explicitly distributed (including leave aboard).
    pub personal: Option<Issue>,
    pub rnf_hex: String,
    pub rha_hex: String,
}

impl View {
    /// Position of both the parent's TOE and all its first-line points.
    pub fn hex(&self, parent: Parent) -> &str {
        match parent {
            Parent::Rnf => &self.rnf_hex,
            Parent::Rha => &self.rha_hex,
        }
    }

    fn distribute(&self, issue: Issue) -> Result<[Cargo; 2], Reject> {
        let mut lights = self.lights.ok_or(Reject)?;
        for (parent, toes) in [
            (Parent::Rnf, issue.rnf.as_slice()),
            (Parent::Rha, issue.rha.as_slice()),
        ] {
            for &[a, b] in toes {
                let points = u32::from(a) + u32::from(b);
                if points == 0 {
                    continue;
                }
                // One full use per TOE. Never pool personal balances.
                if ![
                    Fire::CloseAssault(Assault::MachineGunInfantry),
                    Fire::CloseAssault(Assault::Gun),
                    Fire::AntiArmor,
                ]
                .into_iter()
                .any(|fire| cost(parent, fire) == Some(points))
                {
                    return Err(Reject);
                }
                for (light, debit) in lights.iter_mut().zip([a, b]) {
                    light.points = light.points.checked_sub(u32::from(debit)).ok_or(Reject)?;
                }
            }
        }
        Ok(lights)
    }
}

#[derive(Clone, Copy)]
pub struct Start<'s> {
    pub setup: &'s Setup,
    pub ledger: &'s FirstLineLedger,
    pub strength: &'s OpeningStrength,
    pub facts: &'s Facts,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Event {
    Owner(Side, Order),
    Clock(u64, Input),
    Stop(Box<Record>),
}

pub struct Ammunition<'s> {
    start: Start<'s>,
    clock: FullClock,
    view: View,
    history: Vec<Event>,
}

pub struct Seat<'a, 's>(&'a mut Ammunition<'s>);

impl<'s> Ammunition<'s> {
    pub fn open(start: Start<'s>, clock: &FullClock) -> Result<Self, Error> {
        let v = clock.view();
        if v.revision != 0 || v.date.turn() != 1 || v.required != Required::DetermineInitiative {
            return Err(Error::WrongWindow);
        }
        let ledger = FirstLineLedger::replay(start.setup, start.ledger.journal())
            .map_err(|_| Error::InvalidSetup)?;
        let strength = OpeningStrength::replay(start.setup, &ledger, start.strength.journal())
            .map_err(|_| Error::InvalidSetup)?;
        let profile = strength.completed().ok_or(Error::InvalidSetup)?;
        if ledger.completed() != start.ledger.completed()
            || Some(profile) != start.strength.completed()
            || (profile.rnf.toe, profile.rha.toe) != (3, 6)
        {
            return Err(Error::InvalidSetup);
        }
        let loads = start.facts.loads;
        // Validate the other commodities including both Medium bookings.
        // This is only a preview. H.1 remains their authoritative record.
        loads.distribute(profile)?;
        let spare = |parent, unit: strength::Battalion| -> Result<u16, Error> {
            let free = unit.travel.ok_or(Error::InvalidSetup)?.empty.light;
            let booked = u16::from(loads.stores_light == parent)
                + u16::from(loads.water.parent == parent)
                + u16::from(loads.fuel.is_some_and(|f| f.parent == parent));
            free.checked_sub(booked).ok_or(Error::InvalidSetup)
        };
        let spare_rnf = spare(Parent::Rnf, profile.rnf)?;
        let spare_rha = spare(Parent::Rha, profile.rha)?;
        if spare_rnf + spare_rha < 2 {
            return Err(Error::InvalidSetup);
        }
        let capacity = Truck::Light
            .capacity(Supply::Ammunition, 1)
            .map_err(|_| Error::InvalidSetup)?;
        Ok(Self {
            start,
            clock: *clock,
            view: View {
                clock: v,
                spare_rnf,
                spare_rha,
                capacity,
                lights: None,
                personal: None,
                rnf_hex: "C3721".into(),
                rha_hex: "C3721".into(),
            },
            history: vec![],
        })
    }

    pub fn seat<'a>(&'a mut self, clock: &'a FullClock, actor: Side) -> Option<Seat<'a, 's>> {
        if actor != Commonwealth || *clock != self.clock {
            return None;
        }
        Some(Seat(self))
    }

    pub fn history(&self) -> &[Event] {
        &self.history
    }

    /// Apply each actual host input once, including both seals in either
    /// order. The Commonwealth cannot close Supply without an order.
    pub fn advance(
        &mut self,
        clock: &mut FullClock,
        revision: u64,
        input: Input,
    ) -> Result<(), Error> {
        if *clock != self.clock
            || self.view.lights.is_none()
            || matches!(
                self.view.clock.required,
                Required::Host(Work::Movement { .. }) | Required::Joint(Work::Breakdown)
            )
            || (input == Input::Seal(Commonwealth, Work::Supply) && self.view.personal.is_none())
        {
            return Err(Error::WrongWindow);
        }
        let mut next = *clock;
        next.apply(revision, input)
            .map_err(|_| Error::WrongWindow)?;
        if next.view().first == Some(Axis) {
            return Err(Error::WrongWindow);
        }
        self.history.push(Event::Clock(revision, input));
        self.clock = next;
        self.view.clock = next.view();
        *clock = next;
        Ok(())
    }

    /// Consume evidence of a committed H.1. Do not apply the move or its
    /// fuel bill a second time to the live game.
    pub fn follow(&mut self, clock: &FullClock, movement: &OpeningMove<'_>) -> Result<(), Error> {
        if movement.clock != *clock {
            return Err(Error::WrongWindow);
        }
        self.stop(clock, movement.record().ok_or(Error::Unconfirmed)?)
    }

    fn stop(&mut self, clock: &FullClock, record: &Record) -> Result<(), Error> {
        if self.view.personal.is_none() || record.opening != self.clock {
            return Err(Error::WrongWindow);
        }
        let mut draft = self.clock;
        let s = self.start;
        OpeningMove::replay(
            s.setup,
            &mut draft,
            s.ledger,
            s.strength,
            s.facts.clone(),
            record,
        )?;
        if draft != *clock {
            return Err(Error::ReplayMismatch);
        }
        let after = &record.receipt.after;
        let rnf = after.hex(Parent::Rnf).ok_or(Error::ReplayMismatch)?;
        let rha = after.hex(Parent::Rha).ok_or(Error::ReplayMismatch)?;
        self.view.rnf_hex = rnf.into();
        self.view.rha_hex = rha.into();
        self.clock = draft;
        self.view.clock = draft.view();
        self.history.push(Event::Stop(Box::new(record.clone())));
        Ok(())
    }

    /// Replay with the original private Start, initial and terminal clocks
    /// and authenticated input stream. Prefixes retain pending seals.
    pub fn replay(
        start: Start<'s>,
        initial: &FullClock,
        history: &[Event],
        terminal: &FullClock,
    ) -> Result<Self, Error> {
        let mut clock = *initial;
        let mut host = Self::open(start, initial)?;
        for event in history {
            match event {
                Event::Owner(side, order) => {
                    host.seat(&clock, *side)
                        .ok_or(Error::ReplayMismatch)?
                        .submit(*order)
                        .map_err(|_| Error::ReplayMismatch)?;
                }
                Event::Clock(revision, input) => host.advance(&mut clock, *revision, *input)?,
                Event::Stop(record) => {
                    host.stop(terminal, record)?;
                    clock = host.clock;
                }
            }
        }
        if clock != *terminal {
            return Err(Error::ReplayMismatch);
        }
        Ok(host)
    }
}

impl Seat<'_, '_> {
    pub fn view(&self) -> &View {
        &self.0.view
    }

    pub fn submit(&mut self, order: Order) -> Result<(), Reject> {
        let v = &mut self.0.view;
        if order.revision != v.clock.revision {
            return Err(Reject);
        }
        match order.choice {
            Choice::Load(lights) if v.clock.revision == 0 && v.lights.is_none() => {
                let rnf = lights.iter().filter(|l| l.parent == Parent::Rnf).count() as u16;
                if rnf > v.spare_rnf
                    || 2 - rnf > v.spare_rha
                    || lights.iter().any(|l| l.points > v.capacity)
                {
                    return Err(Reject);
                }
                v.lights = Some(lights);
            }
            Choice::Distribute(issue)
                if v.clock.date.turn() == 1
                    && v.clock.stage == Some(Stage::First)
                    && v.clock.first == Some(Commonwealth)
                    && v.clock.required == Required::Joint(Work::Supply)
                    && v.personal.is_none() =>
            {
                v.lights = Some(v.distribute(issue)?);
                v.personal = Some(issue);
            }
            _ => return Err(Reject),
        }
        self.0.history.push(Event::Owner(Commonwealth, order));
        Ok(())
    }
}

#[cfg(test)]
mod tests;
