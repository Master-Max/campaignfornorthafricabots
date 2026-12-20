use super::*;
use crate::{
    full_clock::{
        AfterPatrol, AxisRail, Decision, Horizon, Landing, OpeningMonth, Planning, Reaction,
        TableDate,
    },
    retreat,
    setup::{
        libyan_deployment::{self as deployment, Choice},
        Setup,
    },
    Side::{Axis, Commonwealth},
};

const RULES: Rulings = Rulings {
    landing: Landing::ScheduledStage,
    axis_planning: Planning::Arrival,
    production: Planning::Arrival,
    horizon: Horizon::OneMonth,
    table: TableDate::PlanningMonth,
    opening_production: OpeningMonth::Due,
    opening_pilots: OpeningMonth::Due,
    axis_rail: AxisRail::AxisTruckConvoy,
    reaction: Reaction::NonPhasing,
    after_patrol: AfterPatrol::ExchangeRoles,
};

const FACTS: Facts = Facts {
    cargo: Cargo::WITNESS,
    hq: HqCost::UnitsOnly,
    stores_access: Access::SameHex,
    water_access: Access::SameHex,
    ammo_access: Access::SameHex,
    users: Users {
        tanks: 9,
        artillery: 12,
        hq_guns: 2,
        light: 15,
        medium: 15,
    },
    weather: Weather::Normal,
    initial_cohesion: 0,
    without_stores: WithoutStores::MissPasta,
};
const THREE: [u32; 6] = [5, 5, 5, 0, 0, 0];

fn deploy(choice: Choice) -> deployment::Ledger {
    let setup = Setup::opening().unwrap();
    let mut ledger = deployment::Ledger::opening(&setup).unwrap();
    ledger
        .seat(Axis)
        .unwrap()
        .submit(deployment::Order {
            revision: 0,
            choice,
        })
        .unwrap();
    deployment::Ledger::replay(&setup, ledger.journal(), 1).unwrap()
}

struct Run {
    clock: FullClock,
    steps: Vec<Step>,
    segments: [Segment; 7],
    first: Side,
}

impl Run {
    fn new(segments: [Segment; 7], first: Side) -> Self {
        let mut run = Self {
            clock: FullClock::new(RULES),
            steps: vec![],
            segments,
            first,
        };
        while run.clock.view().required != Required::Joint(Work::Supply) {
            run.next();
        }
        if first == Commonwealth {
            run.next();
        }
        run
    }

    fn next(&mut self) {
        let v = self.clock.view();
        let input = match v.required {
            Required::DetermineInitiative => Input::Initiative(Axis),
            Required::ChooseOrder(side) => Input::Decide(side, Decision::Second),
            Required::ArrangeOrganization => Input::Arrange(self.segments),
            Required::Host(work) => Input::Complete(work),
            Required::Joint(work) => {
                let first = Input::Seal(self.first, work);
                if self.steps.last() == Some(&(v.revision, first)) {
                    Input::Seal(self.first.other(), work)
                } else {
                    first
                }
            }
            _ => panic!("unexpected step {v:?}"),
        };
        self.clock.apply(v.revision, input).unwrap();
        self.steps.push((v.revision, input));
    }

    fn movement(&mut self) {
        while !matches!(
            self.clock.view().required,
            Required::Host(Work::Movement { .. })
        ) {
            self.next();
        }
    }

    fn retreat(&mut self) {
        while self.clock.view().required != Required::Host(Work::RetreatBeforeAssault) {
            self.next();
        }
    }

    fn pay<'s>(&mut self, setup: Finalized<'s>, facts: Facts, personal: [u32; 6]) -> Closed<'s> {
        let mut ledger = Ledger::open(setup, RULES, facts).unwrap();
        let mut seat = ledger.seat(&self.clock, &self.steps, Axis).unwrap();
        let view = seat.view();
        let order = Order {
            revision: view.revision,
            personal,
        };
        seat.submit(order).unwrap();
        assert_eq!(seat.submit(order), Err(Error::AlreadyIssued));
        assert_eq!(view, seat.view()); // no disclosure while joint seals are outstanding
        self.movement();
        let closed = ledger.finish(&self.clock, &self.steps).unwrap();
        assert_eq!(
            ledger.finish(&self.clock, &self.steps),
            Err(Error::AlreadyIssued)
        );
        let journal = ledger.journal().unwrap();
        assert_eq!(
            closed,
            Ledger::replay(setup, RULES, facts, journal, &self.clock, &self.steps).unwrap()
        );
        let mut stale = journal.clone();
        stale.order.revision += 1;
        assert_eq!(
            Ledger::replay(setup, RULES, facts, &stale, &self.clock, &self.steps),
            Err(Error::Stale)
        );
        closed
    }
}

