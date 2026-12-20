use super::*;
use crate::{
    convoy_plan::{Convoy, Interval, Order, Rulings, Tobruk},
    full_clock::{
        AfterPatrol, AxisRail, Decision, Horizon, OpeningMonth, Planning, Reaction, Segment,
        TableDate,
    },
    ports::Port,
};
use Side::{Axis, Commonwealth};

const GROUP: Group = Group {
    truck: Truck::Medium,
    points: 25,
};
const NONE: Supplies = Supplies {
    ammo: 0,
    fuel: 0,
    stores: 0,
    water: 0,
};

fn stores(stores: u32) -> Supplies {
    Supplies { stores, ..NONE }
}

fn sealed(tripoli: Option<[Supplies; 3]>) -> OpeningConvoys {
    let mut book = OpeningConvoys::new(Rulings {
        interval: Interval::GameTurn,
        tobruk: Tobruk::Unresolved,
    });
    for turn in 1..=2 {
        let due = book.needs_roll().unwrap();
        book.roll(due, 6).unwrap();
        let mut convoys = vec![Convoy {
            lane: "3".into(),
            port: Port::Benghazi,
            stages: [stores(1), NONE, NONE],
        }];
        if let Some(stages) = if turn == 1 {
            tripoli
        } else {
            Some([stores(777), NONE, NONE])
        } {
            convoys.push(Convoy {
                lane: "2".into(),
                port: Port::Tripoli,
                stages,
            });
        }
        book.seat(Principal::Logistics(Axis))
            .unwrap()
            .submit(Order { due, convoys })
            .unwrap();
    }
    book
}

fn prefix(landing: Landing) -> FullClock {
    let mut clock = FullClock::new(full_clock::Rulings {
        landing,
        axis_planning: Planning::Arrival,
        production: Planning::Arrival,
        horizon: Horizon::TwoMonths,
        table: TableDate::ArrivalMonth,
        opening_production: OpeningMonth::Due,
        opening_pilots: OpeningMonth::Due,
        axis_rail: AxisRail::AxisTruckConvoy,
        reaction: Reaction::NonPhasing,
        after_patrol: AfterPatrol::ExchangeRoles,
    });
    for action in [
        Input::Initiative(Axis),
        Input::Seal(Axis, Work::Designation),
        Input::Seal(Commonwealth, Work::Designation),
        Input::Complete(Work::MaltaAvailability),
        Input::Seal(Commonwealth, Work::StrategicAssignment),
        Input::Seal(Axis, Work::StrategicAssignment),
        Input::Complete(Work::MaltaSuppression),
        Input::Complete(Work::MaltaAntiAircraft),
        Input::Complete(Work::MaltaBombing),
    ] {
        clock.apply(clock.view().revision, action).unwrap();
    }
    clock
}

fn owner(t: &mut Tripoli) -> Seat<'_> {
    t.seat(Principal::Logistics(Axis)).unwrap()
}

fn accept(t: &mut Tripoli, action: Host) {
    t.apply(t.journal().len(), action).unwrap();
}

fn reject(t: &mut Tripoli, action: Host, error: Error) {
    let state = t.state;
    let count = t.journal().len();
    assert_eq!(t.apply(count, action), Err(error));
    assert_eq!(t.journal().len(), count);
    assert_eq!(t.state, state);
}

// Only the non-receipt work uses fixture certifications.
fn until(t: &mut Tripoli, target: Required) {
    while t.clock().required != target {
        let action = match t.clock().required {
            Required::Host(work) => Input::Complete(work),
            Required::Joint(work) => {
                accept(t, Host::Clock(Input::Seal(Commonwealth, work)));
                Input::Seal(Axis, work)
            }
            Required::ChooseOrder(side) => Input::Decide(side, Decision::Second),
            Required::ArrangeOrganization => Input::Arrange(Segment::PRINTED),
            Required::ChooseCycle(side) => Input::Decide(side, Decision::Finish),
            other => panic!("unexpected {other:?}"),
        };
        accept(t, Host::Clock(action));
    }
}

fn begin(book: &OpeningConvoys) -> Tripoli {
    let setup = Setup::opening().unwrap();
    Tripoli::start(&setup, book, prefix(Landing::ScheduledStage), GROUP).unwrap()
}

