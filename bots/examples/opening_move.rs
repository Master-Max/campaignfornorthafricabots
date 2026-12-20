//! Private §64 GT1 Stage 1 rehearsal. Italy chooses B. Prior work including
//! Air is host-certified. Stop at joint H.2 or leave H.1 open on abstention.
//! See engine/fixtures/opening-{stack,funding}.md. The load and eligibility
//! findings are independent of the grant and passenger decisions.

#[allow(dead_code)]
#[path = "opening_stack.rs"]
mod stack;

use cna_engine::{
    full_clock::{self as fc, FullClock, Input, Required, Segment, Work},
    opening_move::{Cargo, Facts, Loads, OpeningMove, Parent, Record},
    setup::{
        first_line::{self, FirstLineLedger, Points},
        strength::{Duty, OpeningStrength},
        Setup,
    },
    weather::Weather,
    Side::{self, Axis, Commonwealth},
};
pub use stack::policy::DutyGoal;

pub mod policy {
    use cna_engine::{
        halfaya, movement,
        occupancy::{self, Entry},
        opening_move::{
            Approach, Order,
            Parent::{self, Rha, Rnf},
            Receipt, Reject, Seat, Unit, View,
        },
        stacking::Route,
    };

    #[derive(Clone, Copy, Debug)]
    pub struct Goal {
        /// Try to send both before considering just the priority parent.
        pub try_both: bool,
        pub priority: Parent,
        pub allow_bypass: bool,
        pub keep_fp: u32,
    }

    fn vehicles(parent: Parent, unit: &Unit) -> u16 {
        unit.assigned.light + unit.assigned.medium + if parent == Rha { unit.toe } else { 0 }
    }

    // Check the friendly load after each arrival. Only an actual vehicle
    // arrival claims track space. A previous foot stop counts on that track.
    fn affordable(v: &View, order: Order, keep_fp: u32) -> Option<()> {
        let track = halfaya::quote(&["C3721", "C3821"]).ok()?;
        let cp = match order.approach {
            Approach::Track => track.half_cp,
            Approach::Bypass => 4, // §8.37 r01 Clear, 2 CP for either class
        };
        let mut fuel = v.fuel.filter(|f| v.hex(f.parent) == Some("C3721"));
        let mut arrivals = Vec::new();
        let second = if order.first == Rnf { Rha } else { Rnf };
        for p in [order.first, second]
            .into_iter()
            .take(if order.both { 2 } else { 1 })
        {
            let u = v.unit(p);
            // Conservative policy avoids excess CP, including dry foot.
            if !u.eligible || u.allowance.remaining_half_cp() < cp.into() {
                return None;
            }
            let count = vehicles(p, u);
            if count > 0 {
                // No partial issue between dry infantry and its trucks.
                if u.water_issued < u.water_required + count {
                    return None;
                }
                // Provisional §§49.13, 49.16 whole groups, same-hex
                // first-line access across parents. See also p106 and §53.11.
                let bill = movement::quote(&[cp], 1, count.into()).ok()?.fuel;
                let source = fuel.as_mut()?;
                source.points = source.points.checked_sub(bill)?;
                if source.points < keep_fp {
                    return None;
                }
            }
            if fuel.is_some_and(|f| f.parent == p) {
                fuel = None;
            }
            arrivals.push(u.front.to_owned());
            let route = if order.approach == Approach::Track && count > 0 {
                Route::MotorizedTrack
            } else {
                Route::NoClaim
            };
            v.occupancy
                .check(&occupancy::Order {
                    expected_revision: v.occupancy.revision,
                    origin: "C3721".into(),
                    members: arrivals.clone(),
                    entries: vec![Entry {
                        hex: "C3821".into(),
                        route,
                    }],
                })
                .ok()?;
        }
        Some(())
    }

    pub fn choose(v: &View, goal: Goal) -> Option<Order> {
        if v.closed {
            return None;
        }
        for both in [true, false] {
            if both && !goal.try_both {
                continue;
            }
            // Pay the visitor before moving the fuel source. When RNF
            // walks without trucks it needs no fuel and can follow the guns.
            let first = if both {
                if vehicles(Rnf, &v.rnf) == 0 || v.fuel.is_some_and(|f| f.parent == Rnf) {
                    Rha
                } else {
                    Rnf
                }
            } else {
                goal.priority
            };
            for approach in [Approach::Track, Approach::Bypass] {
                if approach == Approach::Bypass && !goal.allow_bypass {
                    continue;
                }
                let order = Order {
                    revision: v.revision,
                    first,
                    both,
                    approach,
                };
                if affordable(v, order, goal.keep_fp).is_some() {
                    return Some(order);
                }
            }
        }
        None
    }

    pub fn act(mut seat: Seat<'_, '_>, goal: Goal) -> Result<Option<Receipt>, Reject> {
        choose(seat.view(), goal)
            .map(|order| seat.submit(order))
            .transpose()
    }
}

pub fn points(light: u16, medium: u16) -> Points {
    Points {
        light,
        medium,
        heavy: 0,
    }
}

