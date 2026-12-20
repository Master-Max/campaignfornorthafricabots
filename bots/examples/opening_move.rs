//! Private §64 GT1 Stage 1 rehearsal. Italy chooses B. Prior work including
//! Air is host-certified. Stop at joint H.3.a or leave H.1 open on abstention.
//! See engine/fixtures/opening-{stack,funding,response,bypass}.md and
//! libyan-opening.md. Seal §59.2 before §48, then require unchanged
//! Italian deployments through Position. No §19.43 or H.3.c order.

#[path = "opening_move/handoff.rs"]
pub mod handoff;
#[allow(dead_code)]
#[path = "opening_stack.rs"]
mod stack;

use handoff::{Continuity, Run};

use cna_engine::{
    full_clock::{self as fc, FullClock, Input, Required, Segment, Work},
    opening_move::{Cargo, Facts, Journal, Loads, OpeningMove, Parent, Record},
    setup::{
        first_line::{self, FirstLineLedger, Points},
        libyan_deployment as libya,
        strength::{Duty, OpeningStrength},
        Setup,
    },
    weather::Weather,
    Side::{self, Axis, Commonwealth},
};
pub use stack::policy::DutyGoal;

pub mod policy {
    use super::handoff::Observation;
    use cna_engine::{
        full_clock::{self, Required, Work},
        halfaya, movement,
        occupancy::{self, Entry},
        opening_move::{
            Approach, Order,
            Parent::{self, Rha, Rnf},
            Receipt, Reject, Seat, Unit, View,
        },
        setup::{self, libyan_deployment as libya},
        stacking::Route,
        Side::Commonwealth,
    };

    /// Seek a separate foot counter only after preserving the desired
    /// attached infantry strength of 3 Libyan (OA p.148, §§19.13, 59.2).
    #[derive(Clone, Copy, Debug)]
    pub struct DeploymentGoal {
        pub minimum_third_toe: u16,
        pub seek_foot: bool,
    }

    pub fn deployment(view: &libya::View, goal: DeploymentGoal) -> Option<libya::Order> {
        use libya::Choice::*;
        let third = view
            .roster
            .iter()
            .find(|r| r.front() == Some("s02-r03-c06"))?;
        let infantry =
            |r: &&setup::Record| r.attached_to == Some(third.name) && r.code == Some("x");
        let strength = view
            .roster
            .iter()
            .filter(infantry)
            .try_fold(0u16, |sum, r| sum.checked_add(r.deployed_toe?))?;
        let vi = view
            .roster
            .iter()
            .filter(infantry)
            .find(|r| r.front() == Some("s02-r03-c09"))?
            .deployed_toe?;
        let choice = view
            .choices()
            .iter()
            .copied()
            .filter(|choice| {
                let retained = match choice {
                    Intact => Some(strength),
                    SeparateViOnFoot => strength.checked_sub(vi),
                };
                retained.is_some_and(|n| n >= goal.minimum_third_toe)
            })
            .max_by_key(|c| (*c == SeparateViOnFoot) == goal.seek_foot)?;
        Some(libya::Order {
            revision: view.revision,
            choice,
        })
    }

    pub fn deploy(mut seat: libya::Seat<'_>, goal: DeploymentGoal) -> Option<()> {
        let order = deployment(seat.view(), goal)?;
        seat.submit(order).ok()
    }

    #[derive(Clone, Copy, Debug)]
    pub enum Focus {
        Independent,
        InfantryBattalions,
        Guns,
        Armor,
    }

    /// Private inventory at §48 V.H.3.a. Keep both OA assignment and
    /// attachment on each record (§19.13). A gun-bearing HQ or attached
    /// battalion is not a separate deployment or an authorized action.
    pub fn inspect<'a>(seat: &Observation<'a>, goal: Focus) -> Vec<&'a setup::Record> {
        let clock = seat.clock;
        if clock.date.turn() != 1
            || clock.stage != Some(full_clock::Stage::First)
            || clock.phasing != Some(Commonwealth)
            || clock.cycle != Some(1)
            || clock.required != Required::Joint(Work::Position)
        {
            return vec![];
        }
        let Some(own) = seat.axis else { return vec![] };
        let mut records: Vec<_> = own
            .roster
            .iter()
            .filter(|r| match goal {
                Focus::Independent => r.attached_to.is_none(),
                Focus::InfantryBattalions => r.code == Some("x"),
                Focus::Guns => matches!(r.code, Some("h" | "jj")),
                Focus::Armor => r.code == Some("k"),
            })
            .collect();
        records.sort_by_key(|r| r.front());
        records
    }

    /// Independent inventory for later checks only. No funds, eligibility
    /// or action follow from this observation at Position (§§13.25, 19.43).
    pub fn foot_candidate<'a>(seat: &Observation<'a>) -> Option<&'a setup::Record> {
        let vi = seat.separate_foot?;
        inspect(seat, Focus::Independent)
            .contains(&vi)
            .then_some(vi)
    }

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
    pub deployment: Vec<(Side, libya::Order)>,
    pub frozen: libya::View,
    pub continuity: Continuity,
    pub grants: Vec<(Side, first_line::Order)>,
    pub duties: Vec<(Side, Duty)>,
    pub rules: fc::Rulings,
    pub steps: Vec<(u64, Input)>,
}

pub struct Opening {
    setup: Setup,
    division: libya::Ledger,
    ledger: FirstLineLedger,
    strength: OpeningStrength,
    prefix: Prefix,
    clock: FullClock,
}

impl Opening {
    /// A run advances a copy. The starting clock belongs to the sealed prefix.
    pub fn clock(&self) -> FullClock {
        self.clock
    }

