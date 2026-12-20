//! Independent examples in fixtures/opening-stack.md and opening-funding.md.
use super::*;
use crate::{
    full_clock::{self as fc, Decision, Segment},
    setup::{first_line as fl, strength::Duty},
    stacking::{Occupant, Position, Unit as Counter},
};
use Approach::{Bypass, Track};
use Parent::{Rha, Rnf};

fn clock(choice: Decision) -> FullClock {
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
    let mut c = FullClock::new(rules);
    let mut steps = vec![];
    loop {
        let v = c.view();
        let mut apply = |input| {
            steps.push((v.revision, input));
            c.apply(v.revision, input).unwrap();
        };
        match v.required {
            Required::DetermineInitiative => apply(Input::Initiative(Axis)),
            Required::ChooseOrder(Axis) => apply(Input::Decide(Axis, choice)),
            Required::ArrangeOrganization => {
                let mut order = Segment::PRINTED;
                order[..=5].rotate_right(1); // C.6, then C.1, before attrition
                apply(Input::Arrange(order));
            }
            Required::Host(Work::Movement { .. }) => break,
            Required::Host(work) => apply(Input::Complete(work)),
            Required::Joint(work) => {
                apply(Input::Seal(Axis, work));
                apply(Input::Seal(Commonwealth, work));
            }
            unexpected => panic!("{unexpected:?}"),
        }
    }
    assert!(steps
        .iter()
        .any(|(_, i)| *i == Input::Complete(Work::OpeningMaintenanceProhibited)));
    FullClock::replay(rules, &steps).unwrap()
}

fn points(light: u16, medium: u16) -> Points {
    Points {
        light,
        medium,
        heavy: 0,
    }
}

struct Opening {
    setup: Setup,
    ledger: FirstLineLedger,
    strength: OpeningStrength,
}

impl Opening {
    fn new(rnf: Points, passengers: Option<Points>) -> Self {
        let setup = Setup::opening().unwrap();
        let mut ledger = FirstLineLedger::opening(&setup).unwrap();
        let shares = [
            ("s07-r06-c15", rnf),
            ("s07-r04-c08", points(5 - rnf.light, 5 - rnf.medium)),
        ]
        .into_iter()
        .filter(|(_, p)| *p != Points::default())
        .map(|(front, points)| fl::Share {
            front: front.into(),
            points,
        })
        .collect();
        for (revision, action) in [fl::Action::Assign(shares), fl::Action::Finalize]
            .into_iter()
            .enumerate()
        {
            ledger
                .seat(Commonwealth)
                .unwrap()
                .submit(fl::Order {
                    hex: "C3721".into(),
                    action,
                    revision,
                })
                .unwrap();
        }
        let mut strength = OpeningStrength::opening(&setup, &ledger).unwrap();
        strength
            .seat(Commonwealth)
            .unwrap()
            .submit(passengers.map_or(Duty::Empty, Duty::CarryRnf))
            .unwrap();
        Self {
            setup,
            ledger,
            strength,
        }
    }

    fn open(&self, clock: &FullClock, facts: Facts) -> Result<OpeningMove<'_>, Error> {
        OpeningMove::open(&self.setup, clock, &self.ledger, &self.strength, facts)
    }
}

fn facts(carrier: Parent, rnf_water: u16, rha_water: u16) -> Facts {
    let load = Cargo {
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
            fuel: Some(load),
            water: load,
            rnf_water,
            rha_water,
        },
    }
}

fn blockers(count: usize) -> Vec<Member> {
    (0..count)
        .map(|i| Member {
            id: format!("friendly-{i}"),
            hex: "C3821".into(),
            occupant: Occupant {
                unit: Counter::Battalion,
                position: Position::OnRoute,
            },
        })
        .collect()
}

fn order(clock: &FullClock, first: Parent, both: bool, approach: Approach) -> Order {
    Order {
        revision: clock.view().revision,
        first,
        both,
        approach,
    }
}

