//! §64 opening, §48 V.H.3.d through J or the second H.2 window.
//! See fixtures/opening-repeat.md. The authenticated host retains the
//! settled reply, both original setup streams, certifications and outcomes.
//! Bind one game externally. Only View and Seat go to a policy.
//!
//! One continuous motorized move via the track, then unmarked Clear.
//! C3721 transit only (disputed village stopping limit). No C3820 order
//! until directional control, ammunition and Reaction are adjudicated.
//! No J work, second combat, patrol ruling or general repeat permission.

pub mod frontier;
pub mod handover;

use super::*;
use crate::{
    allowance::Action as Spend,
    halfaya, movement,
    opening_move::{self as opening, settlement, TruckFinding},
    setup::{first_line, strength::Duty},
    trucks::Truck,
};

pub const ROUTE: [&str; 3] = ["C3821", "C3721", "C3720"];

/// Trusted local findings, independent of each outside-work certification.
/// Keep local deployments fixed except for the recorded moves, including
/// 1 Libyan present as a combat unit at C4020 since the first H.1. No local
/// combat, changes of load, duties, strength, weather, orders or reserves.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Facts {
    pub quiet_and_unchanged: bool,
    /// No additional traffic or site at C3720 or C3721, no enemies,
    /// mines, contact, control or Reaction on the approach. Both movers
    /// remain otherwise eligible. First-line access as in opening-funding.
    pub clear_route: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Repeat,
    Finish,
    /// One whole parent including its attached points. No intermediate stop.
    Move(Parent),
    /// Close local orders. The host still has to certify the rest of H.1.
    Done,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Order {
    pub revision: u64,
    /// Multiple independent departures can share the same H.1 clock.
    pub occupancy_revision: u64,
    pub action: Action,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Command {
    Certified(Step),
    Ordered(Side, Order),
}

/// Private §8.23 evidence at the end of a specific H.1. An occupied
/// combat hex suffices even when no individual physical front is resolved.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Finish {
    pub step: Step,
    pub parent: Parent,
    pub hex: String,
    pub enemies: Vec<String>,
    /// Keep the separately deployed battalion distinct even where the
    /// division independently qualifies at the same location.
    pub separate_vi: Option<Counter>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Stop {
    pub parent: Parent,
    pub fuel: u32,
    pub trucks: Vec<TruckFinding>,
    pub after: opening::View,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Continuation<'s> {
    reply: Reply<'s>,
    assignments: Vec<(Side, first_line::Order)>,
    duties: Vec<(Side, Duty)>,
    facts: Facts,
    clock: FullClock,
    history: Vec<Step>,
    commands: Vec<Command>,
    finishes: Vec<Finish>,
    stops: Vec<Stop>,
    own: opening::View,
    restriction: Option<Combat>,
    done: bool,
}

pub struct Seat<'a, 's> {
    host: &'a mut Continuation<'s>,
    clock: &'a mut FullClock,
}

fn separated(a: &str, b: &str) -> bool {
    a != b && CampaignBoard::atlas().adjacent(a, b) == Ok(false)
}

impl<'s> Continuation<'s> {
    /// Consume the accepted H.3.c state. Supply the original Commonwealth
    /// ledgers (not inferred assignments with the same final totals).
    pub fn open(
        reply: Reply<'s>,
        clock: &FullClock,
        ledger: &FirstLineLedger,
        strength: &OpeningStrength,
        facts: Facts,
    ) -> Result<Self, Error> {
        if *clock != reply.clock || clock.view().required != Required::Joint(Work::ForceAssignment)
        {
            return Err(Error::WrongWindow);
        }
        let effect = reply.effect.ok_or(Error::WrongWindow)?;
        if !facts.quiet_and_unchanged || !facts.clear_route {
            return Err(Error::Unconfirmed);
        }
        let journal = &reply.movement;
        let mut own = journal.live().clone();
        let profile = strength.completed().ok_or(Error::InvalidSetup)?;
        let assigned = &ledger.completed().ok_or(Error::InvalidSetup)?.assigned;
        for (parent, battalion) in [(Parent::Rnf, profile.rnf), (Parent::Rha, profile.rha)] {
            let unit = own.unit(parent);
            if own.hex(parent) != Some(ROUTE[0])
                || !unit.motorized
                || unit.front != battalion.front
                || assigned.get(unit.front) != Some(&unit.assigned)
                || battalion.assigned != unit.assigned
                || battalion.travel.map(|t| t.carrying) != Some(unit.carrying_rnf)
            {
                return Err(Error::InvalidSetup);
            }
        }
        // §9.33. Both already paid the track entry. The accepted stop
        // checked all traffic there. Crossing back must not add a new user
        // at the origin. No bypasses or other local traffic in this packet.
        if journal.movement.order.approach != opening::Approach::Track
            || !journal.movement.facts.destination.is_empty()
            || !matches!(
                Geography::atlas().side(ROUTE[1], ROUTE[2]),
                Ok(Features::CheckedAbsent)
            )
            || !matches!(Geography::atlas().hex(ROUTE[2]), Ok(h) if h.points() == Features::CheckedAbsent)
        {
            return Err(Error::InvalidSetup);
        }
        own.occupancy.hexes.push(occupancy::Hex {
            id: ROUTE[2].into(),
            terrain: Terrain::Clear,
            site: AirSite::None,
        });
        let mut host = Self {
            history: reply.history.clone(),
            assignments: ledger.journal().to_vec(),
            duties: strength.journal().to_vec(),
            facts,
            clock: *clock,
            commands: vec![],
            finishes: vec![],
            stops: vec![],
            own,
            restriction: effect.restriction,
            done: false,
            reply,
        };
        host.finishes = host.witnesses(host.reply.movement.movement.step, true)?;
        Ok(host)
    }

    // §§8.23, 60.31, September 020. The first observation uses the
    // original C3920 stack, before VI's H.3.c decision. C4020 remains
    // occupied by 1 Libyan. Later observations use actual local positions.
    fn witnesses(&self, step: Step, first: bool) -> Result<Vec<Finish>, Error> {
        let separate_vi = self
            .reply
            .start
            .deployment
            .separate_foot()
            .and_then(|r| r.front());
        let mut enemies = vec!["C4020"];
        if first {
            enemies.push(self.reply.start.deployment.map_stack().hex);
            enemies.push(TO); // Aresca
        } else {
            enemies.extend(
                self.reply
                    .axis
                    .occupancy
                    .members
                    .iter()
                    .map(|m| m.hex.as_str()),
            );
        }
        enemies.sort_unstable();
        enemies.dedup();
        if enemies
            .iter()
            .any(|enemy| ROUTE.iter().any(|hex| !separated(hex, enemy)))
        {
            return Err(Error::InvalidSetup);
        }
        let board = CampaignBoard::atlas();
        [Parent::Rnf, Parent::Rha]
            .into_iter()
            .map(|parent| {
                let hex = self.own.hex(parent).ok_or(Error::InvalidSetup)?;
                let neighbors: Vec<_> = board
                    .neighbors(hex)
                    .map_err(|_| Error::InvalidSetup)?
                    .collect();
                let enemies: Vec<_> = enemies
                    .iter()
                    .filter(|enemy| {
                        neighbors
                            .iter()
                            .any(|(_, via)| board.adjacent(via.id, enemy) == Ok(true))
                    })
                    .map(|id| id.to_string())
                    .collect();
                let separate_vi = separate_vi.and_then(|front| {
                    let position = if first {
                        FROM
                    } else {
                        &self
                            .reply
                            .axis
                            .occupancy
                            .members
                            .iter()
                            .find(|m| m.id == front)?
                            .hex
                    };
                    enemies.iter().any(|id| id == position).then(|| Counter {
                        front: front.into(),
                        hex: position.into(),
                    })
                });
                Ok(Finish {
                    step,
                    parent,
                    hex: hex.into(),
                    enemies,
                    separate_vi,
                })
            })
            .collect()
    }

    pub fn history(&self) -> &[Step] {
        &self.history
    }
    pub fn commands(&self) -> &[Command] {
        &self.commands
    }
    pub fn finishes(&self) -> &[Finish] {
        &self.finishes
    }
    pub fn stops(&self) -> &[Stop] {
        &self.stops
    }
    /// Private historical evidence. The current §13.28 restriction is in
    /// the Axis view and expires at the end of this Close Assault step.
    pub fn reply(&self) -> &Reply<'s> {
        &self.reply
    }

    pub fn view(&self, clock: &FullClock, actor: Side) -> Option<View<'_>> {
        if *clock != self.clock {
            return None;
        }
        let mut view = self.reply.view(&self.reply.clock, actor)?;
        view.clock = clock.view();
        if let Some(axis) = &mut view.axis {
            axis.restriction = self.restriction;
        }
        if actor == Commonwealth {
            view.commonwealth = Some(&self.own);
        }
        for counter in &mut view.counters {
            if let Some(m) = self
                .own
                .occupancy
                .members
                .iter()
                .find(|m| m.id == counter.front)
            {
                counter.hex.clone_from(&m.hex);
            }
        }
        Some(view)
    }

    pub fn seat<'a>(&'a mut self, clock: &'a mut FullClock, actor: Side) -> Option<Seat<'a, 's>> {
        if actor != Commonwealth
            || *clock != self.clock
            || self.done
            || !matches!(
                clock.view().required,
                Required::ChooseCycle(Commonwealth) | Required::Host(Work::Movement { .. })
            )
        {
            return None;
        }
        Some(Seat { host: self, clock })
    }

    fn advance(&mut self, clock: &mut FullClock, step: Step) -> Result<(), Error> {
        if *clock != self.clock {
            return Err(Error::WrongWindow);
        }
        clock
            .apply(step.0, step.1)
            .map_err(|_| Error::WrongWindow)?;
        self.clock = *clock;
        self.history.push(step);
        Ok(())
    }

    /// Authenticate each joint seal separately. Certify private assignments,
    /// simultaneous fire, losses, assaults and releases at their own windows.
    /// No inferred local plot, attack, casualty, release or dice. H.1 needs
    /// both the owner's Done and confirmation of all outside movement.
    pub fn certify(
        &mut self,
        clock: &mut FullClock,
        step: Step,
        complete: bool,
    ) -> Result<(), Error> {
        if !complete {
            return Err(Error::Unconfirmed);
        }
        let finish = match step.1 {
            Input::Seal(_, Work::ForceAssignment | Work::AntiArmorFire)
            | Input::Complete(Work::AntiArmorLosses | Work::CloseAssault | Work::ReserveRelease) => {
                None
            }
            Input::Complete(Work::Movement { .. }) if self.done => {
                Some(self.witnesses(step, false)?)
            }
            _ => return Err(Error::WrongWindow),
        };
        self.advance(clock, step)?;
        if step.1 == Input::Complete(Work::CloseAssault) {
            self.restriction = None;
        }
        if let Some(finish) = finish {
            self.finishes.extend(finish);
            self.own.revision = clock.view().revision;
        }
        self.commands.push(Command::Certified(step));
        Ok(())
    }

    fn stop(&self, parent: Parent) -> Result<Stop, Reject> {
        if self.own.hex(parent) != Some(ROUTE[0])
            || !self
                .finishes
                .iter()
                .any(|f| f.parent == parent && !f.enemies.is_empty())
        {
            return Err(Reject);
        }
        let mut after = self.own.clone();
        let mut unit = *after.unit(parent);
        let order = occupancy::Order {
            expected_revision: after.occupancy.revision,
            members: vec![unit.front.into()],
            origin: ROUTE[0].into(),
            entries: vec![
                occupancy::Entry {
                    hex: ROUTE[1].into(),
                    route: Route::MotorizedTrack,
                },
                occupancy::Entry {
                    hex: ROUTE[2].into(),
                    route: Route::NoClaim,
                },
            ],
        };
        after.occupancy.check(&order).map_err(|_| Reject)?;
        // §§6.17, 8.37 note 8, 49.13–18, 52.42, 53.24. One fresh bill
        // for both entries. Water already issued for these same users.
        let mut entries = Vec::with_capacity(ROUTE.len() - 1);
        let cost = halfaya::price(&ROUTE, |cp| {
            entries.push(cp);
            Ok(())
        })
        .map_err(|_| Reject)?;
        let guns = if parent == Parent::Rha { unit.toe } else { 0 };
        let vehicles = guns + unit.assigned.light + unit.assigned.medium;
        let fuel = movement::quote(&entries, 1, vehicles.into())
            .map_err(|_| Reject)?
            .fuel;
        let mut source = after.fuel.ok_or(Reject)?;
        if after.hex(source.parent) != Some(ROUTE[0]) || unit.water_required > unit.water_issued {
            return Err(Reject);
        }
        source.points = source.points.checked_sub(fuel).ok_or(Reject)?;
        after.fuel = Some(source);
        unit.spent_fp = unit.spent_fp.checked_add(fuel).ok_or(Reject)?;
        let mut trucks = vec![];
        for cp in entries.into_iter().map(u32::from) {
            unit.allowance = unit
                .allowance
                .spend(Spend::OwnVoluntaryMove, cp)
                .map_err(|_| Reject)?;
            for group in [&mut unit.lights, &mut unit.mediums].into_iter().flatten() {
                group.allowance = group
                    .allowance
                    .spend(Spend::OwnVoluntaryMove, cp)
                    .map_err(|_| Reject)?;
            }
        }
        // §§21.25–27, 54.2 ‡. One check at cessation. truck_stop adds
        // the Light penalty for the final entry, add the track entry here.
        for (size, group) in [
            (Truck::Light, &mut unit.lights),
            (Truck::Medium, &mut unit.mediums),
        ] {
            if let Some(group) = group {
                let mut base = cost;
                if size == Truck::Light {
                    base.half_bp += 2;
                }
                let (stage, reason) =
                    settlement::truck_stop(group.stage, size, base).map_err(|_| Reject)?;
                group.stage = stage;
                trucks.push(TruckFinding {
                    parent,
                    size,
                    points: stage.mobile(),
                    half_bp: stage.half_bp(),
                    reason,
                });
            }
        }
        let member = after
            .occupancy
            .members
            .iter_mut()
            .find(|m| m.id == unit.front)
            .ok_or(Reject)?;
        member.hex = ROUTE[2].into();
        member.occupant.position = Position::OffRoute;
        after.occupancy.revision = after.occupancy.revision.checked_add(1).ok_or(Reject)?;
        match parent {
            Parent::Rnf => after.rnf = unit,
            Parent::Rha => after.rha = unit,
        }
        Ok(Stop {
            parent,
            fuel,
            trucks,
            after,
        })
    }
}

