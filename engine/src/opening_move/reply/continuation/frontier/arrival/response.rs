//! Single paid §64 entry during repeated §48 V.H.1. See
//! fixtures/frontier-reaction.md. The host consumes one Arrival, keeps
//! this branch and authenticates game and side externally. Policies get
//! only Seat/View. No clock tick, follower, H.2 seal or combat here.
//!
//! Submit the mover's declaration first. Review the actual trigger, then
//! collect an Axis order if eligible. A separate host settlement publishes
//! the result identically for a decline and a certified absence of options.
//! Retain the original archives, clearance, opening rulings and events for
//! recovery. Never use a historical Arrival as another balance.

use super::*;
use crate::{
    allowance::Allowance,
    breakdown,
    setup::tank_command::{Reading, TankCommand},
    stacking::{self, Timing as Instant},
};

mod track;

/// Public terrain ruling for an attack from C3820, independent of the
/// opposite §10.21 projection. Withhold on unresolved blue bars.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rulings {
    pub aresca: Reading,
    pub assault: Crossing,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Crossing {
    BorderOnly,
    Prohibited,
    Unknown,
}

/// §19.44 vs §8.56 and §6.3 p96. Both debit variants leave the
/// parent stationary. The both-pay branch requires full §52.42 cover
/// even under the reading extending parent CPA use to every attachment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Detachment {
    OwnerOnly,
    BothPay,
    IxOnly,
    Unresolved,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Foot {
    Barred,
    StackedMayReact,
    Unresolved,
}

/// Host only, for exactly this paid order and the verified Italian board.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Evidence {
    pub entry: super::super::Order,
    pub axis_revision: u64,
    pub detachment: Detachment,
    pub foot: Foot,
    /// No eligible alternative responders (including artillery, groups,
    /// trucks, convoys or the intact division). Check VI separately below.
    pub no_others: bool,
    /// Complete, current occupancy and route traffic. No enemy control
    /// before entry or over C3919, no enemy there, no contact, combat,
    /// mines, restrictions, change of duty, supply or prior IX/parent use.
    /// IX shares the division's present cohesion. Immediate departure
    /// through transient overstack allowed (§§9.31–32). No truck split.
    pub clear: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Declaration {
    Omit,
    AgainstDivision,
    AgainstVi,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Choice {
    Declare(Declaration),
    Hold,
    IxTrack,
}

/// Public entry identity plus the acting side's own board revision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Key {
    pub revision: u64,
    pub occupancy_revision: u64,
    pub leader: Parent,
    pub vi_adjacent: bool,
    pub declaration: Option<Declaration>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Order {
    pub key: Key,
    pub choice: Choice,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Event {
    Ordered(Side, Order),
    Reviewed(Evidence),
    Settled,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Accounts {
    pub division: Allowance,
    pub ix: Allowance,
    pub stage: breakdown::Stage,
    pub fuel_spent: u32,
    pub parent_stopped: bool,
}

#[derive(Debug, Eq, PartialEq)]
pub struct View<'a> {
    pub live: super::View<'a>,
    pub announcement: Option<Declaration>,
    pub accounts: Option<Accounts>,
    pub resumed: bool,
}

/// Private evidence for a later H.1 follower. No re-use of the prior
/// answers as an automatic ruling on a second entrant.
#[derive(Debug)]
pub struct Handoff<'a> {
    pub clock: &'a FullClock,
    pub leader: Parent,
    pub mandatory_stop: bool,
    pub declaration: Declaration,
    pub vi_pinned: bool,
    pub control: ControlEvidence,
    pub axis: &'a AxisState,
    pub italian: italy::View,
    pub accounts: Accounts,
    pub commonwealth: &'a opening::View,
    pub ammunition: &'a ammo::View,
    pub vi: foot_supply::View,
}

/// Post-response evidence at C3920. The raw figure is a lower bound
/// from funded, full-defense infantry only, never a combat allocation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ControlEvidence {
    pub stacking: u32,
    pub funded_raw: u32,
    pub ix_attached: bool,
    pub division_projects: bool,
    pub reverse_control: bool,
}

