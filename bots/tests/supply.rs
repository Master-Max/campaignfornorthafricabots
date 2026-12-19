//! Expected results from engine/fixtures/stacking-supply.md, wells and same-hex transfers.
#[path = "../examples/supply.rs"]
mod demo;

use cna_bots::supply::{handle, try_draw, BirView, Handling};
use cna_engine::{
    trucks::{Error, Truck::*},
    water::{Knowledge::*, Trouble::Depleted},
    Side::{Axis, Commonwealth},
};
use demo::{round_trip, visits, Convoy};

#[test]
fn private_depletion_changes_neither_opponent_input_nor_attempt_until_payment() {
    let depleted = visits(1);
    let usable = visits(2);
    assert_eq!(depleted, visits(1));
    assert_eq!(usable, visits(2));
    for [owner, opponent] in [depleted, usable] {
        assert_eq!((owner.water_after, owner.cp_after), (200, 0));
        assert!(owner.attempted);
        assert_eq!(
            opponent.before,
            BirView {
                known_unavailable: false,
                cp: 1,
                room: 400
            }
        );
        assert!(opponent.attempted);
        assert_eq!(opponent.cp_after, 0);
    }
    assert_eq!(depleted[0].knowledge_after, Known(Depleted));
    assert_eq!(usable[0].knowledge_after, Unconfirmed);
    assert_eq!(
        (depleted[1].water_after, depleted[1].knowledge_after),
        (0, Known(Depleted))
    );
    assert_eq!(
        (usable[1].water_after, usable[1].knowledge_after),
        (100, Unconfirmed)
    );
}

#[test]
fn no_attempt_at_known_trouble_or_outside_the_supported_draw() {
    let view = BirView {
        known_unavailable: false,
        cp: 1,
        room: 400,
    };
    assert!(!try_draw(BirView {
        known_unavailable: true,
        ..view
    }));
    assert!(!try_draw(BirView { cp: 0, ..view }));
    assert!(!try_draw(BirView { room: 399, ..view }));
}

#[test]
fn full_loads_and_returns_conserve_stock_and_retain_stage_history() {
    for (truck, capacity, cp) in [(Light, 40, 40), (Medium, 100, 30), (Heavy, 200, 30)] {
        let trip = round_trip(truck);
        assert_eq!(trip, round_trip(truck));
        assert_eq!(
            trip.map(|v| (v.stock, v.aboard, v.remaining_cp, v.unloaded_this_stage)),
            [
                (250, 0, cp, 0),
                (250 - capacity, capacity, cp - 2, 0),
                (250, 0, cp - 4, capacity),
            ]
        );
        assert_eq!(handle(trip[0]), Some(Handling::Load(capacity)));
        assert_eq!(handle(trip[1]), Some(Handling::Unload(capacity)));
        for view in trip {
            assert_eq!(view.stock + view.aboard, 250);
        }
    }
    // The heavy convoy returned 200. Only the untouched 50 are eligible.
    assert_eq!(handle(round_trip(Heavy)[2]), None);
}

#[test]
fn only_owner_can_act_and_one_point_excess_spends_nothing() {
    let mut convoy = Convoy::new(Light);
    assert!(convoy.seat(Commonwealth).is_none());
    let mut seat = convoy.seat(Axis).unwrap();
    let before = seat.view();
    assert_eq!(seat.submit(Handling::Load(41)), Err(Error::TruckCapacity));
    assert_eq!(seat.view(), before);
    seat.submit(handle(before).unwrap()).unwrap();
    let loaded = seat.view();
    let mut short = loaded;
    short.remaining_cp = 1;
    assert_eq!(handle(short), None);
    assert_eq!(
        seat.submit(Handling::Unload(41)),
        Err(Error::InsufficientCargo)
    );
    assert_eq!(seat.view(), loaded);
    assert!(convoy.seat(Commonwealth).is_none());
}