fn arrival(t: &mut Tripoli, outcome: Outcome) {
    until(t, Required::Host(BOMBING));
    accept(t, Host::Resolve(outcome));
    accept(
        t,
        Host::Expend {
            stores: 50,
            fuel: BoxFuel::ApplySixPercent,
        },
    );
    accept(t, Host::Clock(Input::Seal(Commonwealth, Work::Stores)));
    until(t, Required::Host(ARRIVAL));
}

#[test]
fn lane_two_credits_the_box_once_and_hands_off_its_used_berth() {
    // fixtures/convoy-receipt.md, unopposed Tripoli row with opening balances.
    let cargo = Supplies {
        ammo: 500,
        fuel: 3200,
        ..stores(100)
    };
    let book = sealed(Some([cargo, NONE, NONE]));
    let mut t = begin(&book);
    until(&mut t, Required::Host(BOMBING));
    accept(&mut t, Host::Resolve(Outcome::Unattacked));
    accept(
        &mut t,
        Host::Expend {
            stores: 0,
            fuel: BoxFuel::ExcludeOffMap,
        },
    );
    accept(&mut t, Host::Clock(Input::Seal(Commonwealth, Work::Stores)));
    until(&mut t, Required::Host(ARRIVAL));
    let opened = t.journal().len();
    accept(&mut t, Host::OpenBerth { efficiency: 10 });
    accept(&mut t, Host::Discharge(cargo));
    reject(
        &mut t,
        Host::Discharge(cargo),
        Error::Port(ports::Error::InsufficientStock),
    );
    let view = owner(&mut t).view();
    assert_eq!(view.site, Placement::Box("Tripoli"));
    assert_eq!(
        view.stock,
        Supplies {
            ammo: 750,
            fuel: 8200,
            ..stores(350)
        }
    );
    assert_eq!(t.berth().unwrap().site(), Some(view.site));
    accept(&mut t, Host::Clock(Input::Complete(ARRIVAL)));
    until(&mut t, Required::Host(Work::StageEnd));
    let setup = Setup::opening().unwrap();
    let replay = |records: &[Record]| {
        Tripoli::replay(
            &setup,
            &book,
            prefix(Landing::ScheduledStage),
            GROUP,
            records,
            t.journal().len(),
        )
    };
    let mut tampered = t.journal().to_vec();
    // Identical chart, efficiency and usage, but the placement was lost.
    tampered[opened].after.berth = Some(PortStage::new(Port::Tripoli, 10).unwrap());
    assert!(matches!(replay(&tampered), Err(Error::ReplayMismatch)));
    let restored = replay(t.journal()).unwrap();
    assert_eq!(restored.state, t.state);
    let mut end = restored.finish().ok().unwrap();
    assert_eq!(end.berth.site(), Some(view.site));
    assert_eq!(end.berth.remaining_24ths(), 12_500 * 24);
    assert_eq!(end.remaining, [NONE; 3]);
    assert_eq!(end.stock, view.stock);
    let mut aboard = NONE;
    end.berth
        .handle(Direction::Load, &mut end.stock, &mut aboard, stores(1))
        .unwrap();
    assert_eq!(end.berth.remaining_24ths(), 12_499 * 24);
    assert_eq!(end.stock.stores, 349);
    assert_eq!(aboard, stores(1));
}

#[test]
fn route_timing_and_empty_truck_reservations() {
    let setup = Setup::opening().unwrap();
    let clock = prefix(Landing::ScheduledStage);
    assert!(matches!(
        Tripoli::start(&setup, &sealed(None), clock, GROUP),
        Err(Error::MissingTripoli)
    ));
    let book = sealed(Some([stores(1), NONE, NONE]));
    for (truck, max) in [(Truck::Light, 25), (Truck::Medium, 140), (Truck::Heavy, 40)] {
        for points in [0, max + 1] {
            assert!(matches!(
                Tripoli::start(&setup, &book, clock, Group { truck, points }),
                Err(Error::InvalidGroup)
            ));
        }
        assert!(Tripoli::start(&setup, &book, clock, Group { truck, points: max }).is_ok());
    }
    let mut t = Tripoli::start(&setup, &book, prefix(Landing::ConvoyCompletion), GROUP).unwrap();
    let work = Work::ConvoyBombing(Landing::ConvoyCompletion);
    until(&mut t, Required::Host(work));
    reject(
        &mut t,
        Host::Resolve(Outcome::Unattacked),
        Error::WrongWindow,
    );
    reject(
        &mut t,
        Host::Clock(Input::Complete(work)),
        Error::WrongWindow,
    );
    assert_eq!(t.remaining(), None);
    assert_eq!(owner(&mut t).view().landed, NONE);
}

