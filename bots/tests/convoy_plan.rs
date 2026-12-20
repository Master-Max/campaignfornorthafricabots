#[path = "../examples/convoy_plan.rs"]
mod demo;

use cna_engine::{
    convoy_plan::{
        Error, Interval, OpeningConvoys, Plan, Principal, Record, Rulings, Seat, Tobruk,
    },
    full_clock::{ClockError, Input, Required, Work},
    ports::{
        Port::{self, Benghazi, Tripoli},
        Supplies,
    },
    Side::{Axis, Commonwealth},
};
use demo::{
    book, confirm,
    policy::{choose, Item::*},
    replay,
};

const TURN: Rulings = Rulings {
    interval: Interval::GameTurn,
    tobruk: Tobruk::ChartLessBlockage,
};

fn owner(book: &mut OpeningConvoys) -> Seat<'_> {
    book.seat(Principal::Logistics(Axis)).unwrap()
}

fn private(book: &mut OpeningConvoys) {
    assert!(book.seat(Principal::Other).is_none());
    assert!(book.seat(Principal::Logistics(Commonwealth)).is_none());
}

fn cargo(plan: &Plan, lane: &str) -> [Supplies; 3] {
    plan.convoys.iter().find(|c| c.lane == lane).unwrap().stages
}

#[test]
fn turn_and_stage_rulings_change_both_weeks_at_the_same_goals() {
    // §§55.3, 55.16, 55.25 and 60.7. Request one point beyond three
    // full stages at each eastern port. No fallback to a guessed rate.
    let goals = [
        (Port::Tobruk, Stores, 2_041),
        (Benghazi, Ammo, 1_876),
        (Tripoli, Fuel, 8_001),
    ];
    let weekly = book(TURN, [6, 1], &goals).unwrap();
    for plan in weekly.plans().unwrap() {
        assert_eq!(cargo(plan, "6").map(|s| s.stores), [680, 0, 0]);
        assert_eq!(cargo(plan, "3").map(|s| s.ammo), [625, 0, 0]);
    }

    let stage = Rulings {
        interval: Interval::OperationsStage,
        ..TURN
    };
    let staged = book(stage, [6, 1], &goals).unwrap();
    let [first, second] = staged.plans().unwrap();
    assert_eq!(first.convoys.len(), 3);
    assert_eq!(cargo(first, "6").map(|s| s.stores), [680; 3]);
    assert_eq!(cargo(first, "3").map(|s| s.ammo), [625; 3]);
    assert_eq!(cargo(first, "2").map(|s| s.fuel), [8_001, 0, 0]);
    assert_eq!(second.convoys.len(), 2);
    assert_eq!(cargo(second, "6").map(|s| s.stores), [1, 0, 0]);
    assert_eq!(cargo(second, "3").map(|s| s.ammo), [1, 0, 0]);
    assert_eq!(second.unused_24ths, (9_000 - 5) * 24);

    let unresolved = Rulings {
        tobruk: Tobruk::Unresolved,
        ..stage
    };
    let skipped = book(unresolved, [6, 1], &goals).unwrap();
    for plan in skipped.plans().unwrap() {
        assert!(plan.convoys.iter().all(|c| c.port != Port::Tobruk));
    }
    assert_eq!(cargo(&skipped.plans().unwrap()[0], "3"), cargo(first, "3"));
}

