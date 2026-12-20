#[path = "../examples/convoy_receipt.rs"]
mod demo;

use cna_engine::{
    convoy_plan::{
        receipt::{Error, Group, Host, Load, Tripoli, View},
        Error as PlanError, Interval, Principal, Record,
    },
    full_clock::{Input, Required, Stage, Work},
    ports::{Port, Supplies},
    setup::{Placement, Setup},
    trucks::{Supply, Truck},
    Side::{Axis, Commonwealth},
};
use demo::{
    arrive, choose, discharge, run,
    shipping::{
        self,
        policy::{Goal, Item},
    },
    until, Request, ARRIVAL, RULES,
};

const GROUP: Group = Group {
    truck: Truck::Medium,
    points: 50,
};
const GOALS: [Goal; 2] = [
    (Port::Tripoli, Item::Stores, 101),
    (Port::Tripoli, Item::Fuel, 80_000),
];
const REQUESTS: [Request; 2] = [(Supply::Stores, 290), (Supply::Fuel, 6_000)];
const TRUCKS: Required = Required::Host(Work::TruckConvoy);

fn owner(game: &mut Tripoli) -> View {
    game.seat(Principal::Logistics(Axis)).unwrap().view()
}

fn dump(fuel: u32, stores: u32) -> Supplies {
    Supplies {
        ammo: 250,
        fuel,
        stores,
        water: 0,
    }
}

#[test]
fn one_confirmation_and_no_credit_until_scheduled_discharge() {
    let setup = Setup::opening().unwrap();
    let mut book = shipping::book(RULES, [1, 2], &GOALS).unwrap();
    let plans = book.journal().to_vec();
    assert!(matches!(
        plans.as_slice(),
        [
            Record::Roll { die: 1, .. },
            Record::Commit(_),
            Record::Roll { die: 2, .. },
            Record::Commit(_),
        ]
    ));
    assert!(book.seat(Principal::Other).is_none());
    assert!(book.seat(Principal::Logistics(Commonwealth)).is_none());
    let (clock, prefix) = shipping::before_schedule().unwrap();
    assert_eq!(clock.view().required, Required::Host(Work::ConvoySchedule));
    assert!(!prefix
        .iter()
        .any(|&(_, i)| i == Input::Complete(Work::ConvoySchedule)));
    let mut game = Tripoli::start(&setup, &book, clock, GROUP).unwrap();
    assert_eq!(game.clock().revision, clock.view().revision + 1);
    assert_eq!(game.clock().required, Required::Host(Work::ConvoyRecon));
    assert!(game.journal().is_empty());
    assert_eq!(owner(&mut game).stock, dump(5_000, 250));
    let (confirmed, _) = shipping::confirm(&book).unwrap();
    assert_eq!(game.clock(), confirmed.view());
    assert!(matches!(
        Tripoli::start(&setup, &book, confirmed, GROUP),
        Err(Error::Plan(PlanError::WrongWindow))
    ));
    assert_eq!(book.journal(), plans);

    // The owner cannot distinguish these outcomes from the dump before V.D.
    let mut other = Tripoli::start(&setup, &book, clock, GROUP).unwrap();
    arrive(&mut game, &book, 5, 50).unwrap();
    arrive(&mut other, &book, 25, 50).unwrap();
    assert_eq!(game.clock().required, Required::Host(ARRIVAL));
    let before = owner(&mut game);
    assert_eq!(before, owner(&mut other));
    assert_eq!(before.site, Placement::Box("Tripoli"));
    assert_eq!(before.stock, dump(4_700, 200));
    assert_eq!(before.landed, Supplies::default());
    assert_eq!(choose(before, &REQUESTS), None);
    assert_ne!(game.remaining(), other.remaining());
    discharge(&mut game, 10).unwrap();
    discharge(&mut other, 0).unwrap();
    let credited = owner(&mut game);
    assert_eq!(credited.stock, dump(72_332, 295));
    assert_eq!(
        credited.landed,
        Supplies {
            ammo: 0,
            ..dump(67_632, 95)
        }
    );
    assert_eq!(owner(&mut other).stock, before.stock);
    assert_eq!(other.remaining().unwrap()[0].stores, 75);
    assert_eq!(game.remaining(), Some([Supplies::default(); 3]));
    let count = game.journal().len();
    assert_eq!(
        game.apply(count, Host::Discharge(credited.landed)),
        Err(Error::WrongWindow)
    );
    assert_eq!(game.journal().len(), count);
    assert_eq!(owner(&mut game), credited);
    assert!(game.seat(Principal::Other).is_none());
    assert!(game.seat(Principal::Logistics(Commonwealth)).is_none());
}

