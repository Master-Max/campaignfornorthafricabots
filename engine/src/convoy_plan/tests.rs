use super::*;
use crate::full_clock::{
    self, AfterPatrol, AxisRail, Decision, Horizon, Landing, OpeningMonth, Planning, Reaction,
    Segment, TableDate,
};
use Port::{Benghazi, Tripoli};
use Side::{Axis, Commonwealth};

const RULES: Rulings = Rulings {
    interval: Interval::GameTurn,
    tobruk: Tobruk::Unresolved,
};

fn date(turn: u8) -> CampaignDate {
    CampaignDate::from_turn(turn).unwrap()
}

fn owner(book: &mut OpeningConvoys) -> Seat<'_> {
    book.seat(Principal::Logistics(Axis)).unwrap()
}

fn stores(stores: u32) -> Supplies {
    Supplies {
        stores,
        ..Default::default()
    }
}

fn convoy(lane: &str, port: Port, tons: u32) -> Convoy {
    Convoy {
        lane: lane.into(),
        port,
        stages: [stores(tons), stores(0), stores(0)],
    }
}

fn order(turn: u8, convoys: Vec<Convoy>) -> Order {
    Order {
        due: date(turn),
        convoys,
    }
}

fn reject(book: &mut OpeningConvoys, proposal: Order, error: Error) {
    let journal = book.journal().to_vec();
    let pending = book.pending;
    let plans = book.plans.clone();
    assert_eq!(owner(book).submit(proposal), Err(error));
    assert_eq!(book.journal(), journal);
    assert_eq!(book.pending, pending);
    assert_eq!(book.plans, plans);
}

#[test]
fn two_separate_september_b_allowances_no_reroll_or_carry() {
    // p179 §56.5 note applies after adding the fixed 7,000 tons.
    for (die, expected) in (1..=6).zip([9000, 10000, 12000, 13000, 15000, 16000]) {
        let mut book = OpeningConvoys::new(RULES);
        let gt1 = order(1, vec![convoy("3", Benghazi, 1)]);
        reject(&mut book, gt1.clone(), Error::MissingRoll);
        assert_eq!(book.needs_roll(), Some(date(1)));
        assert_eq!(book.roll(date(2), die), Err(Error::WrongDate));
        for invalid in [0, 7, 255] {
            assert_eq!(book.roll(date(1), invalid), Err(Error::InvalidDie));
        }
        assert!(book.journal().is_empty());
        book.roll(date(1), die).unwrap();
        assert_eq!(book.needs_roll(), None);
        assert_eq!(book.roll(date(1), 6), Err(Error::AlreadyRolled));
        assert_eq!(book.roll(date(2), 6), Err(Error::AlreadyRolled));
        assert_eq!(
            owner(&mut book).view().pending,
            Some(Capacity {
                due: date(1),
                level: "B",
                tons: expected,
            })
        );
        owner(&mut book).submit(gt1.clone()).unwrap();
        assert_eq!(book.plans(), Err(Error::Incomplete));
        assert_eq!(book.needs_roll(), Some(date(2)));
        assert_eq!(book.roll(date(1), 6), Err(Error::WrongDate));
        book.roll(date(2), 1).unwrap();
        reject(&mut book, gt1.clone(), Error::WrongDate);
        reject(
            &mut book,
            order(2, vec![convoy("2", Tripoli, 9001)]),
            Error::ShippingLimit,
        );
        owner(&mut book)
            .submit(order(2, vec![convoy("2", Tripoli, 9000)]))
            .unwrap();
        assert_eq!(book.needs_roll(), None);
        assert_eq!(book.roll(date(3), 1), Err(Error::Closed));
        reject(&mut book, gt1, Error::MissingRoll);
        let [first, second] = book.plans().unwrap();
        assert_eq!(first.unused_24ths, u64::from(expected - 1) * 24);
        assert_eq!(second.unused_24ths, 0);
        assert_eq!(book.journal().len(), 4);
    }
}

#[test]
fn only_axis_logistics_controls_private_weekly_convoys() {
    let mut book = OpeningConvoys::new(RULES);
    for turn in 1..=2 {
        assert!(book.seat(Principal::Other).is_none());
        book.roll(date(turn), 2).unwrap();
        assert!(book.seat(Principal::Logistics(Commonwealth)).is_none());
        let mut seat = owner(&mut book);
        let v = seat.view();
        assert_eq!(v.committed.len(), usize::from(turn - 1));
        assert_eq!(
            v.routes.map(|r| (r.lane, r.port, r.tons)),
            [
                ("2", Tripoli, Some(15000)),
                ("3", Benghazi, Some(2500)),
                ("6", Port::Tobruk, None),
            ]
        );
        seat.submit(order(turn, vec![convoy("3", Benghazi, 100)]))
            .unwrap();
    }
    assert!(book.seat(Principal::Logistics(Commonwealth)).is_none());
    assert!(book.seat(Principal::Other).is_none());
    assert_eq!(owner(&mut book).view().committed.len(), 2);
}