    // This rehearsal has no city proposal log. Expose only a read-only
    // reference seat for comparing the printed roster with the live one.
    #[cfg(test)]
    pub fn printed(&self, side: Side) -> cna_engine::setup::Seat<'_> {
        self.setup.seat(side)
    }

    pub fn prepare(
        rnf: Points,
        duty: DutyGoal,
        goal: policy::DeploymentGoal,
        continuity: Continuity,
    ) -> Option<(Self, Prefix)> {
        let setup = Setup::opening().ok()?;
        let mut division = libya::Ledger::opening(&setup).ok()?;
        policy::deploy(division.seat(Axis).ok()?, goal)?;
        let frozen = division.completed()?.axis().clone();
        continuity.verify()?;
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
            deployment: division.journal().to_vec(),
            frozen,
            continuity,
            grants: ledger.journal().to_vec(),
            duties: strength.journal().to_vec(),
            rules,
            steps,
        };
        Some((
            Self {
                setup,
                division,
                prefix: prefix.clone(),
                ledger,
                strength,
                clock,
            },
            prefix,
        ))
    }

    pub fn open(&self, facts: Facts) -> Result<Run<'_>, cna_engine::opening_move::Error> {
        let movement = OpeningMove::open(
            &self.setup,
            &self.clock,
            &self.ledger,
            &self.strength,
            facts,
        )?;
        Ok(Run::new(self, movement))
    }

    pub fn from_prefix(prefix: &Prefix) -> Option<Self> {
        let setup = Setup::opening().ok()?;
        let division = libya::Ledger::replay(&setup, &prefix.deployment, 1).ok()?;
        if division.completed()?.axis() != &prefix.frozen {
            return None;
        }
        prefix.continuity.verify()?;
        let ledger = FirstLineLedger::replay(&setup, &prefix.grants).ok()?;
        let strength = OpeningStrength::replay(&setup, &ledger, &prefix.duties).ok()?;
        strength.completed()?;
        let clock = FullClock::replay(prefix.rules, &prefix.steps).ok()?;
        let v = clock.view();
        if v.date.turn() != 1
            || v.stage != Some(fc::Stage::First)
            || v.cycle != Some(1)
            || v.phasing != Some(Commonwealth)
            || v.required != Required::Host(Work::Movement { reacting: Axis })
        {
            return None;
        }
        Some(Self {
            setup,
            division,
            prefix: prefix.clone(),
            ledger,
            strength,
            clock,
        })
    }

    /// Host only. Keep the terminal clock independently of the journal,
    /// including its private pending seal. Recovery never calls a policy.
    fn recover(
        &self,
        facts: Facts,
        journal: &Journal,
        terminal: &FullClock,
    ) -> Option<(Run<'_>, FullClock)> {
        let mut clock = self.clock;
        let host = OpeningMove::replay_through_breakdown(
            &self.setup,
            &mut clock,
            &self.ledger,
            &self.strength,
            facts,
            journal,
            terminal,
        )
        .ok()?;
        Some((Run::new(self, host), clock))
    }
}

/// Host only. Supply original findings independently of the submitted
/// record. No policy or current preferences participate in recovery.
pub fn replay(prefix: &Prefix, facts: Facts, record: &Record) -> Option<FullClock> {
    let opening = Opening::from_prefix(prefix)?;
    let mut clock = opening.clock();
    OpeningMove::replay(
        &opening.setup,
        &mut clock,
        &opening.ledger,
        &opening.strength,
        facts,
        record,
    )
    .ok()?;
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
        policy::DeploymentGoal {
            minimum_third_toe: 10,
            seek_foot: true,
        },
        Continuity::UNCHANGED,
    )
    .unwrap();
    let original = facts(Rnf, 11, 6);
    let mut host = opening.open(original.clone()).unwrap();
    let mut clock = opening.clock();
    println!(
        "Public H.1 {:?}",
        host.observe(&mut clock, Axis).unwrap().map
    );
    let goal = policy::Goal {
        try_both: true,
        priority: Rha,
        allow_bypass: true,
        keep_fp: 3,
    };
    policy::act(host.seat(&mut clock, Commonwealth).unwrap(), goal)
        .unwrap()
        .unwrap();
    assert_eq!(
        replay(&prefix, original.clone(), host.record().unwrap()),
        Some(clock)
    );
    let revision = clock.view().revision;
    for side in [Axis, Commonwealth] {
        host.confirm_breakdown(&mut clock, side, revision, true)
            .unwrap();
    }
    let saved = host.save(&clock).unwrap();
    let restored = Opening::from_prefix(&prefix).unwrap();
    let (mut recovered, mut end) = restored.restore(original, &saved, &clock).unwrap();
    for side in [Axis, Commonwealth] {
        assert_eq!(
            host.observe(&mut clock, side),
            recovered.observe(&mut end, side)
        );
    }
    let owner = host.observe(&mut clock, Commonwealth).unwrap();
    println!("Public H.3.a {:?}", owner.map);
    let v = owner.commonwealth.unwrap();
    println!("Private Commonwealth GT1/1. RNF {:?}, RHA {:?}, {} FP and {} water left. H.2 {:?}. Next {:?}. Replay matched.",
        v.hex(Rnf),v.hex(Rha),v.fuel.unwrap().points,v.water.points,owner.trucks.unwrap(),owner.clock.required);
    let axis = host.observe(&mut clock, Axis).unwrap();
    use policy::Focus::*;
    for focus in [Independent, InfantryBattalions, Guns, Armor] {
        let records = policy::inspect(&axis, focus);
        println!(
            "Private Axis C3920 {focus:?} inventory. {:?}",
            records.iter().map(|r| r.name).collect::<Vec<_>>()
        );
    }
    println!(
        "Private Axis separate foot candidate only {:?}",
        policy::foot_candidate(&axis).and_then(|r| r.front())
    );
}
