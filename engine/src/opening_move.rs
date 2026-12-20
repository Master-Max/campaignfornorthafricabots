//! §64.2–4, §§60.41, 60.6. The first Commonwealth H.1, Italy choosing
//! B. One final order for one or both whole battalions, in declared order,
//! C3721 → C3821 only. See fixtures/opening-stack.md. Earlier §48 work
//! including Air is certified by the host. No §8.23 repeat qualification,
//! Reaction, combat, additional road users at origin or village capacity
//! ruling. H.1 ends at joint H.2. Separate host confirmations take the
//! live state to H.3.a, without making position decisions for either side.
//!
//! Provisional §§49.13, 49.16, 53.11 ruling (fixtures/opening-funding.md).
//! Charge whole groups per segment despite the fractional p106 chart.
//! Allow direct draw from either parent's first-line cargo in the same
//! hex despite §53.11's parent wording. No siphoning, pooling, automatic
//! fill or tank-capacity inference. See fuel/rounding, fuel/segments and
//! fuel/partial-supply in docs/ambiguities.md.
//!
//! Host owns all inputs, clock, journal and replay. Bind one instance to
//! the current game and these stock reservations. Give only Seat to the
//! authenticated owner. Opening manifests and journals are evidence, never
//! extra spendable balances. The returned state supersedes those manifests.

pub mod ammunition;
pub mod reply;
mod settlement;
mod supplies;
pub use crate::occupancy::opening::Approach;
pub use settlement::{BreakdownView, Journal, NoDraw, Settlement, TruckFinding};
pub use supplies::{Cargo, Loads};

