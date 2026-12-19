//! Synthetic battalions, engine/fixtures/close-assault.md, rows 1, 3 and 4.
#[path = "../examples/foot_assault.rs"]
mod demo;

use cna_engine::{
    allowance::Allowance,
    assault_chart::{Edition, Loss},
    clock::{Required, Work},
    foot_assault::{Assault, Order, Prior, Stop},
    retreat::Marker,
    Side::{Axis, Commonwealth},
};
use demo::{assault_clock, policy::Plan::*, row_four, row_one, Fixture};

#[test]
fn same_loss_budget_reacts_to_base_and_minimum_and_replays_the_recorded_order() {
    // §§15.82–83. At +3 the two refused hexes cost 2 raw, one
    // refused costs 1 raw. Both consume one whole TOE of defense 3.
    for (budget, steps, hex, toe, cp, raw) in [
        (20, 0, "B1222", 3, 3, 2),
        (10, 1, "B1223", 3, 5, 1),
        (0, 2, "B1224", 4, 7, 0),
    ] {
        let fixture = row_four();
        let record = fixture.play(budget);
        let (view, order) = record.decision.as_ref().unwrap();
        assert_eq!((view.base_percent, view.minimum), (0, 2));
        assert_eq!(view.corridor, ["B1223", "B1224"]);
        assert_eq!(order.steps, steps);
        let result = record.result.as_ref().unwrap();
        let owner = result.settled_view(Commonwealth);
        assert_eq!((owner.own.hex.as_str(), owner.own.toe), (hex, toe));
        assert_eq!(owner.own.ledger.spent_half_cp(), 2 * cp);
        assert_eq!(result.losses[1].raw, raw);
        assert_eq!(result.losses[1].percent, 10 * (2 - steps));
        assert_eq!(
            record.clock.required(),
            Required::Host(Work::ReserveRelease)
        );
        assert_ne!(
            record.decision,
            fixture.play(if steps == 0 { 0 } else { 20 }).decision
        );
        assert!(record.replay_matches());

        let mut altered = record.clone();
        altered.decision.as_mut().unwrap().1.steps = (steps + 1) % 3;
        assert!(!altered.replay_matches());
        altered.decision.as_mut().unwrap().1.revision -= 1;
        assert!(!altered.replay_matches());
        altered.decision = None;
        assert!(!altered.replay_matches());
    }
    let mut battle = row_one();
    assert_eq!(battle.play(10).decision.unwrap().1.steps, 1);
    battle.rolls[1].assault = [4, 2]; // Same minimum, 5% base.
    assert_eq!(battle.play(15).decision.unwrap().1.steps, 0);
    assert_eq!(row_one().play(15).decision.unwrap().1.steps, 1);
    let mut battle = row_four();
    battle.rolls[1].assault = [6, 1]; // Same zero base, one hex instead of two.
    assert_eq!(battle.play(10).decision.unwrap().1.steps, 0);
    assert_eq!(row_four().play(10).decision.unwrap().1.steps, 1);
}

#[test]
fn public_vacancy_and_private_casualties_change_future_intents_without_advancing() {
    for (budget, plans, toe, marker, cohesion) in [
        (10, [Advance, Rally], 7, Marker::None, 3),
        (20, [Hold, SeekReplacements], 6, Marker::Contact, 0),
    ] {
        let record = row_one().play(budget);
        assert_eq!(record.plans(), Some(plans));
        let result = record.result.as_ref().unwrap();
        let a = result.settled_view(Axis);
        let d = result.settled_view(Commonwealth);
        assert_eq!(a.own.hex, "B1221");
        assert_eq!((a.own.toe, a.cohesion()), (7, cohesion));
        assert_eq!((d.own.toe, d.own.marker), (toe, marker));
        assert_eq!(a.own.supply.unwrap().ammo, 6);
        assert_eq!(d.own.supply.unwrap().ammo, 7);
        assert!(record.replay_matches());
    }

    // §15.87. 25% of 12 raw costs two of six TOE, enough for 3 DP.
    let mut battle = row_one();
    battle.forces[1].toe = 6;
    battle.forces[1].defense = 2;
    battle.rolls[1].assault = [2, 5];
    let record = battle.play(25);
    let d = record.result.as_ref().unwrap().settled_view(Commonwealth);
    assert_eq!((d.own.toe, d.cohesion()), (4, -3));
    assert_eq!(record.plans(), Some([Hold, Recover]));
    assert!(record.replay_matches());
}

#[test]
fn automatic_engagement_changes_the_rally_budget_without_a_defender_order() {
    for (roll, marker, plan) in [
        ([5, 4], Marker::Engaged, Hold),
        ([6, 5], Marker::Contact, Rally),
    ] {
        let mut battle = row_one();
        battle.rolls[0].assault = roll;
        battle.rolls[1].assault = [6, 6];
        let record = battle.play(0);
        assert_eq!(record.decision, None);
        let d = record.result.as_ref().unwrap().settled_view(Commonwealth);
        assert_eq!((d.own.marker, d.own.toe), (marker, 8));
        assert_eq!(record.plans(), Some([Hold, plan]));
        assert!(record.replay_matches());
    }
}

