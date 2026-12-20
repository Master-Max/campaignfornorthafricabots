//! fixtures/frontier-ammo.md, two Lights only, first H.1.
use super::*;
use crate::{
    full_clock::{self as fc, Decision, Segment},
    opening_move::{self as om, Approach, Loads},
    setup::{
        first_line::{self as fl, Points},
        strength::Duty,
    },
    weather::Weather,
};
use Parent::{Rha, Rnf};

fn initial() -> FullClock {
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
    FullClock::new(rules)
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

    fn start<'a>(&'a self, facts: &'a Facts) -> Start<'a> {
        Start {
            setup: &self.setup,
            ledger: &self.ledger,
            strength: &self.strength,
            facts,
        }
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

fn advance_to(host: &mut Ammunition, clock: &mut FullClock, goal: Work) {
    loop {
        let v = clock.view();
        match v.required {
            Required::Joint(work) | Required::Host(work) if work == goal => return,
            Required::Joint(work) => {
                for side in [Commonwealth, Axis] {
                    host.advance(clock, v.revision, Input::Seal(side, work))
                        .unwrap();
                }
            }
            other => {
                let input = match other {
                    Required::DetermineInitiative => Input::Initiative(Axis),
                    Required::ChooseOrder(Axis) => Input::Decide(Axis, Decision::Second),
                    Required::ArrangeOrganization => {
                        let mut order = Segment::PRINTED;
                        order[..6].rotate_right(1);
                        Input::Arrange(order)
                    }
                    Required::Host(work) => Input::Complete(work),
                    _ => panic!("{other:?}"),
                };
                host.advance(clock, v.revision, input).unwrap();
            }
        }
    }
}

fn submit(host: &mut Ammunition, clock: &FullClock, choice: Choice) -> Result<(), Reject> {
    host.seat(clock, Commonwealth).unwrap().submit(Order {
        revision: clock.view().revision,
        choice,
    })
}

fn run_move<'s>(
    start: Start<'s>,
    clock: &mut FullClock,
    first: Parent,
    both: bool,
) -> OpeningMove<'s> {
    let mut movement = OpeningMove::open(
        start.setup,
        clock,
        start.ledger,
        start.strength,
        start.facts.clone(),
    )
    .unwrap();
    let order = om::Order {
        revision: clock.view().revision,
        first,
        both,
        approach: Approach::Track,
    };
    movement
        .seat(clock, Commonwealth)
        .unwrap()
        .submit(order)
        .unwrap();
    movement
}

const H1: Work = Work::Movement { reacting: Axis };

