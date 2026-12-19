//! Trusted host for two independent exercises in engine/fixtures/stacking-supply.md.
//! Legal arrivals and same-hex access are assumed. No well yield enters the dump.
use cna_bots::supply::{handle, try_draw, BirView, ConvoyView, Handling};
use cna_engine::{
    trucks::{Balances, Error, Group, Order, Storage, Supply, Transfer, Truck, Window},
    water::{Condition, Entry, Knowledge, Request, Source, Well},
    Side::{self, Axis, Commonwealth},
};

/// Host audit only. Each policy sees its own pre-draw view and nothing else.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Visit {
    pub before: BirView,
    pub attempted: bool,
    pub cp_after: u32,
    pub water_after: u32,
    pub knowledge_after: Knowledge,
}

fn visit(well: &mut Well, side: Side, script: &[u8]) -> Visit {
    let mut entry = Entry::new(side, "Bir", 1, 0, 400).unwrap();
    let before = BirView {
        known_unavailable: matches!(well.knowledge(side), Knowledge::Known(_)),
        cp: entry.cp(),
        room: 400 - entry.water(),
    };
    let attempted = try_draw(before);
    if attempted {
        well.draw(side, &mut entry, Request::Table, script).unwrap();
    }
    Visit {
        before,
        attempted,
        cp_after: entry.cp(),
        water_after: entry.water(),
        knowledge_after: well.knowledge(side),
    }
}

pub fn visits(secret: u8) -> [Visit; 2] {
    let mut well = Well::new("Bir", Source::Bir, Condition::Usable).unwrap();
    let first = visit(&mut well, Axis, &[4, secret]);
    // Discovery of an existing secret requires payment but no roll.
    let script: &[u8] = match first.knowledge_after {
        Knowledge::Known(_) => &[],
        _ => &[2],
    };
    [first, visit(&mut well, Commonwealth, script)]
}

/// A single Axis Truck Point at an existing real dump, independent of visits().
pub struct Convoy {
    transfer: Transfer<'static>,
    balances: Balances,
}

pub struct Seat<'a>(&'a mut Convoy);

impl Convoy {
    pub fn new(truck: Truck) -> Self {
        Self {
            transfer: Transfer {
                group: Group::SecondLine,
                truck,
                truck_points: 1,
                truck_hex: "dump",
                stock_hex: "dump",
                storage: Storage::OtherDump,
                supply: Supply::Water,
                window: Window::OwnTruckConvoyMovement,
            },
            balances: Balances {
                stock: 250,
                aboard: 0,
                unloaded_this_stage: 0,
                cp_spent: 0,
            },
        }
    }

    pub fn seat(&mut self, authenticated: Side) -> Option<Seat<'_>> {
        (authenticated == Axis).then_some(Seat(self))
    }
}

impl Seat<'_> {
    pub fn view(&self) -> ConvoyView {
        let t = self.0.transfer;
        let b = self.0.balances;
        ConvoyView {
            capacity: t.truck.capacity(t.supply, t.truck_points).unwrap(),
            remaining_cp: t.truck.convoy_cpa() - b.cp_spent,
            stock: b.stock,
            aboard: b.aboard,
            unloaded_this_stage: b.unloaded_this_stage,
        }
    }

    pub fn submit(&mut self, intent: Handling) -> Result<(), Error> {
        let order = match intent {
            Handling::Load(n) => Order::Load(n),
            Handling::Unload(n) => Order::Unload(n),
        };
        self.0.balances = self.0.transfer.decide(self.0.balances, order)?;
        Ok(())
    }
}

pub fn round_trip(truck: Truck) -> [ConvoyView; 3] {
    let mut convoy = Convoy::new(truck);
    let mut seat = convoy.seat(Axis).unwrap();
    let start = seat.view();
    // Deliberately exceed capacity before letting the policy act.
    assert_eq!(
        seat.submit(Handling::Load(start.capacity + 1)),
        Err(Error::TruckCapacity)
    );
    assert_eq!(seat.view(), start);
    seat.submit(handle(start).unwrap()).unwrap();
    let loaded = seat.view();
    seat.submit(handle(loaded).unwrap()).unwrap();
    [start, loaded, seat.view()]
}

#[cfg(not(test))]
fn main() {
    println!("Private host audit. Separate Bir visits and convoy exercises.");
    for secret in [1, 2] {
        let [first, second] = visits(secret);
        println!(
            "At the Bir, Axis gained {} Water for {} CP. Commonwealth gained {} Water for {} CP.",
            first.water_after,
            first.before.cp - first.cp_after,
            second.water_after,
            second.before.cp - second.cp_after
        );
    }
    for truck in [Truck::Light, Truck::Medium, Truck::Heavy] {
        let trip = round_trip(truck);
        println!(
            "{truck:?} rejected the excess load. (dump, aboard, CP left) {:?}",
            trip.map(|v| (v.stock, v.aboard, v.remaining_cp))
        );
    }
}