fn reject(host: &mut OpeningMove<'_>, clock: &mut FullClock, order: Order) {
    let before = *clock;
    let journal = host.record().cloned();
    let mut seat = host.seat(clock, Commonwealth).unwrap();
    let start = seat.view().clone();
    assert_eq!(seat.submit(order), Err(Reject));
    assert_eq!(*seat.view(), start);
    assert_eq!(*clock, before);
    assert_eq!(host.record(), journal.as_ref());
}

#[test]
fn guns_only_leave_both_first_line_balances_with_stationary_infantry() {
    let opening = Opening::new(points(5, 5), None);
    let mut c = clock(Decision::Second);
    let mut f = facts(Rnf, 1, 6);
    f.destination = blockers(4);
    f.rnf_eligible = false;
    let mut h = opening.open(&c, f).unwrap();
    assert!(h.seat(&mut c, Axis).is_none());
    let mut stale = order(&c, Rha, false, Track);
    stale.revision -= 1;
    reject(&mut h, &mut c, stale);
    let denied = order(&c, Rnf, false, Track);
    reject(&mut h, &mut c, denied);
    let pay = order(&c, Rha, false, Track);
    let mut seat = h.seat(&mut c, Commonwealth).unwrap();
    let before = seat.view().clone();
    assert_eq!((before.fuel.unwrap().points, before.water.points), (19, 12));
    let receipt = seat.submit(pay).unwrap();
    let v = &receipt.after;
    assert_eq!(receipt.spent_fp, 6);
    assert_eq!((v.hex(Rnf), v.hex(Rha)), (Some("C3721"), Some("C3821")));
    assert_eq!(v.rnf, before.rnf);
    assert_eq!(v.rha.allowance.remaining_half_cp(), 28);
    assert_eq!((v.rha.lights, v.rha.mediums), (None, None));
    assert_eq!((v.rha.water_required, v.rnf.water_required), (6, 1));
    assert_eq!(v.water, before.water);
    assert_eq!(
        v.fuel,
        Some(Cargo {
            parent: Rnf,
            points: 13
        })
    );
    assert_eq!(
        h.record().unwrap().departures[0].receipt.destination.points,
        5
    );
    assert_eq!(c.view().required, Required::Joint(Work::Breakdown));
    assert_eq!(v.revision, pay.revision + 1);
    assert!(v.closed);
    reject(&mut h, &mut c, pay);
    let duplicate = order(&c, Rha, false, Track);
    reject(&mut h, &mut c, duplicate);
}

#[test]
fn foot_uses_track_at_five_but_even_one_empty_light_requires_ordered_bypass() {
    let mut c = clock(Decision::Second);
    let walk = order(&c, Rnf, false, Track);
    let foot = Opening::new(points(0, 0), None);
    let mut f = facts(Rha, 1, 0);
    f.destination = blockers(5);
    let mut h = foot.open(&c, f.clone()).unwrap();
    let v = h
        .seat(&mut c, Commonwealth)
        .unwrap()
        .submit(walk)
        .unwrap()
        .after;
    assert_eq!(
        (v.rnf.allowance.remaining_half_cp(), v.rnf.spent_fp),
        (14, 0)
    );
    assert_eq!((v.fuel.unwrap().points, v.water.points), (19, 18));
    assert_eq!(v.rha.assigned, points(5, 5));
    assert_eq!(v.hex(v.water.parent), Some("C3721"));
    assert_eq!(v.rha.lights.unwrap().stage.half_bp(), 0);
    assert_eq!(
        h.record().unwrap().departures[0].traffic,
        opening::Traffic::FootOnly
    );

    let one = Opening::new(points(1, 0), None);
    let mut c = clock(Decision::Second);
    f.loads.rnf_water = 2;
    let mut h = one.open(&c, f).unwrap();
    reject(&mut h, &mut c, walk);
    let v = h
        .seat(&mut c, Commonwealth)
        .unwrap()
        .submit(Order {
            approach: Bypass,
            ..walk
        })
        .unwrap()
        .after;
    assert!(!v.rnf.motorized);
    assert_eq!(
        (v.rnf.allowance.remaining_half_cp(), v.rnf.spent_fp),
        (12, 1)
    );
    assert_eq!(v.rnf.lights.unwrap().stage.half_bp(), 10);
    assert_eq!(v.rnf.water_required, 2);
    assert_eq!(v.hex(v.fuel.unwrap().parent), Some("C3721"));
    assert_eq!(v.fuel.unwrap().points, 18);
}

