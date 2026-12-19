//! §54.2 medium 120 FP / 30 convoy CP, §6.3 handling 2 CP.
//! §4.47 A10, §8.37 clear, §§49.13–16 and ordered §21.38 breakdown.
//! Expected first-stop results from engine/fixtures/commonwealth-tanks.md.
#[path = "../examples/fuel_delivery.rs"]
mod demo;

use cna_bots::Intent;
use cna_engine::{fuel, protocol::Reject, referee::TankProfile, trucks};
use demo::{replay, run, Action::*, Error, Host, Start, OWNER};

const START: Start = Start {
    group: trucks::Group::SecondLine,
    truck_hex: "B1119",
    cargo: 8,
    dump: 1,
    onboard: 1,
    convoy_spent: 28,
    dice: [5, 4],
};

#[test]
fn unload_shortfall_refill_once_then_pay_for_six_entries_and_break_down() {
    let tape = run(START).unwrap();
    assert_eq!(tape.delivery, Unload(4));
    let b = tape.delivered.truck;
    assert_eq!(
        (b.aboard, b.stock, b.unloaded_this_stage, b.cp_spent),
        (4, 5, 4, 30)
    );
    assert_eq!(tape.delivered.onboard, 1);
    assert_eq!(tape.refill, Refill(5));
    let b = tape.filled.truck;
    assert_eq!(
        (b.aboard, b.stock, b.unloaded_this_stage, b.cp_spent),
        (4, 0, 0, 30)
    );
    let f = &tape.finish;
    assert_eq!(tape.filled.onboard, 6);
    assert_eq!(f.before.movement.onboard_fuel, 6);
    assert_eq!(f.before.movement.remaining_half_cp, 30);
    assert_eq!(f.remaining.truck, b);
    assert_eq!(f.remaining.onboard, 0);
    let [record] = f.history.as_slice() else {
        panic!("expected one stop")
    };
    assert_eq!(record.profile, TankProfile::A10Cruiser);
    assert_eq!(record.movement.seat, OWNER);
    assert_eq!(record.movement.receipt.spent_fuel, 6);
    assert_eq!(record.movement.receipt.spent_half_cp, 24);
    assert_eq!(record.movement.receipt.after, f.after.movement);
    assert_eq!(
        (record.draw_count, record.dice, record.raw_percent),
        (1, [5, 4], 25)
    );
    assert_eq!(f.after.tank.cumulative_half_bp, 48);
    assert_eq!((f.after.tank.mobile, f.after.tank.broken), (0, 1));
    assert_eq!(f.after.usable_half_cp(), 0);
    assert_eq!(f.after.movement.remaining_half_cp, 6);
    assert_eq!(record.repair.as_ref().unwrap().location, "B1125");
    replay(START, &tape).unwrap();
}

#[test]
fn varied_finite_stocks_change_affordable_prefix_and_conserve_every_point() {
    for cargo in [0, 1, 2, 3, 4, 5, 6, 120] {
        for dump in [0, 1, 4, 6, 5000] {
            for onboard in 0..=6 {
                for convoy_spent in [28, 29] {
                    let start = Start {
                        cargo,
                        dump,
                        onboard,
                        convoy_spent,
                        ..START
                    };
                    let t = run(start).unwrap();
                    let total = cargo + dump + onboard;
                    let accessible =
                        (dump + onboard + if convoy_spent == 28 { cargo } else { 0 }).min(6);
                    let (hex, spent) = match accessible {
                        0 | 1 => ("B1119", 0),
                        2 | 3 => ("B1121", 2),
                        4 | 5 => ("B1124", 4),
                        _ => ("B1125", 6),
                    };
                    assert_eq!(t.delivered.total(), total);
                    assert_eq!(t.filled.total(), total);
                    assert_eq!(t.filled.onboard, accessible);
                    assert_eq!(
                        t.filled.truck.cp_spent,
                        convoy_spent + if t.delivery == Pass { 0 } else { 2 }
                    );
                    assert_eq!(t.finish.after.movement.hex, hex);
                    assert_eq!(t.finish.remaining.total() + spent, total);
                    assert_eq!(t.finish.remaining.onboard, accessible - spent);
                    assert_eq!(t.finish.history.is_empty(), spent == 0);
                    assert_eq!(t.finish.order == Intent::Abstain, spent == 0);
                    replay(start, &t).unwrap();
                }
            }
        }
    }
}