impl Seat<'_, '_> {
    pub fn view(&self) -> View<'_> {
        self.host
            .view(self.clock, Commonwealth)
            .expect("exclusive Commonwealth seat")
    }

    /// Owner-only feasibility for the next departure along ROUTE, either
    /// before deciding to repeat or within that repeat. Recheck after every
    /// move. No other units or enemy eligibility can be queried here.
    pub fn can_move(&self, parent: Parent) -> bool {
        !self.host.done
            && matches!(
                self.clock.view().required,
                Required::ChooseCycle(Commonwealth) | Required::Host(Work::Movement { .. })
            )
            && self.host.stop(parent).is_ok()
    }

    pub fn submit(&mut self, order: Order) -> Result<(), Reject> {
        let host = &mut self.host;
        if host.done
            || order.revision != self.clock.view().revision
            || order.occupancy_revision != host.own.occupancy.revision
        {
            return Err(Reject);
        }
        match (self.clock.view().required, order.action) {
            (Required::ChooseCycle(Commonwealth), Action::Repeat | Action::Finish) => {
                let choice = if order.action == Action::Repeat {
                    full_clock::Decision::Repeat
                } else {
                    full_clock::Decision::Finish
                };
                host.advance(
                    self.clock,
                    (order.revision, Input::Decide(Commonwealth, choice)),
                )
                .map_err(|_| Reject)?;
                host.own.revision = self.clock.view().revision;
                host.own.closed = order.action == Action::Finish;
            }
            (Required::Host(Work::Movement { .. }), Action::Move(parent)) => {
                let stop = host.stop(parent)?;
                host.own = stop.after.clone();
                host.stops.push(stop);
            }
            (Required::Host(Work::Movement { .. }), Action::Done) => {
                host.done = true;
                host.own.closed = true;
            }
            _ => return Err(Reject),
        }
        host.commands.push(Command::Ordered(Commonwealth, order));
        Ok(())
    }
}

