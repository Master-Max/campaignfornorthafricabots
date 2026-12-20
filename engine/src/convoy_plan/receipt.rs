//! GT1, lane 2 to the Tripoli box only. Use §48 I–IV and the scheduled
//! stage reading of September 106 (§56.25), not September 084's landing at
//! III.B.3. Take over the host's FullClock at III.A. Release only Stage 1
//! cargo at V.D. Preserve other designations for later settlement.
//! Provisional §56.27–28 discharge rule: the host chooses cargo priority
//! but must unload while any whole point fits. Partial discharge and
//! priority are not settled in the text.
//!
//! The host reserves this §60.34 grant and an empty, unmoved third-line
//! group from §60.33 exclusively for this ledger. No other Tripoli stock
//! changes or port traffic before V.D apart from the recorded IV charges.
//! No credits to disputed Benghazi, Tobruk, or §8.87 air reserves. The
//! latter are non-transferable. The four boxes are dumps under §8.88 and
//! p109 §54.12, unlike the smaller In Transit boxes.
//!
//! Certify other work (including the other lanes) separately. Retain the
//! clock prefix, planning journal, initial group and receipt journal on
//! the host. Bind game and role externally and give policy only Seat.

use super::{Interval, OpeningConvoys, Principal, Schedule};
use crate::{
    full_clock::{self, ClockError, FullClock, Input, Landing, Required, Stage, Work},
    ports::{self, Direction, Port, PortStage, Supplies},
    setup::{Placement, Setup, SupplySite},
    trucks::{Supply, Truck, Window},
    Side,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Group {
    pub truck: Truck,
    pub points: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Load {
    pub supply: Supply,
    pub points: u32,
    pub cp_spent: u32,
    /// §8.88 applies even when truck CPA remains.
    pub immobile_through: Stage,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Unattacked,
    /// Host certifies the §41.66 result and apportions actual lost
    /// points among designations. §41.67 rounds once per lane and type.
    Bombed {
        percent: u8,
        losses: [Supplies; 3],
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BoxFuel {
    /// §49.3 "regardless of where it is kept".
    ApplySixPercent,
    /// Read "on the game-map" as excluding the off-map box.
    ExcludeOffMap,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Host {
    Clock(Input),
    /// Certifies the end of III.B.3, including other lanes.
    Resolve(Outcome),
    /// Axis IV seal. Host certifies §51 demand against this specific dump.
    Expend {
        stores: u32,
        fuel: BoxFuel,
    },
    /// One host-certified current efficiency for the entire V.D interval.
    OpenBerth {
        efficiency: u8,
    },
    /// A nonempty part of the surviving Stage 1 cargo. No rounding.
    Discharge(Supplies),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Plan(super::Error),
    MissingTripoli,
    InvalidGroup,
    WrongWindow,
    Stale,
    InvalidLoss,
    InsufficientStock,
    UnfinishedDischarge,
    Port(ports::Error),
    InvalidLoad,
    ReplayMismatch,
    Clock(ClockError),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct View {
    pub revision: u64,
    pub site: Placement,
    /// Finite supply points only. No transferable water in this slice.
    pub stock: Supplies,
    pub landed: Supplies,
    pub group: Group,
    pub load: Option<Load>,
    pub can_load: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct State {
    clock: FullClock,
    booked: [Supplies; 3],
    remaining: Option<[Supplies; 3]>,
    stock: Supplies,
    landed: Supplies,
    berth: Option<PortStage>,
    interval: Interval,
    group: Group,
    load: Option<Load>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Event {
    Host(Host),
    Load(Supply, u32),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Record {
    event: Event,
    after: State,
}

/// Returned to the host at V.M completion, before the stage-end check.
pub struct Handoff {
    pub clock: FullClock,
    pub stock: Supplies,
    pub group: Group,
    pub load: Option<Load>,
    pub berth: PortStage,
    pub interval: Interval,
    pub remaining: [Supplies; 3],
    pub journal: Vec<Record>,
}

pub struct Tripoli {
    state: State,
    journal: Vec<Record>,
}

pub struct Seat<'a>(&'a mut Tripoli);

const SITE: Placement = Placement::Box("Tripoli");
const ARRIVAL: Work = Work::ConvoyArrival(Landing::ScheduledStage);
const BOMBING: Work = Work::ConvoyBombing(Landing::ScheduledStage);

impl Tripoli {
    /// Consume III.A via the actual preplanned guard, never a second draw.
    /// The trusted prefix must end at GT1 III.A. Keep its last revision.
    pub fn start(
        setup: &Setup,
        book: &OpeningConvoys,
        mut clock: FullClock,
        group: Group,
    ) -> Result<Self, Error> {
        let Schedule::Preplanned { current, .. } = book.schedule(&clock).map_err(Error::Plan)?
        else {
            return Err(Error::WrongWindow);
        };
        let booked = current
            .convoys
            .iter()
            .find(|c| c.lane == "2" && c.port == Port::Tripoli)
            .ok_or(Error::MissingTripoli)?
            .stages;
        let max = match group.truck {
            Truck::Light => 25,
            Truck::Medium => 140,
            Truck::Heavy => 40,
        };
        if !(1..=max).contains(&group.points) {
            return Err(Error::InvalidGroup);
        }
        let grant = setup
            .seat(Side::Axis)
            .supplies()
            .iter()
            .find(|s| s.site == SupplySite::Fixed(SITE))
            .ok_or(Error::MissingTripoli)?;
        let [Some(ammo), Some(fuel), Some(stores), None] = grant.points else {
            return Err(Error::MissingTripoli);
        };
        let revision = clock.view().revision;
        book.confirm_preplanned(&mut clock, revision)
            .map_err(Error::Plan)?;
        Ok(Self {
            state: State {
                clock,
                booked,
                remaining: None,
                stock: Supplies {
                    ammo: ammo.into(),
                    fuel: fuel.into(),
                    stores: stores.into(),
                    water: 0,
                },
                landed: Supplies::default(),
                berth: None,
                interval: book.rules.interval,
                group,
                load: None,
            },
            journal: Vec::new(),
        })
    }

    pub fn clock(&self) -> full_clock::View {
        self.state.clock.view()
    }

    /// Host handoff. Keep using this same interval for any later traffic.
    /// Never renew it before the planning ruling's stage/turn boundary.
    pub fn berth(&self) -> Option<&PortStage> {
        self.state.berth.as_ref()
    }

    /// Host only. None is unresolved. Index 0 includes any undischarged
    /// balance. No implicit postponement, reallocation or disappearance.
    pub fn remaining(&self) -> Option<[Supplies; 3]> {
        self.state.remaining
    }

    pub fn seat(&mut self, authenticated: Principal) -> Option<Seat<'_>> {
        (authenticated == Principal::Logistics(Side::Axis)).then_some(Seat(self))
    }

    pub fn apply(&mut self, revision: usize, input: Host) -> Result<(), Error> {
        self.commit(revision, Event::Host(input))
    }

    fn commit(&mut self, revision: usize, event: Event) -> Result<(), Error> {
        if revision != self.journal.len() {
            return Err(Error::Stale);
        }
        let mut after = self.state;
        match event {
            Event::Host(input) => after.host(input)?,
            Event::Load(supply, points) => after.load(supply, points)?,
        }
        self.journal.push(Record { event, after });
        self.state = after;
        Ok(())
    }

    /// Return the running clock and the same authoritative balances.
    pub fn finish(self) -> Result<Handoff, Box<Self>> {
        if self.clock().required != Required::Host(Work::StageEnd) {
            return Err(Box::new(self));
        }
        let s = self.state;
        Ok(Handoff {
            clock: s.clock,
            stock: s.stock,
            group: s.group,
            load: s.load,
            berth: s.berth.expect("V.D completed"),
            interval: s.interval,
            remaining: s.remaining.expect("III.B completed"),
            journal: self.journal,
        })
    }

    pub fn journal(&self) -> &[Record] {
        &self.journal
    }

    pub fn replay(
        setup: &Setup,
        book: &OpeningConvoys,
        clock: FullClock,
        group: Group,
        journal: &[Record],
        count: usize,
    ) -> Result<Self, Error> {
        if count != journal.len() {
            return Err(Error::ReplayMismatch);
        }
        let mut state = Self::start(setup, book, clock, group)?;
        for (i, record) in journal.iter().enumerate() {
            state.commit(i, record.event)?;
            if state.state != record.after {
                return Err(Error::ReplayMismatch);
            }
        }
        Ok(state)
    }
}

impl Seat<'_> {
    pub fn view(&self) -> View {
        let state = &self.0.state;
        View {
            revision: state.clock.view().revision,
            site: SITE,
            stock: state.stock,
            landed: state.landed,
            group: state.group,
            load: state.load,
            can_load: state.can_load(),
        }
    }

    pub fn load(&mut self, revision: u64, supply: Supply, points: u32) -> Result<(), Error> {
        if revision != self.0.clock().revision {
            return Err(Error::Stale);
        }
        self.0
            .commit(self.0.journal.len(), Event::Load(supply, points))
    }
}

fn survivors(booked: [Supplies; 3], outcome: Outcome) -> Result<[Supplies; 3], Error> {
    let Outcome::Bombed { percent, losses } = outcome else {
        return Ok(booked);
    };
    // §41.5, pp. 107–108: the Axis Naval Convoys column gives actual
    // percentages, including 5 and 25 despite §41.66's wording.
    if !matches!(percent, 0 | 5 | 10 | 20 | 25 | 30 | 40 | 50) {
        return Err(Error::InvalidLoss);
    }
    let mut left = booked;
    for field in [
        Supply::Ammunition,
        Supply::Fuel,
        Supply::Stores,
        Supply::Water,
    ] {
        let mut total = 0u64;
        let mut lost = 0u64;
        for (aboard, mut loss) in left.iter_mut().zip(losses) {
            let amount = points(aboard, field);
            let n = *points(&mut loss, field);
            total += u64::from(*amount);
            lost += u64::from(n);
            *amount = amount.checked_sub(n).ok_or(Error::InvalidLoss)?;
        }
        if (total * u64::from(percent)).div_ceil(100) != lost {
            return Err(Error::InvalidLoss);
        }
    }
    Ok(left)
}

fn points(cargo: &mut Supplies, supply: Supply) -> &mut u32 {
    match supply {
        Supply::Ammunition => &mut cargo.ammo,
        Supply::Fuel => &mut cargo.fuel,
        Supply::Stores => &mut cargo.stores,
        Supply::Water => &mut cargo.water,
    }
}

impl State {
    fn host(&mut self, input: Host) -> Result<(), Error> {
        let v = self.clock.view();
        if v.date.turn() != 1 || v.stage.is_some_and(|s| s != Stage::First) {
            return Err(Error::WrongWindow);
        }
        let at_arrival = v.stage == Some(Stage::First) && v.required == Required::Host(ARRIVAL);
        let action = match input {
            Host::Resolve(outcome) if v.required == Required::Host(BOMBING) => {
                self.remaining = Some(survivors(self.booked, outcome)?);
                Input::Complete(BOMBING)
            }
            Host::Expend { stores, fuel } if v.required == Required::Joint(Work::Stores) => {
                self.stock.stores = self
                    .stock
                    .stores
                    .checked_sub(stores)
                    .ok_or(Error::InsufficientStock)?;
                if fuel == BoxFuel::ApplySixPercent {
                    self.stock.fuel -= self.stock.fuel * 6 / 100;
                }
                Input::Seal(Side::Axis, Work::Stores)
            }
            Host::OpenBerth { efficiency } if at_arrival && self.berth.is_none() => {
                self.berth = Some(PortStage::new(Port::Tripoli, efficiency).map_err(Error::Port)?);
                return Ok(());
            }
            Host::Discharge(cargo) if at_arrival => {
                let berth = self.berth.as_mut().ok_or(Error::WrongWindow)?;
                let aboard = &mut self.remaining.as_mut().ok_or(Error::WrongWindow)?[0];
                berth
                    .handle(Direction::Unload, &mut self.stock, aboard, cargo)
                    .map_err(Error::Port)?;
                // Each component is bounded by the single valid weekly manifest.
                self.landed.ammo += cargo.ammo;
                self.landed.fuel += cargo.fuel;
                self.landed.stores += cargo.stores;
                return Ok(());
            }
            Host::Clock(
                Input::Complete(Work::ConvoyBombing(_) | Work::StageEnd)
                | Input::Seal(Side::Axis, Work::Stores),
            ) => return Err(Error::WrongWindow),
            Host::Clock(Input::Complete(ARRIVAL)) if at_arrival => {
                let free = self.berth.ok_or(Error::WrongWindow)?.remaining_24ths();
                let cargo = self.remaining.ok_or(Error::WrongWindow)?[0];
                // §56.28: cannot finish with even one whole point still able to land.
                if (cargo.fuel > 0 && free >= 3)
                    || (cargo.stores > 0 && free >= 24)
                    || (cargo.ammo > 0 && free >= 96)
                {
                    return Err(Error::UnfinishedDischarge);
                }
                Input::Complete(ARRIVAL)
            }
            Host::Clock(action) => action,
            _ => return Err(Error::WrongWindow),
        };
        self.clock.apply(v.revision, action).map_err(Error::Clock)
    }

    fn can_load(&self) -> bool {
        let v = self.clock.view();
        v.date.turn() == 1
            && v.stage == Some(Stage::First)
            && v.required == Required::Host(Work::TruckConvoy)
            && v.phasing == Some(Side::Axis)
            && self.load.is_none()
    }

    fn load(&mut self, supply: Supply, n: u32) -> Result<(), Error> {
        if !self.can_load() {
            return Err(Error::WrongWindow);
        }
        // trucks::Transfer covers on-map hexes only. Use §8.88 here,
        // never pass a box name as a hex or fabricate a major-city site.
        let capacity = self
            .group
            .truck
            .capacity(supply, self.group.points)
            .map_err(|_| Error::InvalidLoad)?;
        if supply == Supply::Water || n == 0 || n > capacity {
            return Err(Error::InvalidLoad);
        }
        let stock = points(&mut self.stock, supply);
        *stock = stock.checked_sub(n).ok_or(Error::InsufficientStock)?;
        self.load = Some(Load {
            supply,
            points: n,
            immobile_through: Stage::First,
            cp_spent: Window::OwnTruckConvoyMovement
                .handling_cp()
                .expect("§53.24"),
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests;
