//! engine/fixtures/logistics-costs.md F1–F4, A1/A2/A4. One event per objective.
#[path = "../examples/resupply.rs"]
mod demo;

use cna_engine::{
    ammo::{self, Assault::*, Fire::*, Source},
    fuel::{self, Supply::*},
    Side::{Axis, Commonwealth},
};
use demo::{
    policy::{AmmoGoal::*, AmmoOrder, FuelGoal::*, FuelOrder::*, Use},
    replay, run, Decision, Error, Host,
    Input::{self, *},
    Step,
};

fn checked(host: &Host, inputs: &[Input]) -> Vec<Step> {
    let tape = run(host, inputs).unwrap();
    assert_eq!(
        replay(host, inputs, &tape).unwrap(),
        tape.last().unwrap().after
    );
    tape
}

fn ammunition(payment: Use, ids: &[&str]) -> Decision {
    Decision::Ammo(AmmoOrder {
        payment,
        points: ids.iter().map(|s| s.to_string()).collect(),
    })
}

fn reject(host: &Host, input: Input, order: Decision, expected: Error) {
    let mut copy = host.clone();
    assert_eq!(copy.submit(Axis, input, &order), Err(expected));
    assert_eq!(&copy, host);
}

#[test]
fn f1_whole_segment_and_a1_selected_guns_wait_for_completed_offloads() {
    let bill = Fuel(SegmentBill(16));
    let barrage = Ammo(Barrage, Fire(4));
    let host = Host::new(15, 12).convoy(1, 4, 0);
    reject(
        &host,
        bill,
        Decision::Fuel(External),
        Error::Fuel(fuel::Error::InsufficientFuel),
    );
    reject(
        &host,
        barrage,
        ammunition(Use::Stock, &["gun/01", "gun/02", "gun/03", "gun/04"]),
        Error::Ammo(ammo::Error::Insufficient),
    );
    let tape = checked(
        &host,
        &[
            bill,
            OffloadFuel,
            bill,
            barrage,
            barrage,
            OffloadAmmo,
            barrage,
        ],
    );
    assert_eq!(tape[0].order, None);
    assert_eq!(tape[1].after.balances(), (0, 16, 0, 0, 12, 4));
    assert_eq!(tape[2].order, Some(Decision::Fuel(External)));
    assert_eq!(
        tape[3].order,
        Some(ammunition(Use::Stock, &["gun/01", "gun/02", "gun/03"]))
    );
    assert_eq!(tape[3].after.balances(), (0, 0, 0, 0, 0, 4));
    assert_eq!(tape[4].order, None);
    assert_eq!(tape[5].after.balances(), (0, 0, 0, 0, 4, 0));
    assert_eq!(tape[6].order, Some(ammunition(Use::Stock, &["gun/01"])));
    assert_eq!(tape[6].after.balances(), (0, 0, 0, 0, 0, 0));
}

#[test]
fn refill_conserves_then_spends_exactly_one_bill_without_pooling() {
    for (stock, goal, expected) in [
        (40, 12, 8),
        (40, 50, 28),
        (3, 12, 3),
        (0, 12, 0),
        (40, 4, 0),
    ] {
        let host = Host::new(stock, 0).cargo(Dump, 32, 4);
        let refill = Fuel(RefillTo(goal));
        let tape = checked(
            &host,
            &[refill, refill, Fuel(SegmentBill(0)), Fuel(SegmentBill(8))],
        );
        assert_eq!(
            tape[0].order,
            (expected > 0).then_some(Decision::Fuel(Refill(expected)))
        );
        assert_eq!(
            tape[0].after.balances(),
            (4 + expected, stock - expected, 0, 0, 0, 0)
        );
        assert_eq!(tape[1].order, None);
        assert_eq!(tape[2].after, tape[0].after);
        let (tank, source, ..) = tape[3].after.balances();
        assert_eq!(
            tank + source,
            4 + stock - if tape[3].order.is_some() { 8 } else { 0 }
        );
    }
    let host = Host::new(4, 0).cargo(FirstLineCargo, 32, 4);
    let bill = Fuel(SegmentBill(8));
    assert_eq!(checked(&host, &[bill])[0].order, None);
    for order in [Onboard, External] {
        reject(
            &host,
            bill,
            Decision::Fuel(order),
            Error::Fuel(fuel::Error::InsufficientFuel),
        );
    }
    reject(
        &host,
        Fuel(RefillTo(40)),
        Decision::Fuel(Refill(29)),
        Error::Fuel(fuel::Error::OverCapacity),
    );
}