pub fn facts(carrier: Parent, rnf_water: u16, rha_water: u16) -> Facts {
    let cargo = Cargo {
        parent: carrier,
        points: 20,
    };
    Facts {
        destination: vec![],
        weather: Weather::Normal,
        clear: true,
        no_reaction: true,
        final_order: true,
        rnf_eligible: true,
        rha_eligible: true,
        prior_foot: None,
        loads: Loads {
            actor: Commonwealth,
            stores_light: carrier,
            stores_medium: [carrier; 2],
            fuel: Some(cargo),
            water: cargo,
            rnf_water,
            rha_water,
        },
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Prefix {
    pub grants: Vec<(Side, first_line::Order)>,
    pub duties: Vec<(Side, Duty)>,
    pub rules: fc::Rulings,
    pub steps: Vec<(u64, Input)>,
}

pub struct Opening {
    pub setup: Setup,
    pub ledger: FirstLineLedger,
    pub strength: OpeningStrength,
    pub clock: FullClock,
}

impl Opening {
    pub fn prepare(rnf: Points, duty: DutyGoal) -> Option<(Self, Prefix)> {
        let setup = Setup::opening().unwrap();
        let mut ledger = FirstLineLedger::opening(&setup).unwrap();
        let rha = points(5u16.checked_sub(rnf.light)?, 5u16.checked_sub(rnf.medium)?);
        stack::assign_trucks(
            ledger.seat(Commonwealth).unwrap(),
            &[("s07-r06-c15", rnf), ("s07-r04-c08", rha)],
        )
        .ok()?;
        let mut strength = OpeningStrength::opening(&setup, &ledger).unwrap();
        stack::select_duty(strength.seat(Commonwealth).unwrap(), duty).unwrap()?;
        let rules = fc::Rulings {
            landing: fc::Landing::ScheduledStage,
            axis_planning: fc::Planning::Arrival,
            production: fc::Planning::Arrival,
            horizon: fc::Horizon::OneMonth,
            table: fc::TableDate::PlanningMonth,
            opening_production: fc::OpeningMonth::Due,
            opening_pilots: fc::OpeningMonth::Due,
            axis_rail: fc::AxisRail::AxisTruckConvoy,
            reaction: fc::Reaction::NonPhasing,
            after_patrol: fc::AfterPatrol::ExchangeRoles,
        };
        let mut clock = FullClock::new(rules);
        let mut steps = Vec::new();
        loop {
            let v = clock.view();
            let mut certify = |input| {
                clock.apply(v.revision, input).unwrap();
                steps.push((v.revision, input));
            };
            match v.required {
                Required::DetermineInitiative => certify(Input::Initiative(Axis)),
                Required::ChooseOrder(Axis) => certify(Input::Decide(Axis, fc::Decision::Second)),
                Required::ArrangeOrganization => {
                    let mut order = Segment::PRINTED;
                    order[..6].rotate_right(1); // C.6 before water and attrition
                    certify(Input::Arrange(order));
                }
                Required::Host(Work::Movement { .. }) => break,
                Required::Host(work) => certify(Input::Complete(work)),
                Required::Joint(work) => {
                    certify(Input::Seal(Axis, work));
                    certify(Input::Seal(Commonwealth, work));
                }
                unexpected => panic!("{unexpected:?}"),
            }
        }
        let prefix = Prefix {
            grants: ledger.journal().to_vec(),
            duties: strength.journal().to_vec(),
            rules,
            steps,
        };
        Some((
            Self {
                setup,
                ledger,
                strength,
                clock,
            },
            prefix,
        ))
    }

    pub fn open(&self, facts: Facts) -> Result<OpeningMove<'_>, cna_engine::opening_move::Error> {
        OpeningMove::open(
            &self.setup,
            &self.clock,
            &self.ledger,
            &self.strength,
            facts,
        )
    }
}

/// Host only. Supply original findings independently of the submitted
/// record. No policy or current preferences participate in recovery.
pub fn replay(prefix: &Prefix, facts: Facts, record: &Record) -> Option<FullClock> {
    let setup = Setup::opening().ok()?;
    let ledger = FirstLineLedger::replay(&setup, &prefix.grants).ok()?;
    let strength = OpeningStrength::replay(&setup, &ledger, &prefix.duties).ok()?;
    let mut clock = FullClock::replay(prefix.rules, &prefix.steps).ok()?;
    OpeningMove::replay(&setup, &mut clock, &ledger, &strength, facts, record).ok()?;
    Some(clock)
}

#[cfg(not(test))]
fn main() {
    use Parent::{Rha, Rnf};
    let (opening, prefix) = Opening::prepare(
        points(5, 5),
        DutyGoal::Lift {
            keep_empty: points(5, 2),
        },
    )
    .unwrap();
    let original = facts(Rnf, 11, 6);
    let mut host = opening.open(original.clone()).unwrap();
    let mut clock = opening.clock;
    let goal = policy::Goal {
        try_both: true,
        priority: Rha,
        allow_bypass: true,
        keep_fp: 3,
    };
    let receipt = policy::act(host.seat(&mut clock, Commonwealth).unwrap(), goal)
        .unwrap()
        .unwrap();
    let record = host.record().unwrap();
    assert_eq!(replay(&prefix, original, record), Some(clock));
    let v = receipt.after;
    println!("Private Commonwealth GT1/1 {:?}. RNF {:?}, RHA {:?}, {} FP and {} water left. Next {:?}. Replay matched.",
        record.order, v.hex(Rnf),v.hex(Rha),v.fuel.unwrap().points,v.water.points,clock.view().required);
}