#[test]
fn both_assignments_leave_or_issue_then_follow_the_actual_stop() {
    let mut shared = Issue::default();
    shared.rnf[0] = [2, 0];
    shared.rha[5] = [0, 2];
    let mut infantry = Issue::default();
    infantry.rnf[1] = [2, 0];
    infantry.rnf[2] = [0, 2];
    let mut gun = Issue::default();
    gun.rha[1] = [2, 1];
    for (owner, assigned, f) in [
        (Rnf, points(5, 5), facts(Rnf, 11, 6)),
        (Rha, points(0, 3), facts(Rha, 4, 13)),
    ] {
        let opening = Opening::new(assigned, Some(points(0, 3)));
        let start = opening.start(&f);
        for (load, issue, left) in [
            (0, Issue::default(), [0, 0]),
            (2, Issue::default(), [2, 2]),
            (2, shared, [0, 0]),
            (2, infantry, [0, 0]),
            (2, gun, [0, 1]),
        ] {
            for (first, both) in [(Rnf, false), (Rha, false), (owner.other(), true)] {
                let mut c = initial();
                let mut host = Ammunition::open(start, &c).unwrap();
                let view = host.seat(&c, Commonwealth).unwrap().view().clone();
                assert_eq!(view.capacity, 2);
                assert_eq!(
                    (view.spare_rnf, view.spare_rha),
                    if owner == Rnf { (2, 0) } else { (0, 2) }
                );
                submit(
                    &mut host,
                    &c,
                    Choice::Load(
                        [Cargo {
                            parent: owner,
                            points: load,
                        }; 2],
                    ),
                )
                .unwrap();
                advance_to(&mut host, &mut c, Work::Supply);
                submit(&mut host, &c, Choice::Distribute(issue)).unwrap();
                advance_to(&mut host, &mut c, H1);
                let movement = run_move(start, &mut c, first, both);
                host.follow(&c, &movement).unwrap();
                assert!(host.follow(&c, &movement).is_err());
                assert!(host.seat(&c, Axis).is_none());
                let v = host.seat(&c, Commonwealth).unwrap().view().clone();
                assert_eq!(v.clock.required, Required::Joint(Work::Breakdown));
                assert_eq!(v.personal, Some(issue));
                assert_eq!(
                    v.lights.unwrap(),
                    left.map(|points| Cargo {
                        parent: owner,
                        points
                    })
                );
                for parent in [Rnf, Rha] {
                    assert_eq!(
                        v.hex(parent),
                        if both || parent == first {
                            "C3821"
                        } else {
                            "C3721"
                        }
                    );
                }
                let mut replay = Ammunition::replay(start, &initial(), host.history(), &c).unwrap();
                assert_eq!(replay.seat(&c, Commonwealth).unwrap().view(), &v);
                assert_eq!(replay.history(), host.history());
            }
        }
    }
}

#[test]
fn setup_needs_actual_passengers_and_spare_carriers_even_for_empty_loads() {
    let o = Opening::new(points(5, 5), Some(points(0, 3)));
    let mixed = Opening::new(points(5, 5), Some(points(2, 2)));
    let f = facts(Rnf, 11, 6);
    let c = initial();
    assert!(Ammunition::open(mixed.start(&f), &c).is_err());
    let mut bad = f.clone();
    bad.loads.stores_medium[0] = Rha;
    assert!(Ammunition::open(o.start(&bad), &c).is_err());
    let mut h = Ammunition::open(o.start(&f), &c).unwrap();
    assert!(h.seat(&c, Axis).is_none());
    for (parent, points) in [(Rha, 0), (Rnf, 3)] {
        assert_eq!(
            submit(&mut h, &c, Choice::Load([Cargo { parent, points }; 2])),
            Err(Reject)
        );
    }
    assert!(h.history().is_empty());
}