/// Independent authenticated inputs. Verify against the retained host
/// before resuming, including the complete outcome of every accepted stop.
/// The terminal clock alone cannot authenticate coincident seal orders,
/// alternative assignments, or individual decisions inside one H.1.
pub struct Replay<'a, 's> {
    pub reply: super::Replay<'a, 's>,
    pub facts: Facts,
    pub commands: &'a [Command],
    pub terminal: &'a FullClock,
}

impl<'s> Replay<'_, 's> {
    pub fn recover(&self, retained: &Continuation<'_>) -> Result<Continuation<'s>, Error> {
        let mismatch = Error::ReplayMismatch;
        let reply = self.reply.rebuild()?;
        let mut clock = *self.reply.terminal;
        let mut host = Continuation::open(
            reply,
            &clock,
            self.reply.ledger,
            self.reply.strength,
            self.facts,
        )?;
        for &command in self.commands {
            match command {
                Command::Certified(step) => host.certify(&mut clock, step, true)?,
                Command::Ordered(actor, order) => host
                    .seat(&mut clock, actor)
                    .ok_or(mismatch)?
                    .submit(order)
                    .map_err(|_| mismatch)?,
            }
        }
        if clock != *self.terminal || host != *retained {
            return Err(mismatch);
        }
        Ok(host)
    }
}

#[cfg(test)]
mod tests;