#[test]
fn no_early_credit_no_forgotten_stores_and_no_observer_or_seal_leak() {
    let mut t = begin(&sealed(Some([stores(100), NONE, NONE])));
    assert!(t.seat(Principal::Other).is_none());
    assert!(t.seat(Principal::Logistics(Commonwealth)).is_none());
    let initial = owner(&mut t).view();
    assert_eq!(initial.site, Placement::Box("Tripoli"));
    assert_eq!(
        initial.stock,
        Supplies {
            ammo: 250,
            fuel: 5000,
            ..stores(250)
        }
    );
    assert_eq!(t.remaining(), None);
    reject(&mut t, Host::Discharge(stores(100)), Error::WrongWindow);
    until(&mut t, Required::Joint(Work::LaneAssignment));
    let before = owner(&mut t).view();
    accept(
        &mut t,
        Host::Clock(Input::Seal(Commonwealth, Work::LaneAssignment)),
    );
    assert_eq!(owner(&mut t).view(), before);
    accept(&mut t, Host::Clock(Input::Seal(Axis, Work::LaneAssignment)));
    until(&mut t, Required::Host(BOMBING));
    reject(
        &mut t,
        Host::Clock(Input::Complete(BOMBING)),
        Error::WrongWindow,
    );
    accept(&mut t, Host::Resolve(Outcome::Unattacked));
    reject(
        &mut t,
        Host::Resolve(Outcome::Unattacked),
        Error::WrongWindow,
    );
    reject(
        &mut t,
        Host::Clock(Input::Seal(Axis, Work::Stores)),
        Error::WrongWindow,
    );
    reject(
        &mut t,
        Host::Expend {
            stores: 251,
            fuel: BoxFuel::ExcludeOffMap,
        },
        Error::InsufficientStock,
    );
    accept(&mut t, Host::Clock(Input::Seal(Commonwealth, Work::Stores)));
    accept(
        &mut t,
        Host::Expend {
            stores: 50,
            fuel: BoxFuel::ExcludeOffMap,
        },
    );
    until(&mut t, Required::Joint(Work::Supply));
    reject(
        &mut t,
        Host::OpenBerth { efficiency: 10 },
        Error::WrongWindow,
    );
    let v = owner(&mut t).view();
    assert_eq!(
        v.stock,
        Supplies {
            ammo: 250,
            fuel: 5000,
            ..stores(200)
        }
    );
    assert_eq!(
        owner(&mut t).load(v.revision, Supply::Stores, 1),
        Err(Error::WrongWindow)
    );
    assert_eq!(v.landed, NONE);
}

#[test]
fn bombardment_rounds_by_weekly_type_and_bounds_each_designation() {
    let mixed = Supplies {
        ammo: 1,
        fuel: 7,
        ..stores(11)
    };
    let book = sealed(Some([
        mixed,
        Supplies {
            ammo: 1,
            ..stores(9)
        },
        NONE,
    ]));
    let mut t = begin(&book);
    until(&mut t, Required::Host(BOMBING));
    let loss = Supplies {
        ammo: 1,
        fuel: 1,
        ..stores(2)
    };
    for (percent, losses) in [
        (11, [NONE; 3]),
        (10, [loss, Supplies { ammo: 1, ..NONE }, NONE]),
        (10, [NONE, loss, NONE]),
        (10, [loss, NONE, stores(1)]),
        (10, [stores(2), NONE, NONE]),
    ] {
        reject(
            &mut t,
            Host::Resolve(Outcome::Bombed { percent, losses }),
            Error::InvalidLoss,
        );
    }
    arrival(
        &mut t,
        Outcome::Bombed {
            percent: 10,
            losses: [loss, NONE, NONE],
        },
    );
    accept(&mut t, Host::OpenBerth { efficiency: 10 });
    reject(
        &mut t,
        Host::Discharge(mixed),
        Error::Port(ports::Error::InsufficientStock),
    );
    let cargo = Supplies {
        fuel: 6,
        ..stores(9)
    };
    accept(&mut t, Host::Discharge(cargo));
    reject(
        &mut t,
        Host::Discharge(stores(1)),
        Error::Port(ports::Error::InsufficientStock),
    );
    assert_eq!(
        t.remaining().unwrap(),
        [
            NONE,
            Supplies {
                ammo: 1,
                ..stores(9)
            },
            NONE
        ]
    );
    assert_eq!(
        owner(&mut t).view().stock,
        Supplies {
            ammo: 250,
            fuel: 4706,
            ..stores(209)
        }
    );
    assert_eq!(t.berth().unwrap().used_24ths(Direction::Unload), 234);
}

