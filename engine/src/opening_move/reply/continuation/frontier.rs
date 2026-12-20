//! First solo C3821 → C3820 attempt in §64 GT1 Stage 1, §48 V.H.1 repeat.
//! See fixtures/frontier-ammo.md and opening-repeat.md. This is a private
//! entry ruling only. Separate host settlement in [arrival] pays the move
//! and opens the §8.51 check. No roll, combat, surrender (September 100),
//! ammunition expenditure or clock change in either step.
//! The host authenticates the game and archives independently and must
//! retain this one-shot branch. Never give a policy the host or its finding.

pub mod arrival;

use super::*;
use crate::{
    ammo::{Assault, Fire},
    libyan_supply as italy,
    opening_move::ammunition as ammo,
};

pub const TARGET: &str = "C3820";

/// Conditional §10.21 finding for **C3920 into C3820 only**. No reverse
/// finding, crossing price or permission follows from this certificate.
/// The assessed blue bars by themselves support only Unknown. For paid
/// entry the certificate must apply to every present front at C3920.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Projection {
    Unknown,
    BorderAndMayEnter,
    Escarpment,
    CannotEnter,
}

/// Host-certified Commonwealth presence at TARGET (§§54.12, 60.44).
/// Real requires independently verified placement in Egypt and current
/// balance after all claims. No draw from it is made or made available.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dump {
    Unknown,
    Absent,
    Dummy,
    Real { remaining: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facts {
    pub projection: Projection,
    pub dump: Dump,
    /// Complete quiet patch except the recorded history and above dump.
    /// Empty target, no mines, works, sites, other control or interference.
    /// Intact units, IX still attached, no other ammunition or intervening
    /// use, loss, issue or allocation. Both parents otherwise eligible.
    pub unchanged: bool,
    /// Effective division cohesion now, distinct from VI's own ledger.
    pub division_cohesion: Option<i32>,
}

/// Original host records. Neither supply stream can be replaced by totals
/// or synthesized from a later owner view. Missing archives cannot open.
#[derive(Clone, Copy)]
pub struct Archive<'a, 's> {
    pub events: &'a [ammo::Event],
    pub first_stop: &'a ammo::View,
    pub italian_order: &'a italy::Journal,
    pub closed: &'a italy::Closed<'s>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    pub revision: u64,
    pub occupancy_revision: u64,
    pub parent: Parent,
}

#[derive(Debug, PartialEq, Eq)]
pub struct View<'a> {
    pub repeat: super::super::View<'a>,
    /// Frozen H.1 archive. Both locations are verified still current.
    pub first_stop: Option<&'a ammo::View>,
    /// VI's personal balance belongs to its actual front in repeat.
    pub italian: Option<italy::View>,
    pub own_dump: Option<Dump>,
}

/// Owner-only departure estimate, using the same segment fuel convention
/// as opening-repeat. No projection, clearance or enemy-dependent signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quote {
    pub half_cp: u16,
    pub fuel: u32,
    pub issued: u32,
    pub aboard: u32,
    /// Remains at C3821. Even same-hex access (§§50.15–17 vs 53.11)
    /// cannot make this a travelling escort or a new free C.6 issue.
    pub other_parent_aboard: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    None,
    Projects,
    UnresolvedTerrain,
    UnresolvedStrength,
}