use crate::{
    allowance::{Action, Allowance},
    breakdown,
    full_clock::{FullClock, Input, Required, Stage, Work},
    geography::EntryCost,
    movement,
    occupancy::{self, opening, Clearance, Member},
    setup::{
        first_line::{FirstLineLedger, Points},
        strength::{self, Battalion, Class, OpeningStrength},
        Setup,
    },
    trucks::Truck,
    weather::Weather,
    Side::{self, Axis, Commonwealth},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Parent {
    Rnf,
    Rha,
}

impl Parent {
    fn other(self) -> Self {
        match self {
            Self::Rnf => Self::Rha,
            Self::Rha => Self::Rnf,
        }
    }
}

/// Trusted findings for the frozen opening. Certify unchanged unit and
/// truck membership, strength, passenger duties and serviceability since
/// setup. All vehicle groups are fresh this stage (§§21.11–26).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Facts {
    pub destination: Vec<Member>,
    pub weather: Weather,
    /// No enemy occupation, ZOC, Contact, Engaged, mines, route changes
    /// or other obstacle on either approach or at either endpoint.
    pub clear: bool,
    pub no_reaction: bool,
    /// All remaining H.1 work is this order. Others hold or are finished.
    pub final_order: bool,
    /// Independent, non-reserve and otherwise eligible under §§8, 18,
    /// 48 V.C and G, including no construction or training restriction.
    pub rnf_eligible: bool,
    pub rha_eligible: bool,
    /// Optional existing §6 record for walking RNF without vehicles only.
    /// None certifies zero spent CP and zero cohesion for that unit.
    pub prior_foot: Option<Allowance>,
    /// Host-certified owner setup and distribution, never an H.1 load.
    pub loads: Loads,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Order {
    pub revision: u64,
    pub first: Parent,
    /// The other independent battalion follows by the same approach.
    pub both: bool,
    pub approach: Approach,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Trucks {
    pub allowance: Allowance,
    pub stage: breakdown::Stage,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Unit {
    pub front: &'static str,
    pub toe: u16,
    pub motorized: bool,
    pub assigned: Points,
    pub carrying_rnf: Points,
    pub allowance: Allowance,
    pub lights: Option<Trucks>,
    pub mediums: Option<Trucks>,
    /// §§52.41–42. Already distributed in C.1. Never spend it again.
    pub water_issued: u16,
    pub water_required: u16,
    pub spent_fp: u32,
    /// Opening permission only, still subject to costs, traffic and
    /// the live window. Never authorizes a repeat after View::closed.
    pub eligible: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View {
    pub revision: u64,
    pub closed: bool,
    pub occupancy: occupancy::View,
    pub rnf: Unit,
    pub rha: Unit,
    pub fuel: Option<Cargo>,
    pub water: Cargo,
}

impl View {
    pub fn unit(&self, parent: Parent) -> &Unit {
        match parent {
            Parent::Rnf => &self.rnf,
            Parent::Rha => &self.rha,
        }
    }

    /// Positions of all first-line points and their loads follow the
    /// parent counter. There is no separate truck counter or truck order.
    pub fn hex(&self, parent: Parent) -> Option<&str> {
        let front = self.unit(parent).front;
        self.occupancy
            .members
            .iter()
            .find(|m| m.id == front)
            .map(|m| m.hex.as_str())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub spent_fp: u32,
    pub after: View,
}

/// Host only. Also retain the original setup, first-line and strength
/// journals and clock prefix independently. Never publish this record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Record {
    pub opening: FullClock,
    pub facts: Facts,
    /// Recomputed after IV and C.1. Includes the §49.16 origin and
    /// balances before any H.1 cost, even for a two-counter order.
    pub before: View,
    pub actor: Side,
    pub order: Order,
    pub departures: Vec<opening::Record>,
    pub step: (u64, Input),
    pub receipt: Receipt,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    WrongWindow,
    InvalidSetup,
    ReplayMismatch,
    /// The frozen inputs do not support bypassing a required roll.
    DrawRequired,
    Unconfirmed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Reject;

pub struct OpeningMove<'a> {
    setup: &'a Setup,
    clock: FullClock,
    facts: Facts,
    start: View,
    journal: Option<Journal>,
}

pub struct Seat<'a, 's> {
    host: &'a mut OpeningMove<'s>,
    clock: &'a mut FullClock,
}

impl<'s> OpeningMove<'s> {
    pub fn open(
        setup: &'s Setup,
        clock: &FullClock,
        ledger: &FirstLineLedger,
        strength: &OpeningStrength,
        facts: Facts,
    ) -> Result<Self, Error> {
        let v = clock.view();
        if v.date.turn() != 1
            || v.stage != Some(Stage::First)
            || v.initiative != Some(Axis)
            || v.first != Some(Commonwealth)
            || v.cycle != Some(1)
            || v.actor() != Some(Commonwealth)
            || !matches!(v.required, Required::Host(Work::Movement { .. }))
        {
            return Err(Error::WrongWindow);
        }
        if facts.weather != Weather::Normal
            || !facts.clear
            || !facts.no_reaction
            || !facts.final_order
        {
            return Err(Error::InvalidSetup);
        }
        // A completed duty on some other split cannot authorize this move.
        let profile = strength.completed().ok_or(Error::InvalidSetup)?;
        let verified = OpeningStrength::replay(setup, ledger, strength.journal())
            .map_err(|_| Error::InvalidSetup)?;
        if verified.completed() != Some(profile) {
            return Err(Error::InvalidSetup);
        }
        let occupancy = opening::Opening::new(setup, facts.destination.clone())
            .map_err(|_| Error::InvalidSetup)?;
        let (fuel, water) = facts.loads.distribute(profile)?;
        let start = View {
            revision: v.revision,
            closed: false,
            occupancy: occupancy
                .view(Commonwealth)
                .map_err(|_| Error::InvalidSetup)?
                .clone(),
            rnf: Unit::new(
                profile.rnf,
                facts.rnf_eligible,
                facts.prior_foot,
                facts.loads.rnf_water,
            )?,
            rha: Unit::new(profile.rha, facts.rha_eligible, None, facts.loads.rha_water)?,
            fuel,
            water,
        };
        Ok(Self {
            setup,
            clock: *clock,
            facts,
            start,
            journal: None,
        })
    }

    pub fn seat<'a>(&'a mut self, clock: &'a mut FullClock, actor: Side) -> Option<Seat<'a, 's>> {
        if actor != Commonwealth || *clock != self.clock {
            return None;
        }
        Some(Seat { host: self, clock })
    }

    pub fn record(&self) -> Option<&Record> {
        self.journal.as_ref().map(|j| &j.movement)
    }

    pub fn replay(
        setup: &'s Setup,
        clock: &mut FullClock,
        ledger: &FirstLineLedger,
        strength: &OpeningStrength,
        facts: Facts,
        record: &Record,
    ) -> Result<Self, Error> {
        let mut host = Self::open(setup, clock, ledger, strength, facts)?;
        let mut draft = *clock;
        host.seat(&mut draft, record.actor)
            .ok_or(Error::ReplayMismatch)?
            .submit(record.order)
            .map_err(|_| Error::ReplayMismatch)?;
        if host.record() != Some(record) {
            return Err(Error::ReplayMismatch);
        }
        *clock = draft;
        Ok(host)
    }
}

impl Seat<'_, '_> {
    pub fn view(&self) -> &View {
        self.host
            .journal
            .as_ref()
            .map_or(&self.host.start, Journal::live)
    }

    pub fn submit(&mut self, order: Order) -> Result<Receipt, Reject> {
        if self.view().closed || order.revision != self.view().revision {
            return Err(Reject);
        }
        // All bookings, including the first of two stops, are provisional
        // until the complete order and clock transition succeed.
        let mut after = self.view().clone();
        let mut board = opening::Opening::new(self.host.setup, self.host.facts.destination.clone())
            .map_err(|_| Reject)?;
        after.depart(&mut board, order.first, order.approach)?;
        if order.both {
            after.depart(&mut board, order.first.other(), order.approach)?;
        }
        let mut clock = *self.clock;
        let Required::Host(work @ Work::Movement { .. }) = clock.view().required else {
            return Err(Reject);
        };
        let step = (order.revision, Input::Complete(work));
        clock.apply(step.0, step.1).map_err(|_| Reject)?;
        after.revision = clock.view().revision;
        after.closed = true;
        let receipt = Receipt {
            spent_fp: after.rnf.spent_fp + after.rha.spent_fp,
            after,
        };
        self.host.journal = Some(Journal::new(Record {
            opening: *self.clock,
            facts: self.host.facts.clone(),
            before: self.host.start.clone(),
            actor: Commonwealth,
            order,
            departures: board.journal().to_vec(),
            step,
            receipt: receipt.clone(),
        }));
        *self.clock = clock;
        self.host.clock = clock;
        Ok(receipt)
    }
}

impl View {
    fn depart(
        &mut self,
        board: &mut opening::Opening,
        parent: Parent,
        approach: Approach,
    ) -> Result<(), Reject> {
        let mut unit = *self.unit(parent);
        if !unit.eligible {
            return Err(Reject);
        }
        let traffic = if unit.motorized || unit.assigned != Points::default() {
            opening::Traffic::IncludesVehicles
        } else {
            opening::Traffic::FootOnly
        };
        let order = opening::Order {
            expected_revision: self.occupancy.revision,
            front: unit.front.into(),
            approach,
        };
        let price = board
            .preview(Commonwealth, &order, traffic)
            .map_err(|_| Reject)?
            .base;
        unit.charge(parent, price)?;
        if unit.spent_fp > 0 {
            let mut source = self.fuel.ok_or(Reject)?;
            if self.hex(source.parent) != Some("C3721") {
                return Err(Reject);
            }
            source.points = source.points.checked_sub(unit.spent_fp).ok_or(Reject)?;
            self.fuel = Some(source);
        }
        self.occupancy = board
            .apply(
                Commonwealth,
                order,
                traffic,
                Clearance {
                    geography: true,
                    pricing: true,
                    contact: true,
                },
            )
            .map_err(|_| Reject)?
            .after;
        match parent {
            Parent::Rnf => self.rnf = unit,
            Parent::Rha => self.rha = unit,
        }
        Ok(())
    }
}

impl Unit {
    fn new(
        b: Battalion,
        eligible: bool,
        prior: Option<Allowance>,
        water_issued: u16,
    ) -> Result<Self, Error> {
        let travel = b.travel.ok_or(Error::InvalidSetup)?;
        let infantry = matches!(b.class, Class::MachineGunInfantry);
        if let Some(a) = prior {
            if !infantry
                || a.stage() != 1
                || a.basic_cp() != travel.cpa
                || b.assigned != Points::default()
            {
                return Err(Error::InvalidSetup);
            }
        }
        let allowance =
            prior.unwrap_or(Allowance::new(1, travel.cpa, 0).map_err(|_| Error::InvalidSetup)?);
        let group = |size| {
            let count = b.assigned.count(size);
            if count == 0 {
                return Ok(None);
            }
            Ok(Some(Trucks {
                allowance: Allowance::new(1, strength::first_line_cpa(size), 0)
                    .map_err(|_| Error::InvalidSetup)?,
                stage: breakdown::Stage::new(
                    breakdown::Vehicle::Trucks,
                    breakdown::Weather::Normal,
                    count.into(),
                )
                .map_err(|_| Error::InvalidSetup)?,
            }))
        };
        Ok(Self {
            front: b.front,
            toe: b.toe,
            motorized: travel.motorized,
            assigned: b.assigned,
            carrying_rnf: travel.carrying,
            allowance,
            lights: group(Truck::Light)?,
            mediums: group(Truck::Medium)?,
            water_issued,
            water_required: u16::from(infantry),
            spent_fp: 0,
            eligible: eligible && !allowance.disorganized(),
        })
    }

    fn charge(&mut self, parent: Parent, cost: EntryCost) -> Result<(), Reject> {
        let cp = u32::from(cost.half_cp);
        self.allowance = self
            .allowance
            .spend(Action::OwnVoluntaryMove, cp)
            .map_err(|_| Reject)?;
        let guns = if parent == Parent::Rha { self.toe } else { 0 };
        let vehicles = guns + self.assigned.light + self.assigned.medium;
        self.water_required += vehicles;
        // §§52.51–53. First dry stage has no immediate infantry loss,
        // but only unaccompanied foot within basic CPA can move dry.
        if self.water_required > self.water_issued
            && (vehicles != 0 || self.allowance.excess_half_cp() > 0)
        {
            return Err(Reject);
        }
        // §§49.12–16, Sept 096–098. One fresh segment at rate 1 per
        // two-pounder and Truck Point, including all empty trucks. No
        // passenger charge. p106 fractional bills remain disputed.
        if vehicles > 0 {
            self.spent_fp = movement::quote(&[cost.half_cp], 1, vehicles.into())
                .map_err(|_| Reject)?
                .fuel;
        }
        // §21.11 excludes the guns. §54.2 ‡ adds one BP per non-road
        // entry for Lights. Neither approach reaches a playable 2L column.
        for (group, size) in [
            (&mut self.lights, Truck::Light),
            (&mut self.mediums, Truck::Medium),
        ] {
            if let Some(t) = group {
                t.allowance = t
                    .allowance
                    .spend(Action::OwnVoluntaryMove, cp)
                    .map_err(|_| Reject)?;
                // Project the cumulative BP for the owner at the stop. A
                // payable roll is outside this one-edge opening.
                t.stage = settlement::truck_stop(t.stage, size, cost)
                    .map_err(|_| Reject)?
                    .0;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