#[test]
fn bypass_is_explicit_and_never_overrides_a_six_point_terrain_stop() {
    let opening = Opening::new(points(5, 5), Some(points(0, 3)));
    for count in [5, 6] {
        let mut c = clock(Decision::Second);
        let mut f = facts(Rnf, 1, 6);
        f.destination = blockers(count);
        let mut h = opening.open(&c, f).unwrap();
        let track = order(&c, Rha, false, Track);
        let bypass = order(&c, Rha, false, Bypass);
        reject(&mut h, &mut c, track);
        if count == 6 {
            reject(&mut h, &mut c, bypass);
        } else {
            let v = h
                .seat(&mut c, Commonwealth)
                .unwrap()
                .submit(bypass)
                .unwrap()
                .after;
            assert_eq!(
                (v.rha.allowance.remaining_half_cp(), v.rha.spent_fp),
                (26, 6)
            );
            let guns = v
                .occupancy
                .members
                .iter()
                .find(|m| m.id == v.rha.front)
                .unwrap();
            assert_eq!(guns.occupant.position, Position::OffRoute);
        }
    }
}

#[test]
fn both_departures_pay_every_point_and_retain_separate_basic_allowances_and_bp() {
    for (approach, cp, light_bp, medium_bp) in [(Track, 2, 6, 4), (Bypass, 4, 10, 8)] {
        let opening = Opening::new(points(5, 5), Some(points(0, 3)));
        let mut c = clock(Decision::Second);
        let mut h = opening.open(&c, facts(Rnf, 11, 6)).unwrap();
        let wrong = order(&c, Rnf, true, approach);
        // RNF has already left with the nine remaining FP when the guns
        // try to draw. Even its first stop must roll back.
        reject(&mut h, &mut c, wrong);
        let receipt = h
            .seat(&mut c, Commonwealth)
            .unwrap()
            .submit(Order {
                first: Rha,
                ..wrong
            })
            .unwrap();
        let v = receipt.after;
        assert_eq!(
            (receipt.spent_fp, v.rha.spent_fp, v.rnf.spent_fp),
            (16, 6, 10)
        );
        assert_eq!((v.fuel.unwrap().points, v.water.points), (3, 2));
        assert_eq!((v.hex(Rha), v.hex(Rnf)), (Some("C3821"), Some("C3821")));
        assert_eq!(v.rnf.carrying_rnf, points(0, 3));
        assert_eq!((v.rnf.water_required, v.rha.water_required), (11, 6));
        assert_eq!(v.rnf.allowance.remaining_half_cp(), 40 - cp);
        assert_eq!(v.rha.allowance.remaining_half_cp(), 30 - cp);
        assert_eq!(v.rnf.allowance.cohesion(), 0);
        for (group, cpa, bp) in [(v.rnf.lights, 25, light_bp), (v.rnf.mediums, 20, medium_bp)] {
            let g = group.unwrap();
            assert_eq!((g.stage.mobile(), g.stage.half_bp()), (5, bp));
            assert_eq!(
                (g.allowance.basic_cp(), g.allowance.spent_half_cp()),
                (cpa, cp)
            );
        }
        let record = h.record().unwrap();
        assert_eq!(record.departures.len(), 2);
        assert_eq!(record.departures[1].receipt.destination.points, 2);
        assert_eq!(v.occupancy.revision, 2);
        assert_eq!(v.revision, wrong.revision + 1);
    }
}

