//! §5.2 III.G.3, §12.6 p.97 Infantry column 5–6, §§13.1–28.
#[path = "../examples/retreat.rs"]
mod demo;

use cna_engine::{
    allowance::Allowance,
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
        basic_cp: 8,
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

        let moved = play(setup, Reach("B1222")).unwrap();
        assert_eq!(
            moved.before,
            host.game.view(&host.clock, phasing.other()).unwrap()
        );
        assert_eq!(moved.orders, [Withdraw(vec!["B1222"])]);
        assert_eq!(moved.after.decision, Some(Decision::Retreated));
        assert_eq!(moved.after.hex, "B1222");
        assert_eq!(moved.after.marker, Marker::None);
        // 3 barrage + 2 break-off + 2 Clear entry.
        assert_eq!(moved.before.allowance.spent_half_cp(), 6);
        assert_eq!(moved.after.allowance.spent_half_cp(), 14);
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
fn holding_off_debit_changes_both_former_exact_budget_routes_even_on_41() {
    for phasing in [Axis, Commonwealth] {
        for (engaged, goal, path) in [
            (false, Reach("B1224"), vec!["B1222", "B1223", "B1224"]),
            (true, Reach("B1123"), vec!["B1222", "B1123"]),
        ] {
            let setup = Setup {
                engaged,
                ..contact(phasing)
            };
            let record = play(setup, goal).unwrap();
            assert_eq!(record.shot.dice, [4, 1]);
            assert_eq!((record.shot.lost, record.shot.pinned), (0, false));
            assert_eq!(record.second_shot.announcement.target.number, "2");
            assert_eq!(record.second_shot.announcement.firing_side, phasing);
            assert_eq!(record.second_shot.column, Some(13));
            assert_eq!(record.second_shot.lost, 2);
            assert_eq!(record.before.allowance.remaining_half_cp(), 10);
            assert_eq!(record.after.allowance.spent_half_cp(), 6);
            assert_eq!(record.after.hex, "B1221");
            assert_eq!(
                record.after.marker,
                if engaged {
                    Marker::Engaged
                } else {
                    Marker::Contact
                }
            );
            assert_eq!(record.orders, [Stay]);
            assert_eq!(record.combat, None);
            assert_eq!(replay(&record).as_ref(), Some(&record));

            // Negative control. Resetting the seat's allowance would make
            // the policy choose an eight-CP move. Replay rejects that ledger.
            let mut reset = record.clone();
            reset.before.allowance = Allowance::new(1, 8, 0).unwrap();
            assert_eq!(
                demo::policy::choose(&reset.before, goal, false),
                Withdraw(path)
            );
            assert!(replay(&reset).is_none());
        }
    }
}

#[test]
fn more_basic_cp_allows_an_engaged_escape_with_the_same_charge() {
    for phasing in [Axis, Commonwealth] {
        let setup = Setup {
            engaged: true,
            ..contact(phasing)
        };
        let short = play(setup, Reach("B1222")).unwrap();
        assert_eq!(short.orders, [Stay]);
        let escape = play(
            Setup {
                basic_cp: 10,
                ..setup
            },
            Reach("B1222"),
        )
        .unwrap();
        assert_eq!(escape.orders, [Withdraw(vec!["B1222"])]);
        assert_eq!(escape.after.hex, "B1222");
        assert_eq!(escape.after.marker, Marker::None);
        // 3 barrage + 4 break-off + 2 Clear entry.
        assert_eq!(escape.after.allowance.spent_half_cp(), 18);
        assert_eq!(replay(&escape), Some(escape));
    }
}

#[test]
fn ordered_barrage_dice_change_the_pin_but_hide_losses_from_the_policy() {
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
    assert_eq!(miss.after.allowance.spent_half_cp(), 14);
    assert_eq!(pin.survivors, 8);
    assert_eq!(loss.survivors, 7);
    assert_eq!(pin.before, loss.before);
    for record in [pin, loss] {
        assert!(record.before.pinned && record.after.pinned);
        assert_eq!(record.after.allowance.spent_half_cp(), 6);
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
    let mut record = play(setup, Reach("B1222")).unwrap();
    let changed = play(setup, Hold).unwrap();
    assert_eq!(changed.before, record.before);
    assert_eq!(changed.orders, [Stay]);
    assert_ne!(changed.after, record.after);
    assert_eq!(replay(&record).as_ref(), Some(&record));
    let mut changed_shot = record.clone();
    changed_shot.second_shot.dice = [1, 1];
    assert!(replay(&changed_shot).is_none());
    record.orders.push(Stay);
    assert!(replay(&record).is_none());
    record.orders.pop();
    record.setup.dice = [4, 2];
    assert!(replay(&record).is_none());
    record.setup = setup;
    record.orders.clear();
    assert!(replay(&record).is_none());
}