#[test]
fn explicit_once_only_orders_and_atomic_source_debits() {
    let o = Opening::new(points(5, 5), Some(points(0, 3)));
    let f = facts(Rnf, 11, 6);
    let start = o.start(&f);
    let mut c = initial();
    let mut h = Ammunition::open(start, &c).unwrap();
    assert!(h.advance(&mut c, 0, Input::Initiative(Axis)).is_err());
    let load = Choice::Load(
        [Cargo {
            parent: Rnf,
            points: 2,
        }; 2],
    );
    submit(&mut h, &c, load).unwrap();
    assert_eq!(submit(&mut h, &c, load), Err(Reject));
    let leave = Choice::Distribute(Issue::default());
    assert_eq!(submit(&mut h, &c, leave), Err(Reject));
    advance_to(&mut h, &mut c, Work::Supply);
    assert!(Ammunition::open(start, &c).is_err());
    assert!(h.seat(&initial(), Commonwealth).is_none());
    let rev = c.view().revision;
    let before = c;
    assert!(h
        .advance(&mut c, rev, Input::Seal(Commonwealth, Work::Supply))
        .is_err());
    assert_eq!(before, c);
    h.advance(&mut c, rev, Input::Seal(Axis, Work::Supply))
        .unwrap();
    assert!(h.seat(&before, Commonwealth).is_none());
    assert!(Ammunition::replay(start, &initial(), h.history(), &before).is_err());
    let mut seat = h.seat(&c, Commonwealth).unwrap();
    assert_eq!(
        seat.submit(Order {
            revision: rev - 1,
            choice: leave
        }),
        Err(Reject)
    );
    let prior = seat.view().clone();
    for (inf, gun) in [
        ([2, 0], [2, 0]),
        ([2, 1], [0, 0]),
        ([0, 0], [2, 2]),
        ([1, 0], [0, 0]),
        ([255, 255], [0, 0]),
    ] {
        let mut issue = Issue::default();
        issue.rnf[0] = inf;
        issue.rha[0] = gun;
        assert_eq!(submit(&mut h, &c, Choice::Distribute(issue)), Err(Reject));
        assert_eq!(h.seat(&c, Commonwealth).unwrap().view(), &prior);
    }
    submit(&mut h, &c, leave).unwrap();
    assert_eq!(submit(&mut h, &c, leave), Err(Reject));
    h.advance(&mut c, rev, Input::Seal(Commonwealth, Work::Supply))
        .unwrap();
    assert_eq!(submit(&mut h, &c, leave), Err(Reject));
    advance_to(&mut h, &mut c, H1);
    let r = c.view().revision;
    assert!(h.advance(&mut c, r, Input::Complete(H1)).is_err());
    let mut other = f.clone();
    other.loads.water.points = 21;
    let mut different = c;
    let wrong = run_move(o.start(&other), &mut different, Rha, false);
    assert!(h.follow(&different, &wrong).is_err());
    let movement = run_move(start, &mut c, Rha, false);
    h.follow(&c, &movement).unwrap();
    let mut corrupt = h.history().to_vec();
    let Some(Event::Stop(record)) = corrupt.last_mut() else {
        panic!()
    };
    record.receipt.after.rha.toe = 7;
    assert!(Ammunition::replay(start, &initial(), &corrupt, &c).is_err());
    let mut unauthorized = h.history().to_vec();
    let Event::Owner(actor, _) = &mut unauthorized[0] else {
        panic!()
    };
    *actor = Axis;
    assert!(Ammunition::replay(start, &initial(), &unauthorized, &c).is_err());
}

#[test]
fn specific_weapon_prices_are_never_permissions() {
    assert_eq!(cost(Rnf, Fire::CloseAssault(Assault::Infantry)), None);
    assert_eq!(
        cost(Rnf, Fire::CloseAssault(Assault::MachineGunInfantry)),
        Some(2)
    );
    assert_eq!(cost(Rnf, Fire::AntiArmor), None);
    assert_eq!(cost(Rha, Fire::Barrage), None);
    assert_eq!(cost(Rha, Fire::CloseAssault(Assault::Gun)), Some(2));
    assert_eq!(cost(Rha, Fire::AntiArmor), Some(3));
}

#[test]
fn a_different_passenger_duty_cannot_supply_the_recorded_movement() {
    let mounted = Opening::new(points(5, 5), Some(points(0, 3)));
    let walking = Opening::new(points(5, 5), None);
    let f = facts(Rnf, 11, 6);
    let start = mounted.start(&f);
    let mut c = initial();
    let mut h = Ammunition::open(start, &c).unwrap();
    submit(
        &mut h,
        &c,
        Choice::Load(
            [Cargo {
                parent: Rnf,
                points: 2,
            }; 2],
        ),
    )
    .unwrap();
    advance_to(&mut h, &mut c, Work::Supply);
    submit(&mut h, &c, Choice::Distribute(Issue::default())).unwrap();
    advance_to(&mut h, &mut c, H1);
    let mut other = c;
    let unrelated = run_move(walking.start(&f), &mut other, Rha, false);
    assert!(h.follow(&other, &unrelated).is_err());
    let movement = run_move(start, &mut c, Rha, false);
    h.follow(&c, &movement).unwrap();
    assert!(Ammunition::replay(walking.start(&f), &initial(), h.history(), &c).is_err());
    assert!(
        Ammunition::replay(start, &initial(), &h.history()[..h.history().len() - 1], &c).is_err()
    );
}