#[test]
fn chart_percentages_charge_each_cargo_type_before_tripoli_discharge() {
    let cargo = Supplies {
        ammo: 500,
        fuel: 3200,
        ..stores(100)
    };
    let book = sealed(Some([cargo, NONE, NONE]));
    // §41.5 gives 5% at 81–120/23 and 25% at 201–260/64.
    for (percent, ammo, fuel, stores_lost) in [
        (0, 0, 0, 0),
        (5, 25, 160, 5),
        (10, 50, 320, 10),
        (20, 100, 640, 20),
        (25, 125, 800, 25),
        (30, 150, 960, 30),
        (40, 200, 1280, 40),
        (50, 250, 1600, 50),
    ] {
        let mut t = begin(&book);
        let loss = Supplies {
            ammo,
            fuel,
            ..stores(stores_lost)
        };
        arrival(
            &mut t,
            Outcome::Bombed {
                percent,
                losses: [loss, NONE, NONE],
            },
        );
        accept(&mut t, Host::OpenBerth { efficiency: 10 });
        let surviving = Supplies {
            ammo: 500 - ammo,
            fuel: 3200 - fuel,
            ..stores(100 - stores_lost)
        };
        accept(&mut t, Host::Discharge(surviving));
        let view = owner(&mut t).view();
        assert_eq!(view.landed, surviving);
        assert_eq!(
            view.stock,
            Supplies {
                ammo: 750 - ammo,
                fuel: 7900 - fuel,
                ..stores(300 - stores_lost)
            }
        );
        assert_eq!(t.remaining().unwrap(), [NONE; 3]);
    }
    let mut t = begin(&book);
    until(&mut t, Required::Host(BOMBING));
    for percent in [1, 15, 60, 70, 80, 90, 100] {
        let p = u32::from(percent);
        let loss = Supplies {
            ammo: 5 * p,
            fuel: 32 * p,
            ..stores(p)
        };
        reject(
            &mut t,
            Host::Resolve(Outcome::Bombed {
                percent,
                losses: [loss, NONE, NONE],
            }),
            Error::InvalidLoss,
        );
    }
}

#[test]
fn one_damaged_interval_across_partial_receipts_and_replay() {
    let book = sealed(Some([
        Supplies {
            fuel: 8,
            ..stores(1500)
        },
        NONE,
        NONE,
    ]));
    let mut t = begin(&book);
    arrival(&mut t, Outcome::Unattacked);
    reject(
        &mut t,
        Host::Clock(Input::Complete(ARRIVAL)),
        Error::WrongWindow,
    );
    reject(
        &mut t,
        Host::OpenBerth { efficiency: 11 },
        Error::Port(ports::Error::InvalidEfficiency),
    );
    accept(&mut t, Host::OpenBerth { efficiency: 1 });
    accept(&mut t, Host::Discharge(stores(1499)));
    reject(
        &mut t,
        Host::OpenBerth { efficiency: 10 },
        Error::WrongWindow,
    );
    reject(
        &mut t,
        Host::Discharge(Supplies {
            fuel: 1,
            ..stores(1)
        }),
        Error::Port(ports::Error::TonnageExceeded),
    );
    reject(
        &mut t,
        Host::Clock(Input::Complete(ARRIVAL)),
        Error::UnfinishedDischarge,
    );
    accept(&mut t, Host::Discharge(Supplies { fuel: 8, ..NONE }));
    assert_eq!(t.berth().unwrap().remaining_24ths(), 0);
    assert_eq!(t.remaining().unwrap()[0], stores(1));
    accept(&mut t, Host::Clock(Input::Complete(ARRIVAL)));
    reject(&mut t, Host::Discharge(stores(1)), Error::WrongWindow);
    let n = t.journal().len();
    assert_eq!(
        t.apply(n - 1, Host::Discharge(stores(1))),
        Err(Error::Stale)
    );
    let setup = Setup::opening().unwrap();
    let replay = |journal: &[Record]| {
        Tripoli::replay(
            &setup,
            &book,
            prefix(Landing::ScheduledStage),
            GROUP,
            journal,
            n,
        )
    };
    assert_eq!(replay(t.journal()).unwrap().state, t.state);
    assert!(matches!(
        replay(&t.journal()[..n - 1]),
        Err(Error::ReplayMismatch)
    ));
    let mut bad = t.journal().to_vec();
    bad[n - 1].after.stock.fuel += 1;
    assert!(matches!(replay(&bad), Err(Error::ReplayMismatch)));
}

