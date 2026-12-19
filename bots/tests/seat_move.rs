//! Extracted §9.4 (data/chart-readings/p097/a.json) and §9.28 give the
//! counter classes. See engine/fixtures/stacking-supply.md for the Clear cap
//! and engine/fixtures/movement-stop.md for stop, rejection and replay cases.
//! The A10-specific fuel and BAR come from engine/fixtures/commonwealth-tanks.md.
#[path = "../examples/seat_move.rs"]
mod demo;

use cna_bots::Intent;
use cna_engine::{
    orders::OrderError,
    protocol::{Reject, RepairEntry},
    stacking::Unit::{BattalionShell, BattleGroupShell, BrigadeShell, Division},
};
use demo::{Host, OWNER};

const GOAL: &str = "B1324";

fn one_goal(
    friends: &[cna_engine::stacking::Unit],
    half_cp: u32,
    fuel: u32,
    dice: [u8; 2],
) -> Host {
    Host::new("B1119", &[(GOAL, friends)], half_cp, fuel, dice)
}

#[test]
fn clear_six_stops_but_seven_cannot_be_submitted_even_with_a_previously_valid_order() {
    // Full division 5 + moving battalion 1. A battalion shell adds zero.
    let mut at_limit = one_goal(
        &[Division, BattalionShell { assigned: false }],
        30,
        6,
        [4, 5],
    );
    let order = at_limit.plan(OWNER, &[GOAL]).unwrap();
    assert!(matches!(&order, Intent::Move { path, .. }
        if path.len() == 7 && path.first() == Some(&"B1119") && path.last() == Some(&GOAL)));
    assert!(at_limit.submit(OWNER, "001", &order).unwrap().is_some());

    // A brigade or battle-group shell adds one in either case.
    for extra in [BrigadeShell, BattleGroupShell] {
        let mut over = one_goal(&[Division, extra], 30, 6, [4, 5]);
        let before = over.observe(OWNER).unwrap();
        let abstain = over.plan(OWNER, &[GOAL]).unwrap();
        assert_eq!(abstain, Intent::Abstain);
        assert_eq!(over.submit(OWNER, "001", &abstain), Ok(None));
        assert_eq!(
            over.submit(OWNER, "001", &order),
            Err(OrderError::Rejected(Reject::InvalidPath))
        );
        assert_eq!(over.counts(), (0, 0));
        assert_eq!(over.observe(OWNER).unwrap(), before);
    }
}

#[test]
fn no_partial_route_and_no_client_shortcut_around_budgets_or_edges() {
    let mut funded = one_goal(&[Division], 30, 6, [5, 4]);
    let full = funded.plan(OWNER, &[GOAL]).unwrap();
    for (cp, fuel, why) in [
        (23, 6, Reject::OverBudget),
        (30, 5, Reject::InsufficientFuel),
    ] {
        let mut short = one_goal(&[Division], cp, fuel, [5, 4]);
        let before = short.observe(OWNER).unwrap();
        assert_eq!(short.plan(OWNER, &[GOAL]), Ok(Intent::Abstain));
        assert_eq!(
            short.submit(OWNER, "001", &full),
            Err(OrderError::Rejected(why))
        );
        assert_eq!(short.counts(), (0, 0));
        assert_eq!(short.observe(OWNER).unwrap(), before);
    }
    for (path, why) in [
        (vec!["B1119", "B1120"], Reject::InvalidPath),
        (
            vec!["B1119", "B1123", "B1121", "B1122", "B1123", "B1223", GOAL],
            Reject::UnsupportedEdge,
        ),
    ] {
        let forged = Intent::Move {
            expected_revision: 0,
            path,
        };
        assert_eq!(
            funded.submit(OWNER, "001", &forged),
            Err(OrderError::Rejected(why))
        );
        assert_eq!(funded.counts(), (0, 0));
    }
    assert!(funded.submit(OWNER, "001", &full).unwrap().is_some());
}