#[test]
fn witness_conserves_all_loads_and_withdrawing_vi_keeps_only_its_five() {
    let deployment = deploy(Choice::SeparateViOnFoot);
    let setup = deployment.completed().unwrap();
    for (hq, remainder, first) in [
        (HqCost::UnitsOnly, 18, Axis),
        (HqCost::PlusGuns, 10, Commonwealth),
    ] {
        let mut segments = Segment::PRINTED;
        if first == Commonwealth {
            segments[..6].rotate_right(1);
        }
        let mut run = Run::new(segments, first);
        let closed = run.pay(setup, Facts { hq, ..FACTS }, THREE);
        assert!(closed.view(Commonwealth).is_none());
        let v = closed.view(Axis).unwrap();
        let audit = closed.audit();
        assert_eq!(audit.water_loss, [2, 2]);
        assert_eq!(audit.fuel_loss, 1);
        assert_eq!(v.cargo.stores.iter().sum::<u32>(), remainder);
        assert_eq!(audit.division_stores + 20 + remainder, 225);
        assert_eq!(v.cargo.water, [0, 9]);
        assert_eq!(
            audit.division_pasta + 1 + audit.division_water + 1 + 4 + 9,
            80
        );
        assert_eq!(v.tank_fuel, [1; 9]);
        assert_eq!(v.cargo.fuel, 10);
        assert_eq!(v.cargo.ammo, [0; 8]);
        assert_eq!(v.personal, THREE);
        assert_eq!(v.retained(), 10);
        let evidence = closed.evidence().unwrap();
        assert_eq!(
            evidence.receipts[if first == Axis { 2 } else { 1 }].issue,
            Issue::CarryAmmo(5)
        );
        run.retreat();
        let handoff = closed.handoff(&run.clock, &run.steps).unwrap();
        assert!(handoff.view(Commonwealth).is_none());
        assert_eq!(
            handoff.audit().remaining,
            Stock {
                stores: 0,
                water: 0,
                ammo: 0
            }
        );
        assert_eq!(handoff.audit().water_loss, 0);
        let mut slot = Some(handoff);
        let result = foot_supply::Handoff::settle(
            &mut slot,
            &run.clock,
            &run.steps,
            retreat::Decision::Retreated,
        )
        .unwrap();
        assert_eq!(
            (
                result.after.stores_issued,
                result.after.water_issued,
                result.after.ammo
            ),
            (20, 1, 5)
        );
        assert_eq!(result.after.pasta, foot_supply::Pasta::Paid);
        assert_eq!(result.after.ammo + v.retained(), 15);
        assert_eq!(
            setup.separate_foot().unwrap().formation,
            Some("3rd Libyan Regt HQ")
        );
        result
            .verify(setup, RULES, &run.steps, &run.clock, &evidence)
            .unwrap();
    }
}

#[test]
fn scarce_priority_and_partial_issue_do_not_create_an_extra_shot() {
    let deployment = deploy(Choice::SeparateViOnFoot);
    let setup = deployment.completed().unwrap();
    let mut facts = FACTS;
    facts.cargo.ammo[7] = 0;
    for (personal, retained, unissued) in [
        ([5, 4, 5, 0, 0, 0], 10, 0),
        ([5, 5, 4, 0, 0, 0], 9, 0),
        ([0, 0, 0, 5, 3, 4], 12, 2),
    ] {
        let mut run = Run::new(Segment::PRINTED, Axis);
        let closed = run.pay(setup, facts, personal);
        let v = closed.view(Axis).unwrap();
        assert_eq!(v.retained(), retained);
        assert_eq!(v.cargo.ammo.iter().sum::<u32>(), unissued);
        assert_eq!(unissued + retained + v.personal[VI], 14);
        if personal[VI] == 4 {
            assert_eq!(closed.evidence(), Err(Error::PartialVi));
        } else {
            run.retreat();
            assert_eq!(
                closed
                    .handoff(&run.clock, &run.steps)
                    .unwrap()
                    .view(Axis)
                    .unwrap()
                    .ammo,
                personal[VI]
            );
        }
    }
    facts.cargo.ammo = [0; 8];
    let mut run = Run::new(Segment::PRINTED, Axis);
    let closed = run.pay(setup, facts, [0; 6]);
    assert_eq!(closed.view(Axis).unwrap().retained(), 0);
    assert_eq!(closed.audit().vi[2].issue, Issue::CarryAmmo(0));
}