#[test]
fn split_loads_follow_their_own_parent_and_unused_water_is_not_refunded() {
    let opening = Opening::new(points(0, 3), Some(points(0, 3)));
    for both in [true, false] {
        let mut c = clock(Decision::Second);
        let mut h = opening.open(&c, facts(Rha, 4, 13)).unwrap();
        let pay = order(&c, Rnf, both, Track);
        let v = h
            .seat(&mut c, Commonwealth)
            .unwrap()
            .submit(pay)
            .unwrap()
            .after;
        assert_eq!(v.rnf.spent_fp, 3);
        assert_eq!(v.rha.spent_fp, if both { 13 } else { 0 });
        assert_eq!(v.fuel.unwrap().points, if both { 3 } else { 16 });
        assert_eq!(v.water.points, 2);
        assert_eq!(
            v.hex(v.water.parent),
            Some(if both { "C3821" } else { "C3721" })
        );
        assert_eq!(v.rha.assigned, points(5, 2));
    }
}

#[test]
fn rejection_on_second_stacking_fuel_water_or_eligibility_check_is_atomic() {
    let opening = Opening::new(points(5, 5), Some(points(0, 3)));
    let mut c = clock(Decision::Second);
    let both = order(&c, Rha, true, Track);
    for case in 0..4 {
        let mut f = facts(Rnf, 11, 6);
        match case {
            0 => f.destination = blockers(4),
            1 => f.loads.fuel.as_mut().unwrap().points = 16, // IV leaves 15
            2 => f.loads.rnf_water = 10,
            _ => f.rnf_eligible = false,
        }
        let mut h = opening.open(&c, f).unwrap();
        reject(&mut h, &mut c, both);
        let one = Order {
            both: false,
            ..both
        };
        assert_eq!(
            h.seat(&mut c, Commonwealth)
                .unwrap()
                .submit(one)
                .unwrap()
                .spent_fp,
            6
        );
        c = clock(Decision::Second);
    }
}

#[test]
fn no_free_tanks_and_short_water_remains_spent() {
    let opening = Opening::new(points(5, 5), None);
    let mut c = clock(Decision::Second);
    let pay = order(&c, Rha, false, Track);
    for fuel in [None, Some(5), Some(6)] {
        let mut f = facts(Rnf, 1, 6);
        f.loads.fuel = fuel.map(|points| Cargo {
            parent: Rnf,
            points,
        });
        let mut h = opening.open(&c, f).unwrap();
        if fuel == Some(6) {
            let v = h
                .seat(&mut c, Commonwealth)
                .unwrap()
                .submit(pay)
                .unwrap()
                .after;
            assert_eq!(v.fuel.unwrap().points, 0);
        } else {
            reject(&mut h, &mut c, pay);
        }
    }
    let mut c = clock(Decision::Second);
    let mut f = facts(Rnf, 1, 5);
    f.loads.water.points = 6;
    let mut h = opening.open(&c, f).unwrap();
    reject(&mut h, &mut c, pay);
    let seat = h.seat(&mut c, Commonwealth).unwrap();
    assert_eq!(
        (seat.view().water.points, seat.view().fuel.unwrap().points),
        (0, 19)
    );
}

#[test]
fn prior_foot_spend_dry_limit_and_cohesion_carry_forward() {
    let opening = Opening::new(points(0, 0), None);
    for prior in [7, 8, 12] {
        for water in [0, 1] {
            let mut c = clock(Decision::Second);
            let mut f = facts(Rha, water, 0);
            f.loads.water.points = water.into();
            f.loads.fuel = None;
            f.prior_foot = Some(
                Allowance::new(1, 8, 0)
                    .unwrap()
                    .spend(Action::OwnVoluntaryMove, 2 * prior)
                    .unwrap(),
            );
            let mut h = opening.open(&c, f).unwrap();
            let walk = order(&c, Rnf, false, Track);
            if prior == 12 || (prior == 8 && water == 0) {
                reject(&mut h, &mut c, walk);
            } else {
                let v = h
                    .seat(&mut c, Commonwealth)
                    .unwrap()
                    .submit(walk)
                    .unwrap()
                    .after;
                assert_eq!(v.rnf.allowance.spent_half_cp(), 2 * (prior + 1));
                assert_eq!(v.rnf.allowance.cohesion(), if prior == 7 { 0 } else { -1 });
                assert_eq!(
                    (v.rnf.water_required, v.rnf.water_issued, v.rnf.toe),
                    (1, water, 3)
                );
            }
        }
    }
}