#[test]
fn rejected_orders_leave_entire_host_and_window_unchanged() {
    let mut host = Host::new(START).unwrap();
    let denied = Error::Move(Reject::WrongSeat);
    assert_eq!(host.view("other"), Err(denied));
    let reject = |host: &mut Host, actor, action, error| {
        let before = host.clone();
        assert_eq!(host.submit(actor, action), Err(error));
        assert_eq!(*host, before);
    };
    reject(&mut host, "other", Unload(4), denied);
    reject(&mut host, OWNER, Refill(1), Error::WrongWindow);
    reject(
        &mut host,
        OWNER,
        Unload(9),
        Error::Truck(trucks::Error::InsufficientCargo),
    );
    host.submit(OWNER, Unload(2)).unwrap();
    reject(&mut host, OWNER, Unload(2), Error::WrongWindow);
    reject(&mut host, "other", Refill(1), denied);
    reject(
        &mut host,
        OWNER,
        DrawConvoy(1),
        Error::Fuel(fuel::Error::OffloadRequired),
    );
    reject(
        &mut host,
        OWNER,
        Refill(4),
        Error::Fuel(fuel::Error::InsufficientFuel),
    );
    reject(
        &mut host,
        OWNER,
        Refill(6),
        Error::Fuel(fuel::Error::OverCapacity),
    );
    host.submit(OWNER, Refill(1)).unwrap();
    reject(&mut host, OWNER, Refill(1), Error::WrongWindow);
    reject(
        &mut host,
        OWNER,
        MixedPayment,
        Error::Fuel(fuel::Error::UnsupportedMixedPayment),
    );
    let (convoy, tank) = host.view(OWNER).unwrap();
    assert_eq!(
        (convoy.stock, convoy.unloaded_this_stage, tank.onboard),
        (2, 2, 2)
    );

    let mut late = Host::new(Start {
        convoy_spent: 29,
        ..START
    })
    .unwrap();
    reject(
        &mut late,
        OWNER,
        Unload(1),
        Error::Truck(trucks::Error::ExceedsCpa),
    );
    let mut full = Host::new(Start {
        dump: 5000,
        ..START
    })
    .unwrap();
    reject(
        &mut full,
        OWNER,
        Unload(1),
        Error::Truck(trucks::Error::StockCapacity),
    );
}

#[test]
fn enforce_input_limits_before_projection() {
    for (input, expected) in [
        (
            Start {
                group: trucks::Group::MixedOrEncumbered,
                ..START
            },
            Error::Truck(trucks::Error::UnsupportedGroup),
        ),
        (
            Start {
                truck_hex: "B1120",
                ..START
            },
            Error::Truck(trucks::Error::DifferentHex),
        ),
        (
            Start {
                cargo: 121,
                ..START
            },
            Error::Truck(trucks::Error::TruckCapacity),
        ),
        (
            Start {
                dump: 5001,
                ..START
            },
            Error::Truck(trucks::Error::StockCapacity),
        ),
        (
            Start {
                convoy_spent: 31,
                ..START
            },
            Error::Truck(trucks::Error::ExceedsCpa),
        ),
        (
            Start {
                onboard: 7,
                ..START
            },
            Error::Fuel(fuel::Error::OverCapacity),
        ),
        (
            Start {
                dice: [0, 6],
                ..START
            },
            Error::InvalidDice,
        ),
    ] {
        assert_eq!(Host::new(input), Err(expected));
    }
}

#[test]
fn private_pair_changes_loss_only_and_replay_resubmits_recorded_decisions() {
    let other = Start {
        dice: [4, 5],
        ..START
    };
    assert_eq!(
        Host::new(START).unwrap().view(OWNER),
        Host::new(other).unwrap().view(OWNER)
    );
    let mut t = run(START).unwrap();
    let mobile = run(other).unwrap();
    assert_eq!(t.delivery, mobile.delivery);
    assert_eq!(t.refill, mobile.refill);
    assert_eq!(t.finish.before, mobile.finish.before);
    assert_eq!(t.finish.order, mobile.finish.order);
    assert_eq!(t.finish.after.movement, mobile.finish.after.movement);
    assert_eq!(mobile.finish.after.tank.mobile, 1);
    assert_eq!(replay(other, &t), Err(Error::Mismatch));
    t.finish.history[0].dice.reverse();
    assert_eq!(replay(START, &t), Err(Error::Mismatch));
    t.finish.history[0].dice.reverse();
    t.finish.order = Intent::Move {
        expected_revision: 1,
        path: vec!["B1119", "B1120"],
    };
    assert_eq!(replay(START, &t), Err(Error::Move(Reject::StaleRevision)));
    t.refill = Refill(6);
    assert_eq!(
        replay(START, &t),
        Err(Error::Fuel(fuel::Error::OverCapacity))
    );
    t.delivery = Unload(9);
    assert_eq!(
        replay(START, &t),
        Err(Error::Truck(trucks::Error::InsufficientCargo))
    );
}

#[test]
fn replay_cannot_borrow_undelivered_cargo_to_extend_a_route() {
    let short = Start {
        convoy_spent: 29,
        ..START
    };
    let mut tape = run(short).unwrap();
    assert_eq!(tape.delivery, Pass);
    assert_eq!(tape.filled.onboard, 2);
    assert_eq!(tape.filled.truck.aboard, 8);
    tape.finish.order = run(START).unwrap().finish.order;
    assert_eq!(
        replay(short, &tape),
        Err(Error::Move(Reject::InsufficientFuel))
    );
}