#[test]
fn retained_barrage_cost_changes_the_defenders_plan_at_minus_four() {
    // 12 vs 32 -> 1−3, then two shifts left. p.96 §6.3 star.
    // CPA 8, Contact plus two Clear entries costs 6, leaving no room
    // for the same plan when the earlier 3 CP charge stays on the books.
    for (prior, spent, plan) in [(Prior::None, 2, Rally), (Prior::BothFired, 6, Hold)] {
        let mut battle = row_one();
        battle.prior = prior;
        battle.forces[0].toe = 4;
        battle.forces[1].defense = 4;
        battle.rolls[0].assault = [5, 3];
        battle.rolls[1].assault = [6, 6];
        for (i, force) in battle.forces.iter_mut().enumerate() {
            let cp = Allowance::new(1, 8, 0).unwrap();
            force.ledger = if prior == Prior::BothFired {
                cp.spend_barrage(i == 0).unwrap()
            } else {
                cp
            }
            .into();
        }
        let record = battle.play(0);
        assert_eq!(record.decision, None);
        let result = record.result.as_ref().unwrap();
        assert_eq!(result.column.chart_column(), 5);
        let d = result.settled_view(Commonwealth);
        assert_eq!(d.own.ledger.spent_half_cp(), spent);
        assert_eq!(result.settled_view(Axis).own.ledger.spent_half_cp(), 10);
        assert_eq!(record.plans(), Some([Hold, plan]));
        assert!(record.replay_matches());
    }
}

#[test]
fn no_attacker_seat_and_bad_orders_do_not_consume_the_choice() {
    let battle = row_four();
    let mut live = battle.forces.clone();
    let mut clock = assault_clock();
    let mut window = Assault::open(&mut clock, &mut live, battle.input()).unwrap();
    assert!(window.seat(Axis).is_none());
    let mut seat = window.seat(Commonwealth).unwrap();
    let before = seat.view().clone();
    let good = demo::policy::defend(&before, 10);
    assert!(!seat.submit(Order {
        revision: good.revision - 1,
        ..good
    }));
    assert!(!seat.submit(Order { steps: 3, ..good }));
    assert_eq!(seat.view(), &before);
    assert!(seat.submit(good));
    assert!(!seat.submit(Order { steps: 0, ..good }));
    assert!(window.seat(Commonwealth).is_none());
    let expected = battle.play(10);
    assert_eq!(window.settle(), expected.result);
    assert_eq!((clock, live), (expected.clock, expected.live));
}

#[test]
fn private_enemy_changes_are_absent_from_the_other_seats_views_and_choices() {
    let first = row_one().play(10);
    let mut hidden = row_one();
    hidden.forces[0].id = "private".into();
    hidden.forces[0].supply.as_mut().unwrap().ammo = 2;
    hidden.rolls[0].assault = [6, 5];
    let other = hidden.play(10);
    assert_eq!(first.decision, other.decision);
    assert_eq!(first.plans(), other.plans());
    let a = first.result.as_ref().unwrap();
    let b = other.result.as_ref().unwrap();
    assert_ne!(a.losses[0], b.losses[0]);
    assert_eq!(a.settled_view(Commonwealth), b.settled_view(Commonwealth));
    assert_ne!(a.settled_view(Axis), b.settled_view(Axis));

    let mut hidden = row_one();
    hidden.forces[1].ledger = Allowance::new(1, 10, -1).unwrap().into();
    hidden.forces[1].supply.as_mut().unwrap().ammo = 1;
    let other = hidden.play(10);
    assert_eq!(other.plans(), Some([Advance, Recover]));
    let b = other.result.unwrap();
    assert_ne!(a.settled_view(Commonwealth), b.settled_view(Commonwealth));
    assert_eq!(a.settled_view(Axis), b.settled_view(Axis));
}

fn stopped(battle: Fixture, stop: Stop, ordered: bool) {
    let record = battle.play(20);
    assert_eq!(record.result, Err(stop));
    assert_eq!(record.decision.is_some(), ordered);
    assert_eq!(record.plans(), None);
    assert_eq!(record.live, battle.forces);
    assert_eq!(record.clock, assault_clock());
    assert!(record.replay_matches());
}

#[test]
fn stops_replay_original_dice_and_any_choice_without_spending_or_planning() {
    let mut battle = row_one();
    battle.rolls[0].assault = [5, 4];
    stopped(battle, Stop::EngagementConflict, true);

    let mut battle = row_one();
    battle.forces[0].basic_morale = 2;
    battle.rolls[1].assault = [3, 4];
    stopped(battle, Stop::DefenderLoss(Loss::Missing), false);

    let mut battle = row_four();
    battle.edition = Edition::Printed;
    battle.forces[0].basic_morale = 1;
    battle.rolls[1].assault = [2, 6];
    stopped(battle, Stop::DefenderLoss(Loss::Overlap(15, 10)), false);

    let mut battle = row_one();
    battle.rolls[1].assault = [1, 1];
    stopped(battle, Stop::Capture, false);

    let mut battle = row_one();
    for side in 0..2 {
        battle.forces[side].ledger = Allowance::new(1, 10, -7).unwrap().into();
        battle.rolls[side].morale = [6, 4];
        stopped(
            battle.clone(),
            if side == 0 {
                Stop::Surrender
            } else {
                Stop::BothEngagedWithoutAssault
            },
            false,
        );
    }
}
