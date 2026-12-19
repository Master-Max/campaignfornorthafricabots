//! §§52.13–16, 53.22–24 and engine/fixtures/stacking-supply.md.
//! A successful explicit load is charged separately in this exercise.
#[path = "../examples/water_convoy.rs"]
mod example;

use cna_engine::{
    trucks::{Balances, Error as TruckError},
    water::{Condition::*, Error as WaterError, Knowledge::*, Request::*, Trouble::*},
    Side::{Axis, Commonwealth},
};
use example::{practice, replay, Arrival, Error, Host, Site::*};

fn bir() -> Arrival {
    Arrival {
        site: Bir(Usable),
        medium_points: 5,
        initial: Balances {
            aboard: 25,
            stock: 150,
            unloaded_this_stage: 10,
            cp_spent: 2,
        },
    }
}

#[test]
fn every_bir_yield_enters_the_convoy_before_any_surplus_moves() {
    let arrival = bir();
    for (face, points) in [(1, 50), (2, 100), (3, 150), (4, 200), (5, 300), (6, 400)] {
        let rolls = [face, 1];
        let dice = &rolls[..if face >= 4 { 2 } else { 1 }];
        let tape = practice(arrival, 125, dice).unwrap();
        assert_eq!(tape.draw, Some(Table));
        assert_eq!(tape.opposing_knowledge, Unconfirmed);
        assert_eq!(
            tape.loaded.well,
            if face >= 4 {
                Known(Depleted)
            } else {
                Unconfirmed
            }
        );
        let b = tape.loaded.convoy;
        assert_eq!(
            (b.aboard, b.stock, b.unloaded_this_stage),
            (25 + points, 150, 10)
        );
        assert_eq!(b.remaining_cp, 25);
        let surplus = points.saturating_sub(100);
        assert_eq!(tape.unload, (surplus > 0).then_some(surplus));
        let end = tape.after.convoy;
        assert_eq!(end.aboard, (25 + points).min(125));
        assert_eq!(end.stock, 150 + surplus);
        assert_eq!(end.unloaded_this_stage, 10 + surplus);
        assert_eq!(end.remaining_cp, if surplus > 0 { 23 } else { 25 });
        assert_eq!(end.aboard + end.stock, 175 + points);
        assert_eq!(replay(arrival, dice, &tape), Ok(tape));
    }
}

#[test]
fn same_goal_adapts_to_owned_stock_room_and_time() {
    let mut city = Arrival {
        site: City,
        medium_points: 1,
        ..bir()
    };
    for (aboard, draw) in [(0, Some(Points(75))), (30, Some(Points(45))), (75, None)] {
        city.initial.aboard = aboard;
        let tape = practice(city, 75, &[]).unwrap();
        assert_eq!(tape.draw, draw);
        assert_eq!(tape.after.convoy.aboard, 75);
        assert_eq!(tape.after.convoy.stock, 150);
        assert_eq!(replay(city, &[], &tape), Ok(tape));
    }
    city.initial.cp_spent = 27;
    let full = practice(city, 200, &[]).unwrap();
    assert_eq!(full.draw, Some(Points(25)));
    assert_eq!(full.after.convoy.remaining_cp, 0);
    assert_eq!(full.after.convoy.aboard, 100);
    let mut arrival = bir();
    arrival.initial.stock = 990;
    let limited = practice(arrival, 125, &[4, 2]).unwrap();
    assert_eq!(limited.unload, Some(10));
    assert_eq!(
        (limited.after.convoy.stock, limited.after.convoy.aboard),
        (1000, 215)
    );
    arrival.initial.cp_spent = 26;
    let short = practice(arrival, 125, &[4, 2]).unwrap();
    assert_eq!(short.unload, None);
    assert_eq!(
        (short.after.convoy.remaining_cp, short.after.convoy.aboard),
        (1, 225)
    );
}