/// Host only. Even a favorable ruling requires a separate arrival and
/// §8.51–56 inquiry before another move. A single leader has one SP and
/// cannot project back. Neither leader outspeeds IX by six. No assault
/// announcement, detachment (§19.44), payer, shell, path or roll assumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    DepartureUnavailable,
    UnresolvedControl,
    /// Unverified presence, or literal real dump vs usable stock.
    UnresolvedDump,
    /// Positive stock vs enough for one use (§§50.12–14).
    ResidualPoint,
    DryLeaderBarred,
    RequiresReactionCheck {
        mandatory_stop: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Finding {
    pub order: Order,
    pub quote: Option<Quote>,
    pub control: Control,
    pub entry: Entry,
    /// Geography only. A stacked foot VI still raises §8.53a. A departed
    /// VI is neither a responder nor a source of strength at C3920.
    pub vi_adjacent: bool,
    pub retained_issued: u32,
    pub vi_issued_here: u32,
    pub unallocated: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Frontier<'s> {
    repeat: Continuation<'s>,
    events: Vec<ammo::Event>,
    first_stop: ammo::View,
    closed: italy::Closed<'s>,
    facts: Facts,
    attempt: Option<Finding>,
}

pub struct Seat<'a, 's>(&'a mut Frontier<'s>);

impl<'s> Frontier<'s> {
    /// Rebuild and compare the original continuation before branching.
    /// This freezes its exact command sequence including the Repeat order.
    pub fn open(
        original: &Continuation<'_>,
        replay: &super::Replay<'_, 's>,
        archive: Archive<'_, '_>,
        facts: Facts,
    ) -> Result<Self, Error> {
        let repeat = replay.recover(original)?;
        let v = repeat.clock.view();
        if v.cycle != Some(2)
            || v.phasing != Some(Commonwealth)
            || v.required != Required::Host(Work::Movement { reacting: Axis })
            || !matches!(
                repeat.commands.last(),
                Some(Command::Ordered(
                    Commonwealth,
                    super::Order {
                        action: Action::Repeat,
                        ..
                    }
                ))
            )
            || repeat.done
            || !repeat.stops.is_empty()
            || repeat.restriction.is_some()
        {
            return Err(Error::WrongWindow);
        }
        if !facts.unchanged || matches!(facts.dump, Dump::Real { remaining: 501.. }) {
            return Err(Error::Unconfirmed);
        }

        let r = &replay.reply;
        let movement = &r.movement.movement;
        let mismatch = Error::ReplayMismatch;
        let end = r
            .history
            .iter()
            .position(|step| step == &movement.step)
            .ok_or(mismatch)?;
        let prefix = &r.history[..end];
        let steps = archive.events.iter().filter_map(|e| match e {
            ammo::Event::Clock(rev, input) => Some((*rev, *input)),
            _ => None,
        });
        if !steps.eq(prefix.iter().copied())
            || !matches!(archive.events.last(), Some(ammo::Event::Stop(record)) if **record == *movement)
        {
            return Err(mismatch);
        }
        let mut stop = movement.opening;
        stop.apply(movement.step.0, movement.step.1)
            .map_err(|_| mismatch)?;
        let mut supply = ammo::Ammunition::replay(
            ammo::Start {
                setup: r.setup,
                ledger: r.ledger,
                strength: r.strength,
                facts: &movement.facts,
            },
            &FullClock::new(r.start.rules),
            archive.events,
            &stop,
        )?;
        let first_stop = supply
            .seat(&stop, Commonwealth)
            .ok_or(mismatch)?
            .view()
            .clone();
        if first_stop != *archive.first_stop
            || first_stop.personal.is_none()
            || first_stop.lights.is_none()
            || [Parent::Rnf, Parent::Rha]
                .iter()
                .any(|&p| first_stop.hex(p) != ROUTE[0] || repeat.own.hex(p) != Some(ROUTE[0]))
        {
            return Err(mismatch);
        }
        let closed = italy::Ledger::replay(
            r.start.deployment,
            r.start.rules,
            archive.closed.audit().opening,
            archive.italian_order,
            &movement.opening,
            prefix,
        )
        .map_err(|_| mismatch)?;
        if closed != *archive.closed
            || r.facts.supply.as_ref() != Some(&closed.evidence().map_err(|_| mismatch)?)
        {
            return Err(mismatch);
        }
        let axis = &repeat.reply.axis;
        let foot = repeat.reply.settled.as_ref().ok_or(mismatch)?.after;
        let at = |id: &str| {
            axis.occupancy
                .members
                .iter()
                .find(|m| m.id == id)
                .map(|m| m.hex.as_str())
        };
        if at(axis.truck_recipient) != Some(FROM)
            || !matches!(at(foot.front), Some(FROM | TO))
            || foot.ammo != closed.audit().after.personal[italy::VI]
            || !matches!(Geography::atlas().side(FROM, TARGET), Ok(Features::Assessed(s)) if s.uncertain && s.marks == ["blue_bars", "border"])
            || !matches!(
                Geography::atlas().side(ROUTE[0], TARGET),
                Ok(Features::CheckedAbsent)
            )
            || !matches!(Geography::atlas().hex(TARGET), Ok(h) if h.fill == Fill::CheckedClear && h.points() == Features::CheckedAbsent)
            || !separated(TO, TARGET)
        {
            return Err(mismatch);
        }
        Ok(Self {
            repeat,
            events: archive.events.to_vec(),
            first_stop,
            closed,
            facts,
            attempt: None,
        })
    }

    pub fn view(&self, clock: &FullClock, actor: Side) -> Option<View<'_>> {
        Some(View {
            repeat: self.repeat.view(clock, actor)?,
            first_stop: (actor == Commonwealth).then_some(&self.first_stop),
            italian: self.closed.view(actor),
            own_dump: (actor == Commonwealth).then_some(self.facts.dump),
        })
    }

    pub fn seat(&mut self, clock: &FullClock, actor: Side) -> Option<Seat<'_, 's>> {
        (actor == Commonwealth && *clock == self.repeat.clock && self.attempt.is_none())
            .then_some(Seat(self))
    }

    /// Private referee record, including denials. No §10.16 trigger yet.
    pub fn finding(&self) -> Option<Finding> {
        self.attempt
    }

    fn quote(&self, parent: Parent) -> Option<Quote> {
        self.prepare(parent).map(|(quote, _)| quote)
    }

    // One staged transaction for both the owner estimate and the private
    // commit. No enemy, authority or Reaction facts enter the estimate.
    fn prepare(&self, parent: Parent) -> Option<(Quote, Stop)> {
        let own = &self.repeat.own;
        let mut unit = *own.unit(parent);
        if !self.repeat.finishes.iter().any(|f| {
            f.step == self.repeat.reply.movement.movement.step
                && f.parent == parent
                && f.hex == ROUTE[0]
                && !f.enemies.is_empty()
        }) || unit.water_required > unit.water_issued
        {
            return None;
        }
        let mut after = own.clone();
        let board = &mut after.occupancy;
        board.hexes.push(occupancy::Hex {
            id: TARGET.into(),
            terrain: Terrain::Clear,
            site: AirSite::None,
        });
        board
            .check(&occupancy::Order {
                expected_revision: board.revision,
                members: vec![unit.front.into()],
                origin: ROUTE[0].into(),
                entries: vec![occupancy::Entry {
                    hex: TARGET.into(),
                    route: Route::NoClaim,
                }],
            })
            .ok()?;
        let cost = halfaya::quote(&[ROUTE[0], TARGET]).ok()?;
        let cp = u32::from(cost.half_cp);
        let guns = if parent == Parent::Rha { unit.toe } else { 0 };
        let vehicles = guns + unit.assigned.light + unit.assigned.medium;
        let fuel = movement::quote(&[cost.half_cp], 1, vehicles.into())
            .ok()?
            .fuel;
        let mut source = own.fuel?;
        if own.hex(source.parent) != Some(ROUTE[0]) {
            return None;
        }
        // §§49.13–18, 53.24 and September 096–098. Fresh whole group
        // at C3821, same-hex first-line access as on the first order.
        source.points = source.points.checked_sub(fuel)?;
        after.fuel = Some(source);
        unit.spent_fp = unit.spent_fp.checked_add(fuel)?;
        unit.allowance = unit.allowance.spend(Spend::OwnVoluntaryMove, cp).ok()?;
        let mut trucks = vec![];
        for (group, size) in [
            (&mut unit.lights, Truck::Light),
            (&mut unit.mediums, Truck::Medium),
        ] {
            if let Some(group) = group {
                group.allowance = group.allowance.spend(Spend::OwnVoluntaryMove, cp).ok()?;
                // §§21.11–33, 54.2 ‡. Add one Light penalty and carry
                // the first stop's actual BP. No intrinsic gun check.
                let (stage, reason) = settlement::truck_stop(group.stage, size, cost).ok()?;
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
        let member = board.members.iter_mut().find(|m| m.id == unit.front)?;
        member.hex = TARGET.into();
        member.occupant.position = Position::OffRoute;
        board.revision = board.revision.checked_add(1)?;
        match parent {
            Parent::Rnf => after.rnf = unit,
            Parent::Rha => after.rha = unit,
        }
        let personal = self.first_stop.personal?;
        let toes = match parent {
            Parent::Rnf => personal.rnf.as_slice(),
            Parent::Rha => personal.rha.as_slice(),
        };
        let lights = self.first_stop.lights?;
        let cargo = |p| {
            lights
                .iter()
                .filter(|l| l.parent == p)
                .map(|l| l.points)
                .sum()
        };
        let quote = Quote {
            half_cp: cost.half_cp,
            fuel,
            issued: toes.iter().flatten().copied().map(u32::from).sum(),
            aboard: cargo(parent),
            other_parent_aboard: cargo(parent.other()),
        };
        Some((
            quote,
            Stop {
                parent,
                fuel,
                trucks,
                after,
            },
        ))
    }

    fn judge(&self, order: Order) -> Finding {
        let reply = &self.repeat.reply;
        let foot = reply.settled.as_ref().expect("verified VI").after;
        let vi_adjacent = reply
            .axis
            .occupancy
            .members
            .iter()
            .any(|m| m.id == foot.front && m.hex == FROM);
        let stock = self.closed.audit().after;
        let retained_issued = stock.retained();
        let vi_issued_here = if vi_adjacent { foot.ammo } else { 0 };
        let unallocated = stock.cargo.ammo.iter().sum();
        // §§10.11–15, 50.12–17, September 101. Five-SP division at
        // C3920. Each paid x TOE contributes one raw. A dry division
        // with only VI armed cannot reach ten. Do not allocate truck
        // stock or silently promote partial issues to whole ratings.
        let vi_raw = if foot.defense() == foot_supply::Defense::Full {
            vi_issued_here
        } else {
            0
        };
        let control = match (self.facts.projection, self.facts.division_cohesion) {
            (Projection::Escarpment | Projection::CannotEnter, _) | (_, Some(..=-26)) => {
                Control::None
            }
            _ if retained_issued + unallocated == 0 => Control::None,
            (_, None) => Control::UnresolvedStrength,
            _ if retained_issued + vi_raw < 10 => Control::UnresolvedStrength,
            (Projection::Unknown, _) => Control::UnresolvedTerrain,
            (Projection::BorderAndMayEnter, _) => Control::Projects,
        };
        let quote = self.quote(order.parent);
        let entry = match (quote, control) {
            (None, _) => Entry::DepartureUnavailable,
            (_, Control::UnresolvedStrength | Control::UnresolvedTerrain) => {
                Entry::UnresolvedControl
            }
            (_, Control::None) => Entry::RequiresReactionCheck {
                mandatory_stop: false,
            },
            (Some(q), Control::Projects) => self.controlled(q, order.parent),
        };
        Finding {
            order,
            quote,
            control,
            entry,
            vi_adjacent,
            retained_issued,
            vi_issued_here,
            unallocated,
        }
    }

    fn controlled(&self, q: Quote, parent: Parent) -> Entry {
        // Every positive personal issue covers one complete use on its
        // own TOE. No pooling or combat expenditure (§§50.12–17).
        let class = if parent == Parent::Rnf {
            Assault::MachineGunInfantry
        } else {
            Assault::Gun
        };
        let rate = Fire::CloseAssault(class).rate();
        let supported = Entry::RequiresReactionCheck {
            mandatory_stop: true,
        };
        if q.issued > 0 || q.aboard >= rate {
            return supported;
        }
        match self.facts.dump {
            Dump::Real { remaining } if remaining >= rate => supported,
            Dump::Unknown | Dump::Real { .. } => Entry::UnresolvedDump,
            Dump::Absent | Dump::Dummy if q.aboard > 0 => Entry::ResidualPoint,
            Dump::Absent | Dump::Dummy => Entry::DryLeaderBarred,
        }
    }
}

impl Seat<'_, '_> {
    pub fn view(&self) -> View<'_> {
        self.0
            .view(&self.0.repeat.clock, Commonwealth)
            .expect("bound seat")
    }
    pub fn quote(&self, parent: Parent) -> Option<Quote> {
        self.0.quote(parent)
    }

    /// Ok acknowledges receipt only, identically for *all* current orders.
    /// No control oracle from success, retries or a changed public view.
    pub fn submit(&mut self, order: Order) -> Result<(), Reject> {
        let host = &mut self.0;
        if host.attempt.is_some()
            || order.revision != host.repeat.clock.view().revision
            || order.occupancy_revision != host.repeat.own.occupancy.revision
        {
            return Err(Reject);
        }
        host.attempt = Some(host.judge(order));
        Ok(())
    }
}

pub struct Replay<'a, 's> {
    pub repeat: super::Replay<'a, 's>,
    pub archive: Archive<'a, 's>,
    pub facts: Facts,
    pub attempt: Option<(Side, Order)>,
}

impl<'s> Replay<'_, 's> {
    pub fn recover(&self, retained: &Frontier<'_>) -> Result<Frontier<'s>, Error> {
        let mut host = Frontier::open(&retained.repeat, &self.repeat, self.archive, self.facts)?;
        if let Some((actor, order)) = self.attempt {
            host.seat(self.repeat.terminal, actor)
                .ok_or(Error::ReplayMismatch)?
                .submit(order)
                .map_err(|_| Error::ReplayMismatch)?;
        }
        if host != *retained {
            return Err(Error::ReplayMismatch);
        }
        Ok(host)
    }
}

#[cfg(test)]
mod tests;
