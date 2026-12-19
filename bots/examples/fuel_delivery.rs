//! One operational second-line medium TP has already arrived at an existing
//! friendly OtherDump at B1119. Finite, fuel-only balances after all travel,
//! no relay, earlier unloading, mixed freight, direct convoy draw or siphon.
//! Host grants one own Truck Convoy Movement unload (§§53.21–24, §6.3),
//! then a later eligible A10 refill and first stop, with no intervening
//! changes. No schedule inference, free combat offload or unlimited source.
//! §§49.13–16, September 097–098: refill to capacity is a separate goal
//! before planning. Provisional rate × ceil(segment movement CP / 5) once
//! onboard. See engine/fixtures/{stacking-supply,commonwealth-tanks,route-patch}.md.
//! Normal weather, clear empty patch. Tape and errors stay with the host.
#[allow(dead_code)]
#[path = "route_patch.rs"]
mod patch;
#[allow(dead_code)]
#[path = "support/resupply.rs"]
mod supply;

use cna_bots::{
    supply::{handle, ConvoyView, Handling},
    Intent,
};
use cna_engine::{
    fuel,
    protocol::{Reject, StopView},
    referee::{StopRecord, StopReferee, TankProfile},
    trucks::{self, Balances, Group, Order, Storage, Supply, Transfer, Truck, Window},
};
pub use patch::OWNER;
use supply::{FuelGoal, FuelOrder, FuelView};

