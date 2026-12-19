//! One legal whole-CP arrival by an operational second-line medium convoy
//! during its own Truck Convoy Movement. The host supplies post-entry balances.
//! The site is a Major City (§54.11) or a Bir with a real dump (§24.9).
//! No other cargo, travel, consumption, repeat draw, reload or relay.
//!
//! Working interpretation of §§52.13–16, 52.45, 53.21–24 and §6.3 (p. 96)
//! for engine/fixtures/stacking-supply.md. Order a draw (1 CP) and explicitly
//! load its entire yield (2 CP if positive). Whether a draw alone places
//! water aboard is open. Reserve room and CP for success before discovery.
//! Only a later unload credits the dump. A Bir needs room for all 400
//! possible points in this exercise. The 100-room overflow case stays open.
//! September 102 permits a city request up to carrying capacity.

use cna_bots::supply::{handle, try_draw, BirView, ConvoyView, Handling};
use cna_engine::{
    trucks::{self, Balances, Group, Order, Storage, Supply, Transfer, Truck, Window},
    water::{self, Condition, Entry, Knowledge, Request, Source, Well},
    Side::{self, Axis, Commonwealth},
};

#[derive(Clone, Copy, Debug)]
pub enum Site {
    City,
    Bir(Condition),
}

#[derive(Clone, Copy, Debug)]
pub struct Arrival {
    pub site: Site,
    pub medium_points: u32,
    pub initial: Balances,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct View {
    pub convoy: ConvoyView,
    pub well: Knowledge,
}

/// Keep up to the requested quantity aboard. Use the source once if short.
pub fn choose_draw(view: View, goal: u32) -> Option<Request> {
    let b = view.convoy;
    let room = b.capacity - b.aboard;
    if b.remaining_cp < 3 || b.aboard >= goal || room == 0 {
        return None;
    }
    match view.well {
        Knowledge::Unlimited => Some(Request::Points(room.min(goal - b.aboard))),
        Knowledge::Unconfirmed
            if try_draw(BirView {
                known_unavailable: false,
                cp: b.remaining_cp,
                room,
            }) =>
        {
            Some(Request::Table)
        }
        _ => None,
    }
}

/// After observing the actual yield, deposit only surplus cargo.
fn choose_unload(b: ConvoyView, goal: u32) -> Option<u32> {
    match handle(b, goal) {
        Some(Handling::Unload(n)) => Some(n),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Draw(water::Error),
    Truck(trucks::Error),
    ReplayMismatch,
}

pub struct Host {
    tx: Transfer<'static>,
    balances: Balances,
    well: Well,
    attempted: bool,
}

impl Host {
    pub fn new(arrival: Arrival) -> Result<Self, Error> {
        let (source, condition, storage) = match arrival.site {
            Site::City => (Source::MajorCity, Condition::Usable, Storage::MajorCity),
            Site::Bir(condition) => (Source::Bir, condition, Storage::OtherDump),
        };
        let tx = Transfer {
            group: Group::SecondLine,
            truck: Truck::Medium,
            truck_points: arrival.medium_points,
            truck_hex: "well",
            stock_hex: "well",
            storage,
            supply: Supply::Water,
            window: Window::OwnTruckConvoyMovement,
        };
        let b = arrival.initial;
        if b.aboard
            > tx.truck
                .capacity(tx.supply, tx.truck_points)
                .map_err(Error::Truck)?
        {
            return Err(Error::Truck(trucks::Error::TruckCapacity));
        }
        if b.cp_spent > tx.truck.convoy_cpa() {
            return Err(Error::Truck(trucks::Error::ExceedsCpa));
        }
        if b.stock > storage.limit(tx.supply).map_err(Error::Truck)? {
            return Err(Error::Truck(trucks::Error::StockCapacity));
        }
        if b.unloaded_this_stage > b.stock {
            return Err(Error::Truck(trucks::Error::InvalidStockHistory));
        }
        Ok(Self {
            tx,
            balances: b,
            well: Well::new(tx.truck_hex, source, condition).map_err(Error::Draw)?,
            attempted: false,
        })
    }

    pub fn view(&self, actor: Side) -> Option<View> {
        if actor != Axis {
            return None;
        }
        let b = self.balances;
        let t = self.tx;
        Some(View {
            well: self.well.knowledge(actor),
            convoy: ConvoyView {
                capacity: t.truck.capacity(t.supply, t.truck_points).unwrap(),
                remaining_cp: t.truck.convoy_cpa() - b.cp_spent,
                aboard: b.aboard,
                stock: b.stock,
                unloaded_this_stage: b.unloaded_this_stage,
                dump_room: t.storage.limit(t.supply).unwrap() - b.stock,
            },
        })
    }

    /// Host-only adjudication. Dice and diagnostics never enter the policy.
    pub fn draw_load(&mut self, actor: Side, request: Request, dice: &[u8]) -> Result<(), Error> {
        let b = self
            .view(actor)
            .ok_or(Error::Draw(water::Error::WrongSide))?
            .convoy;
        if self.attempted {
            return Err(Error::Draw(water::Error::UnsupportedRepeat));
        }
        let handling = self.tx.window.handling_cp().map_err(Error::Truck)?;
        if b.remaining_cp <= handling {
            return Err(Error::Truck(trucks::Error::ExceedsCpa));
        }
        // Entry is a temporary adapter over the single convoy balance.
        let mut entry = Entry::new(
            actor,
            self.tx.truck_hex,
            b.remaining_cp,
            b.aboard,
            b.capacity,
        )
        .map_err(Error::Draw)?;
        let receipt = self
            .well
            .draw(actor, &mut entry, request, dice)
            .map_err(Error::Draw)?;
        self.balances.aboard = entry.water();
        self.balances.cp_spent += b.remaining_cp - entry.cp();
        if receipt.points > 0 {
            self.balances.cp_spent += handling;
        }
        self.attempted = true;
        Ok(())
    }
}

/// Private referee tape. No goal or policy is required to replay it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Record {
    pub before: View,
    pub draw: Option<Request>,
    pub rolls: Vec<u8>,
    pub loaded: View,
    pub unload: Option<u32>,
    pub after: View,
    pub opposing_knowledge: Knowledge,
}

pub fn practice(arrival: Arrival, goal: u32, dice: &[u8]) -> Result<Record, Error> {
    let host = Host::new(arrival)?;
    let draw = choose_draw(host.view(Axis).unwrap(), goal);
    settle(host, draw, dice, |b| choose_unload(b, goal))
}

pub fn replay(arrival: Arrival, dice: &[u8], tape: &Record) -> Result<Record, Error> {
    if tape.rolls != dice {
        return Err(Error::ReplayMismatch);
    }
    let result = settle(Host::new(arrival)?, tape.draw, &tape.rolls, |_| tape.unload)?;
    if &result != tape {
        return Err(Error::ReplayMismatch);
    }
    Ok(result)
}

fn settle(
    mut host: Host,
    draw: Option<Request>,
    dice: &[u8],
    unload: impl FnOnce(ConvoyView) -> Option<u32>,
) -> Result<Record, Error> {
    let before = host.view(Axis).unwrap();
    if let Some(request) = draw {
        host.draw_load(Axis, request, dice)?;
    } else if !dice.is_empty() {
        return Err(Error::Draw(water::Error::ExtraDice));
    }
    let loaded = host.view(Axis).unwrap();
    let unload = unload(loaded.convoy);
    if let Some(n) = unload {
        host.balances = host
            .tx
            .decide(host.balances, Order::Unload(n))
            .map_err(Error::Truck)?;
    }
    Ok(Record {
        before,
        draw,
        rolls: dice.to_vec(),
        loaded,
        unload,
        after: host.view(Axis).unwrap(),
        opposing_knowledge: host.well.knowledge(Commonwealth),
    })
}

#[cfg(not(test))]
fn main() {
    let opening = Arrival {
        site: Site::Bir(Condition::Usable),
        medium_points: 4,
        initial: Balances {
            aboard: 0,
            stock: 100,
            unloaded_this_stage: 0,
            cp_spent: 2,
        },
    };
    for dice in [&[2][..], &[4, 1]] {
        let tape = practice(opening, 125, dice).unwrap();
        assert_eq!(replay(opening, dice, &tape).unwrap(), tape);
        let b = tape.after.convoy;
        println!(
            "Loaded {}, unloaded {}, aboard {}, dump {}, CP left {}. Replay matched.",
            tape.loaded.convoy.aboard,
            tape.unload.unwrap_or(0),
            b.aboard,
            b.stock,
            b.remaining_cp
        );
    }
}