#[derive(Debug, Eq, PartialEq)]
struct Departure {
    axis: AxisState,
    italian: italy::View,
    accounts: Accounts,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Window<'s> {
    paid: Arrival<'s>,
    rulings: Rulings,
    events: Vec<Event>,
    declaration: Option<Declaration>,
    reviewed: Option<Detachment>,
    response: Option<Choice>,
    control: Option<ControlEvidence>,
    accounts: Accounts,
    moved: Option<Departure>,
}

pub struct Seat<'a, 's> {
    host: &'a mut Window<'s>,
    actor: Side,
}

impl<'s> Window<'s> {
    pub fn open(paid: Arrival<'s>, setup: &Setup, rulings: Rulings) -> Result<Self, Error> {
        let host = &paid.original;
        let reply = &host.repeat.reply;
        let trigger = paid
            .reaction(&host.repeat.clock)
            .ok_or(Error::WrongWindow)?;
        let command = TankCommand::opening(setup, reply.start.deployment, rulings.aresca)
            .map_err(|_| Error::InvalidSetup)?;
        if reply.start.rules.reaction != full_clock::Reaction::NonPhasing
            || !command.one_retained(&reply.facts.extras)
            || !reply.hidden_traffic.is_empty()
            || command
                .view(Axis)
                .map_err(|_| Error::InvalidSetup)?
                .aresca_trucks
                != reply.axis.aresca_trucks
            || trigger.attached_ix.formation != Some("Trvli/LTC")
            || trigger.attached_ix.deployed_toe != Some(9)
            || trigger.attached_ix.toe != Some("9 x CV33")
            || trigger.attached_ix.placement != Placement::Hex(FROM)
            || trigger.division.placement != Placement::Hex(FROM)
            || trigger.leader.allowance.basic_cp() > 20
            || reply.facts.pinned
        {
            return Err(Error::Unconfirmed);
        }
        // §§4.46, 8.54, pp139/172. Actual CV33 rating, not code k.
        // Both §59.2 regiments still count. The additional attachment
        // cannot turn the parent into a shell by departing.
        let cohesion = host.facts.division_cohesion.ok_or(Error::Unconfirmed)?;
        let accounts = Accounts {
            division: Allowance::new(1, 10, cohesion).map_err(|_| Error::Unconfirmed)?,
            ix: Allowance::new(1, 25, cohesion).map_err(|_| Error::Unconfirmed)?,
            stage: breakdown::Stage::new(
                breakdown::Vehicle::TankRightTwo,
                breakdown::Weather::Normal,
                9,
            )
            .map_err(|_| Error::InvalidSetup)?,
            fuel_spent: 0,
            parent_stopped: false,
        };
        Ok(Self {
            paid,
            rulings,
            events: vec![],
            declaration: None,
            reviewed: None,
            response: None,
            control: None,
            accounts,
            moved: None,
        })
    }

    fn clock(&self) -> &FullClock {
        &self.paid.original.repeat.clock
    }
    fn receipt(&self) -> &Receipt {
        self.paid.receipt().expect("paid window")
    }
    fn axis(&self) -> &AxisState {
        &self.paid.original.repeat.reply.axis
    }
    fn finding(&self) -> Finding {
        self.paid.original.attempt.expect("paid entry")
    }

    fn key(&self, actor: Side) -> Key {
        let stop = &self.receipt().stop;
        Key {
            revision: self.clock().view().revision,
            occupancy_revision: if actor == Axis {
                self.axis().occupancy.revision
            } else {
                stop.after.occupancy.revision
            },
            leader: stop.parent,
            vi_adjacent: self.finding().vi_adjacent,
            declaration: self.declaration,
        }
    }

    // §§15.15–16, 15.25, 15.34, 50–52, September 099. Two RNF
    // TOE need four points. Only personal or own travelling stock.
    // Require at least one point per lift truck on hand at the stop.
    // No dismount or implied draw. Six RHA guns would need six ammo
    // for three Forward guns, beyond the two Lights' four-point maximum.
    fn feasible(&self, declaration: Declaration) -> bool {
        if declaration == Declaration::Omit {
            return true;
        }
        let stop = &self.receipt().stop;
        let unit = stop.after.unit(stop.parent);
        let q = self.finding().quote.expect("paid quote");
        stop.parent == Parent::Rnf
            && self.rulings.assault == Crossing::BorderOnly
            && self.paid.original.facts.projection == Projection::BorderAndMayEnter
            && (declaration != Declaration::AgainstVi || self.finding().vi_adjacent)
            && unit.motorized
            && unit.toe == 3
            && unit.water_issued >= unit.water_required
            && unit.allowance.spend(Spend::Assault, 10).is_ok()
            && stop.after.fuel.is_some_and(|f| {
                f.parent == stop.parent && f.points >= u32::from(unit.carrying_rnf.medium)
            })
            && q.issued + q.aboard >= 2 * Fire::CloseAssault(Assault::MachineGunInfantry).rate()
    }