#[test]
fn hidden_failure_costs_one_cp_and_cannot_create_or_disclose_cargo() {
    let available = practice(bir(), 125, &[2]).unwrap();
    for trouble in [Depleted, Poisoned] {
        let arrival = Arrival {
            site: Bir(Secret(Commonwealth, trouble)),
            ..bir()
        };
        let tape = practice(arrival, 125, &[]).unwrap();
        assert_eq!(available.before, tape.before);
        assert_eq!(available.draw, tape.draw);
        assert_eq!(tape.unload, None);
        assert_eq!(tape.after.well, Known(trouble));
        assert_eq!(
            tape.after.convoy,
            cna_bots::supply::ConvoyView {
                remaining_cp: 27,
                ..tape.before.convoy
            }
        );
        assert_eq!(replay(arrival, &[], &tape), Ok(tape));
        let known = Arrival {
            site: Bir(Revealed(trouble)),
            ..arrival
        };
        let skip = practice(known, 125, &[]).unwrap();
        assert_eq!(skip.draw, None);
        assert_eq!(skip.before, skip.after);
    }
}

#[test]
fn no_probe_with_insufficient_room_or_cp_even_if_the_roll_would_fit() {
    for condition in [Usable, Secret(Commonwealth, Depleted)] {
        let mut arrival = Arrival {
            site: Bir(condition),
            medium_points: 1,
            ..bir()
        };
        arrival.initial.aboard = 0;
        let tape = practice(arrival, 100, &[]).unwrap();
        assert_eq!(tape.draw, None);
        assert_eq!(tape.before, tape.after);
        let mut host = Host::new(arrival).unwrap();
        assert_eq!(
            host.draw_load(Axis, Table, &[2]),
            Err(Error::Draw(WaterError::UnsupportedOverflowDisposition))
        );
        assert_eq!(host.view(Axis), Some(tape.before));
        arrival.medium_points = 4;
        for spent in [28, 29, 30] {
            arrival.initial.cp_spent = spent;
            let mut host = Host::new(arrival).unwrap();
            let before = host.view(Axis);
            assert_eq!(practice(arrival, 100, &[]).unwrap().draw, None);
            assert_eq!(
                host.draw_load(Axis, Table, &[]),
                Err(Error::Truck(TruckError::ExceedsCpa))
            );
            assert_eq!(host.view(Axis), before);
        }
    }
}

#[test]
fn owner_only_and_single_use_even_across_bad_dice_and_retry() {
    let mut host = Host::new(bir()).unwrap();
    let before = host.view(Axis);
    assert_eq!(host.view(Commonwealth), None);
    assert_eq!(
        host.draw_load(Commonwealth, Table, &[2]),
        Err(Error::Draw(WaterError::WrongSide))
    );
    assert_eq!(
        host.draw_load(Axis, Table, &[4]),
        Err(Error::Draw(WaterError::MissingDie))
    );
    assert_eq!(host.view(Axis), before);
    host.draw_load(Axis, Table, &[2]).unwrap();
    let loaded = host.view(Axis);
    assert_eq!(
        host.draw_load(Axis, Table, &[2]),
        Err(Error::Draw(WaterError::UnsupportedRepeat))
    );
    assert_eq!(host.view(Axis), loaded);
    assert_eq!(host.view(Commonwealth), None);
}

#[test]
fn recorded_orders_and_private_dice_reconstruct_each_transition() {
    let dice = &[4, 2];
    let tape = practice(bir(), 125, dice).unwrap();
    assert_eq!(replay(bir(), &[4, 3], &tape), Err(Error::ReplayMismatch));
    let mut edit = tape.clone();
    edit.loaded.convoy.stock += 1;
    assert_eq!(replay(bir(), dice, &edit), Err(Error::ReplayMismatch));
    edit = tape.clone();
    edit.unload = Some(99);
    assert_eq!(replay(bir(), dice, &edit), Err(Error::ReplayMismatch));
    edit = tape.clone();
    edit.opposing_knowledge = Known(Depleted);
    assert_eq!(replay(bir(), dice, &edit), Err(Error::ReplayMismatch));
    // A legal order can differ from the current policy. Replay the recorded
    // decision to retain the whole yield, without using the original goal.
    edit = tape.clone();
    edit.unload = None;
    edit.after = edit.loaded;
    assert_eq!(replay(bir(), dice, &edit), Ok(edit));
}