#[test]
fn mixed_cargo_uses_the_same_port_balance_down_to_one_fuel_point() {
    // September fixture plus one fuel point. Give the whole stores first
    // priority so only the last eighth of a ton waits for the next interval.
    let goals = [
        (Benghazi, Stores, 100),
        (Benghazi, Ammo, 500),
        (Benghazi, Fuel, 3_201),
    ];
    let live = book(TURN, [1, 2], &goals).unwrap();
    let [first, second] = live.plans().unwrap();
    assert_eq!(first.unused_24ths, 6_500 * 24);
    assert_eq!(
        cargo(first, "3")[0],
        Supplies {
            ammo: 500,
            fuel: 3_200,
            stores: 100,
            water: 0
        }
    );
    assert_eq!(cargo(second, "3")[0].fuel, 1);
    assert_eq!(second.unused_24ths, 10_000 * 24 - 3);

    let stage = Rulings {
        interval: Interval::OperationsStage,
        ..TURN
    };
    let mut staged = book(stage, [1, 2], &goals).unwrap();
    let seat = owner(&mut staged);
    let view = seat.view();
    assert_eq!(
        cargo(&view.committed[0], "3").map(|s| s.fuel),
        [3_200, 1, 0]
    );
    assert_eq!(choose(view, &goals), None);
}

#[test]
fn abstention_leaves_an_owner_offer_pending_without_an_empty_commit_or_reroll() {
    let goals = [(Port::Tobruk, Ammo, 1)];
    let unresolved = Rulings {
        tobruk: Tobruk::Unresolved,
        ..TURN
    };
    let mut live = book(unresolved, [1, 0], &goals).unwrap();
    private(&mut live);
    assert_eq!(live.journal().len(), 1); // Never attempted the second die.
    assert_eq!(live.needs_roll(), None);
    assert_eq!(confirm(&live), Err(Error::Incomplete));
    let mut seat = owner(&mut live);
    let view = seat.view();
    assert_eq!(choose(view, &goals), None);
    assert_eq!(choose(view, &[]), None);
    let offer = view.pending.unwrap();
    let retry = choose(view, &[(Tripoli, Fuel, 1)]).unwrap();
    assert_eq!(retry.due, offer.due);
    seat.submit(retry).unwrap();
    assert_eq!(choose(seat.view(), &goals), None);

    let mut satisfied = book(TURN, [1, 6], &goals).unwrap();
    assert_eq!(satisfied.journal().len(), 3);
    assert_eq!(confirm(&satisfied), Err(Error::Incomplete));
    let mut restored = OpeningConvoys::replay(TURN, satisfied.journal(), 3).unwrap();
    let seat = owner(&mut satisfied);
    assert_eq!(seat.view(), owner(&mut restored).view());
    assert_eq!(seat.view().pending.unwrap().due.turn(), 2);
    assert_eq!(choose(seat.view(), &goals), None);
}

#[test]
fn stale_order_cannot_replace_the_sealed_week_or_spend_the_next_offer() {
    let goals = [(Tripoli, Stores, 15_000)];
    let mut live = OpeningConvoys::new(TURN);
    private(&mut live);
    assert_eq!(choose(owner(&mut live).view(), &goals), None);
    live.roll(live.needs_roll().unwrap(), 1).unwrap();
    let first = choose(owner(&mut live).view(), &goals).unwrap();
    owner(&mut live).submit(first.clone()).unwrap();
    live.roll(live.needs_roll().unwrap(), 2).unwrap();
    let saved = live.journal().to_vec();
    let second = choose(owner(&mut live).view(), &goals).unwrap();
    assert_eq!(owner(&mut live).submit(first), Err(Error::WrongDate));
    assert_eq!(live.journal(), saved);
    assert_eq!(
        choose(owner(&mut live).view(), &goals),
        Some(second.clone())
    );
    owner(&mut live).submit(second).unwrap();
    assert_eq!(live.plans().unwrap()[1].unused_24ths, 4_000 * 24);
    assert_eq!(choose(owner(&mut live).view(), &goals), None);
    private(&mut live);
}