#[test]
fn one_commit_and_draw_across_retry_and_recovery_with_private_repair_facts() {
    for (dice, broken) in [([5, 4], true), ([4, 5], false)] {
        let mut host = one_goal(&[Division], 30, 6, dice);
        let order = host.plan(OWNER, &[GOAL]).unwrap();
        let initial = host.observe(OWNER).unwrap();
        assert_eq!(initial.1, None);
        // Changing only the hidden roll cannot change the chosen route.
        let mut other_roll = one_goal(&[Division], 30, 6, [1, 1]);
        assert_eq!(other_roll.plan(OWNER, &[GOAL]).unwrap(), order);
        assert_eq!(host.plan("other", &[GOAL]), Err(Reject::WrongSeat));
        assert_eq!(host.observe("other"), Err(Reject::WrongSeat));
        assert_eq!(
            host.submit("other", "001", &order),
            Err(OrderError::Rejected(Reject::WrongSeat))
        );
        assert_eq!(host.counts(), (0, 0));
        let receipt = host.submit(OWNER, "001", &order).unwrap().unwrap();
        assert_eq!(receipt.movement.spent_half_cp, 24);
        assert_eq!(receipt.movement.spent_fuel, 6);
        assert_eq!(receipt.movement.after.onboard_fuel, 0);
        assert_eq!(receipt.movement.after.revision, 1);
        assert_eq!(receipt.tank.cumulative_half_bp, 48);
        let after = host.observe(OWNER).unwrap();
        assert_eq!(after.0.hex, GOAL);
        assert_eq!(after.0.mobile, u32::from(!broken));
        assert_eq!(after.0.broken, u32::from(broken));
        assert!(after.0.segment_closed);
        assert_eq!(after.0.remaining_half_cp, 6);
        assert_eq!(after.0.usable_half_cp, if broken { 0 } else { 6 });
        assert_eq!(
            after.1,
            broken.then(|| RepairEntry {
                marker_id: "016".into(),
                location: GOAL.into(),
                vehicle_type: "Tank",
                state: "Broken down",
                broken_toe_points: 1,
            })
        );
        for recover in [false, true] {
            if recover {
                host.recover().unwrap();
            }
            assert_eq!(host.plan(OWNER, &[GOAL]), Ok(Intent::Abstain));
            assert_eq!(host.submit(OWNER, "001", &order), Ok(Some(receipt.clone())));
            assert_eq!(
                host.submit(OWNER, "002", &order),
                Err(OrderError::Rejected(Reject::StaleRevision))
            );
            assert_eq!(host.observe(OWNER).unwrap(), after);
            assert_eq!(host.observe("other"), Err(Reject::WrongSeat));
            assert_eq!(
                host.submit("other", "001", &order),
                Err(OrderError::Rejected(Reject::WrongSeat))
            );
            assert_eq!(host.counts(), (1, 1));
        }
    }
}

#[test]
fn visible_priorities_occupancy_and_balances_change_the_choice() {
    let near = "B1121";
    let other = "B1219";
    let by_priority = [GOAL, near, other];
    let near_first = [near, GOAL, other];
    // The host lists targets in a different order from the policy. All
    // distances and prices are derived from the accepted patch, never inputs.
    for (crowded, cp, fuel, goals, expected, entries) in [
        (false, 30, 6, by_priority, GOAL, 6),
        (false, 30, 6, near_first, near, 2),
        (true, 30, 6, by_priority, near, 2),
        (false, 30, 2, by_priority, near, 2),
        (false, 4, 6, by_priority, other, 1),
    ] {
        let friends: &[_] = if crowded {
            &[Division, BrigadeShell]
        } else {
            &[Division]
        };
        let targets = [(other, &[][..]), (near, &[][..]), (GOAL, friends)];
        let mut host = Host::new("B1119", &targets, cp, fuel, [4, 5]);
        let order = host.plan(OWNER, &goals).unwrap();
        assert_eq!(host.plan(OWNER, &goals).unwrap(), order);
        assert_eq!(host.plan(OWNER, &["unknown", "B1119"]), Ok(Intent::Abstain));
        let receipt = host.submit(OWNER, "003", &order).unwrap().unwrap();
        assert_eq!(receipt.movement.after.hex, expected);
        assert_eq!(receipt.movement.spent_half_cp, 4 * entries);
        assert_eq!(
            receipt.movement.spent_fuel,
            if entries == 6 { 6 } else { 2 }
        );
        let status = host.observe(OWNER).unwrap();
        host.recover().unwrap();
        assert_eq!(host.submit(OWNER, "003", &order), Ok(Some(receipt)));
        assert_eq!(host.observe(OWNER).unwrap(), status);
        assert_eq!(host.counts(), (1, 1));
    }
}

#[test]
fn can_cross_a_full_friendly_hex_without_stopping_there() {
    let targets = [("B1221", &[Division, BrigadeShell][..]), ("B1222", &[][..])];
    let mut host = Host::new("B1220", &targets, 30, 6, [1, 1]);
    let order = host.plan(OWNER, &["B1221", "B1222"]).unwrap();
    let Intent::Move { path, .. } = &order else {
        panic!("expected the second choice")
    };
    assert_eq!(path, &["B1220", "B1221", "B1222"]);
    assert_eq!(
        host.submit(OWNER, "004", &order)
            .unwrap()
            .unwrap()
            .movement
            .spent_half_cp,
        8
    );
}

#[test]
fn competing_preferences_cannot_reuse_the_committed_request_id() {
    let targets = [("B1222", &[][..]), ("B1219", &[][..])];
    let mut host = Host::new("B1220", &targets, 30, 6, [6, 3]);
    let first = host.plan(OWNER, &["B1222", "B1219"]).unwrap();
    let second = host.plan(OWNER, &["B1219", "B1222"]).unwrap();
    assert_ne!(first, second);
    host.submit(OWNER, "005", &first).unwrap().unwrap();
    host.recover().unwrap();
    assert_eq!(
        host.submit(OWNER, "005", &second),
        Err(OrderError::RequestIdConflict)
    );
    assert_eq!(host.observe(OWNER).unwrap().0.hex, "B1222");
    assert_eq!(host.counts(), (1, 1));
}

#[test]
fn runnable_example() {
    demo::main();
}