    fn vi_pinned(&self) -> bool {
        let stop = &self.receipt().stop;
        self.declaration == Some(Declaration::AgainstVi)
            && self
                .paid
                .reaction(self.clock())
                .and_then(|r| r.adjacent_vi)
                .is_some_and(|vi| {
                    stop.after.unit(stop.parent).allowance.basic_cp() >= vi.allowance.basic_cp() + 6
                })
    }

    fn can_respond(&self) -> bool {
        matches!(
            self.reviewed,
            Some(Detachment::BothPay | Detachment::IxOnly)
        )
    }

    pub fn seat(&mut self, clock: &FullClock, actor: Side) -> Option<Seat<'_, 's>> {
        let active = match actor {
            Commonwealth => self.declaration.is_none(),
            Axis => self.can_respond() && self.response.is_none(),
        };
        (active && clock == self.clock() && self.control.is_none())
            .then_some(Seat { host: self, actor })
    }

    pub fn view(&self, clock: &FullClock, actor: Side) -> Option<View<'_>> {
        let mut live = self.paid.view(clock, actor)?;
        if let Some(after) = &self.moved {
            let member = after.axis.occupancy.members.last()?;
            live.board.counters.push(Counter {
                front: member.id.clone(),
                hex: member.hex.clone(),
            });
            if let Some(owner) = live.board.axis.as_mut() {
                owner.state = &after.axis;
                live.italian = Some(after.italian);
            }
        }
        Some(View {
            live,
            announcement: self.declaration.filter(|d| *d != Declaration::Omit),
            accounts: (actor == Axis)
                .then_some(self.moved.as_ref().map_or(self.accounts, |m| m.accounts)),
            resumed: self.control.is_some(),
        })
    }

    /// No command for an ineligible unit, no implicit election by the host.
    pub fn review(&mut self, clock: &FullClock, evidence: Evidence) -> Result<(), Error> {
        if self.clock() != clock
            || self.declaration.is_none()
            || self.reviewed.is_some()
            || evidence.entry != self.receipt().clearance.order
            || evidence.axis_revision != self.axis().occupancy.revision
        {
            return Err(Error::WrongWindow);
        }
        if !evidence.clear
            || !evidence.no_others
            || (self.finding().vi_adjacent && !self.vi_pinned() && evidence.foot != Foot::Barred)
            || evidence.detachment == Detachment::Unresolved
        {
            return Err(Error::Unconfirmed);
        }
        if evidence.detachment != Detachment::OwnerOnly {
            self.departure(evidence.detachment)?;
        }
        self.events.push(Event::Reviewed(evidence));
        self.reviewed = Some(evidence.detachment);
        Ok(())
    }

    pub fn settle(&mut self, clock: &FullClock) -> Result<(), Error> {
        if self.clock() != clock
            || self.control.is_some()
            || self.reviewed.is_none()
            || (self.can_respond() && self.response.is_none())
        {
            return Err(Error::WrongWindow);
        }
        let moved = if self.response == Some(Choice::IxTrack) {
            Some(self.departure(self.reviewed.ok_or(Error::WrongWindow)?)?)
        } else {
            None
        };
        let post = self.recheck(moved.as_ref())?;
        self.moved = moved;
        self.control = Some(post);
        self.events.push(Event::Settled);
        Ok(())
    }

    // §§10.11–15. IX takes no infantry, ammunition or trucks. Recheck
    // the occupants after the split. The leader still has just one SP,
    // and C3919 is not adjacent to it. No speculative §10.16 disclosure.
    fn recheck(&self, moved: Option<&Departure>) -> Result<ControlEvidence, Error> {
        let (axis, stock) = moved.map_or(
            (self.axis(), self.paid.original.closed.audit().after),
            |after| (&after.axis, after.italian),
        );
        let here: Vec<_> = axis
            .occupancy
            .members
            .iter()
            .filter(|m| m.hex == FROM)
            .collect();
        let occupants: Vec<_> = here.iter().map(|m| m.occupant).collect();
        let stacking = stacking::check(
            Terrain::Clear,
            AirSite::None,
            Instant::AllStopped,
            Route::NoClaim,
            &occupants,
        )
        .map_err(|_| Error::Unconfirmed)?
        .points;
        let vi = self
            .paid
            .original
            .repeat
            .reply
            .settled
            .as_ref()
            .ok_or(Error::ReplayMismatch)?
            .after;
        let mut funded_raw = stock.retained();
        if here.iter().any(|m| m.id == vi.front) && vi.defense() == foot_supply::Defense::Full {
            funded_raw += vi.ammo;
        }
        let division_projects = self.paid.original.facts.projection
            == Projection::BorderAndMayEnter
            && stacking > 1
            && funded_raw >= 10
            && !self.accounts.division.disorganized();
        if division_projects != self.receipt().mandatory_stop {
            return Err(Error::Unconfirmed);
        }
        Ok(ControlEvidence {
            stacking,
            funded_raw,
            division_projects,
            ix_attached: axis
                .roster
                .iter()
                .any(|u| u.code == Some("k") && u.attached_to.is_some()),
            reverse_control: false,
        })
    }

    pub fn handoff(&self, clock: &FullClock) -> Option<Handoff<'_>> {
        if self.control.is_none() || self.clock() != clock {
            return None;
        }
        let receipt = self.receipt();
        let axis = self.view(clock, Axis)?;
        Some(Handoff {
            clock: self.clock(),
            leader: receipt.stop.parent,
            mandatory_stop: receipt.mandatory_stop,
            declaration: self.declaration?,
            vi_pinned: self.vi_pinned(),
            control: self.control?,
            axis: axis.live.board.axis?.state,
            italian: axis.live.italian?,
            accounts: axis.accounts?,
            commonwealth: &receipt.stop.after,
            ammunition: &receipt.ammunition,
            vi: axis.live.board.axis?.foot?,
        })
    }

    pub fn events(&self) -> &[Event] {
        &self.events
    }
    pub fn original(&self) -> &Arrival<'s> {
        &self.paid
    }

    /// Rebuild any prefix against the matching retained checkpoint.
    pub fn recover(
        &self,
        replay: &Replay<'_, 's>,
        clearance: Clearance,
        rulings: Rulings,
        events: &[Event],
    ) -> Result<Self, Error> {
        let paid = self.paid.recover(replay, clearance)?;
        let clock = replay.repeat.terminal;
        let mut rebuilt = Self::open(paid, replay.repeat.reply.setup, rulings)?;
        for &event in events {
            match event {
                Event::Ordered(actor, order) => rebuilt
                    .seat(clock, actor)
                    .ok_or(Error::ReplayMismatch)?
                    .submit(order)
                    .map_err(|_| Error::ReplayMismatch)?,
                Event::Reviewed(evidence) => rebuilt.review(clock, evidence)?,
                Event::Settled => rebuilt.settle(clock)?,
            }
        }
        if rebuilt != *self {
            return Err(Error::ReplayMismatch);
        }
        Ok(rebuilt)
    }
}

impl Seat<'_, '_> {
    pub fn view(&self) -> View<'_> {
        self.host
            .view(self.host.clock(), self.actor)
            .expect("bound seat")
    }
    pub fn key(&self) -> Key {
        self.host.key(self.actor)
    }
    pub fn can_declare(&self, declaration: Declaration) -> bool {
        self.actor == Commonwealth
            && self.host.declaration.is_none()
            && self.host.feasible(declaration)
    }
    pub fn submit(&mut self, order: Order) -> Result<(), Reject> {
        if order.key != self.key() {
            return Err(Reject);
        }
        match order.choice {
            Choice::Declare(d) if self.can_declare(d) => self.host.declaration = Some(d),
            Choice::Hold | Choice::IxTrack
                if self.actor == Axis
                    && self.host.can_respond()
                    && self.host.response.is_none() =>
            {
                self.host.response = Some(order.choice)
            }
            _ => return Err(Reject),
        }
        self.host.events.push(Event::Ordered(self.actor, order));
        Ok(())
    }
}
