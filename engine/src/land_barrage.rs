//! One Land-only §5.2 Barrage Step on the verified Clear patch. Each side
//! has one ordinary foot battalion and one homogeneous firing gun battalion.
//! Both secretly plotted, unsplit shots use the surviving strength at entry.
//! §§11.21–26 charge each occupant once. §32 replaces detailed logistics
//! (§§32.11–16, 32.21–24, 32.56, September 070). No truck rolls.
//!
//! The host confirms both sides chose to fire from declared origins with
//! eligible gun positions fixed. Exclude extra targets, intervening effects,
//! reserves, earlier combat charges, motorization and special supply.
//! It authenticates each actor and binds revisions to this game and turn.
//! Only Seat goes to a player. The host retains dice, supply traces and audit.
//! The clock stops at Retreat Before Assault. Host adjudicates subsequent
//! work, including clearing §12.44 pins at Combat Segment end, before a
//! fresh window. Nothing here grants a second attack or a right to abstain.

use crate::{
    allowance::{self, Allowance},
    clock::{LandClock, Required, Stage, Work},
    contact::{self, Attack, Defender},
    fire::{self, Cover, Shot},
    land_cycle::SupplyUnit,
    protocol::MAX_ID_BYTES,
    route::Board,
    secrets::{self, Announcement, Class, Order, Player, Stack, Target, Unit},
    Side::{self, Axis, Commonwealth},
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Battalion {
    pub id: String,
    pub toe: u8,
    pub allowance: Allowance,
    pub pinned: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Source {
    pub id: String,
    pub unit: SupplyUnit,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Force {
    pub hex: &'static str,
    pub foot: Battalion,
    pub gun: Battalion,
    pub rating: u8,
    /// One exclusive friendly real Supply Unit. Removed at zero of both.
    pub supply: Option<Source>,
}

pub struct Clearance<'a> {
    /// Host has checked all opening conditions above, including ownership,
    /// real supply and no unoccupied enemy ZOC along this exact trace.
    pub eligible: bool,
    /// Origin first, through the source inclusive. No movement is performed.
    pub trace: &'a [&'a str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Purpose {
    Ordinary,
    /// Host confirms prior §10.33 designation by the phasing player only.
    HoldingOff,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    WrongWindow,
    Unsupported,
    Supply,
    Trace,
    ShortAmmo,
    Cost(allowance::Error),
    Plot(secrets::Error),
    Fire(fire::Error),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View {
    pub revision: u64,
    pub side: Side,
    pub phasing: Side,
    pub own: Force,
    pub targets: Vec<Target>,
    pub own_plot: Option<Target>,
    pub announcements: Option<[Announcement; 2]>,
}

pub struct Seat<'a> {
    player: &'a mut Player,
    view: View,
}

impl Seat<'_> {
    pub fn view(&self) -> View {
        View {
            own_plot: self.player.plot(),
            ..self.view.clone()
        }
    }

    pub fn submit(&mut self, order: Order) -> Result<(), secrets::Error> {
        self.player.submit(
            order,
            self.view.revision,
            self.view.announcements.is_none(),
            &self.view.targets,
        )
    }
}

/// Host-only outcome, in Axis, Commonwealth order throughout.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Settlement {
    pub shots: [Shot; 2],
    pub held_off: bool,
}

/// Borrow the actual clock and both formations exclusively. Until resolution
/// succeeds, dropping this window releases both reservations without a debit.
pub struct Barrage<'a> {
    clock: &'a mut LandClock,
    forces: &'a mut [Force; 2],
    players: [Player; 2],
    reserved: [Force; 2],
    phasing: Side,
    purpose: Purpose,
    announced: Option<[Announcement; 2]>,
}

impl Force {
    fn player(&self, actor: &str) -> Result<Player, Error> {
        let unit = |b: &Battalion, class, barrage_rating| Unit {
            id: b.id.clone(),
            toe: b.toe,
            class,
            barrage_rating,
        };
        let stack = Stack {
            counter: self.hex.into(),
            units: vec![
                unit(&self.foot, Class::Infantry, None),
                unit(&self.gun, Class::Gun, Some(self.rating)),
            ],
        };
        Player::new(actor, &[(self.hex, &stack)]).map_err(Error::Plot)
    }

    fn reserve(
        &mut self,
        other: &Force,
        phasing: bool,
        clearance: &Clearance<'_>,
    ) -> Result<(), Error> {
        if !clearance.eligible
            || self.foot.pinned
            || self.gun.pinned
            || self.foot.allowance.basic_cp() > 10
            || self.gun.allowance.basic_cp() <= 10
            || self.foot.id.trim().is_empty()
            || self.gun.id.trim().is_empty()
        {
            return Err(Error::Unsupported);
        }
        let source = self.supply.as_mut().ok_or(Error::Supply)?;
        let unit = &mut source.unit;
        if source.id.trim().is_empty()
            || source.id.len() > MAX_ID_BYTES
            || unit.ammo > 40
            || unit.fuel > 60
            || (unit.ammo == 0 && unit.fuel == 0)
            || unit.hex == other.hex
        {
            return Err(Error::Supply);
        }
        // §32.16 traces as a medium truck for the firing gun. Costs in
        // half CP compare directly with half the gun's whole-CP allowance.
        let trace = clearance.trace;
        if trace.first() != Some(&self.hex)
            || trace.last().copied() != Some(unit.hex.as_str())
            || trace.contains(&other.hex)
        {
            return Err(Error::Trace);
        }
        let mut remaining = self.gun.allowance.basic_cp();
        for side in trace.windows(2) {
            let price = Board::route_patch()
                .edge_cost(side[0], side[1])
                .ok_or(Error::Trace)?;
            remaining = remaining.checked_sub(price).ok_or(Error::Trace)?;
        }
        // §32.21 per firing battalion, regardless of TOE, target or result.
        unit.ammo = unit
            .ammo
            .checked_sub(if phasing { 4 } else { 2 })
            .ok_or(Error::ShortAmmo)?;
        if unit.ammo == 0 && unit.fuel == 0 {
            self.supply = None;
        }
        for b in [&mut self.foot, &mut self.gun] {
            b.allowance = b.allowance.spend_barrage(phasing).map_err(Error::Cost)?;
        }
        // §32.23–24 additional fuel at the CPA boundary is outside this
        // exercise. Do not silently pass it when charging a gun combat CP.
        if self.gun.allowance.excess_half_cp() > 0 {
            return Err(Error::Unsupported);
        }
        Ok(())
    }

