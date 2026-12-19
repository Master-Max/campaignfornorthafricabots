//! Host-side comparisons for engine/fixtures/armor.md, §§14.26, 14.41–46,
//! p.98 §14.6 and p.108 §50.2. All seat decisions use the example policies.
#[path = "../examples/armor.rs"]
mod demo;

use cna_engine::{
    armor::{Allocation, Error, Exchange, Order, StrengthDisclosure, View},
    Side::{Axis, Commonwealth},
};
use demo::{
    play,
    policy::{Bot, Priority::*},
    start, ACTORS, ROLLS,
};

const AX: Bot = Bot {
    owner: Axis,
    priority: KeepAssault,
};
const CW: Bot = Bot {
    owner: Commonwealth,
    priority: KeepFire,
};

fn views(host: &mut Exchange) -> [View; 2] {
    ACTORS.map(|actor| host.seat(actor).unwrap().view())
}

fn loss(fire: u8, assault: u8) -> Allocation {
    Allocation {
        serial: 7,
        fire,
        assault,
    }
}

#[test]
fn frozen_fire_allows_all_three_owner_splits_and_replay_ignores_new_preferences() {
    let mut records = vec![];
    for (priorities, losses, raw) in [
        ([KeepAssault, KeepFire], [loss(2, 0), loss(0, 2)], [8, 0]),
        ([Split, Split], [loss(1, 1); 2], [4, 3]),
        ([KeepFire, KeepAssault], [loss(0, 2), loss(2, 0)], [0, 6]),
    ] {
        let mut host = start([10; 2]);
        let record = play(&mut host, priorities, ROLLS).unwrap();
        assert_eq!(
            record.orders,
            [Order {
                serial: 7,
                fire: 2,
                assault: 2
            }; 2]
        );
        // Raw 8 and 6 both use column 1. Phasing 63 shifts to 61,62.
        // Four damage destroys two TOE at either protection 2 or 3.
        assert_eq!(
            record.outcome.shots.map(|s| {
                let shot = s.unwrap();
                (shot.raw, shot.column, shot.row, shot.damage)
            }),
            [(8, 1, 16, 4), (6, 1, 16, 4)]
        );
        assert_eq!(record.allocations, losses.map(Some));
        let [ax, cw] = views(&mut host);
        assert_eq!([AX.assault_raw(&ax), CW.assault_raw(&cw)], raw.map(Some));
        for view in [&ax, &cw] {
            let (report, announcement) = view.result.as_ref().unwrap();
            assert_eq!(
                (report.surviving, report.destroyed, report.dump_remaining),
                (2, 2, 4)
            );
            assert_eq!(announcement.strength, StrengthDisclosure::Disputed);
        }
        records.push((record, [ax, cw]));
    }
    // All three runs are complete. Reapply the original decisions, with
    // no policy argument, even after a different legal split was exercised.
    for (record, expected) in records {
        let mut restored = start([10; 2]).replay(&record).unwrap();
        assert_eq!(views(&mut restored), expected);
        assert_eq!(restored.audit(), Some(record));
    }
}

#[test]
fn local_ammo_changes_commitments_and_caps_the_preferred_split() {
    for (dumps, fire, losses) in [
        ([7, 10], [1, 2], [loss(1, 1), loss(1, 0)]),
        ([10, 7], [2, 1], [loss(1, 0), loss(1, 1)]),
    ] {
        let mut host = start(dumps);
        let record = play(&mut host, [KeepAssault; 2], ROLLS).unwrap();
        assert_eq!(
            record.orders.map(|o| (o.fire, o.assault)),
            fire.map(|f| (f, 2))
        );
        assert_eq!(record.allocations, losses.map(Some));
        assert_eq!(record.outcome.reports.map(|r| r.dump_remaining), [4; 2]);
        assert_eq!(start(dumps).replay(&record).unwrap().audit(), Some(record));
    }

    // Only the two assault TOE are funded. One side fires, its victim has
    // no allocation choice. Withheld TOE survive without joining assault.
    let mut host = start([4, 10]);
    let record = play(&mut host, [Split; 2], [None, ROLLS[1]]).unwrap();
    assert_eq!(record.orders[0].fire, 0);
    assert_eq!(record.allocations, [None; 2]);
    assert_eq!(record.outcome.reports[0].surviving, 2);
    assert_eq!(AX.assault_raw(&views(&mut host)[0]), Some(0));
}

