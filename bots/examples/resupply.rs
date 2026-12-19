//! Private host rehearsal of independent F1–F4 and A1/A2/A4 ledger events.
//! Assume legal participants at one origin, externally supplied whole bills,
//! completed offloads and adjudicated captures. No movement or combat resolution.
#[path = "support/resupply.rs"]
pub mod policy;

use cna_engine::{ammo, fuel, Side};
use policy::{AmmoGoal, AmmoOrder, AmmoView, FuelGoal, FuelOrder, FuelView, Use};

const ORIGIN: &str = "B1219";
const LOT: &str = "01";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Host {
    owner: Side,
    capacity: u32,
    tank: fuel::Tank,
    supply: fuel::Supply,
    fuel: u32,
    convoy_fuel: u32,
    at_sea: u32,
    ledger: ammo::Ledger,
    convoy_ammo: u32,
    // Control of the ammunition dump can change independently of the unit.
    owns_dump: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Input {
    Fuel(FuelGoal),
    Ammo(ammo::Fire, AmmoGoal),
    OffloadFuel,
    OffloadAmmo,
    Stores { year: u16, month: u8 },
    HotWeather,
    CaptureDump,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum View {
    Fuel(FuelView),
    Ammo(AmmoView),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Decision {
    Fuel(FuelOrder),
    Ammo(AmmoOrder),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
    Unauthorized,
    InvalidOrder,
    Fuel(fuel::Error),
    Ammo(ammo::Error),
    Mismatch,
}

impl Host {
    /// F1 pair of tanks and A1 four German 150 mm TOE. Independent stores.
    pub fn new(fuel: u32, rounds: u32) -> Self {
        let capacity = fuel::capacity(20, 4, 2).unwrap();
        let stock = ammo::Stock {
            hex: ORIGIN.into(),
            source: ammo::Source::Dump,
            points: rounds,
        };
        Self {
            owner: Side::Axis,
            capacity,
            tank: fuel::Tank::new(capacity, 0).unwrap(),
            supply: fuel::Supply::Dump,
            fuel,
            convoy_fuel: 0,
            at_sea: 0,
            ledger: ammo::Ledger {
                stocks: [(LOT.into(), stock)].into(),
                toes: Default::default(),
            },
            convoy_ammo: 0,
            owns_dump: true,
        }
        .unit(
            &["gun/01", "gun/02", "gun/03", "gun/04"],
            &[ammo::Fire::Barrage],
        )
    }

    pub fn owner(mut self, side: Side) -> Self {
        self.owner = side;
        self
    }

    pub fn unit(mut self, ids: &[&str], functions: &[ammo::Fire]) -> Self {
        self.ledger.toes = ids
            .iter()
            .map(|&id| {
                (
                    id.into(),
                    ammo::Toe {
                        hex: ORIGIN.into(),
                        functions: functions.to_vec(),
                        carried: None,
                    },
                )
            })
            .collect();
        self
    }

    pub fn cargo(mut self, supply: fuel::Supply, capacity: u32, onboard: u32) -> Self {
        self.supply = supply;
        self.capacity = capacity;
        self.tank = fuel::Tank::new(capacity, onboard).unwrap();
        self
    }

    pub fn convoy(mut self, fuel: u32, ammo: u32, sea: u32) -> Self {
        self.convoy_fuel = fuel;
        self.convoy_ammo = ammo;
        self.at_sea = sea;
        self
    }

    pub fn enemy_dump(mut self) -> Self {
        self.owns_dump = false;
        self
    }

    pub fn ammo_source(mut self, source: ammo::Source) -> Self {
        self.stock().source = source;
        self
    }

    fn stock(&mut self) -> &mut ammo::Stock {
        self.ledger.stocks.get_mut(LOT).unwrap()
    }

    /// Private audit in order of operating tank, external fuel, convoy fuel,
    /// at-sea fuel, external ammo and convoy ammo. Carried shots live on TOE IDs.
    pub fn balances(&self) -> (u32, u32, u32, u32, u32, u32) {
        (
            self.tank.points(),
            self.fuel,
            self.convoy_fuel,
            self.at_sea,
            self.ledger.stocks[LOT].points,
            self.convoy_ammo,
        )
    }

    pub fn view(&self, actor: Side, input: Input) -> Result<View, Error> {
        if actor != self.owner {
            return Err(Error::Unauthorized);
        }
        match input {
            Input::Fuel(_) => Ok(View::Fuel(FuelView {
                onboard: self.tank.points(),
                capacity: self.capacity,
                available: if self.supply == fuel::Supply::SecondOrThirdLineCargo {
                    0
                } else {
                    self.fuel
                },
            })),
            Input::Ammo(fire, _) => {
                let stock = &self.ledger.stocks[LOT];
                let eligible = self.owns_dump
                    && matches!(
                        stock.source,
                        ammo::Source::Dump
                            | ammo::Source::AttachedFirstLine
                            | ammo::Source::AirFacilityDump
                    );
                let mut view = AmmoView {
                    available: if eligible { stock.points } else { 0 },
                    rate: fire.rate(),
                    empty: vec![],
                    ready: vec![],
                };
                for (id, toe) in &self.ledger.toes {
                    if !toe.functions.contains(&fire) {
                        continue;
                    }
                    match toe.carried {
                        None => view.empty.push(id.clone()),
                        Some(load) if load == fire => view.ready.push(id.clone()),
                        _ => (),
                    }
                }
                Ok(View::Ammo(view))
            }
            _ => Err(Error::InvalidOrder),
        }
    }

    /// Authorize just the submitted source and quantity against this opportunity.
    pub fn submit(&mut self, actor: Side, input: Input, decision: &Decision) -> Result<(), Error> {
        if actor != self.owner {
            return Err(Error::Unauthorized);
        }
        match (input, decision) {
            (Input::Fuel(goal), Decision::Fuel(order)) => {
                let mut source = fuel::Stock {
                    hex: ORIGIN,
                    supply: self.supply,
                    points: self.fuel,
                };
                match (goal, order) {
                    (FuelGoal::RefillTo(target), FuelOrder::Refill(n))
                        if *n <= target.saturating_sub(self.tank.points()) =>
                    {
                        self.tank.replenish(ORIGIN, &mut source, *n)
                    }
                    (FuelGoal::SegmentBill(bill), FuelOrder::Onboard) => {
                        self.tank.pay(ORIGIN, bill, fuel::Payment::Onboard)
                    }
                    (FuelGoal::SegmentBill(bill), FuelOrder::External) => {
                        self.tank
                            .pay(ORIGIN, bill, fuel::Payment::External(&mut source))
                    }
                    _ => return Err(Error::InvalidOrder),
                }
                .map_err(Error::Fuel)?;
                self.fuel = source.points;
                Ok(())
            }
            (Input::Ammo(fire, goal), Decision::Ammo(order)) => {
                let (limit, payment) = match (goal, order.payment) {
                    (AmmoGoal::Load(n), Use::Load) => (n, ammo::Use::LoadFrom(LOT)),
                    (AmmoGoal::Fire(n), Use::Stock) => (n, ammo::Use::FireFrom(LOT)),
                    (AmmoGoal::Fire(n), Use::Carried) => (n, ammo::Use::FireCarried),
                    _ => return Err(Error::InvalidOrder),
                };
                if order.points.len() > limit || (!self.owns_dump && order.payment != Use::Carried)
                {
                    return Err(Error::InvalidOrder);
                }
                let orders = order
                    .points
                    .iter()
                    .map(|point| ammo::Order::Land {
                        point,
                        fire,
                        payment,
                    })
                    .collect::<Vec<_>>();
                self.ledger
                    .apply(ammo::Mode::Detailed, &orders)
                    .map_err(Error::Ammo)
            }
            _ => Err(Error::InvalidOrder),
        }
    }

    fn automatic(&mut self, input: Input) -> Result<(), Error> {
        match input {
            Input::OffloadFuel if self.supply == fuel::Supply::Dump => {
                self.fuel = self
                    .fuel
                    .checked_add(self.convoy_fuel)
                    .ok_or(Error::InvalidOrder)?;
                self.convoy_fuel = 0;
            }
            Input::OffloadAmmo
                if self.owns_dump && self.ledger.stocks[LOT].source == ammo::Source::Dump =>
            {
                self.stock().points = self.ledger.stocks[LOT]
                    .points
                    .checked_add(self.convoy_ammo)
                    .ok_or(Error::InvalidOrder)?;
                self.convoy_ammo = 0;
            }
            Input::CaptureDump if self.ledger.stocks[LOT].source == ammo::Source::Dump => {
                self.stock().points = ammo::captured(self.ledger.stocks[LOT].points);
                self.owns_dump = !self.owns_dump;
            }
            Input::Stores { .. } | Input::HotWeather => {
                let event = if let Input::Stores { year, month } = input {
                    fuel::Event::Stores {
                        commonwealth: self.owner == Side::Commonwealth,
                        year,
                        month,
                    }
                } else {
                    fuel::Event::HotWeather
                };
                use fuel::Exposure::*;
                let remaining = |points, exposure| {
                    fuel::loss(points, exposure, event)
                        .map(|loss| points - loss)
                        .map_err(Error::Fuel)
                };
                let tank = remaining(self.tank.points(), InUseOnMap)?;
                let fuel = remaining(self.fuel, StoredOnMap)?;
                let convoy = remaining(self.convoy_fuel, StoredOnMap)?;
                let sea = remaining(self.at_sea, AtSea)?;
                self.tank = fuel::Tank::new(self.capacity, tank).map_err(Error::Fuel)?;
                (self.fuel, self.convoy_fuel, self.at_sea) = (fuel, convoy, sea);
            }
            _ => return Err(Error::InvalidOrder),
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Step {
    pub input: Input,
    pub view: Option<View>,
    pub order: Option<Decision>,
    pub after: Host,
}

fn step(host: &mut Host, input: Input, recorded: Option<&Step>) -> Result<Step, Error> {
    let actor = host.owner;
    let (view, order) = match input {
        Input::Fuel(_) | Input::Ammo(_, _) => {
            let view = host.view(actor, input)?;
            let order = match recorded {
                Some(entry) => entry.order.clone(),
                None => match (&view, input) {
                    (View::Fuel(v), Input::Fuel(goal)) => {
                        policy::fuel(*v, goal).map(Decision::Fuel)
                    }
                    (View::Ammo(v), Input::Ammo(_, goal)) => {
                        policy::ammo(v, goal).map(Decision::Ammo)
                    }
                    _ => unreachable!(),
                },
            };
            if let Some(ref order) = order {
                host.submit(actor, input, order)?;
            }
            (Some(view), order)
        }
        _ => {
            host.automatic(input)?;
            (None, None)
        }
    };
    Ok(Step {
        input,
        view,
        order,
        after: host.clone(),
    })
}

pub fn run(initial: &Host, inputs: &[Input]) -> Result<Vec<Step>, Error> {
    let mut host = initial.clone();
    inputs
        .iter()
        .map(|&input| step(&mut host, input, None))
        .collect()
}

pub fn replay(initial: &Host, inputs: &[Input], tape: &[Step]) -> Result<Host, Error> {
    if inputs.len() != tape.len() {
        return Err(Error::Mismatch);
    }
    let mut host = initial.clone();
    for (&input, entry) in inputs.iter().zip(tape) {
        if entry.input != input || step(&mut host, input, Some(entry))? != *entry {
            return Err(Error::Mismatch);
        }
    }
    Ok(host)
}

#[cfg(not(test))]
fn main() {
    use ammo::Fire::Barrage;
    use Input::*;
    let bill = Fuel(FuelGoal::SegmentBill(16));
    let shot = Ammo(Barrage, AmmoGoal::Fire(4));
    let inputs = [bill, OffloadFuel, bill, shot, shot, OffloadAmmo, shot];
    let host = Host::new(15, 12).convoy(1, 4, 0);
    let tape = run(&host, &inputs).unwrap();
    assert_eq!(
        replay(&host, &inputs, &tape).unwrap(),
        tape.last().unwrap().after
    );
    for entry in tape {
        println!("{:?} → {:?}", entry.input, entry.order);
    }
}