#[test]
fn barred_vi_cannot_backdate_a_later_distribution() {
    let deployment = deploy(Choice::SeparateViOnFoot);
    let setup = deployment.completed().unwrap();
    for allow_later in [true, false] {
        let mut facts = Facts {
            stores_access: Access::AttachedOnly,
            water_access: Access::AttachedOnly,
            ammo_access: if allow_later {
                Access::SameHex
            } else {
                Access::AttachedOnly
            },
            ..FACTS
        };
        facts.users = Users {
            tanks: 9,
            artillery: 0,
            hq_guns: 0,
            light: 0,
            medium: 0,
        };
        facts.cargo.water = [16, 34]; // rounded separately: 0+2, not 3
        let mut run = Run::new(Segment::PRINTED, Commonwealth);
        let vi = if allow_later { 5 } else { 0 };
        let closed = run.pay(setup, facts, [5, vi, 5, 0, 0, 0]);
        assert_eq!(closed.audit().water_loss, [0, 2]);
        let v = closed.view(Axis).unwrap();
        assert_eq!(v.cargo.water, [0, 27]);
        assert_eq!(v.cargo.stores.iter().sum::<u32>(), 38);
        assert_eq!(v.cargo.ammo.iter().sum::<u32>(), 5 - vi);
        run.retreat();
        let foot = closed
            .handoff(&run.clock, &run.steps)
            .unwrap()
            .view(Axis)
            .unwrap();
        assert_eq!(
            (foot.stores_issued, foot.water_issued, foot.ammo),
            (0, 0, vi)
        );
        assert_eq!(foot.allowance.cohesion(), -1);
        assert_eq!(foot.pasta, foot_supply::Pasta::Missed);
    }
}

#[test]
fn invalid_orders_are_atomic_and_private() {
    let deployment = deploy(Choice::SeparateViOnFoot);
    let setup = deployment.completed().unwrap();
    let mut run = Run::new(Segment::PRINTED, Axis);
    let mut ledger = Ledger::open(
        setup,
        RULES,
        Facts {
            ammo_access: Access::AttachedOnly,
            ..FACTS
        },
    )
    .unwrap();
    assert!(matches!(
        ledger.seat(&run.clock, &run.steps, Commonwealth),
        Err(Error::Unavailable)
    ));
    assert_eq!(
        ledger.finish(&run.clock, &run.steps),
        Err(Error::MissingOrder)
    );
    let mut seat = ledger.seat(&run.clock, &run.steps, Axis).unwrap();
    let before = seat.view();
    for (personal, error) in [
        (THREE, Error::Access),
        ([6, 0, 0, 0, 0, 0], Error::Capacity),
        ([5, 0, 5, 5, 1, 0], Error::Insufficient),
    ] {
        assert_eq!(
            seat.submit(Order {
                revision: before.revision,
                personal
            }),
            Err(error)
        );
        assert_eq!(seat.view(), before);
    }
    assert!(ledger.journal().is_none());
    run.next();
    assert!(matches!(
        ledger.seat(&run.clock, &run.steps, Axis),
        Err(Error::Window)
    ));
}

#[test]
fn malformed_manifest_and_unverified_inputs_fail_closed() {
    let intact = deploy(Choice::Intact);
    assert!(matches!(
        Ledger::open(intact.completed().unwrap(), RULES, FACTS),
        Err(Error::Deployment)
    ));
    let deployment = deploy(Choice::SeparateViOnFoot);
    let setup = deployment.completed().unwrap();
    for i in 0..6 {
        let mut facts = FACTS;
        match i {
            0 => facts.cargo.stores[0] += 1,
            1 => facts.cargo.water[1] += 1,
            2 => facts.cargo.fuel = 51,
            3 => facts.cargo.ammo[7] = 3,
            4 => facts.weather = Weather::Hot,
            _ => facts.users.light = 16,
        }
        assert!(Ledger::open(setup, RULES, facts).is_err());
    }
    let mut segments = Segment::PRINTED;
    segments.swap(0, 2);
    let run = Run::new(segments, Axis);
    let mut ledger = Ledger::open(setup, RULES, FACTS).unwrap();
    assert!(matches!(
        ledger.seat(&run.clock, &run.steps, Axis),
        Err(Error::UnsupportedFacts)
    ));
    let mut run = Run::new(Segment::PRINTED, Axis);
    let mut facts = FACTS;
    facts.cargo.stores[0..2].fill(0);
    let mut short = Ledger::open(setup, RULES, facts).unwrap();
    assert!(matches!(
        short.seat(&run.clock, &run.steps, Axis),
        Err(Error::Insufficient)
    ));
    let closed = run.pay(setup, FACTS, THREE);
    run.retreat();
    run.steps.swap(1, 2); // same terminal clock, different joint history
    assert_eq!(FullClock::replay(RULES, &run.steps), Ok(run.clock));
    assert_eq!(closed.handoff(&run.clock, &run.steps), Err(Error::History));
}