#[test]
fn f2_cargo_identity_changes_eligibility_and_onboard_takes_precedence() {
    let bill = Fuel(SegmentBill(2));
    for (source, onboard, order, end) in [
        (OwnTruckCargo, 0, Some(External), (0, 1)),
        (FirstLineCargo, 0, Some(External), (0, 1)),
        (SecondOrThirdLineCargo, 0, None, (0, 3)),
        (OwnTruckCargo, 2, Some(Onboard), (0, 3)),
    ] {
        let host = Host::new(3, 0).cargo(source, 8, onboard);
        let tape = checked(&host, &[bill]);
        assert_eq!(tape[0].order, order.map(Decision::Fuel));
        let (tank, cargo, ..) = tape[0].after.balances();
        assert_eq!((tank, cargo), end);
        if order.is_none() {
            reject(
                &host,
                bill,
                Decision::Fuel(External),
                Error::Fuel(fuel::Error::OffloadRequired),
            );
        }
    }
}

#[test]
fn f3_f4_current_levels_reach_the_next_policy_after_each_loss() {
    for (side, month, stock, left) in [
        (Commonwealth, 8, 100, 91),
        (Commonwealth, 9, 100, 94),
        (Axis, 8, 99, 94),
    ] {
        // Six rate-4 points, CPA 20 each, have room for the surviving stock.
        let host = Host::new(stock, 0)
            .owner(side)
            .cargo(Dump, 96, 0)
            .convoy(0, 0, 100);
        let tape = checked(&host, &[Stores { year: 1941, month }, Fuel(RefillTo(96))]);
        assert_eq!(tape[0].after.balances(), (0, left, 0, 100, 0, 0));
        assert_eq!(tape[1].order, Some(Decision::Fuel(Refill(left))));
    }
    let tape = checked(
        &Host::new(1000, 0),
        &[
            Stores {
                year: 1941,
                month: 8,
            },
            HotWeather,
            Fuel(RefillTo(32)),
        ],
    );
    assert_eq!(tape[0].after.balances().1, 940);
    assert_eq!(tape[1].after.balances().1, 893);
    assert_eq!(tape[2].after.balances(), (32, 861, 0, 0, 0, 0));
    let truck = Host::new(40, 0).cargo(OwnTruckCargo, 20, 20);
    let tape = checked(&truck, &[HotWeather, Fuel(SegmentBill(2))]);
    assert_eq!(tape[0].after.balances(), (20, 38, 0, 0, 0, 0));
    assert_eq!(tape[1].order, Some(Decision::Fuel(Onboard)));
    assert_eq!(
        run(&Host::new(19, 0), &[HotWeather]),
        Err(Error::Fuel(fuel::Error::FractionalHotLoss))
    );
}

#[test]
fn a2_rate_and_remaining_ammunition_control_each_event() {
    let defense = CloseAssault(Armor);
    let host = Host::new(0, 2).unit(&["tank"], &[AntiArmor, defense]);
    let tape = checked(&host, &[Ammo(AntiArmor, Fire(1)), Ammo(defense, Fire(1))]);
    assert_eq!(tape[0].order, None);
    assert_eq!(tape[1].order, Some(ammunition(Use::Stock, &["tank"])));
    assert_eq!(tape[1].after.balances().4, 0);
    for (fire, stock, left) in [(CloseAssault(Infantry), 1, 0), (AntiAir, 3, 1)] {
        let host = Host::new(0, stock)
            .unit(&["01"], &[fire])
            .ammo_source(Source::AttachedFirstLine);
        let action = Ammo(fire, Fire(1));
        let tape = checked(&host, &[action, action]);
        assert_eq!(tape[0].order, Some(ammunition(Use::Stock, &["01"])));
        assert_eq!(tape[1].order, None);
        assert_eq!(tape[1].after.balances().4, left);
        reject(
            &tape[0].after,
            action,
            ammunition(Use::Stock, &["01"]),
            Error::Ammo(ammo::Error::Insufficient),
        );
    }
}

#[test]
fn loaded_rounds_follow_ids_and_functions_until_consumed() {
    let host = Host::new(0, 12).unit(&["03", "01", "02"], &[Barrage, AntiArmor]);
    let load = Ammo(Barrage, Load(1));
    let shoot = Ammo(Barrage, Fire(3));
    let tape = checked(
        &host,
        &[load, shoot, Ammo(AntiArmor, Fire(1)), shoot, shoot],
    );
    assert_eq!(tape[0].order, Some(ammunition(Use::Load, &["01"])));
    assert_eq!(tape[0].after.balances().4, 8);
    assert_eq!(tape[1].order, Some(ammunition(Use::Stock, &["02", "03"])));
    assert_eq!(tape[1].after.balances().4, 0);
    assert_eq!(tape[2].order, None);
    assert_eq!(tape[3].order, Some(ammunition(Use::Carried, &["01"])));
    assert_eq!(tape[4].order, None);
    reject(
        &tape[0].after,
        load,
        ammunition(Use::Load, &["01"]),
        Error::Ammo(ammo::Error::AlreadyLoaded),
    );
    reject(
        &tape[0].after,
        shoot,
        ammunition(Use::Carried, &["01", "02"]),
        Error::Ammo(ammo::Error::Insufficient),
    );
    reject(
        &tape[0].after,
        Ammo(AntiArmor, Fire(1)),
        ammunition(Use::Carried, &["01"]),
        Error::Ammo(ammo::Error::DifferentLoad),
    );
    let one = checked(&host, &[load, Ammo(Barrage, Fire(1))]);
    assert_eq!(one[1].order, Some(ammunition(Use::Carried, &["01"])));
    assert_eq!(one[1].after.balances().4, 8);
}