#[test]
fn hidden_order_draws_and_opponents_pending_decision_do_not_reach_axis() {
    let mut histories = vec![];
    for (stock, dice) in [
        (10, [Some([6, 3]), Some([5, 1])]),
        (7, [Some([1, 1]), Some([6, 5])]),
    ] {
        let mut host = start([10, stock]);
        let mut history = vec![views(&mut host)[0].clone()];
        for (actor, bot) in [(ACTORS[1], CW), (ACTORS[0], AX)] {
            let mut seat = host.seat(actor).unwrap();
            let order = bot.commit(&seat.view()).unwrap();
            seat.submit(order).unwrap();
            history.push(views(&mut host)[0].clone());
        }
        host.resolve(dice).unwrap();
        let [ax, cw] = views(&mut host);
        // Incoming 3 or 2 both cost one Pz. Only the first A10 owner owes a split.
        assert_eq!(ax.allocate, Some(1));
        assert_eq!(cw.allocate.is_some(), stock == 10);
        history.push(ax.clone());
        let choice = AX.allocate(&ax).unwrap();
        assert_eq!(choice, loss(1, 0));
        host.seat(ACTORS[0]).unwrap().allocate(choice).unwrap();
        assert_eq!(host.settlement().is_none(), stock == 10);
        history.push(views(&mut host)[0].clone());
        if let Some(reply) = CW.allocate(&cw) {
            host.seat(ACTORS[1]).unwrap().allocate(reply).unwrap();
        }
        assert!(host.audit().is_some());
        history.push(views(&mut host)[0].clone());
        histories.push(history);
    }
    assert_eq!(histories[0], histories[1]);
}

#[test]
fn reject_wrong_owner_early_stale_and_impossible_decisions_without_consuming_a_choice() {
    let mut host = start([7, 10]);
    assert!(matches!(host.seat("outsider"), Err(Error::WrongSeat)));
    let initial = views(&mut host);
    assert_eq!(AX.commit(&initial[1]), None);
    let order = AX.commit(&initial[0]).unwrap();
    let mut seat = host.seat(ACTORS[0]).unwrap();
    assert_eq!(
        seat.submit(Order { fire: 3, ..order }),
        Err(Error::InvalidAssignment)
    );
    assert_eq!(views(&mut host), initial);
    host.seat(ACTORS[0]).unwrap().submit(order).unwrap();
    let mut other = host.seat(ACTORS[1]).unwrap();
    other.submit(CW.commit(&other.view()).unwrap()).unwrap();
    let mut seat = host.seat(ACTORS[0]).unwrap();
    assert_eq!(AX.commit(&seat.view()), None);
    assert_eq!(AX.allocate(&seat.view()), None);
    assert_eq!(seat.allocate(loss(1, 1)), Err(Error::Closed));
    host.resolve(ROLLS).unwrap();
    let pending = views(&mut host);
    assert_eq!(CW.allocate(&pending[0]), None);
    assert_eq!(AX.assault_raw(&pending[0]), None);
    for (bad, err) in [
        (
            Allocation {
                serial: 6,
                ..loss(1, 1)
            },
            Error::Stale,
        ),
        (loss(1, 0), Error::InvalidAllocation),
        (loss(2, 0), Error::InvalidAllocation),
    ] {
        assert_eq!(host.seat(ACTORS[0]).unwrap().allocate(bad), Err(err));
        assert_eq!(views(&mut host), pending);
        assert!(host.audit().is_none());
    }
    assert_eq!(host.resolve(ROLLS), Err(Error::Closed));
    for (i, bot) in [AX, CW].into_iter().enumerate() {
        let choice = bot.allocate(&pending[i]).unwrap();
        let mut seat = host.seat(ACTORS[i]).unwrap();
        seat.allocate(choice).unwrap();
        assert_eq!(seat.allocate(choice), Err(Error::Closed));
    }
    let mut record = host.audit().unwrap();
    assert_eq!(record.allocations[0], Some(loss(1, 1)));
    record.allocations[0] = Some(loss(0, 2)); // legal alternative, inconsistent receipt
    assert!(matches!(
        start([7, 10]).replay(&record),
        Err(Error::InvalidReplay)
    ));
    record.allocations[0] = None;
    assert!(matches!(
        start([7, 10]).replay(&record),
        Err(Error::InvalidReplay)
    ));
}
