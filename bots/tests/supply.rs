//! Expected results from engine/fixtures/stacking-supply.md, wells and same-hex transfers.
#[path = "../examples/supply.rs"]
mod demo;

use cna_bots::supply::{handle, try_draw, BirView, Handling};
use cna_engine::{
    trucks::{Balances, Error, Truck::*},
    water::{Error as WaterError, Knowledge::*, Trouble::Depleted},
    Side::{Axis, Commonwealth},
};
use demo::{provision, replay_provision, replay_visits, visits, Convoy, ReplayError};

#[test]
fn private_depletion_changes_neither_opponent_input_nor_attempt_until_payment() {
    let depleted = visits(1);
    let usable = visits(2);
    assert_eq!(replay_visits(1, &depleted).unwrap(), depleted);
    assert_eq!(replay_visits(2, &usable).unwrap(), usable);
    assert_eq!(
        depleted.each_ref().map(|v| v.draws.as_slice()),
        [&[4, 1][..], &[], &[]]
    );
    assert_eq!(
        usable.each_ref().map(|v| v.draws.as_slice()),
        [&[4, 2][..], &[2], &[2]]
    );
    for [owner, opponent, _] in [&depleted, &usable] {
        assert_eq!((owner.side, opponent.side), (Axis, Commonwealth));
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
    assert!(depleted[2].before.known_unavailable);
    assert!(!depleted[2].attempted);
    assert_eq!((depleted[2].cp_after, depleted[2].water_after), (1, 0));
    assert_eq!(usable[2], usable[1]);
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

fn inventory(stock: u32, aboard: u32) -> Balances {
    Balances {
        stock,
        aboard,
        unloaded_this_stage: 0,
        cp_spent: 0,
    }
}

#[test]
fn same_goal_adapts_to_observed_limits_and_stops_even_with_cp_left() {
    use Handling::*;
    for (truck, initial, expected, final_aboard) in [
        (Light, inventory(250, 10), Some(Load(30)), 40),
        (Medium, inventory(250, 10), Some(Load(65)), 75),
        (Medium, inventory(25, 10), Some(Load(25)), 35),
        (Medium, inventory(0, 10), None, 10),
        (Medium, inventory(250, 75), None, 75),
        (Heavy, inventory(250, 120), Some(Unload(45)), 75),
        (Heavy, inventory(990, 120), Some(Unload(10)), 110),
        (Heavy, inventory(1000, 120), None, 120),
        (
            Medium,
            Balances {
                cp_spent: 29,
                ..inventory(250, 10)
            },
            None,
            10,
        ),
        (
            Medium,
            Balances {
                cp_spent: 28,
                ..inventory(250, 10)
            },
            Some(Load(65)),
            75,
        ),
    ] {
        let mut convoy = Convoy::new(truck, initial);
        let mut seat = convoy.seat(Axis).unwrap();
        let trace = provision(&mut seat, 75);
        let mut restored = Convoy::new(truck, initial);
        assert_eq!(replay_provision(&mut restored, &trace), Ok(seat.view()));
        assert_eq!(restored.seat(Axis).unwrap().view(), seat.view());
        assert!(restored.seat(Commonwealth).is_none());
        assert_eq!(trace[0].1, expected);
        assert_eq!(trace.len(), 1 + usize::from(expected.is_some()));
        let &(end, stop) = trace.last().unwrap();
        assert_eq!(stop, None);
        assert_eq!(end.aboard, final_aboard);
        assert_eq!(end.stock + end.aboard, initial.stock + initial.aboard);
        assert_eq!(
            end.unloaded_this_stage,
            initial.aboard.saturating_sub(final_aboard)
        );
        assert_eq!(
            end.remaining_cp,
            truck.convoy_cpa() - initial.cp_spent - 2 * u32::from(expected.is_some())
        );
    }
}

#[test]
fn changed_goal_can_pick_up_only_untouched_stock() {
    let mut convoy = Convoy::new(Heavy, inventory(50, 200));
    let mut restored = convoy.clone();
    let mut seat = convoy.seat(Axis).unwrap();
    let reduce = provision(&mut seat, 30);
    let replenish = provision(&mut seat, 200);
    assert_eq!(reduce[0].1, Some(Handling::Unload(170)));
    assert_eq!(reduce[1], (replenish[0].0, None));
    assert_eq!(replenish[0].1, Some(Handling::Load(50)));
    let (end, stop) = replenish[1];
    assert_eq!(
        (
            end.stock,
            end.aboard,
            end.unloaded_this_stage,
            end.remaining_cp
        ),
        (170, 80, 170, 26)
    );
    assert_eq!(stop, None);
    assert_eq!(replay_provision(&mut restored, &reduce), Ok(replenish[0].0));
    assert_eq!(replay_provision(&mut restored, &replenish), Ok(end));
    assert_eq!(restored.seat(Axis).unwrap().view(), seat.view());
}

#[test]
fn full_loads_and_returns_conserve_stock_and_retain_stage_history() {
    for (truck, capacity, cp) in [(Light, 40, 40), (Medium, 100, 30), (Heavy, 200, 30)] {
        // Direct fixture check, independent of the bot's inventory objective.
        let mut convoy = Convoy::new(truck, inventory(250, 0));
        let mut seat = convoy.seat(Axis).unwrap();
        let start = seat.view();
        seat.submit(Handling::Load(capacity)).unwrap();
        let loaded = seat.view();
        seat.submit(Handling::Unload(capacity)).unwrap();
        let trip = [start, loaded, seat.view()];
        assert_eq!(
            trip.map(|v| (v.stock, v.aboard, v.remaining_cp, v.unloaded_this_stage)),
            [
                (250, 0, cp, 0),
                (250 - capacity, capacity, cp - 2, 0),
                (250, 0, cp - 4, capacity),
            ]
        );
        for view in trip {
            assert_eq!(view.stock + view.aboard, 250);
        }
    }
}

#[test]
fn only_owner_can_act_and_one_point_excess_spends_nothing() {
    let mut convoy = Convoy::new(Light, inventory(250, 0));
    assert!(convoy.seat(Commonwealth).is_none());
    let mut seat = convoy.seat(Axis).unwrap();
    let before = seat.view();
    assert_eq!(seat.submit(Handling::Load(41)), Err(Error::TruckCapacity));
    assert_eq!(seat.view(), before);
    seat.submit(handle(before, 40).unwrap()).unwrap();
    let loaded = seat.view();
    let mut short = loaded;
    short.remaining_cp = 1;
    assert_eq!(handle(short, 0), None);
    assert_eq!(
        seat.submit(Handling::Unload(41)),
        Err(Error::InsufficientCargo)
    );
    assert_eq!(seat.view(), loaded);
    assert!(convoy.seat(Commonwealth).is_none());
}

#[test]
fn bir_requires_exact_private_draws_orders_and_results() {
    use ReplayError::*;
    let tape = visits(2);
    assert_eq!(replay_visits(2, &tape[..2]), Err(OrderCount));
    let mut extra = tape.to_vec();
    extra.push(tape[2].clone());
    assert_eq!(replay_visits(2, &extra), Err(OrderCount));
    // A different valid face leaves all balances and knowledge identical.
    assert_eq!(replay_visits(3, &tape), Err(WrongDraw));
    for (draws, error) in [
        (vec![4], Water(WaterError::MissingDie)),
        (vec![4, 0], Water(WaterError::InvalidDie)),
        (vec![4, 2, 6], Water(WaterError::ExtraDice)),
        (vec![4, 3], WrongDraw),
    ] {
        let mut bad = tape.clone();
        bad[0].draws = draws;
        assert_eq!(replay_visits(2, &bad), Err(error));
    }
    for index in [1, 2] {
        let mut bad = visits(1);
        bad[index].draws.push(2);
        assert_eq!(replay_visits(1, &bad), Err(Water(WaterError::ExtraDice)));
    }
    let mut bad = visits(1);
    bad[2].attempted = true;
    assert_eq!(
        replay_visits(1, &bad),
        Err(Water(WaterError::KnownUnavailable))
    );
    let mut bad = tape.clone();
    bad[1].side = Axis;
    assert_eq!(replay_visits(2, &bad), Err(Mismatch));
    let mut bad = tape.clone();
    bad[1].water_after += 1;
    assert_eq!(replay_visits(2, &bad), Err(Mismatch));
    let mut bad = tape;
    bad[1].before.known_unavailable = true;
    assert_eq!(replay_visits(2, &bad), Err(Mismatch));
}

#[test]
fn replay_honors_recorded_abstentions_even_when_current_policies_would_act() {
    let mut tape = visits(1);
    // An earlier policy declined the first Commonwealth opportunity. The
    // secret stays private until the next arrival pays to discover it.
    tape[2] = tape[1].clone();
    let skipped = &mut tape[1];
    skipped.attempted = false;
    skipped.cp_after = 1;
    skipped.knowledge_after = Unconfirmed;
    assert!(try_draw(skipped.before));
    assert_eq!(replay_visits(1, &tape).unwrap(), tape);

    let mut convoy = Convoy::new(Medium, inventory(250, 10));
    let start = convoy.seat(Axis).unwrap().view();
    assert_eq!(handle(start, 75), Some(Handling::Load(65)));
    assert_eq!(replay_provision(&mut convoy, &[(start, None)]), Ok(start));
    assert_eq!(convoy.seat(Axis).unwrap().view(), start);

    // A previous policy split the same pickup, paying for two actions.
    let partial = cna_bots::supply::ConvoyView {
        stock: 225,
        dump_room: 775,
        aboard: 35,
        remaining_cp: 28,
        ..start
    };
    let end = cna_bots::supply::ConvoyView {
        stock: 185,
        dump_room: 815,
        aboard: 75,
        remaining_cp: 26,
        ..start
    };
    let split = [
        (start, Some(Handling::Load(25))),
        (partial, Some(Handling::Load(40))),
        (end, None),
    ];
    assert_eq!(replay_provision(&mut convoy, &split), Ok(end));
    assert_eq!(convoy.seat(Axis).unwrap().view(), end);
}

#[test]
fn convoy_rejects_broken_tapes_without_committing_a_prefix() {
    use ReplayError::*;
    let mut host = Convoy::new(Medium, inventory(250, 10));
    let mut restored = host.clone();
    let tape = provision(&mut host.seat(Axis).unwrap(), 75);
    let [first, last] = tape[..] else { panic!() };
    let mut wrong = last;
    wrong.0.unloaded_this_stage += 1;
    for (bad, error) in [
        (vec![], OrderCount),
        (vec![first], OrderCount),
        (vec![last], Mismatch),
        (vec![first, last, last], OrderCount),
        (vec![first, last, first], OrderCount),
        (vec![first, wrong], Mismatch),
        (vec![(first.0, Some(Handling::Load(64))), last], Mismatch),
        (
            vec![(first.0, Some(Handling::Load(91))), last],
            Transfer(Error::TruckCapacity),
        ),
    ] {
        assert_eq!(replay_provision(&mut restored, &bad), Err(error));
        assert_eq!(restored.seat(Axis).unwrap().view(), first.0);
    }
    let mut different = Convoy::new(Heavy, inventory(250, 10));
    assert_eq!(replay_provision(&mut different, &tape), Err(Mismatch));
    assert_eq!(replay_provision(&mut restored, &tape), Ok(last.0));
}
