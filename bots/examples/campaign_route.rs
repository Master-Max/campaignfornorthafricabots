//! Private GT1 practice at §48 V.H.1–3.a. Synthetic A10, normal weather,
//! sole and final mover, no eligible Reaction, no §21.41 origin exception.
//! Both sides certify all other H.2 work clear. See engine/fixtures/
//! halfaya-movement.md. An abstention or denial leaves H.1 with the host.

use cna_engine::{
    allowance::Allowance,
    campaign_route::{CampaignRoute, Error, Order, Receipt, Reject, Setup, Stock, Unit, View},
    equipment::Tank,
    fuel::Supply,
    full_clock::{self as full, FullClock, Input, Required, Work},
    halfaya::Window,
    protocol,
    weather::Weather,
    Side::{self, Axis, Commonwealth},
};

pub mod policy {
    use cna_engine::{
        board::CampaignBoard,
        calendar::CampaignDate,
        campaign_route::{Order, Source, View},
        halfaya, movement,
        protocol::RepairEntry,
    };
    use std::{
        cmp::Reverse,
        collections::{BTreeSet, BinaryHeap},
    };

    // §§8.13, 8.33–47. Search the small September patch beyond this
    // segment's budget. Break ties by BP, then canonical path. Only the
    // public Halfaya quote can admit an edge, never a clearance probe.
    fn shortest(origin: &str, goal: &str) -> Option<Vec<&'static str>> {
        let board = CampaignBoard::atlas();
        let start = board.resolve(origin).ok()?.id;
        let mut queue = BinaryHeap::from([Reverse((0, 0, vec![start]))]);
        let mut settled = BTreeSet::new();
        while let Some(Reverse((_, _, path))) = queue.pop() {
            let here = *path.last()?;
            if !settled.insert(here) {
                continue;
            }
            if here == goal {
                return Some(path);
            }
            for (_, next) in board.neighbors(here).ok()? {
                if !settled.contains(next.id) {
                    let mut candidate = path.clone();
                    candidate.push(next.id);
                    if let Ok(cost) = halfaya::quote(&candidate) {
                        queue.push(Reverse((cost.half_cp, cost.half_bp, candidate)));
                    }
                }
            }
        }
        None
    }

    /// Longest affordable prefix. Price each proposed segment as a whole
    /// (§§49.13–16, September 097–098), preferring onboard on a tie.
    pub fn choose(view: &View, date: CampaignDate, goal: &str) -> Option<Order> {
        if view.closed || view.usable_half_cp() == 0 {
            return None;
        }
        let unit = &view.unit;
        let rate = unit.model.ratings(date).fuel_rate;
        let path = shortest(&unit.hex, goal)?;
        for end in (2..=path.len()).rev() {
            let cost = halfaya::quote(&path[..end]).ok()?;
            if u32::from(cost.half_cp) > view.usable_half_cp() {
                continue;
            }
            let fuel = movement::quote(&[cost.half_cp], rate, unit.tank.mobile)
                .ok()?
                .fuel;
            let source = if unit.onboard >= fuel {
                Source::Onboard
            } else if let Some(stock) = view.stock.as_ref().filter(|s| s.points >= fuel) {
                Source::External(stock.id.clone())
            } else {
                continue;
            };
            return Some(Order {
                revision: view.revision,
                unit: unit.id.clone(),
                path: path[..end].iter().map(|id| id.to_string()).collect(),
                source,
            });
        }
        None
    }

    /// §21.42–44 at H.3.a. Mobility alone grants no authority to fight.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum Status {
        Mobile { usable_half_cp: u32 },
        Broken(RepairEntry),
    }

    pub fn observe(view: &View) -> Status {
        if view.unit.tank.barred_from_combat_by_breakdown() {
            Status::Broken(view.repair.clone().expect("broken A10 has a marker"))
        } else {
            Status::Mobile {
                usable_half_cp: view.usable_half_cp(),
            }
        }
    }
}

// Host only. Follow the reviewed campaign-route fixture's clock readings.
// §64.4 Italian initiative, Axis chooses second. Certify unrelated work
// including Air in sequence, without adjudicating those mechanics here.
pub fn opening() -> FullClock {
    let mut clock = FullClock::new(full::Rulings {
        landing: full::Landing::ScheduledStage,
        axis_planning: full::Planning::Arrival,
        production: full::Planning::Arrival,
        horizon: full::Horizon::OneMonth,
        table: full::TableDate::PlanningMonth,
        opening_production: full::OpeningMonth::Due,
        opening_pilots: full::OpeningMonth::Due,
        axis_rail: full::AxisRail::AxisTruckConvoy,
        reaction: full::Reaction::NonPhasing,
        after_patrol: full::AfterPatrol::ExchangeRoles,
    });
    loop {
        let v = clock.view();
        let input = match v.required {
            Required::DetermineInitiative => Input::Initiative(Axis),
            Required::ChooseOrder(side) => Input::Decide(side, full::Decision::Second),
            Required::ArrangeOrganization => Input::Arrange(full::Segment::PRINTED),
            Required::Joint(work) => {
                clock.apply(v.revision, Input::Seal(Axis, work)).unwrap();
                Input::Seal(Commonwealth, work)
            }
            Required::Host(Work::Movement { .. }) => return clock,
            Required::Host(work) => Input::Complete(work),
            _ => unreachable!(),
        };
        clock.apply(v.revision, input).unwrap();
    }
}