const ORIGIN: &str = "B1119";
const GOAL: &str = "B1125";
const DELIVERY: Transfer<'static> = Transfer {
    group: Group::SecondLine,
    truck: Truck::Medium,
    truck_points: 1,
    truck_hex: ORIGIN,
    stock_hex: ORIGIN,
    storage: Storage::OtherDump,
    supply: Supply::Fuel,
    window: Window::OwnTruckConvoyMovement,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Start {
    pub group: Group,
    pub truck_hex: &'static str,
    pub cargo: u32,
    pub dump: u32,
    pub onboard: u32,
    pub convoy_spent: u32,
    pub dice: [u8; 2],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Truck(trucks::Error),
    Fuel(fuel::Error),
    Move(Reject),
    InvalidDice,
    WrongWindow,
    Mismatch,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Unload(u32),
    Refill(u32),
    DrawConvoy(u32),
    MixedPayment,
    Pass,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Inventory {
    pub truck: Balances,
    pub onboard: u32,
}

impl Inventory {
    pub fn total(self) -> u32 {
        self.truck.aboard + self.truck.stock + self.onboard
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Phase {
    Delivery,
    Refill,
    Movement,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Host {
    inventory: Inventory,
    phase: Phase,
    capacity: u32,
    dice: [u8; 2],
}

fn authorize(actor: &str) -> Result<(), Error> {
    if actor == OWNER {
        Ok(())
    } else {
        Err(Error::Move(Reject::WrongSeat))
    }
}

impl Host {
    pub fn new(input: Start) -> Result<Self, Error> {
        if input.group != DELIVERY.group {
            return Err(Error::Truck(trucks::Error::UnsupportedGroup));
        }
        if input.truck_hex != DELIVERY.stock_hex {
            return Err(Error::Truck(trucks::Error::DifferentHex));
        }
        let capacity = fuel::capacity(15, 2, 1).map_err(Error::Fuel)?;
        fuel::Tank::new(capacity, input.onboard).map_err(Error::Fuel)?;
        if input.cargo > DELIVERY.truck.capacity(Supply::Fuel, 1).unwrap() {
            return Err(Error::Truck(trucks::Error::TruckCapacity));
        }
        if input.dump > DELIVERY.storage.limit(Supply::Fuel).unwrap() {
            return Err(Error::Truck(trucks::Error::StockCapacity));
        }
        if input.convoy_spent > DELIVERY.truck.convoy_cpa() {
            return Err(Error::Truck(trucks::Error::ExceedsCpa));
        }
        if !input.dice.iter().all(|face| (1..=6).contains(face)) {
            return Err(Error::InvalidDice);
        }
        Ok(Self {
            inventory: Inventory {
                truck: Balances {
                    aboard: input.cargo,
                    stock: input.dump,
                    cp_spent: input.convoy_spent,
                    unloaded_this_stage: 0,
                },
                onboard: input.onboard,
            },
            phase: Phase::Delivery,
            capacity,
            dice: input.dice,
        })
    }

    pub fn view(&self, actor: &str) -> Result<(ConvoyView, FuelView), Error> {
        authorize(actor)?;
        let b = self.inventory.truck;
        Ok((
            ConvoyView {
                capacity: DELIVERY.truck.capacity(Supply::Fuel, 1).unwrap(),
                aboard: b.aboard,
                stock: b.stock,
                dump_room: DELIVERY.storage.limit(Supply::Fuel).unwrap() - b.stock,
                unloaded_this_stage: b.unloaded_this_stage,
                remaining_cp: DELIVERY.truck.convoy_cpa() - b.cp_spent,
            },
            FuelView {
                capacity: self.capacity,
                onboard: self.inventory.onboard,
                available: b.stock,
            },
        ))
    }

    pub fn submit(&mut self, actor: &str, action: Action) -> Result<(), Error> {
        authorize(actor)?;
        let mut next = self.inventory;
        let b = &mut next.truck;
        let phase = match (self.phase, action) {
            (Phase::Delivery, Action::Unload(n)) => {
                *b = DELIVERY
                    .decide(*b, Order::Unload(n))
                    .map_err(Error::Truck)?;
                Phase::Refill
            }
            (Phase::Delivery, Action::Pass) => Phase::Refill,
            (Phase::Refill, Action::Pass) => Phase::Movement,
            (Phase::Refill, Action::Refill(n) | Action::DrawConvoy(n)) => {
                let mut tank = fuel::Tank::new(self.capacity, next.onboard).map_err(Error::Fuel)?;
                let mut source = match action {
                    Action::DrawConvoy(_) => fuel::Stock {
                        hex: DELIVERY.truck_hex,
                        supply: fuel::Supply::SecondOrThirdLineCargo,
                        points: b.aboard,
                    },
                    _ => fuel::Stock {
                        hex: DELIVERY.stock_hex,
                        supply: fuel::Supply::Dump,
                        points: b.stock,
                    },
                };
                tank.replenish(ORIGIN, &mut source, n)
                    .map_err(Error::Fuel)?;
                // Consume older stock first. Track only the delivered remainder.
                b.stock = source.points;
                b.unloaded_this_stage = b.unloaded_this_stage.min(b.stock);
                next.onboard = tank.points();
                Phase::Movement
            }
            (Phase::Movement, Action::MixedPayment) => {
                return Err(Error::Fuel(fuel::Error::UnsupportedMixedPayment))
            }
            _ => return Err(Error::WrongWindow),
        };
        assert_eq!(next.total(), self.inventory.total());
        self.inventory = next;
        self.phase = phase;
        Ok(())
    }

    // Consume the prepared balances. Only the referee pays for travel.
    fn travel(self, actor: &str, recorded: Option<&Intent<'static>>) -> Result<Finish, Error> {
        authorize(actor)?;
        if self.phase != Phase::Movement {
            return Err(Error::WrongWindow);
        }
        let (setup, map) = patch::setup(
            TankProfile::A10Cruiser,
            ORIGIN,
            30,
            self.inventory.onboard,
            self.dice,
        );
        let mut game = StopReferee::new(setup);
        let before = game.view(actor).map_err(Error::Move)?;
        let order = match recorded {
            Some(Intent::Move {
                expected_revision,
                path,
            }) => Intent::Move {
                expected_revision: *expected_revision,
                path: path.clone(),
            },
            Some(Intent::Abstain) => Intent::Abstain,
            None => map.plan(&before.movement, GOAL),
        };
        let receipt = patch::submit(&mut game, actor, &order).map_err(Error::Move)?;
        let after = game.view(actor).map_err(Error::Move)?;
        let spent = receipt.map_or(0, |r| r.movement.spent_fuel);
        let remaining = Inventory {
            onboard: after.movement.onboard_fuel,
            ..self.inventory
        };
        assert_eq!(remaining.total() + spent, self.inventory.total());
        Ok(Finish {
            before,
            order,
            after,
            remaining,
            history: game.history().to_vec(),
        })
    }
}

// Keep cargo beyond the shortfall aboard. Never load from the receiving dump.
fn deliver((convoy, tank): (ConvoyView, FuelView)) -> Action {
    let need = (tank.capacity - tank.onboard).saturating_sub(tank.available);
    match handle(convoy, convoy.aboard.saturating_sub(need)) {
        Some(Handling::Unload(n)) => Action::Unload(n),
        _ => Action::Pass,
    }
}

fn refill(tank: FuelView) -> Action {
    match supply::fuel(tank, FuelGoal::RefillTo(tank.capacity)) {
        Some(FuelOrder::Refill(n)) => Action::Refill(n),
        _ => Action::Pass,
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct Finish {
    pub before: StopView,
    pub order: Intent<'static>,
    pub after: StopView,
    pub remaining: Inventory,
    pub history: Vec<StopRecord>,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Tape {
    pub start: Start,
    pub delivery: Action,
    pub delivered: Inventory,
    pub refill: Action,
    pub filled: Inventory,
    pub finish: Finish,
}

fn exercise(start: Start, recorded: Option<&Tape>) -> Result<Tape, Error> {
    let mut host = Host::new(start)?;
    let delivery = match recorded {
        Some(t) => t.delivery,
        None => deliver(host.view(OWNER)?),
    };
    host.submit(OWNER, delivery)?;
    let delivered = host.inventory;
    let refill = match recorded {
        Some(t) => t.refill,
        None => refill(host.view(OWNER)?.1),
    };
    host.submit(OWNER, refill)?;
    let filled = host.inventory;
    let finish = host.travel(OWNER, recorded.map(|t| &t.finish.order))?;
    Ok(Tape {
        start,
        delivery,
        delivered,
        refill,
        filled,
        finish,
    })
}

pub fn run(start: Start) -> Result<Tape, Error> {
    exercise(start, None)
}

pub fn replay(start: Start, tape: &Tape) -> Result<(), Error> {
    if start != tape.start || exercise(start, Some(tape))? != *tape {
        return Err(Error::Mismatch);
    }
    Ok(())
}

#[cfg(not(test))]
fn main() {
    for cargo in [0, 2, 4, 8] {
        let start = Start {
            group: Group::SecondLine,
            truck_hex: ORIGIN,
            cargo,
            dump: 0,
            onboard: 0,
            convoy_spent: 28,
            dice: [5, 4],
        };
        let tape = run(start).unwrap();
        replay(start, &tape).unwrap();
        println!(
            "{cargo} FP aboard truck, {:?}, {:?}, {:?}, replay matched",
            tape.delivery, tape.refill, tape.finish.after
        );
    }
}