#[test]
fn priority_depends_on_actual_stock_after_losses_expenditure_and_shipping() {
    let setup = Setup::opening().unwrap();
    // 9,000 tons gives 101 stores + 71,192 fuel. §41.67 rounds stores
    // losses to 6 or 26. IV removes the stated stores and 300 fuel.
    for (percent, spent, requests, expected, stock) in [
        (5, 50, &REQUESTS[..], Some(REQUESTS[0]), dump(72_332, 5)),
        (25, 50, &REQUESTS[..], Some(REQUESTS[1]), dump(52_094, 275)),
        (25, 35, &REQUESTS[..], Some(REQUESTS[0]), dump(58_094, 0)),
        (25, 50, &REQUESTS[..1], None, dump(58_094, 275)),
        (5, 50, &REQUESTS[1..], Some(REQUESTS[1]), dump(66_332, 295)),
    ] {
        let practice = run(&setup, [1, 2], &GOALS, GROUP, percent, spent, requests).unwrap();
        let end = &practice.end;
        assert_eq!(end.stock, stock);
        assert_eq!(
            end.load,
            expected.map(|(supply, points)| Load {
                supply,
                points,
                cp_spent: 2,
                immobile_through: Stage::First
            })
        );
        assert_eq!(end.group, GROUP);
        assert_eq!(end.interval, Interval::GameTurn);
        assert_eq!(end.remaining, [Supplies::default(); 3]);
        // §54.5 in 24ths of a ton. Only survivors count against §55.3.
        let (fuel, stores) = if percent == 5 {
            (67_632u64, 95u64)
        } else {
            (53_394, 75)
        };
        assert_eq!(
            end.berth.remaining_24ths(),
            15_000 * 24 - fuel * 3 - stores * 24
        );
        let (_, replay) = practice.replay(&setup).unwrap();
        assert_eq!(replay.journal, end.journal);
        assert_eq!(replay.load, end.load);
        assert_eq!(replay.stock, end.stock);
        assert_eq!(replay.clock, end.clock);
    }
    assert!(matches!(
        run(&setup, [1, 2], &GOALS, GROUP, 15, 50, &REQUESTS),
        Err(Error::InvalidLoss)
    ));
    // The same September demand, fuel first. All stores now wait for GT2.
    let swapped = [GOALS[1], GOALS[0]];
    let changed = run(&setup, [1, 2], &swapped, GROUP, 5, 50, &REQUESTS).unwrap();
    assert_eq!(changed.end.stock, dump(67_100, 200));
    assert_eq!(changed.end.load.unwrap().supply, Supply::Fuel);
}

#[test]
fn closed_port_and_wrong_seat_window_give_no_load_and_rejection_is_atomic() {
    let setup = Setup::opening().unwrap();
    let book = shipping::book(RULES, [1, 2], &GOALS).unwrap();
    let (clock, _) = shipping::before_schedule().unwrap();
    let mut game = Tripoli::start(&setup, &book, clock, GROUP).unwrap();
    arrive(&mut game, &book, 5, 50).unwrap();
    discharge(&mut game, 0).unwrap();
    until(&mut game, TRUCKS).unwrap();
    assert_eq!(game.clock().phasing, Some(Commonwealth));
    let prior = owner(&mut game);
    assert_eq!(choose(prior, &[(Supply::Stores, 1)]), None);
    game.apply(
        game.journal().len(),
        Host::Clock(Input::Complete(Work::TruckConvoy)),
    )
    .unwrap();
    until(&mut game, TRUCKS).unwrap();
    let count = game.journal().len();
    let view = owner(&mut game);
    assert!(view.can_load);
    assert_eq!(choose(view, &REQUESTS), None);
    let mut seat = game.seat(Principal::Logistics(Axis)).unwrap();
    assert_eq!(
        seat.load(prior.revision, Supply::Stores, 1),
        Err(Error::Stale)
    );
    assert_eq!(
        seat.load(view.revision, Supply::Stores, 290),
        Err(Error::InsufficientStock)
    );
    assert_eq!(seat.view(), view);
    assert_eq!(game.journal().len(), count);
    let requests = [
        (Supply::Water, 1),
        (Supply::Stores, 0),
        (Supply::Ammunition, 201),
        (Supply::Ammunition, 200),
    ];
    let (kind, n) = choose(view, &requests).unwrap();
    assert_eq!((kind, n), requests[3]);
    let mut seat = game.seat(Principal::Logistics(Axis)).unwrap();
    seat.load(view.revision, kind, n).unwrap();
    assert_eq!(choose(seat.view(), &requests), None);
    assert_eq!(seat.load(view.revision, kind, n), Err(Error::WrongWindow));
    assert_eq!(seat.view().stock.ammo, 50);
    assert_eq!(game.journal().len(), count + 1);
}

#[test]
fn replay_ignores_new_preferences_and_returns_a_continuable_clock() {
    let setup = Setup::opening().unwrap();
    let mut goals = GOALS;
    let mut requests = REQUESTS;
    let mut original = run(&setup, [1, 2], &goals, GROUP, 5, 50, &requests).unwrap();
    requests.reverse();
    let reprioritized = run(&setup, [1, 2], &goals, GROUP, 5, 50, &requests).unwrap();
    assert_eq!(reprioritized.plans, original.plans);
    assert_ne!(reprioritized.end.load, original.end.load);
    goals.reverse();
    let changed = run(&setup, [1, 2], &goals, GROUP, 5, 50, &requests).unwrap();
    assert_ne!(changed.plans, original.plans);
    let (book, mut replay) = original.replay(&setup).unwrap();
    assert_eq!(book.journal(), original.plans);
    assert_eq!(book.plans().unwrap()[1].convoys[0].stages[0].fuel, 8_808);
    assert_eq!(replay.journal, original.end.journal);
    assert_eq!(replay.berth, original.end.berth);
    assert_eq!(replay.remaining, original.end.remaining);
    assert_eq!(replay.stock, original.end.stock);
    assert_eq!(replay.load, original.end.load);
    assert_eq!(replay.clock, original.end.clock);
    for clock in [&mut replay.clock, &mut original.end.clock] {
        assert_eq!(clock.view().required, Required::Host(Work::StageEnd));
        clock
            .apply(clock.view().revision, Input::Complete(Work::StageEnd))
            .unwrap();
        assert_eq!(clock.view().stage, Some(Stage::Second));
        assert_eq!(clock.view().required, Required::ChooseOrder(Axis));
    }
    assert_eq!(replay.clock, original.end.clock);
    original.end.journal.pop();
    assert!(matches!(
        original.replay(&setup),
        Err(Error::ReplayMismatch)
    ));
}