#[test]
fn route_identity_and_manifest_validation_are_atomic() {
    let mut book = OpeningConvoys::new(RULES);
    book.roll(date(1), 6).unwrap();
    let valid = convoy("2", Tripoli, 1);
    for (lane, port) in [
        ("1", Port::ActivatedBizerta),
        ("4", Benghazi),
        ("5", Port::Tobruk),
        ("2", Benghazi),
        ("3", Tripoli),
        ("6", Port::Derna),
        ("02", Tripoli),
        ("", Tripoli),
    ] {
        reject(
            &mut book,
            order(1, vec![valid.clone(), convoy(lane, port, 1)]),
            Error::InvalidRoute,
        );
    }
    let mut water = convoy("3", Benghazi, 1);
    water.stages[2].water = 1;
    let mut duplicate = valid.clone();
    duplicate.stages.swap(0, 1);
    for (convoys, error) in [
        (vec![], Error::InvalidConvoyCount),
        (vec![valid.clone(); 4], Error::InvalidConvoyCount),
        (vec![valid.clone(), duplicate], Error::DuplicateLane),
        (vec![valid.clone(), water], Error::Water),
        (vec![convoy("3", Benghazi, 0)], Error::EmptyConvoy),
        (vec![convoy("6", Port::Tobruk, 1)], Error::UnresolvedPort),
        (vec![convoy("2", Tripoli, 15001)], Error::PortLimit),
        (vec![convoy("3", Benghazi, 2501)], Error::PortLimit),
    ] {
        reject(&mut book, order(1, convoys), error);
    }
    let mut huge = valid;
    huge.stages = [Supplies {
        ammo: u32::MAX,
        fuel: u32::MAX,
        ..stores(u32::MAX)
    }; 3];
    reject(&mut book, order(1, vec![huge]), Error::PortLimit);
}

#[test]
fn mixed_points_across_all_routes_and_stages_use_exact_weight() {
    let mut book = OpeningConvoys::new(Rulings {
        tobruk: Tobruk::ChartLessBlockage,
        ..RULES
    });
    book.roll(date(1), 6).unwrap();
    // 15,000 + (79 * 4 + 3 + 8/8) + (679 + 8/8) = 16,000.
    let tripoli = convoy("2", Tripoli, 15000);
    let mut benghazi = convoy("3", Benghazi, 0);
    benghazi.stages[1] = Supplies {
        ammo: 79,
        fuel: 8,
        ..stores(3)
    };
    let mut tobruk = convoy("6", Port::Tobruk, 0);
    tobruk.stages[2] = Supplies {
        fuel: 9,
        ..stores(679)
    };
    reject(&mut book, order(1, vec![tobruk.clone()]), Error::PortLimit);
    tobruk.stages[2].fuel = 8;
    benghazi.stages[1].fuel += 1;
    reject(
        &mut book,
        order(1, vec![tripoli.clone(), benghazi.clone(), tobruk.clone()]),
        Error::ShippingLimit,
    );
    benghazi.stages[1].fuel -= 2;
    owner(&mut book)
        .submit(order(1, vec![tripoli, benghazi, tobruk]))
        .unwrap();
    let seat = owner(&mut book);
    let plan = &seat.view().committed[0];
    assert_eq!(plan.unused_24ths, 3);
    assert_eq!(plan.convoys[0].cargo(Stage::First), stores(15000));
    assert_eq!(plan.convoys[1].cargo(Stage::Second).fuel, 7);
    assert_eq!(plan.convoys[2].cargo(Stage::Third).fuel, 8);
}

#[test]
fn interval_reading_changes_port_limit_but_never_the_weekly_convoy_identity() {
    let mut split = convoy("3", Benghazi, 2500);
    split.stages[2].fuel = 1;
    let proposal = order(1, vec![split]);
    let mut book = OpeningConvoys::new(RULES);
    book.roll(date(1), 1).unwrap();
    reject(&mut book, proposal.clone(), Error::PortLimit);
    let mut book = OpeningConvoys::new(Rulings {
        interval: Interval::OperationsStage,
        ..RULES
    });
    book.roll(date(1), 1).unwrap();
    reject(
        &mut book,
        order(1, vec![convoy("3", Benghazi, 2501)]),
        Error::PortLimit,
    );
    owner(&mut book).submit(proposal).unwrap();
    let seat = owner(&mut book);
    let plan = &seat.view().committed[0];
    assert_eq!(plan.convoys.len(), 1);
    assert_eq!(plan.convoys[0].ton_24ths(), 60_003);
    assert_eq!(plan.unused_24ths, 155_997);
}

fn sealed() -> OpeningConvoys {
    let mut book = OpeningConvoys::new(RULES);
    for (turn, die) in [(1, 1), (2, 6)] {
        book.roll(date(turn), die).unwrap();
        owner(&mut book)
            .submit(order(
                turn,
                vec![convoy("2", Tripoli, u32::from(turn) * 5000)],
            ))
            .unwrap();
    }
    book
}

