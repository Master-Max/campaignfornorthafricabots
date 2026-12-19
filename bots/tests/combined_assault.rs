//! Host checks against engine/fixtures/combined-assault.md, §§14.26,
//! 14.41–46, 15.79, 11.21–27 and detailed §50.2 with September 101.
#[path = "../examples/combined_assault.rs"]
mod demo;

use cna_engine::{
    armor::{Allocation, Error, Order},
    assault::{Stop, View},
    assault_chart::{Error as ChartError, Loss},
    Side::{Axis, Commonwealth},
};
use demo::{
    policy::{plan, Plan, Priority::*},
    Host,
};

#[test]
fn all_nine_owner_splits_carry_paid_fire_and_only_surviving_assault_tanks() {
    let choices = [(KeepAssault, 2), (Split, 1), (KeepFire, 0)];
    for (axis, a) in choices {
        for (cw, d) in choices {
            let record = Host::new([18; 2], [3, 4]).play([axis, cw], [0; 2]).unwrap();
            assert!(record.replay_matches());
            let audit = record.audit().unwrap();
            let fire = &audit.armor;
            assert_eq!(fire.serial, 7);
            assert_eq!(
                fire.orders,
                [Order {
                    serial: 7,
                    fire: 2,
                    assault: 2
                }; 2]
            );
            assert_eq!(fire.dice, [Some([6, 3]), Some([6, 1])]);
            assert_eq!(fire.outcome.combat_hex, "B1220");
            for (i, n) in [a, d].into_iter().enumerate() {
                let shot = fire.outcome.shots[i].unwrap();
                assert_eq!(
                    (shot.raw, shot.actual, shot.row, shot.damage),
                    ([8, 6][i], 1, 16, 4)
                );
                assert_eq!(
                    fire.allocations[i],
                    Some(Allocation {
                        serial: 7,
                        fire: n,
                        assault: 2 - n
                    })
                );
                let r = fire.outcome.reports[i];
                assert_eq!(
                    (r.exposed, r.destroyed, r.surviving, r.dump_remaining),
                    (4, 2, 2, 12)
                );
                let c = audit.contributions[i];
                assert_eq!(
                    (c.assault_tanks, c.firing_survivors, c.withheld),
                    (n, 2 - n, 0)
                );
                assert_eq!(c.raw, 24 + [4, 3][i] * u32::from(n));
                assert_eq!(c.assault_ammo, 8 + 2 * u32::from(n));
                assert_eq!(c.dump_remaining, 12 - c.assault_ammo);
                for cp in [c.infantry_cp, c.tank_cp] {
                    assert_eq!(cp.spent_half_cp(), [10, 6][i]);
                }
            }
            let actual = [a, d].map(|n| if n == 0 { 2 } else { 3 });
            assert_eq!(audit.actual, actual);
            let column = match (a, d) {
                (0, 1 | 2) => 8,
                (1 | 2, 0) => 10,
                _ => 9,
            };
            assert_eq!(audit.column.chart_column(), column);
            assert_eq!(audit.attack.loss_percent, if column == 10 { 5 } else { 10 });
            assert_eq!(audit.defense.loss, Loss::Percent(0));
            assert!(!audit.attack.engaged_if_no_retreat);
            assert_eq!(audit.defense.minimum_retreat, None);
        }
    }
}

#[test]
fn reserving_ammo_changes_assignment_without_borrowing_the_infantry_budget() {
    let play = |reserve| {
        Host::new([18, 32], [3, 4])
            .play([Split; 2], [reserve, 0])
            .unwrap()
    };
    let full = play(0);
    let limited = play(3);
    let a = full.audit().unwrap();
    let b = limited.audit().unwrap();
    assert_eq!(a.setup, b.setup);
    assert_eq!(a.armor.orders[0].fire, 2);
    assert_eq!(
        b.armor.orders[0],
        Order {
            serial: 7,
            fire: 1,
            assault: 2
        }
    );
    assert_eq!(a.armor.orders[1], b.armor.orders[1]);
    assert_eq!(b.armor.outcome.reports.map(|r| r.dump_remaining), [15, 26]);
    assert_eq!(
        b.contributions
            .map(|c| (c.withheld, c.assault_ammo, c.dump_remaining)),
        [(1, 10, 5), (0, 12, 14)]
    );
    assert!(limited.replay_matches());
    assert_eq!(full.verify(b), Err(Stop::InvalidReplay));

    let quiet = play(u32::MAX);
    let q = quiet.audit().unwrap();
    assert_eq!(q.armor.dice, [None, Some([6, 1])]);
    assert_eq!(q.armor.allocations, [None; 2]);
    assert_eq!(q.contributions[0].dump_remaining, 10);
    assert!(quiet.replay_matches());
    assert!(matches!(
        Host::new([7, 18], [3, 4]).play([Split; 2], [0; 2]),
        Err(Stop::InsufficientAmmo)
    ));
}

