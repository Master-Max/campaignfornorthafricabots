use super::*;
use crate::{
    full_clock::{
        self, AfterPatrol, AxisRail, Horizon, Landing, OpeningMonth, Planning, Reaction, Segment,
        TableDate,
    },
    setup::{
        libyan_deployment::{Choice, Ledger, Order},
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

struct Case {
    setup: Ledger,
    clock: FullClock,
    history: Vec<(u64, Input)>,
    evidence: Evidence,
}

fn deployment(choice: Choice) -> Ledger {
    let setup = Setup::opening().unwrap();
    let mut deployment = Ledger::opening(&setup).unwrap();
    deployment
        .seat(Axis)
        .unwrap()
        .submit(Order {
            revision: 0,
            choice,
        })
        .unwrap();
    Ledger::replay(&setup, deployment.journal(), 1).unwrap()
}

impl Case {
    fn opening() -> Self {
        Self::run(full_clock::Decision::Second, Segment::PRINTED)
    }

    fn run(order: full_clock::Decision, segments: [Segment; 7]) -> Self {
        let mut case = Self {
            setup: deployment(Choice::SeparateViOnFoot),
            clock: FullClock::new(RULES),
            history: vec![],
            evidence: Evidence {
                source: Source::NoAccess,
                initial_cohesion: 0,
                without_stores: WithoutStores::MissPasta,
                weather: Weather::Normal,
                receipts: vec![],
            },
        };
        while case.clock.view().required != Required::Host(Work::RetreatBeforeAssault) {
            match case.clock.view().required {
                Required::DetermineInitiative => case.input(Input::Initiative(Axis)),
                Required::ChooseOrder(side) => case.input(Input::Decide(side, order)),
                Required::ArrangeOrganization => case.input(Input::Arrange(segments)),
                Required::Host(work) => case.input(Input::Complete(work)),
                Required::Joint(work) => {
                    let revision = case.clock.view().revision;
                    let issue = match work {
                        Work::Stores => Some(Issue::Stores {
                            ration: Ration::Full,
                            points: 0,
                            pasta: 0,
                        }),
                        Work::Water => Some(Issue::Water(0)),
                        Work::Supply => Some(Issue::CarryAmmo(0)),
                        _ => None,
                    };
                    if let Some(issue) = issue {
                        case.evidence.receipts.push(Receipt { revision, issue });
                    }
                    case.input(Input::Seal(Axis, work));
                    case.input(Input::Seal(Commonwealth, work));
                }
                other => panic!("unexpected window {other:?}"),
            }
        }
        case
    }

    fn input(&mut self, input: Input) {
        let revision = self.clock.view().revision;
        self.clock.apply(revision, input).unwrap();
        self.history.push((revision, input));
    }

    fn allocated(&mut self, points: u32, pasta: u32, water: u32, ammo: u32) {
        self.evidence.source = Source::DivisionFirstLine(Stock {
            stores: points,
            water: 40,
            ammo,
        });
        for r in &mut self.evidence.receipts {
            r.issue = match r.issue {
                Issue::Stores { .. } => Issue::Stores {
                    ration: Ration::Full,
                    points,
                    pasta,
                },
                Issue::Water(_) => Issue::Water(water),
                Issue::CarryAmmo(_) => Issue::CarryAmmo(ammo),
            };
        }
    }

    fn prepare(&self) -> Result<Handoff, Error> {
        Handoff::prepare(
            self.setup.completed().unwrap(),
            RULES,
            &self.history,
            &self.clock,
            &self.evidence,
        )
    }

    fn view(&self) -> View {
        self.prepare().unwrap().view(Axis).unwrap()
    }

    fn settle(&self, pending: &mut Option<Handoff>, decision: Decision) -> Result<Settled, Error> {
        Handoff::settle(pending, &self.clock, &self.history, decision)
    }
}

#[test]
fn explicit_zeros_need_no_truck_access_and_both_choices_replay_once() {
    let c = Case::opening();
    let before = c.view();
    assert_eq!(
        (before.front, before.toe, before.allowance.basic_cp()),
        ("s02-r03-c09", 5, 10)
    );
    assert_eq!(
        (
            before.short_turns(),
            before.dry_stages(),
            before.allowance.cohesion()
        ),
        (1, 1, -1)
    );
    assert_eq!((before.ammo, before.defense()), (0, Defense::None));
    assert!(!before.eligible_for_zoc());
    assert!(!before.permits_enemy_zoc_entry(false));
    assert!(before.permits_enemy_zoc_entry(true));
    assert!(before.mobile());
    for (decision, spent) in [(Decision::Stayed, 0), (Decision::Retreated, 2)] {
        let mut pending = Some(c.prepare().unwrap());
        let initial = pending.as_ref().unwrap();
        assert_eq!(initial.view(Commonwealth), None);
        assert_eq!(initial, &c.prepare().unwrap());
        let audit = initial.audit().clone();
        let settled = c.settle(&mut pending, decision).unwrap();
        assert_eq!(settled.audit(), &audit);
        settled
            .verify(
                c.setup.completed().unwrap(),
                RULES,
                &c.history,
                &c.clock,
                &c.evidence,
            )
            .unwrap();
        let mut other = c.evidence.clone();
        other.without_stores = WithoutStores::NoPastaDue;
        assert_eq!(
            settled.verify(
                c.setup.completed().unwrap(),
                RULES,
                &c.history,
                &c.clock,
                &other
            ),
            Err(Error::History)
        );
        assert_eq!(settled.after.allowance.cohesion(), -1);
        assert_eq!(settled.after.allowance.spent_half_cp(), spent);
        assert_eq!(settled.after.allowance.remaining_half_cp(), 20 - spent);
        assert_eq!(settled.after.ammo, 0);
        assert_eq!(c.settle(&mut pending, decision), Err(Error::AlreadySettled));
        let at_limit = settled.after.project_own_move(20 - spent).unwrap();
        assert_eq!(at_limit.project_own_move(2), Err(Error::RationLimit));
        assert_eq!(
            c.settle(&mut Some(c.prepare().unwrap()), decision),
            Ok(settled)
        );
    }
}

#[test]
fn full_paid_cargo_loss_debits_and_excess_use_one_ledger() {
    let mut c = Case::opening();
    c.allocated(20, 1, 1, 5);
    let handoff = c.prepare().unwrap();
    let v = handoff.view(Axis).unwrap();
    assert_eq!(
        (v.stores_due, v.short_turns(), v.dry_stages(), v.pasta),
        (20, 0, 0, Pasta::Paid)
    );
    assert!(!v.capped_at_cpa());
    assert_eq!(v.defense(), Defense::Full);
    assert!(v.permits_offensive_assault());
    assert!(v.eligible_for_zoc());
    assert!(v.permits_enemy_zoc_entry(false));
    assert_eq!(handoff.audit().water_loss, 2);
    assert_eq!(
        handoff.audit().remaining,
        Stock {
            stores: 0,
            water: 36,
            ammo: 0
        }
    );
    let moved = c.settle(&mut Some(handoff), Decision::Retreated).unwrap();
    let at_limit = moved.after.project_own_move(18).unwrap();
    assert_eq!((at_limit.allowance.cohesion(), at_limit.ammo), (0, 5));
    let excess = at_limit.project_own_move(2).unwrap();
    assert_eq!(
        (
            excess.allowance.cohesion(),
            excess.allowance.excess_half_cp()
        ),
        (-1, 2)
    );
    assert_eq!(
        moved.after.project_own_move(u32::MAX),
        Err(Error::Allowance(allowance::Error::Overflow))
    );
}

#[test]
fn substandard_full_issues_and_authorized_half_are_different() {
    let mut c = Case::opening();
    for points in [1, 10, 19, 20] {
        c.allocated(points, 1, 1, 5);
        let v = c.view();
        assert_eq!(v.stores_due, 20);
        assert_eq!(v.allowance.cohesion(), if points == 20 { 0 } else { -1 });
        assert!(!v.capped_at_cpa());
    }
    c.allocated(10, 1, 1, 5);
    for (demand, available) in [(20, 20), (20, 9), (15, 10), (20, 10)] {
        c.evidence.receipts[0].issue = Issue::Stores {
            ration: Ration::Half { demand, available },
            points: 10,
            pasta: 1,
        };
        if (demand, available) != (20, 10) {
            assert_eq!(c.prepare(), Err(Error::UnauthorizedRation));
            continue;
        }
        let v = c.view();
        assert_eq!(
            (v.stores_due, v.short_turns(), v.allowance.cohesion()),
            (10, 0, 0)
        );
        assert!(v.half_rations && v.mobile());
        assert!(!v.permits_enemy_zoc_entry(true));
        assert_eq!(v.project_own_move(22), Err(Error::RationLimit));
    }
}

#[test]
fn ordinary_and_pasta_water_have_independent_consequences() {
    let mut c = Case::opening();
    c.allocated(20, 1, 0, 5);
    let dry = c.view();
    assert_eq!((dry.toe, dry.dry_stages(), dry.pasta), (5, 1, Pasta::Paid));
    assert!(dry.capped_at_cpa() && dry.mobile());
    assert_eq!(dry.defense(), Defense::Half);
    assert!(!dry.permits_offensive_assault());
    c.allocated(20, 0, 1, 5);
    for (natural, effective) in [(-9, -9), (-10, -26), (-27, -27)] {
        c.evidence.initial_cohesion = natural;
        let v = c.view();
        assert_eq!(v.allowance.cohesion(), i64::from(natural));
        assert_eq!(v.effective_cohesion(), effective);
        assert_eq!(v.mobile(), natural == -9);
        assert_eq!(v.dry_stages(), 0);
        assert!(v.capped_at_cpa());
        if v.mobile() {
            assert_eq!(v.defense(), Defense::Full);
            assert_eq!(v.project_own_move(22), Err(Error::RationLimit));
        } else {
            let mut pending = Some(c.prepare().unwrap());
            assert_eq!(
                c.settle(&mut pending, Decision::Retreated),
                Err(Error::Disorganized)
            );
            assert_eq!(pending, Some(c.prepare().unwrap()));
        }
    }
    c.allocated(20, 1, 1, 5);
    for natural in [-10, -25, -26] {
        c.evidence.initial_cohesion = natural;
        assert_eq!(c.view().effective_cohesion(), i64::from(natural));
        assert_eq!(c.view().mobile(), natural > -26);
    }
}

#[test]
fn no_stores_readings_apply_after_one_dp_and_retain_original_cohesion() {
    let mut c = Case::opening();
    c.evidence.initial_cohesion = -9;
    let missing = c.view();
    assert_eq!(
        (missing.allowance.cohesion(), missing.effective_cohesion()),
        (-10, -26)
    );
    c.evidence.without_stores = WithoutStores::NoPastaDue;
    let conditional = c.view();
    assert_eq!(
        (
            conditional.allowance.cohesion(),
            conditional.effective_cohesion()
        ),
        (-10, -10)
    );
    assert_eq!(conditional.pasta, Pasta::NotDue);
    assert!(conditional.mobile() && !missing.mobile());
    c.evidence.initial_cohesion = i32::MIN;
    assert_eq!(c.prepare(), Err(Error::Overflow));
    c.evidence.initial_cohesion = 11;
    assert_eq!(
        c.prepare(),
        Err(Error::Allowance(allowance::Error::InvalidCohesion))
    );
}

#[test]
fn missing_duplicate_misdated_or_reordered_receipts_never_certify_zero() {
    let mut c = Case::opening();
    let original = c.evidence.clone();
    for n in 0..3 {
        c.evidence = original.clone();
        c.evidence.receipts.remove(n);
        assert_eq!(c.prepare(), Err(Error::InvalidReceipt));
        c.evidence = original.clone();
        c.evidence.receipts.push(c.evidence.receipts[n]);
        assert_eq!(c.prepare(), Err(Error::InvalidReceipt));
        c.evidence = original.clone();
        c.evidence.receipts[n].revision += 1;
        assert_eq!(c.prepare(), Err(Error::InvalidReceipt));
    }
    c.evidence = original;
    c.evidence.receipts.swap(0, 2);
    assert_eq!(c.prepare(), Err(Error::InvalidReceipt));
}

#[test]
fn bad_loads_double_spending_and_retroactive_funding_are_rejected() {
    let mut c = Case::opening();
    c.allocated(20, 1, 1, 5);
    for (stores, water, ammo, error) in [
        (31, 40, 5, Error::Capacity),
        (20, 41, 5, Error::Capacity),
        (20, 40, 9, Error::Capacity),
        (20, 1, 5, Error::Insufficient),
        (19, 2, 5, Error::Insufficient),
        (20, 2, 4, Error::InvalidReceipt),
        (20, u32::MAX, 5, Error::Capacity),
    ] {
        c.evidence.source = Source::DivisionFirstLine(Stock {
            stores,
            water,
            ammo,
        });
        assert_eq!(c.prepare(), Err(error));
    }
    c.evidence.source = Source::NoAccess;
    assert_eq!(c.prepare(), Err(Error::Insufficient));
    for (stores, pasta, water, ammo) in [
        (21, 1, 1, 0),
        (20, 2, 0, 0),
        (0, 1, 1, 0),
        (20, 1, 2, 0),
        (20, 1, 1, 4),
    ] {
        c.allocated(stores, pasta, water, ammo);
        assert_eq!(c.prepare(), Err(Error::InvalidReceipt));
    }
    // IV unpaid. A made-up stores issue at V.C.6 is not a late cure.
    c = Case::opening();
    c.evidence.receipts[2].issue = Issue::Stores {
        ration: Ration::Full,
        points: 20,
        pasta: 1,
    };
    assert_eq!(c.prepare(), Err(Error::InvalidReceipt));
    let mut order = Segment::PRINTED;
    order.rotate_right(2);
    c = Case::run(full_clock::Decision::Second, order);
    c.allocated(20, 1, 1, 5);
    assert_eq!(c.view().ammo, 5); // C.6 before C.1 is legal, still no backdating.
    order = Segment::PRINTED;
    order.swap(0, 2);
    c = Case::run(full_clock::Decision::Second, order);
    assert_eq!(c.prepare(), Err(Error::History));
}

#[test]
fn terminal_revision_alone_cannot_substitute_for_the_actual_seal_history() {
    let mut c = Case::opening();
    let mut pending = Some(c.prepare().unwrap());
    let original = c.history.clone();
    // The first pair of joint seals can be reversed without changing
    // terminal state. Even this legal alternative is a different history.
    c.history.swap(1, 2);
    assert_eq!(FullClock::replay(RULES, &c.history), Ok(c.clock));
    assert_eq!(
        c.settle(&mut pending, Decision::Stayed),
        Err(Error::History)
    );
    assert!(pending.is_some());
    c.history.remove(1);
    assert_eq!(c.prepare(), Err(Error::History));
    c.history = original;
    c.input(Input::Complete(Work::RetreatBeforeAssault));
    assert_eq!(c.prepare(), Err(Error::WrongWindow));
    assert_eq!(
        c.settle(&mut pending, Decision::Retreated),
        Err(Error::History)
    );
    assert!(pending.is_some());
}

#[test]
fn reject_intact_division_other_role_weather_and_earlier_steps() {
    let mut c = Case::run(full_clock::Decision::First, Segment::PRINTED);
    assert_eq!(c.prepare(), Err(Error::WrongWindow));
    c = Case::opening();
    c.setup = deployment(Choice::Intact);
    assert_eq!(c.prepare(), Err(Error::Deployment));
    c.setup = deployment(Choice::SeparateViOnFoot);
    c.evidence.weather = Weather::Hot;
    assert_eq!(c.prepare(), Err(Error::UnsupportedWeather));
    c.evidence.weather = Weather::Normal;
    c.history.pop();
    c.clock = FullClock::replay(RULES, &c.history).unwrap();
    assert_eq!(
        c.clock.view().required,
        Required::Host(Work::BarrageResolution)
    );
    assert_eq!(c.prepare(), Err(Error::WrongWindow));
}