#[test]
fn a4_capture_changes_control_and_reduces_only_the_remaining_lot() {
    let host = Host::new(0, 10).unit(&["tank"], &[CloseAssault(Armor)]);
    let action = Ammo(CloseAssault(Armor), Fire(1));
    let tape = checked(&host, &[CaptureDump, action, CaptureDump, action, action]);
    assert_eq!(tape[0].after.balances().4, 4);
    assert_eq!(tape[1].order, None);
    assert_eq!(tape[2].after.balances().4, 2);
    assert_eq!(tape[3].order, Some(ammunition(Use::Stock, &["tank"])));
    assert_eq!(tape[3].after.balances().4, 0);
    assert_eq!(tape[4].order, None);
}

#[test]
fn hidden_stock_never_changes_a_view_or_authorizes_a_draw() {
    let bill = Fuel(SegmentBill(2));
    let fire = Ammo(Barrage, Fire(1));
    let shot = ammunition(Use::Stock, &["gun/01"]);
    let inputs = [bill, fire];
    let baseline = checked(&Host::new(0, 0), &inputs);
    for hidden in [4, 400] {
        let mut host = Host::new(hidden, hidden)
            .cargo(SecondOrThirdLineCargo, 32, 0)
            .enemy_dump()
            .convoy(hidden, hidden, hidden);
        let tape = checked(&host, &inputs);
        for (a, b) in baseline.iter().zip(&tape) {
            assert_eq!((&a.view, &a.order), (&b.view, &b.order));
        }
        reject(&host, fire, shot.clone(), Error::InvalidOrder);
        let before = host.clone();
        for (input, decision) in [(fire, shot.clone()), (bill, Decision::Fuel(External))] {
            assert_eq!(host.view(Commonwealth, input), Err(Error::Unauthorized));
            assert_eq!(
                host.submit(Commonwealth, input, &decision),
                Err(Error::Unauthorized)
            );
            assert_eq!(host, before);
        }
        let convoy = Host::new(0, hidden).ammo_source(Source::ThirdLineConvoy);
        assert_eq!(checked(&convoy, &[fire])[0].view, baseline[1].view);
        reject(
            &convoy,
            fire,
            shot.clone(),
            Error::Ammo(ammo::Error::IneligibleSource),
        );
    }
}

#[test]
fn replay_accepts_an_earlier_policy_and_rejects_changed_inputs_views_and_results() {
    let host = Host::new(8, 8).cargo(Dump, 32, 8);
    let inputs = [Fuel(SegmentBill(8)), Ammo(Barrage, Fire(2))];
    let mut tape = checked(&host, &inputs);
    assert_eq!(tape[0].order, Some(Decision::Fuel(Onboard)));
    assert!(tape[1].order.is_some());
    // The earlier policy paid externally, then declined a legal shot.
    let mut earlier = host.clone();
    let external = Decision::Fuel(External);
    earlier.submit(Axis, inputs[0], &external).unwrap();
    tape[0].order = Some(external);
    tape[0].after = earlier.clone();
    tape[1].order = None;
    tape[1].after = earlier.clone();
    assert_eq!(replay(&host, &inputs, &tape), Ok(earlier));
    assert_eq!(replay(&host, &inputs, &tape[..1]), Err(Error::Mismatch));
    assert_eq!(
        replay(&host, &inputs, &[tape.clone(), tape.clone()].concat()),
        Err(Error::Mismatch)
    );
    // A different authorized choice of TOE and batch size must also replay.
    let mut single = tape.clone();
    let other = ammunition(Use::Stock, &["gun/04"]);
    single[1].after.submit(Axis, inputs[1], &other).unwrap();
    single[1].order = Some(other);
    assert_eq!(replay(&host, &inputs, &single).unwrap().balances().4, 4);
    let mut bad = tape.clone();
    bad[1].input = Ammo(Barrage, Fire(1));
    assert_eq!(replay(&host, &inputs, &bad), Err(Error::Mismatch));
    bad = tape.clone();
    bad[1].view = None;
    assert_eq!(replay(&host, &inputs, &bad), Err(Error::Mismatch));
    bad = tape.clone();
    bad[1].order = Some(ammunition(Use::Stock, &["gun/01", "gun/01"]));
    assert_eq!(
        replay(&host, &inputs, &bad),
        Err(Error::Ammo(ammo::Error::Duplicate))
    );
    tape[1].after = host.clone();
    assert_eq!(replay(&host, &inputs, &tape), Err(Error::Mismatch));
}
