//! §5.2 III.G.3, §12.6 p.97 Infantry column 5–6, §§13.1–28.
#[path = "../examples/retreat.rs"]
mod demo;

use cna_engine::{
    clock::{Required, Stage, Work},
    retreat::{Choice, Combat, Decision, Marker, Proposal, Reject},
    Side::{self, Axis, Commonwealth},
};
use demo::{
    play,
    policy::{Goal::*, Order::*},
    replay, Setup,
};

fn contact(phasing: Side) -> Setup {
    Setup {
        phasing,
        engaged: false,
        dice: [4, 1],
    }
}

#[test]
fn both_portions_charge_break_off_and_apply_combat_limits_only_at_destination() {
    for phasing in [Axis, Commonwealth] {
        let setup = contact(phasing);
        let host = setup.open().unwrap();
        assert_eq!(host.clock.first(), Some(Axis));
        assert_eq!(host.clock.stage(), Some(Stage::First));
        assert_eq!(
            host.clock.required(),
            Required::Host(Work::RetreatBeforeAssault)
        );
        assert_eq!(host.clock.phasing(), Some(phasing));
        assert!(host.game.view(&host.clock, phasing).is_none());
        assert_eq!(host.game.combat_at("B1221"), None);

        let moved = play(setup, Reach("B1224")).unwrap();
        assert_eq!(
            moved.before,
            host.game.view(&host.clock, phasing.other()).unwrap()
        );
        assert_eq!(moved.orders, [Withdraw(vec!["B1222", "B1223", "B1224"])]);
        assert_eq!(moved.after.decision, Some(Decision::Retreated));
        assert_eq!(moved.after.hex, "B1224");
        assert_eq!(moved.after.marker, Marker::None);
        assert_eq!(moved.after.allowance.spent_half_cp(), 16);
        assert_eq!((moved.after.onboard, moved.after.mobile), (None, None));
        assert_eq!(
            moved.assignment.required(),
            Required::Host(Work::ForceAssignment)
        );
        assert_eq!(moved.assignment.revision(), host.clock.revision() + 1);
        assert_eq!(
            moved.combat,
            Some(Combat {
                may_fire_anti_armor: false,
                may_withhold_from_anti_armor_effects: false,
                offensive_rating: 0,
                defensive_rating: 0,
                include_in_loss_base: true,
            })
        );
        assert_eq!(replay(&moved).as_ref(), Some(&moved));
    }
}

#[test]
fn engagement_changes_affordability_and_the_public_stagger_matters() {
    let setup = Setup {
        engaged: true,
        ..contact(Axis)
    };
    let far = play(setup, Reach("B1224")).unwrap();
    assert_eq!(far.orders, [Stay]);
    assert_eq!(far.after.marker, Marker::Engaged);
    assert_eq!(far.after.allowance.spent_half_cp(), 0);
    assert_eq!(far.combat, None);

    let near = play(setup, Reach("B1123")).unwrap();
    assert_eq!(near.before, far.before);
    assert_eq!(near.orders, [Withdraw(vec!["B1222", "B1123"])]);
    assert_eq!(near.after.hex, "B1123");
    assert_eq!(near.after.allowance.spent_half_cp(), 16);
    assert_eq!(near.after.marker, Marker::None);
    assert_eq!(replay(&near), Some(near));
}

#[test]
fn prior_barrage_uses_ordered_dice_and_only_the_pin_reaches_the_retreat_policy() {
    let trial = |dice| {
        play(
            Setup {
                dice,
                ..contact(Commonwealth)
            },
            Reach("B1222"),
        )
        .unwrap()
    };
    let miss = trial([2, 4]);
    let pin = trial([4, 2]);
    let loss = trial([6, 6]);
    assert_eq!(miss.orders, [Withdraw(vec!["B1222"])]);
    assert_eq!(miss.after.allowance.spent_half_cp(), 8);
    assert_eq!(pin.survivors, 8);
    assert_eq!(loss.survivors, 7);
    assert_eq!(pin.before, loss.before);
    for record in [pin, loss] {
        assert!(record.before.pinned && record.after.pinned);
        assert_eq!(record.orders, [Stay]);
        assert_eq!(record.after.hex, "B1221");
        assert_eq!(record.after.decision, Some(Decision::Stayed));
        assert_eq!(record.combat, None);
        assert_eq!(replay(&record), Some(record));
    }
    assert!(play(
        Setup {
            dice: [0, 2],
            ..contact(Axis)
        },
        Hold
    )
    .is_none());
}

#[test]
fn rejection_is_opaque_atomic_and_never_orders_a_forced_retreat() {
    let setup = contact(Axis);
    let mut host = setup.open().unwrap();
    let clock = host.clock;
    let view = host.game.view(&clock, Commonwealth).unwrap();
    let order = Proposal {
        serial: view.serial,
        unit: &view.unit,
        choice: Choice::Move(&["B1222"]),
    };
    let original = host.game.clone();
    for (actor, attempt) in [
        (Axis, order),
        (
            Commonwealth,
            Proposal {
                serial: view.serial - 1,
                ..order
            },
        ),
        // B1121 and the origin are both controlled by B1220 (§13.26).
        (
            Commonwealth,
            Proposal {
                choice: Choice::Move(&["B1121"]),
                ..order
            },
        ),
    ] {
        assert_eq!(host.game.submit(&clock, actor, attempt, None), Err(Reject));
        assert_eq!(host.game, original);
    }
    host.game.submit(&clock, Commonwealth, order, None).unwrap();
    let committed = host.game.clone();
    assert_eq!(host.game.combat_at("B1221"), None);
    assert!(host.game.combat_at("B1222").is_some());
    assert_eq!(
        host.game.submit(&clock, Commonwealth, order, None),
        Err(Reject)
    );
    assert_eq!(host.game, committed);

    let record = play(setup, Reach("B1121")).unwrap();
    assert_eq!(record.orders, [Withdraw(vec!["B1121"]), Stay]);
    assert_eq!(record.after.decision, Some(Decision::Stayed));
    assert_eq!(record.after.hex, view.hex);
    assert_eq!(record.after.allowance, view.allowance);
    assert_eq!(record.after.marker, view.marker);
    assert_eq!(record.combat, None);
    assert!(host.game.view(&record.assignment, Commonwealth).is_none());
    assert_eq!(replay(&record), Some(record));
}

#[test]
fn replay_consumes_exact_orders_even_after_switching_to_hold() {
    let setup = contact(Axis);
    let mut record = play(setup, Reach("B1224")).unwrap();
    let changed = play(setup, Hold).unwrap();
    assert_eq!(changed.before, record.before);
    assert_eq!(changed.orders, [Stay]);
    assert_ne!(changed.after, record.after);
    assert_eq!(replay(&record).as_ref(), Some(&record));
    record.orders.push(Stay);
    assert!(replay(&record).is_none());
    record.orders.pop();
    record.setup.dice = [4, 2];
    assert!(replay(&record).is_none());
    record.setup = setup;
    record.orders.clear();
    assert!(replay(&record).is_none());
}