#[test]
fn supply_before_water_requires_a_feasible_later_draw_without_spending_it_early() {
    let deployment = deploy(Choice::SeparateViOnFoot);
    let setup = deployment.completed().unwrap();
    let mut segments = Segment::PRINTED;
    segments[..6].rotate_right(1);
    for first in [Axis, Commonwealth] {
        let mut run = Run::new(segments, first);
        let mut facts = FACTS;
        for loads in [[8, 0], [40, 29]] {
            facts.cargo.water = loads;
            let mut ledger = Ledger::open(setup, RULES, facts).unwrap();
            assert!(matches!(
                ledger.seat(&run.clock, &run.steps, Axis),
                Err(Error::Insufficient)
            ));
            assert!(ledger.journal().is_none());
        }
        // 40 + 30 less 2 + 1 loss and eight pasta leaves exactly 59.
        facts.cargo.water = [40, 30];
        let mut ledger = Ledger::open(setup, RULES, facts).unwrap();
        let before = ledger.seat(&run.clock, &run.steps, Axis).unwrap().view();
        assert!(!before.water_distributed);
        assert_eq!(before.cargo.water, [30, 29]);
        let closed = run.pay(setup, facts, THREE);
        assert_eq!(closed.audit().after.cargo.water, [0, 0]);
    }
}

#[test]
fn projected_receipts_cannot_be_used_with_a_different_order_of_seals() {
    let deployment = deploy(Choice::SeparateViOnFoot);
    let setup = deployment.completed().unwrap();
    let mut segments = Segment::PRINTED;
    segments[..6].rotate_right(1);
    for personal in [THREE, [0; 6]] {
        let mut run = Run::new(segments, Axis);
        let closed = run.pay(setup, FACTS, personal);
        let evidence = closed.evidence().unwrap();
        run.retreat();
        let prepare = |history: &[Step]| {
            foot_supply::Handoff::prepare(setup, RULES, history, &run.clock, &evidence)
        };
        assert!(prepare(&run.steps).is_ok());
        run.steps.swap(1, 2);
        assert_eq!(FullClock::replay(RULES, &run.steps), Ok(run.clock));
        assert_eq!(prepare(&run.steps), Err(foot_supply::Error::History));
    }
}

#[test]
fn same_public_window_hides_seal_order_and_replay_binds_private_inputs() {
    let deployment = deploy(Choice::SeparateViOnFoot);
    let setup = deployment.completed().unwrap();
    let mut segments = Segment::PRINTED;
    segments[..6].rotate_right(1);
    let mut run = Run::new(segments, Axis);
    let mut ledger = Ledger::open(setup, RULES, FACTS).unwrap();
    let before = ledger.seat(&run.clock, &run.steps, Axis).unwrap().view();
    assert!(!before.water_distributed);
    assert_eq!(before.cargo.water, [30, 38]);
    assert_eq!(before.cargo.fuel, 19);
    assert_eq!(before.cargo.ammo, FACTS.cargo.ammo);
    assert_eq!(before.tank_fuel, [0; 9]);
    run.first = Commonwealth;
    run.next();
    let mut seat = ledger.seat(&run.clock, &run.steps, Axis).unwrap();
    assert_eq!(seat.view(), before);
    seat.submit(Order {
        revision: before.revision,
        personal: THREE,
    })
    .unwrap();
    assert_eq!(ledger.finish(&run.clock, &run.steps), Err(Error::Window));
    run.movement();
    let expected = ledger.finish(&run.clock, &run.steps).unwrap();
    let journal = ledger.journal().unwrap();
    let mut changed = FACTS;
    changed.cargo.fuel = 21;
    let replayed = Ledger::replay(setup, RULES, changed, journal, &run.clock, &run.steps).unwrap();
    assert_eq!(expected.evidence(), replayed.evidence());
    assert_ne!(expected, replayed);
    let mut alternate = journal.clone();
    alternate.order.personal.swap(0, 3);
    let replayed = Ledger::replay(setup, RULES, FACTS, &alternate, &run.clock, &run.steps).unwrap();
    assert_eq!(expected.evidence(), replayed.evidence());
    assert_ne!(expected, replayed);
    run.steps.swap(1, 2);
    assert_eq!(FullClock::replay(RULES, &run.steps), Ok(run.clock));
    assert_eq!(
        Ledger::replay(setup, RULES, FACTS, journal, &run.clock, &run.steps),
        Err(Error::History)
    );
}
