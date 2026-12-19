//! Trusted host for two independent exercises in engine/fixtures/stacking-supply.md.
//! Legal arrivals and same-hex access are assumed. No well yield enters the dump.
use cna_bots::supply::{handle, try_draw, BirView, ConvoyView, Handling};
use cna_engine::{
    trucks::{Balances, Error, Group, Order, Storage, Supply, Transfer, Truck, Window},
    water::{Condition, Entry, Error as WaterError, Knowledge, Request, Source, Well},
    Side::{self, Axis, Commonwealth},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReplayError {
    OrderCount,
    WrongDraw,
    Mismatch,
    Water(WaterError),
    Transfer(Error),
}

/// Host audit only. Each policy sees its own pre-draw view and nothing else.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Visit {
    pub side: Side,
    pub draws: Vec<u8>,
    pub before: BirView,
    pub attempted: bool,
    pub cp_after: u32,
    pub water_after: u32,
    pub knowledge_after: Knowledge,
}

fn visit(
    well: &mut Well,
    side: Side,
    script: &[u8],
    recorded: Option<&Visit>,
) -> Result<Visit, ReplayError> {
    let mut entry = Entry::new(side, "Bir", 1, 0, 400).unwrap();
    let before = BirView {
        known_unavailable: matches!(well.knowledge(side), Knowledge::Known(_)),
        cp: entry.cp(),
        room: 400 - entry.water(),
    };
    let (attempted, dice) = match recorded {
        Some(step) => (step.attempted, step.draws.as_slice()),
        None if try_draw(before) => (true, script),
        None => (false, &[][..]),
    };
    let draws = if attempted {
        let receipt = well
            .draw(side, &mut entry, Request::Table, dice)
            .map_err(ReplayError::Water)?;
        // Different valid secret faces can produce the same outcome.
        if dice != script {
            return Err(ReplayError::WrongDraw);
        }
        receipt
            .availability
            .into_iter()
            .chain(receipt.secret_roll)
            .collect()
    } else if !dice.is_empty() {
        return Err(ReplayError::Water(WaterError::ExtraDice));
    } else {
        Vec::new()
    };
    let actual = Visit {
        side,
        draws,
        before,
        attempted,
        cp_after: entry.cp(),
        water_after: entry.water(),
        knowledge_after: well.knowledge(side),
    };
    if recorded.is_some_and(|step| *step != actual) {
        return Err(ReplayError::Mismatch);
    }
    Ok(actual)
}

fn arrivals(secret: u8, tape: Option<&[Visit; 3]>) -> Result<[Visit; 3], ReplayError> {
    let mut well = Well::new("Bir", Source::Bir, Condition::Usable).unwrap();
    let first = visit(&mut well, Axis, &[4, secret], tape.map(|t| &t[0]))?;
    // Discovery of an existing secret requires payment but no roll.
    let script: &[u8] = match first.knowledge_after {
        Knowledge::Known(_) => &[],
        _ => &[2],
    };
    let discovery = visit(&mut well, Commonwealth, script, tape.map(|t| &t[1]))?;
    // A new eligible arrival by the same side can use what it learned.
    let later = visit(&mut well, Commonwealth, script, tape.map(|t| &t[2]))?;
    Ok([first, discovery, later])
}

pub fn visits(secret: u8) -> [Visit; 3] {
    arrivals(secret, None).unwrap()
}

pub fn replay_visits(secret: u8, tape: &[Visit]) -> Result<[Visit; 3], ReplayError> {
    let recorded = tape.try_into().map_err(|_| ReplayError::OrderCount)?;
    arrivals(secret, Some(recorded))
}

/// A single Axis Truck Point at an existing real dump, independent of visits().
#[derive(Clone)]
pub struct Convoy {
    transfer: Transfer<'static>,
    balances: Balances,
}

pub struct Seat<'a>(&'a mut Convoy);

impl Convoy {
    pub fn new(truck: Truck, balances: Balances) -> Self {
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
            balances,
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
            // Other terrain, §54.12 water column (PDF p. 109).
            dump_room: 1000 - b.stock,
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

/// Include the terminal observation and the decision to stop in the audit.
pub fn provision(seat: &mut Seat<'_>, goal: u32) -> Vec<(ConvoyView, Option<Handling>)> {
    let mut trace = Vec::new();
    loop {
        let before = seat.view();
        let order = handle(before, goal);
        trace.push((before, order));
        let Some(order) = order else { return trace };
        seat.submit(order).unwrap();
        assert!(seat.view().aboard.abs_diff(goal) < before.aboard.abs_diff(goal));
    }
}

/// The next observation records the previous transfer's outcome. A terminal
/// abstention seals each goal, including when no transfer was made. Replay
/// receives no goal and commits the reconstructed balances only on success.
pub fn replay_provision(
    convoy: &mut Convoy,
    tape: &[(ConvoyView, Option<Handling>)],
) -> Result<ConvoyView, ReplayError> {
    let mut restored = convoy.clone();
    let mut seat = restored.seat(Axis).unwrap();
    for (index, &(before, order)) in tape.iter().enumerate() {
        if seat.view() != before {
            return Err(ReplayError::Mismatch);
        }
        match order {
            Some(order) => seat.submit(order).map_err(ReplayError::Transfer)?,
            None if index + 1 == tape.len() => {
                *convoy = restored;
                return Ok(before);
            }
            None => return Err(ReplayError::OrderCount),
        }
    }
    Err(ReplayError::OrderCount)
}

#[cfg(not(test))]
fn main() {
    println!("Private host audit. Separate Bir visits and convoy exercises.");
    for secret in [1, 2] {
        let tape = visits(secret);
        let [first, second, later] = replay_visits(secret, &tape).unwrap();
        println!(
            "Bir gains for Axis and Commonwealth were {} and {}. On a later arrival Commonwealth {}.",
            first.water_after, second.water_after,
            if later.attempted { "drew again" } else { "skipped the known depleted well" }
        );
    }
    for (truck, stock, aboard, goal) in [
        (Truck::Light, 250, 0, 75),
        (Truck::Medium, 250, 10, 75),
        (Truck::Heavy, 25, 10, 75),
        (Truck::Heavy, 250, 120, 75),
    ] {
        let mut convoy = Convoy::new(
            truck,
            Balances {
                stock,
                aboard,
                unloaded_this_stage: 0,
                cp_spent: 0,
            },
        );
        let mut restored = convoy.clone();
        let tape = provision(&mut convoy.seat(Axis).unwrap(), goal);
        assert_eq!(
            replay_provision(&mut restored, &tape).unwrap(),
            convoy.seat(Axis).unwrap().view()
        );
        for (view, order) in tape {
            println!(
                "{truck:?} goal {goal}, dump {}, aboard {}, CP left {}. {}",
                view.stock,
                view.aboard,
                view.remaining_cp,
                order.map_or_else(|| "Stop".to_string(), |o| format!("{o:?}"))
            );
        }
    }
    println!("Bir and convoy replays matched.");
}