#[test]
fn zero_efficiency_missing_designation_and_rounded_loss_never_create_stock() {
    for (booked, outcome, efficiency) in [
        ([stores(3), NONE, NONE], Outcome::Unattacked, 0),
        ([NONE, stores(3), NONE], Outcome::Unattacked, 10),
        (
            [stores(1), NONE, NONE],
            Outcome::Bombed {
                percent: 50,
                losses: [stores(1), NONE, NONE],
            },
            10,
        ),
    ] {
        let mut t = begin(&sealed(Some(booked)));
        arrival(&mut t, outcome);
        accept(&mut t, Host::OpenBerth { efficiency });
        let v = owner(&mut t).view();
        assert!(t
            .apply(t.journal().len(), Host::Discharge(stores(1)))
            .is_err());
        assert_eq!(owner(&mut t).view(), v);
        accept(&mut t, Host::Clock(Input::Complete(ARRIVAL)));
        assert_eq!(v.landed, NONE);
        assert_eq!(v.stock.stores, 200);
    }
}

#[test]
fn only_axis_truck_window_can_draw_a_load_requiring_the_arrival() {
    let setup = Setup::opening().unwrap();
    for delivered in [false, true] {
        let book = sealed(Some([stores(100), NONE, NONE]));
        let mut t = begin(&book);
        arrival(&mut t, Outcome::Unattacked);
        accept(
            &mut t,
            Host::OpenBerth {
                efficiency: if delivered { 10 } else { 0 },
            },
        );
        if delivered {
            accept(&mut t, Host::Discharge(stores(100)));
        }
        accept(&mut t, Host::Clock(Input::Complete(ARRIVAL)));
        until(&mut t, Required::Host(Work::TruckConvoy));
        assert_eq!(t.clock().phasing, Some(Commonwealth));
        let before = owner(&mut t).view();
        assert_eq!(
            owner(&mut t).load(before.revision, Supply::Stores, 1),
            Err(Error::WrongWindow)
        );
        accept(&mut t, Host::Clock(Input::Complete(Work::TruckConvoy)));
        until(&mut t, Required::Host(Work::TruckConvoy));
        let mut seat = owner(&mut t);
        let v = seat.view();
        assert!(v.can_load);
        assert_eq!(
            seat.load(before.revision, Supply::Stores, 1),
            Err(Error::Stale)
        );
        for n in [0, 376] {
            assert_eq!(
                seat.load(v.revision, Supply::Stores, n),
                Err(Error::InvalidLoad)
            );
        }
        assert_eq!(seat.view(), v);
        let result = seat.load(v.revision, Supply::Stores, 300);
        if delivered {
            assert_eq!(result, Ok(()));
            let after = seat.view();
            assert_eq!(after.stock.stores, 0);
            assert_eq!(
                after.load,
                Some(Load {
                    supply: Supply::Stores,
                    points: 300,
                    cp_spent: 2,
                    immobile_through: Stage::First
                })
            );
            assert_eq!(
                seat.load(v.revision, Supply::Stores, 1),
                Err(Error::WrongWindow)
            );
        } else {
            assert_eq!(result, Err(Error::InsufficientStock));
            assert_eq!(seat.view(), v);
        }
        until(&mut t, Required::Host(Work::StageEnd));
        let replay = Tripoli::replay(
            &setup,
            &book,
            prefix(Landing::ScheduledStage),
            GROUP,
            t.journal(),
            t.journal().len(),
        )
        .unwrap();
        assert_eq!(replay.state, t.state);
        let handoff = t.finish().ok().unwrap();
        assert_eq!(
            handoff.remaining[0],
            if delivered { NONE } else { stores(100) }
        );
        assert_eq!(handoff.load.is_some(), delivered);
    }
}