#[test]
fn replay_checks_results_including_unused_tonnage_and_partial_offers() {
    let book = sealed();
    let journal = book.journal();
    for count in 0..=journal.len() {
        let restored = OpeningConvoys::replay(RULES, &journal[..count], count).unwrap();
        assert_eq!(restored.journal(), &journal[..count]);
        assert_eq!(restored.pending.is_some(), count % 2 == 1);
        assert_eq!(restored.plans, book.plans[..count / 2]);
    }
    assert!(matches!(
        OpeningConvoys::replay(RULES, &journal[..3], 4),
        Err(Error::ReplayMismatch)
    ));
    let mut altered = journal.to_vec();
    let Record::Roll { die, .. } = &mut altered[0] else {
        unreachable!()
    };
    *die = 6;
    assert!(matches!(
        OpeningConvoys::replay(RULES, &altered, 4),
        Err(Error::ReplayMismatch)
    ));
    let mut altered = journal.to_vec();
    let Record::Commit(plan) = &mut altered[3] else {
        unreachable!()
    };
    plan.unused_24ths += 1;
    assert!(matches!(
        OpeningConvoys::replay(RULES, &altered, 4),
        Err(Error::ReplayMismatch)
    ));
}

// Unrelated work is certified here only to reach the real §48 windows.
fn advance_to_schedule(clock: &mut FullClock, history: &mut Vec<(u64, Input)>) {
    loop {
        let v = clock.view();
        let mut apply = |input| {
            clock.apply(v.revision, input).unwrap();
            history.push((v.revision, input));
        };
        match v.required {
            Required::Host(Work::ConvoySchedule) => return,
            Required::DetermineInitiative => apply(Input::Initiative(Axis)),
            Required::ChooseOrder(side) => apply(Input::Decide(side, Decision::First)),
            Required::ArrangeOrganization => apply(Input::Arrange(Segment::PRINTED)),
            Required::ChooseCycle(side) => apply(Input::Decide(side, Decision::Finish)),
            Required::Joint(work) => {
                apply(Input::Seal(Axis, work));
                apply(Input::Seal(Commonwealth, work));
            }
            Required::Host(work) => apply(Input::Complete(work)),
            Required::AutomaticVictory(_) | Required::CampaignEnd => panic!("missed III.A"),
        }
    }
}

#[test]
fn gt1_schedule_reuses_gt2_then_normal_planning_targets_october() {
    let rules = full_clock::Rulings {
        landing: Landing::ScheduledStage,
        axis_planning: Planning::Schedule,
        production: Planning::Arrival,
        horizon: Horizon::TwoMonths,
        table: TableDate::ArrivalMonth,
        opening_production: OpeningMonth::Due,
        opening_pilots: OpeningMonth::Due,
        axis_rail: AxisRail::NavalConvoy,
        reaction: Reaction::NonPhasing,
        after_patrol: AfterPatrol::ExchangeRoles,
    };
    let book = sealed();
    let mut history = Vec::new();
    let mut clock = FullClock::new(rules);
    assert_eq!(book.schedule(&clock), Err(Error::WrongWindow));
    advance_to_schedule(&mut clock, &mut history);
    let before = clock;
    let revision = clock.view().revision;
    assert_eq!(
        OpeningConvoys::new(RULES).confirm_preplanned(&mut clock, revision),
        Err(Error::Incomplete)
    );
    assert_eq!(
        book.confirm_preplanned(&mut clock, revision - 1),
        Err(Error::Clock(ClockError::StaleRevision))
    );
    assert_eq!(clock, before);
    let [first, second] = book.plans().unwrap();
    assert_eq!(
        book.schedule(&clock),
        Ok(Schedule::Preplanned {
            current: first,
            next: second
        })
    );
    history.push((
        revision,
        book.confirm_preplanned(&mut clock, revision).unwrap(),
    ));
    assert_eq!(
        clock.view().required,
        Required::Host(Work::AxisReplacements)
    );
    assert_eq!(
        book.confirm_preplanned(&mut clock, revision),
        Err(Error::WrongWindow)
    );
    advance_to_schedule(&mut clock, &mut history);
    let before = clock;
    let revision = clock.view().revision;
    assert_eq!(
        book.confirm_preplanned(&mut clock, revision),
        Err(Error::WrongWindow)
    );
    assert_eq!(clock, before);
    assert_eq!(
        book.schedule(&clock),
        Ok(Schedule::Ordinary {
            current: second,
            plan_for: date(3)
        })
    );
    let recovered = FullClock::replay(rules, &history).unwrap();
    let replay = OpeningConvoys::replay(RULES, book.journal(), 4).unwrap();
    assert_eq!(recovered, clock);
    assert_eq!(replay.schedule(&recovered), book.schedule(&clock));
}