#[test]
fn authenticated_projections_hide_enemy_stock_choices_and_host_only_engagement() {
    let run = |dump, priority, pair| {
        Host::new([18, dump], pair)
            .play([KeepAssault, priority], [0; 2])
            .unwrap()
    };
    let base = run(18, KeepAssault, [3, 4]);
    let changed = run(32, Split, [3, 4]);
    let axis = base.receipt("axis").unwrap();
    let cw = base.receipt("commonwealth").unwrap();
    assert_eq!(base.receipt("observer"), None);
    assert_eq!((axis.side, cw.side), (Axis, Commonwealth));
    assert_eq!(changed.receipt("axis"), Some(axis));
    assert_eq!(plan(&axis), Plan::ReviewLoss);
    assert_eq!(plan(&cw), Plan::RequestAmmo);
    assert_eq!(plan(&changed.receipt("commonwealth").unwrap()), Plan::Hold);
    let View {
        serial,
        side,
        own,
        loss,
        minimum_retreat,
    } = cw;
    assert_eq!(
        (serial, side, own.raw, loss, minimum_retreat),
        (7, Commonwealth, 30, Loss::Percent(0), None)
    );

    let engaging = run(18, KeepAssault, [4, 5]);
    let contact = Host::new([18; 2], [4, 5])
        .play([KeepFire, KeepAssault], [0; 2])
        .unwrap();
    assert_eq!(
        engaging.receipt("commonwealth"),
        contact.receipt("commonwealth")
    );
    assert!(engaging.audit().unwrap().attack.engaged_if_no_retreat);
    assert!(!contact.audit().unwrap().attack.engaged_if_no_retreat);
    assert!(engaging.replay_matches() && contact.replay_matches());
}

#[test]
fn replay_binds_original_choices_setup_and_even_equivalent_rolls() {
    let original = Host::new([18; 2], [3, 4])
        .play([KeepAssault; 2], [0; 2])
        .unwrap();
    let changed = Host::new([18; 2], [3, 4]).play([Split; 2], [0; 2]).unwrap();
    let audit = original.audit().unwrap();
    let other = changed.audit().unwrap();
    assert_eq!(audit.armor.orders, other.armor.orders);
    assert_ne!(audit.armor.allocations, other.armor.allocations);
    assert_eq!(original.verify(other), Err(Stop::InvalidReplay));
    assert_eq!(original.verify(audit).as_ref(), Ok(audit));

    for i in 0..3 {
        let mut forged = audit.clone();
        match i {
            0 => {
                forged.armor.dice[0] = Some([6, 4]);
                forged.armor.outcome.shots[0].as_mut().unwrap().dice = [6, 4];
            }
            1 => forged.rolls[0].morale = [3, 2],
            _ => forged.rolls[0].assault = [3, 5],
        }
        assert_eq!(audit.setup.replay(&forged).as_ref(), Ok(&forged));
        assert_eq!(original.verify(&forged), Err(Stop::InvalidReplay));
    }

    let mut stale = audit.clone();
    stale.setup.serial = 8;
    stale.armor.serial = 8;
    for order in &mut stale.armor.orders {
        order.serial = 8;
    }
    for loss in stale.armor.allocations.iter_mut().flatten() {
        loss.serial = 8;
    }
    assert!(stale.setup.replay(&stale).is_ok());
    assert_eq!(original.verify(&stale), Err(Stop::InvalidReplay));

    // Even a self-consistent alternate support package cannot replace the
    // frozen one after damage. Only the unit ID changes here.
    let mut forged = audit.clone();
    forged.setup.support[0].infantry_id = "other".into();
    assert!(forged.setup.replay(&forged).is_ok());
    assert_eq!(original.verify(&forged), Err(Stop::InvalidReplay));
    assert!(original.replay_matches());
}

#[test]
fn pending_and_rejected_choices_never_produce_a_partial_handoff() {
    let record = Host::new([18; 2], [3, 4]).play([Split; 2], [0; 2]).unwrap();
    let audit = record.audit().unwrap();
    let mut exchange = audit.setup.exchange().unwrap();
    for (actor, order) in audit.setup.actors.iter().zip(audit.armor.orders) {
        exchange.seat(actor).unwrap().submit(order).unwrap();
    }
    exchange.resolve(audit.armor.dice).unwrap();
    exchange
        .seat("axis")
        .unwrap()
        .allocate(audit.armor.allocations[0].unwrap())
        .unwrap();
    let before = exchange.seat("commonwealth").unwrap().view();
    let choice = audit.armor.allocations[1].unwrap();
    for (bad, error) in [
        (
            Allocation {
                serial: 8,
                ..choice
            },
            Error::Stale,
        ),
        (Allocation { fire: 2, ..choice }, Error::InvalidAllocation),
    ] {
        let mut seat = exchange.seat("commonwealth").unwrap();
        assert_eq!(seat.allocate(bad), Err(error));
        assert_eq!(seat.view(), before);
        assert!(exchange.audit().is_none());
    }
    assert_eq!(
        audit.setup.resolve(exchange, audit.rolls),
        Err(Stop::Pending)
    );
}

#[test]
fn stopped_chart_preserves_dice_and_replays_without_a_receipt() {
    let record = Host::new([18; 2], [0, 4]).play([Split; 2], [0; 2]).unwrap();
    assert_eq!(record.audit(), Err(Stop::Chart(ChartError::InvalidDie)));
    assert_eq!(record.receipt("axis"), None);
    assert_eq!(record.receipt("commonwealth"), None);
    assert!(record.replay_matches());
}