#[test]
fn require_actual_authority_duties_non_passenger_capacity_and_valid_distribution() {
    let opening = Opening::new(points(5, 5), Some(points(0, 3)));
    let c = clock(Decision::Second);
    let f = facts(Rnf, 11, 6);
    assert!(matches!(
        opening.open(&clock(Decision::First), f.clone()),
        Err(Error::WrongWindow)
    ));
    let draft = FirstLineLedger::opening(&opening.setup).unwrap();
    let other = Opening::new(points(4, 5), Some(points(0, 3)));
    for ledger in [&draft, &other.ledger] {
        assert!(
            OpeningMove::open(&opening.setup, &c, ledger, &opening.strength, f.clone()).is_err()
        );
    }
    let undecided = OpeningStrength::opening(&opening.setup, &opening.ledger).unwrap();
    assert!(OpeningMove::open(&opening.setup, &c, &opening.ledger, &undecided, f.clone()).is_err());
    let split = Opening::new(points(0, 3), Some(points(0, 3)));
    let mut invalid = facts(Rha, 4, 13);
    invalid.loads.stores_medium[0] = Rnf; // all three already carry troops
    assert!(split.open(&c, invalid).is_err());
    for case in 0..10 {
        let mut bad = f.clone();
        match case {
            0 => bad.clear = false,
            1 => bad.final_order = false,
            2 => bad.no_reaction = false,
            3 => bad.weather = Weather::Hot,
            4 => bad.loads.actor = Axis,
            5 => bad.loads.fuel.as_mut().unwrap().points = 51,
            6 => bad.loads.water.points = 41,
            7 => bad.loads.water.points = 17, // IV leaves only 16
            8 => bad.loads.fuel.as_mut().unwrap().parent = Rha,
            _ => bad.prior_foot = Some(Allowance::new(1, 8, 0).unwrap()),
        }
        assert!(matches!(opening.open(&c, bad), Err(Error::InvalidSetup)));
    }
}

#[test]
fn journal_rebuilds_from_prior_decisions_and_rejects_forgery_before_clock_commit() {
    let Opening {
        setup,
        ledger,
        strength,
    } = Opening::new(points(5, 5), Some(points(0, 3)));
    let initial = clock(Decision::Second);
    let mut c = initial;
    let f = facts(Rnf, 11, 6);
    let mut h = OpeningMove::open(&setup, &c, &ledger, &strength, f.clone()).unwrap();
    let pay = order(&c, Rha, true, Track);
    h.seat(&mut c, Commonwealth).unwrap().submit(pay).unwrap();
    let ledger = FirstLineLedger::replay(&setup, ledger.journal()).unwrap();
    let strength = OpeningStrength::replay(&setup, &ledger, strength.journal()).unwrap();
    let mut replay_clock = initial;
    assert!(h.seat(&mut replay_clock, Commonwealth).is_none());
    let record = h.record().unwrap();
    assert_eq!(record.before.fuel.unwrap().points, 19);
    assert_eq!(record.before.water.points, 2);
    for case in 0..6 {
        let mut bad = record.clone();
        match case {
            0 => bad.receipt.after.fuel.as_mut().unwrap().points += 1,
            1 => bad.actor = Axis,
            2 => bad.facts.loads.water.points += 1,
            3 => bad.departures.clear(),
            4 => bad.step.0 += 1,
            _ => bad.before.fuel.as_mut().unwrap().points += 1,
        }
        assert!(matches!(
            OpeningMove::replay(
                &setup,
                &mut replay_clock,
                &ledger,
                &strength,
                f.clone(),
                &bad
            ),
            Err(Error::ReplayMismatch)
        ));
        assert_eq!(replay_clock, initial);
    }
    let replay =
        OpeningMove::replay(&setup, &mut replay_clock, &ledger, &strength, f, record).unwrap();
    assert_eq!(h.record(), replay.record());
    assert_eq!(replay_clock, c);
}

mod breakdown_cases;
