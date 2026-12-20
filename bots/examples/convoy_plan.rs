//! Private September practice, §§64.2–4, 60.37 and 56.21–27.
//! Use the FullClock reading of campaign/first-stage (I–IV before V.A).
//! The direct V.A entry in engine/fixtures/september-convoys.md would skip
//! GT1 III.A. Here both weeks are sealed before I, one roll each, and III.A
//! only confirms GT2 (convoy/september-plans). Both questions remain open.
//! Stop before reconnaissance. No attacks, landings, dump credits or GT3.
use cna_engine::{
    convoy_plan::{Error, OpeningConvoys, Principal, Record, Rulings},
    full_clock::{self as full, FullClock, Input, Work},
    Side::{Axis, Commonwealth},
};

pub mod policy {
    use cna_engine::{
        convoy_plan::{Convoy, Interval, Order, View},
        ports::{Port, Supplies},
    };

    #[derive(Clone, Copy)]
    pub enum Item {
        Ammo,
        Fuel,
        Stores,
    }

    impl Item {
        fn slot(self, cargo: &mut Supplies) -> &mut u32 {
            match self {
                Self::Ammo => &mut cargo.ammo,
                Self::Fuel => &mut cargo.fuel,
                Self::Stores => &mut cargo.stores,
            }
        }

        fn weight(self) -> u64 {
            let mut unit = Supplies::default();
            *self.slot(&mut unit) = 1;
            unit.ton_24ths()
        }

        fn points(self, mut cargo: Supplies) -> u32 {
            *self.slot(&mut cargo)
        }
    }

    /// Cumulative September target in points at this port. A later, higher
    /// target can top up the same item after more urgent requests.
    pub type Goal = (Port, Item, u32);

    /// Fill in priority order, earliest stage first (September item 106).
    /// A full port or an indivisible point needn't block a later request.
    pub fn choose(view: View<'_>, goals: &[Goal]) -> Option<Order> {
        let capacity = view.pending?;
        let mut space = u64::from(capacity.tons) * 24;
        let mut lanes = view.routes.map(|route| Convoy {
            lane: route.lane.into(),
            port: route.port,
            stages: [Supplies::default(); 3],
        });
        for &(port, item, target) in goals {
            let Some(index) = view.routes.iter().position(|route| route.port == port) else {
                continue;
            };
            let Some(tons) = view.routes[index].tons else {
                continue; // No assumption about disputed Tobruk efficiency.
            };
            // Repeated targets also count this week's draft allocations.
            let mut need = view
                .committed
                .iter()
                .flat_map(|p| &p.convoys)
                .chain(&lanes)
                .filter(|c| c.port == port)
                .flat_map(|c| c.stages)
                .fold(target, |n, cargo| n.saturating_sub(item.points(cargo)));

            let lane = &mut lanes[index];
            let weight = item.weight();
            let limit = u64::from(tons) * 24;
            let mut weekly = lane.ton_24ths();
            for stage in &mut lane.stages {
                let used = match view.interval {
                    Interval::GameTurn => weekly,
                    Interval::OperationsStage => stage.ton_24ths(),
                };
                let room = space.min(limit - used);
                let points = u64::from(need).min(room / weight) as u32;
                let load = u64::from(points) * weight;
                *item.slot(stage) += points;
                need -= points;
                space -= load;
                weekly += load;
            }
        }
        let convoys: Vec<_> = lanes.into_iter().filter(|c| c.ton_24ths() > 0).collect();
        (!convoys.is_empty()).then_some(Order {
            due: capacity.due,
            convoys,
        })
    }
}

// Trusted host only. An abstention leaves the current offer open. §56.12
// needs at least one convoy, so the clock cannot start with an empty week.
pub fn book(
    rules: Rulings,
    dice: [u8; 2],
    goals: &[policy::Goal],
) -> Result<OpeningConvoys, Error> {
    let mut book = OpeningConvoys::new(rules);
    for die in dice {
        let due = book.needs_roll().ok_or(Error::Closed)?;
        book.roll(due, die)?;
        let mut seat = book.seat(Principal::Logistics(Axis)).unwrap();
        let Some(order) = policy::choose(seat.view(), goals) else {
            break;
        };
        seat.submit(order)?;
    }
    Ok(book)
}