#[test]
fn private_future_capacity_and_other_priorities_cannot_rewrite_recorded_choices() {
    // §54.5. After 71,997 fuel, neither ammo nor stores fits in 3/8 ton.
    // The lower-priority fuel top-up uses it, leaving just one fuel for GT2.
    let mut goals = [
        (Tripoli, Fuel, 71_997),
        (Tripoli, Ammo, 1),
        (Benghazi, Stores, 1),
        (Tripoli, Fuel, 72_001),
    ];
    let mut live = book(TURN, [1, 2], &goals).unwrap();
    let original = live.plans().unwrap().clone();
    let [first, second] = &original;
    assert_eq!(first.capacity.tons, 9_000);
    assert_eq!(first.unused_24ths, 0);
    assert_eq!(cargo(first, "2")[0].fuel, 72_000);
    assert_eq!(second.capacity.tons, 10_000);
    assert_eq!(cargo(second, "2")[0].fuel, 1);
    assert_eq!(cargo(second, "2")[0].ammo, 1);
    assert_eq!(cargo(second, "3")[0].stores, 1);
    assert_eq!(second.unused_24ths, 10_000 * 24 - 123);
    let journal = live.journal().to_vec();
    assert_eq!(book(TURN, [1, 2], &goals).unwrap().journal(), journal);
    let future = book(TURN, [1, 6], &goals).unwrap();
    assert_eq!(&future.plans().unwrap()[0], first);
    assert_eq!(future.plans().unwrap()[1].capacity.tons, 16_000);
    let larger = book(TURN, [2, 1], &goals).unwrap();
    assert_eq!(larger.plans(), Err(Error::Incomplete)); // all demand fit in GT1
    assert_eq!(larger.journal().len(), 3);

    // FullClock reading of campaign/first-stage. GT1 III.A consumes one
    // clock window and neither draws a third die nor charges GT2 again.
    let (mut clock, history) = confirm(&live).unwrap();
    assert_eq!(clock.view().date.turn(), 1);
    assert_eq!(clock.view().initiative, Some(Axis));
    assert_eq!(clock.view().required, Required::Host(Work::ConvoyRecon));
    let revision = clock.view().revision;
    assert_eq!(
        history.last(),
        Some(&(revision - 1, Input::Complete(Work::ConvoySchedule)))
    );
    assert_eq!(
        live.confirm_preplanned(&mut clock, revision),
        Err(Error::WrongWindow)
    );
    assert_eq!(live.journal(), journal);
    assert_eq!(live.plans().unwrap(), &original);
    assert_eq!(live.needs_roll(), None);
    private(&mut live);

    goals.swap(0, 1);
    let changed = book(TURN, [1, 2], &goals).unwrap();
    assert_eq!(cargo(&changed.plans().unwrap()[0], "2")[0].fuel, 71_968);
    assert_ne!(changed.journal(), journal);
    assert_eq!(confirm(&changed).unwrap(), (clock, history.clone()));
    let (mut restored, replayed) = replay(TURN, &journal, &history).unwrap();
    assert_eq!(restored.journal(), journal);
    assert_eq!(owner(&mut restored).view(), owner(&mut live).view());
    assert_eq!(replayed, clock);
    private(&mut restored);
}

#[test]
fn replay_rechecks_the_manifest_and_the_actual_confirmation_revision() {
    let live = book(TURN, [1, 2], &[(Tripoli, Stores, 18_000)]).unwrap();
    let (_, history) = confirm(&live).unwrap();
    let journal = live.journal();
    assert!(matches!(
        replay(TURN, &journal[..3], &history),
        Err(Error::ReplayMismatch)
    ));
    let mut bad = journal.to_vec();
    let Record::Commit(second) = &mut bad[3] else {
        unreachable!()
    };
    second.convoys[0].lane = "4".into();
    assert!(matches!(
        replay(TURN, &bad, &history),
        Err(Error::InvalidRoute)
    ));
    let mut stale = history.clone();
    stale.last_mut().unwrap().0 -= 1;
    assert!(matches!(
        replay(TURN, journal, &stale),
        Err(Error::Clock(ClockError::StaleRevision))
    ));
    let mut wrong = history.clone();
    wrong.last_mut().unwrap().1 = Input::Complete(Work::ConvoyRecon);
    assert!(matches!(
        replay(TURN, journal, &wrong),
        Err(Error::ReplayMismatch)
    ));
    assert!(replay(TURN, journal, &history).is_ok());
}