pub fn setup(onboard: u32, dump: u32) -> Setup {
    let origin = "C4120";
    let clear = [
        "C3718", "C3818", "C3918", "C3919", "C3920", "C4018", "C4019", "C4020", "C4118", "C4119",
        "C4120",
    ]
    .map(String::from);
    Setup {
        unit: Unit {
            id: "A10-01".into(),
            owner: Commonwealth,
            model: Tank::A10Cruiser,
            hex: origin.into(),
            allowance: Allowance::new(1, 15, 0).unwrap(),
            onboard,
            tank: protocol::Tank {
                cumulative_half_bp: 0,
                mobile: 1,
                broken: 0,
            },
        },
        stock: Some(Stock {
            id: "01".into(),
            hex: origin.into(),
            supply: Supply::Dump,
            points: dump,
        }),
        window: Window {
            eligible: true,
            occupancy: clear.to_vec(),
            traffic: clear.into(),
        },
        weather: Weather::Normal,
        final_mover: true,
        no_reaction: true,
        otherwise_clear: [Axis, Commonwealth],
        marker_id: "007".into(),
        dice: Some([5, 6]),
    }
}

/// Private host journal, including the independent inputs needed to
/// distinguish draws even when the authorized observations coincide.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Journal {
    opening: FullClock,
    setup: Setup,
    actor: Side,
    pub order: Option<Order>,
    pub outcome: Option<Result<Receipt, Reject>>,
    pub after: View,
    pub clock: FullClock,
}

fn run(
    opening: FullClock,
    setup: Setup,
    actor: Side,
    decide: impl FnOnce(&View) -> Option<Order>,
) -> Result<Journal, Error> {
    let mut clock = opening;
    let mut route = CampaignRoute::open(&clock, setup.clone())?;
    let mut seat = route.seat(&mut clock, actor).ok_or(Error::WrongWindow)?;
    let order = decide(&seat.view());
    let outcome = order.clone().map(|intent| seat.submit(intent));
    let after = seat.view();
    Ok(Journal {
        opening,
        setup,
        actor,
        order,
        outcome,
        after,
        clock,
    })
}

pub fn practice(clock: FullClock, setup: Setup, actor: Side, goal: &str) -> Result<Journal, Error> {
    let date = clock.view().date;
    run(clock, setup, actor, |view| policy::choose(view, date, goal))
}

/// No goals or new policy decisions. Reapply even a denied attempt, and
/// compare the untouched seat and clock for an explicit abstention.
pub fn replay(
    clock: FullClock,
    setup: Setup,
    actor: Side,
    saved: &Journal,
) -> Result<Journal, Error> {
    let repeated = run(clock, setup, actor, |_| saved.order.clone())?;
    if &repeated != saved {
        return Err(Error::ReplayMismatch);
    }
    Ok(repeated)
}

impl Journal {
    pub fn position(&self) -> Option<policy::Status> {
        (self.clock.view().required == Required::Joint(Work::Position))
            .then(|| policy::observe(&self.after))
    }
}

#[cfg(not(test))]
fn main() -> Result<(), Error> {
    let clock = opening();
    let mut denied = setup(6, 0);
    denied.window.traffic.clear();
    for (inputs, goal) in [
        (setup(2, 1), "C3718"),
        (setup(2, 5), "C3718"),
        (setup(6, 5), "C4020"),
        (setup(1, 1), "C3718"),
        (denied, "C3718"),
    ] {
        let saved = practice(clock, inputs.clone(), Commonwealth, goal)?;
        replay(clock, inputs, Commonwealth, &saved)?;
        match (&saved.order, &saved.outcome) {
            (Some(order), Some(Ok(receipt))) => println!(
                "Goal {goal}, {} via {:?}, {} FP spent, {} onboard, {} in dump, H.3 {:?}",
                order.path.join(" → "),
                order.source,
                receipt.spent_fp,
                saved.after.unit.onboard,
                saved.after.stock.as_ref().unwrap().points,
                saved.position().unwrap()
            ),
            (_, Some(Err(Reject))) => println!("Goal {goal}, denied in H.1"),
            (_, None) => println!("Goal {goal}, abstain in H.1"),
            _ => unreachable!(),
        }
    }
    Ok(())
}