    fn receive(&mut self, shot: &mut Shot) {
        let b = match shot.announcement.target.class {
            Class::Gun => &mut self.gun,
            Class::Infantry => &mut self.foot,
            Class::Armor => unreachable!("validated two-class plot"),
        };
        shot.lost = shot.lost.min(b.toe);
        b.toe -= shot.lost;
        shot.pinned &= b.toe != 0;
        b.pinned = shot.pinned;
    }
}

impl<'a> Barrage<'a> {
    /// All paired inputs are Axis, Commonwealth. Opening declares these two
    /// firing origins only after validating both complete reservations.
    pub fn open(
        clock: &'a mut LandClock,
        actors: [&str; 2],
        forces: &'a mut [Force; 2],
        clearance: [Clearance<'_>; 2],
        purpose: Purpose,
    ) -> Result<Self, Error> {
        if clock.required() != Required::Host(Work::Barrage) {
            return Err(Error::WrongWindow);
        }
        let phasing = clock.phasing().ok_or(Error::WrongWindow)?;
        let stage = forces[0].gun.allowance.stage();
        // Allowance stage ordinals start at one and span turns.
        let expected = match clock.stage() {
            Some(Stage::First) => 1,
            Some(Stage::Second) => 2,
            Some(Stage::Third) => 0,
            None => return Err(Error::WrongWindow),
        };
        if stage == 0
            || stage % 3 != expected
            || actors.iter().any(|a| a.trim().is_empty())
            || actors[0] == actors[1]
            || Board::route_patch()
                .edge_cost(forces[0].hex, forces[1].hex)
                .is_none()
            || forces
                .iter()
                .any(|f| f.gun.allowance.stage() != stage || f.foot.allowance.stage() != stage)
        {
            return Err(Error::Unsupported);
        }
        let players = [forces[0].player(actors[0])?, forces[1].player(actors[1])?];
        let mut reserved = forces.clone();
        for (i, side) in [Axis, Commonwealth].into_iter().enumerate() {
            reserved[i].reserve(&forces[1 - i], phasing == side, &clearance[i])?;
        }
        Ok(Self {
            clock,
            forces,
            players,
            reserved,
            phasing,
            purpose,
            announced: None,
        })
    }

    pub fn seat(&mut self, actor: &str) -> Result<Seat<'_>, Error> {
        let i = self
            .players
            .iter()
            .position(|p| p.owns(actor))
            .ok_or(Error::Plot(secrets::Error::WrongSeat))?;
        if self.clock.required() != Required::Host(Work::Barrage) {
            return Err(Error::WrongWindow);
        }
        let view = View {
            revision: self.clock.revision(),
            side: [Axis, Commonwealth][i],
            phasing: self.phasing,
            own: self.forces[i].clone(),
            targets: self.players[1 - i].targets(),
            own_plot: self.players[i].plot(),
            announcements: self.announced,
        };
        Ok(Seat {
            player: &mut self.players[i],
            view,
        })
    }

    /// Public release of both targets and pre-loss Actual Barrage Points.
    pub fn settle(&mut self) -> Result<[Announcement; 2], Error> {
        if self.announced.is_some() {
            return Err(Error::WrongWindow);
        }
        let pair = [
            self.players[0].announce(Axis).map_err(Error::Plot)?,
            self.players[1]
                .announce(Commonwealth)
                .map_err(Error::Plot)?,
        ];
        self.announced = Some(pair);
        Ok(pair)
    }

    pub fn resolve(&mut self, dice: [[u8; 2]; 2]) -> Result<Settlement, Error> {
        if self.clock.required() != Required::Host(Work::Barrage) {
            return Err(Error::WrongWindow);
        }
        let pair = self.announced.ok_or(Error::WrongWindow)?;
        let mut shots = [
            fire::lookup(pair[0], Cover::Clear, dice[0]).map_err(Error::Fire)?,
            fire::lookup(pair[1], Cover::Clear, dice[1]).map_err(Error::Fire)?,
        ];
        let actual_points = pair[usize::from(self.phasing == Commonwealth)]
            .actual_points
            .into();
        let held_off = self.purpose == Purpose::HoldingOff
            && contact::satisfies(
                Attack::HoldingOff { actual_points },
                &[Defender::NonGunBattalion, Defender::Gun],
            )
            .map_err(|_| Error::Unsupported)?;
        let mut next = *self.clock;
        next.complete(next.revision(), Work::Barrage)
            .map_err(|_| Error::WrongWindow)?;
        self.reserved[0].receive(&mut shots[1]);
        self.reserved[1].receive(&mut shots[0]);
        std::mem::swap(self.forces, &mut self.reserved);
        *self.clock = next;
        Ok(Settlement { shots, held_off })
    }
}

#[cfg(test)]
mod tests;