// As in the works exercise, defer replacement and rail work to Operations.
// No port, landing or production timing ruling is settled by this clock.
pub const CLOCK: full::Rulings = full::Rulings {
    landing: full::Landing::ScheduledStage,
    axis_planning: full::Planning::Arrival,
    production: full::Planning::Arrival,
    horizon: full::Horizon::TwoMonths,
    table: full::TableDate::PlanningMonth,
    opening_production: full::OpeningMonth::Due,
    opening_pilots: full::OpeningMonth::Due,
    axis_rail: full::AxisRail::AxisTruckConvoy,
    reaction: full::Reaction::NonPhasing,
    after_patrol: full::AfterPatrol::ExchangeRoles,
};

pub type History = Vec<(u64, Input)>;

pub fn confirm(book: &OpeningConvoys) -> Result<(FullClock, History), Error> {
    book.plans()?;
    let (mut clock, mut history) = before_schedule()?;
    let revision = clock.view().revision;
    history.push((revision, book.confirm_preplanned(&mut clock, revision)?));
    Ok((clock, history))
}

/// Stop at III.A so a receipt host can own the confirmation itself.
pub fn before_schedule() -> Result<(FullClock, History), Error> {
    let mut clock = FullClock::new(CLOCK);
    let mut history = Vec::new();
    // §60.6 fixes initiative. The host certifies unrelated §48 II work,
    // including the §64.52 campaign availability check, for this exercise.
    for input in [
        Input::Initiative(Axis),
        Input::Seal(Axis, Work::Designation),
        Input::Seal(Commonwealth, Work::Designation),
        Input::Complete(Work::MaltaAvailability),
        Input::Seal(Axis, Work::StrategicAssignment),
        Input::Seal(Commonwealth, Work::StrategicAssignment),
        Input::Complete(Work::MaltaSuppression),
        Input::Complete(Work::MaltaAntiAircraft),
        Input::Complete(Work::MaltaBombing),
    ] {
        let revision = clock.view().revision;
        clock.apply(revision, input).map_err(Error::Clock)?;
        history.push((revision, input));
    }
    Ok((clock, history))
}

/// Reapply private dice and accepted orders, then repeat the actual handoff
/// at the recorded revision. No current goals or policy calls during replay.
pub fn replay(
    rules: Rulings,
    journal: &[Record],
    history: &[(u64, Input)],
) -> Result<(OpeningConvoys, FullClock), Error> {
    let book = OpeningConvoys::replay(rules, journal, 4)?; // two rolls and two commitments
    let (&(revision, input), prior) = history.split_last().ok_or(Error::ReplayMismatch)?;
    let mut clock = FullClock::replay(CLOCK, prior).map_err(Error::Clock)?;
    if book.confirm_preplanned(&mut clock, revision)? != input {
        return Err(Error::ReplayMismatch);
    }
    Ok((book, clock))
}

#[cfg(not(test))]
fn main() -> Result<(), Error> {
    use cna_engine::{
        convoy_plan::{Interval, Tobruk},
        ports::Port::{Benghazi, Tobruk as TobrukPort, Tripoli},
    };
    use policy::Item::*;

    let rules = Rulings {
        interval: Interval::GameTurn,
        tobruk: Tobruk::ChartLessBlockage,
    };
    let goals = [
        (TobrukPort, Ammo, 200),
        (Benghazi, Stores, 5_000),
        (Tripoli, Fuel, 85_001),
        (Tripoli, Stores, 2_000),
    ];
    let live = book(rules, [1, 2], &goals)?;
    let (clock, history) = confirm(&live)?;
    let (restored, replayed) = replay(rules, live.journal(), &history)?;
    assert_eq!(restored.plans()?, live.plans()?);
    assert_eq!(replayed, clock);

    println!("Private Axis plans under turn limits and chart blockage at Tobruk");
    for plan in live.plans()? {
        println!(
            "GT{} • {} tons allowed, {} unused",
            plan.capacity.due.turn(),
            plan.capacity.tons,
            plan.unused_24ths as f64 / 24.0
        );
        for convoy in &plan.convoys {
            for (i, cargo) in convoy.stages.iter().enumerate() {
                if cargo.ton_24ths() > 0 {
                    println!(
                        "  Stage {} via {} to {:?} • {} ammo, {} fuel, {} stores",
                        i + 1,
                        convoy.lane,
                        convoy.port,
                        cargo.ammo,
                        cargo.fuel,
                        cargo.stores
                    );
                }
            }
        }
    }
    println!("GT1 III.A confirmed GT2 without further roll or charge. Replay matched.");
    Ok(())
}
