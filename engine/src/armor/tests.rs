use super::*;

const ACTORS: [&str; 2] = ["x", "y"];
const HIGH: Option<[u8; 2]> = Some([6, 6]);

fn groups() -> [Tanks; 2] {
    // §4.49 September 018 supersedes the displaced printed p.173 row.
    // §4.47 p.138 A10 Cruiser. Synthetic TOE and dedicated dumps.
    [
        Tanks {
            unit: "01".into(),
            equipment: "Pz III E".into(),
            hex: "B1219".into(),
            anti_armor: 4,
            protection: 3,
            toe: 2,
            status: Status::Ready,
            dump: 6,
        },
        Tanks {
            unit: "02".into(),
            equipment: "A10 Cruiser".into(),
            hex: "B1220".into(),
            anti_armor: 3,
            protection: 2,
            toe: 2,
            status: Status::Ready,
            dump: 6,
        },
    ]
}

fn game(tanks: [Tanks; 2]) -> Exchange {
    Exchange::new(7, Side::Axis, ACTORS, tanks).unwrap()
}

fn order(fire: u8, assault: u8) -> Order {
    Order {
        serial: 7,
        fire,
        assault,
        first_loss: FirstLoss::AntiArmor,
    }
}

fn submit(h: &mut Exchange, i: usize, o: Order) {
    h.seat(ACTORS[i]).unwrap().submit(o).unwrap();
}

#[test]
fn chart_example_paired_rows_phasing_floor_rounding_and_cap() {
    let shot = |raw, phase, dice| shoot(raw, phase, Some(dice)).unwrap().unwrap();
    // §14.43's 35 gives seven both before and after the Phasing modifier.
    assert_eq!(shot(50, false, [3, 5]).damage, 7);
    assert_eq!(shot(50, true, [3, 5]).damage, 7);
    assert_eq!(shot(50, false, [5, 3]).damage, 9);
    assert_eq!(shot(50, true, [1, 2]).row, 1);
    assert_eq!(shot(50, true, [1, 3]).damage, 3);
    assert_eq!(shot(50, false, [1, 3]).damage, 4);
    assert_eq!(shot(4, false, [5, 1]).damage, 1);
    assert_eq!(shot(4, true, [5, 1]).damage, 0);
    assert_eq!(shot(5, false, [5, 2]).damage, 3);
    assert_eq!(shot(14, false, [6, 6]).column, 1);
    assert_eq!(shot(15, false, [6, 6]).column, 2);
    assert_eq!(shot(155, false, [6, 6]).column, 16);
    let max = shot(255 * 255, false, [6, 6]);
    assert_eq!((max.actual, max.column, max.damage), (6503, 16, 32));
    for large in 1..=6 {
        for small in [1, 3, 5] {
            let a = shot(80, false, [large, small]);
            let b = shot(80, false, [large, small + 1]);
            assert_eq!((a.row, a.damage), (b.row, b.damage));
            assert_eq!(shot(80, true, a.dice).row, (a.row - 1).max(1));
        }
    }
}

#[test]
fn simultaneous_mutual_destruction_replays_in_either_commit_order() {
    let run = |first: usize| {
        let mut h = game(groups());
        submit(&mut h, first, order(2, 0));
        submit(&mut h, 1 - first, order(2, 0));
        assert_eq!(h.rolls_required(), Ok([true, true]));
        let result = h.resolve([HIGH, HIGH]).unwrap().clone();
        assert_eq!(result.combat_hex, "B1220");
        assert_eq!(result.shots.map(|s| s.unwrap().raw), [8, 6]);
        assert_eq!(result.shots.map(|s| s.unwrap().damage), [4, 4]);
        assert_eq!(
            result.reports,
            [Report {
                exposed: 2,
                destroyed: 2,
                surviving: 0,
                surviving_assault: 0,
                dump_remaining: 0,
            }; 2]
        );
        assert_eq!(h.resolve([HIGH, HIGH]), Err(Error::Closed));
        result
    };
    assert_eq!(run(0), run(1));
}

#[test]
fn no_enemy_order_signal_and_no_private_enemy_loss_signal() {
    let run = |enemy_order: Order| {
        let mut h = game(groups());
        let before = h.seat("x").unwrap().view();
        submit(&mut h, 1, enemy_order);
        assert_eq!(h.seat("x").unwrap().view(), before);
        submit(&mut h, 0, order(2, 0));
        let committed = h.seat("x").unwrap().view();
        assert_eq!(committed.result, None);
        let lost = h.resolve([HIGH, None]).unwrap().reports[1].destroyed;
        (committed, h.seat("x").unwrap().view(), lost)
    };
    let (a, b, lost) = run(order(0, 2));
    let (c, d, other) = run(order(0, 1));
    assert_eq!((lost, other), (2, 1));
    assert_eq!(a, c);
    assert_eq!(b, d);
    assert_eq!(
        b.result.unwrap().1,
        Announcement {
            equipment: Some("A10 Cruiser".into()),
            actual: None
        }
    );
    let (e, f, _) = run(order(0, 0));
    assert_eq!(a, e);
    assert_eq!(f.result.unwrap().1.equipment, None);
}

#[test]
fn pinned_withheld_and_retreated_targets_differ() {
    for (status, exposed) in [
        (Status::Pinned, 0),
        (Status::Ready, 0),
        (Status::Retreated, 2),
    ] {
        let mut tanks = groups();
        tanks[1].status = status;
        let mut h = game(tanks);
        if status != Status::Ready {
            for bad in [order(1, 0), order(0, 1)] {
                assert_eq!(
                    h.seat("y").unwrap().submit(bad),
                    Err(Error::InvalidAssignment)
                );
            }
        }
        submit(&mut h, 1, order(0, 0));
        submit(&mut h, 0, order(2, 0));
        assert_eq!(h.rolls_required(), Ok([true, false]));
        assert_eq!(h.resolve([HIGH, HIGH]), Err(Error::WrongDiceCount));
        let s = h.resolve([HIGH, None]).unwrap();
        assert_eq!(
            (s.reports[1].exposed, s.reports[1].destroyed),
            (exposed, exposed)
        );
        assert_eq!(
            (s.reports[0].dump_remaining, s.reports[1].dump_remaining),
            (0, 6)
        );
    }
}

#[test]
fn valentine_return_fire_and_owner_loss_priority() {
    for (first_loss, remaining) in [(FirstLoss::AntiArmor, 2), (FirstLoss::Assault, 0)] {
        let mut t = groups();
        t[0].toe = 9;
        t[0].dump = 27;
        // §4.47 p.138 Valentine Mk.II
        t[1].equipment = "Valentine Mk.II".into();
        t[1].protection = 5;
        t[1].toe = 7;
        t[1].dump = 15;
        let mut h = Exchange::new(7, Side::Commonwealth, ACTORS, t).unwrap();
        submit(&mut h, 0, order(9, 0));
        submit(
            &mut h,
            1,
            Order {
                first_loss,
                ..order(5, 2)
            },
        );
        let s = h.resolve([HIGH, Some([5, 5])]).unwrap();
        assert_eq!(s.combat_hex, "B1219");
        assert_eq!(s.shots.map(|s| s.unwrap().damage), [9, 4]);
        assert_eq!(s.reports.map(|r| r.destroyed), [2, 2]);
        assert_eq!(s.reports[1].surviving_assault, remaining);
        assert_eq!(
            h.seat("x").unwrap().view().result.unwrap().1.actual,
            Some(2)
        );
    }
}

#[test]
fn invalid_setup_and_private_orders_fail_atomically() {
    let mut t = groups();
    t[0].hex = "B1222".into();
    assert!(matches!(
        Exchange::new(7, Side::Axis, ACTORS, t),
        Err(Error::UnsupportedEdge)
    ));
    for invalid in [
        Tanks {
            protection: 0,
            ..groups()[0].clone()
        },
        Tanks {
            status: Status::Retreated,
            ..groups()[0].clone()
        },
    ] {
        assert!(matches!(
            Exchange::new(7, Side::Axis, ACTORS, [invalid, groups()[1].clone()]),
            Err(Error::InvalidSetup)
        ));
    }
    let mut t = groups();
    t[0].dump = 5;
    let mut h = game(t);
    assert!(matches!(h.seat("unknown"), Err(Error::WrongSeat)));
    let mut seat = h.seat("x").unwrap();
    let before = seat.view();
    assert_eq!(
        seat.submit(Order {
            serial: 6,
            ..order(1, 0)
        }),
        Err(Error::Stale)
    );
    assert_eq!(seat.submit(order(255, 255)), Err(Error::InvalidAssignment));
    assert_eq!(seat.submit(order(1, 2)), Err(Error::InvalidAssignment));
    assert_eq!(seat.submit(order(2, 0)), Err(Error::InsufficientAmmo));
    assert_eq!(seat.view(), before);
    seat.submit(order(1, 0)).unwrap();
    assert_eq!(seat.submit(order(0, 0)), Err(Error::Closed));
    assert_eq!(h.resolve([HIGH, None]), Err(Error::MissingOrder));
    submit(&mut h, 1, order(1, 0));
    let views = |h: &mut Exchange| ACTORS.map(|a| h.seat(a).unwrap().view());
    let frozen = views(&mut h);
    assert_eq!(h.resolve([HIGH, None]), Err(Error::WrongDiceCount));
    for dice in [[HIGH, Some([1, 7])], [Some([0, 6]), HIGH]] {
        assert_eq!(h.resolve(dice), Err(Error::InvalidDie));
        assert_eq!(views(&mut h), frozen);
    }
    let s = h.resolve([HIGH, HIGH]).unwrap();
    assert_eq!(s.reports.map(|r| r.dump_remaining), [2, 3]);
    assert_eq!(s.reports.map(|r| r.destroyed), [1, 1]);
    assert_eq!(views(&mut h)[0].result.as_ref().unwrap().1.actual, Some(0));
}

#[test]
fn assault_only_preserves_ammunition_and_needs_no_dice() {
    let mut h = game(groups());
    for i in 0..2 {
        submit(&mut h, i, order(0, 2));
    }
    assert_eq!(h.rolls_required(), Ok([false, false]));
    assert_eq!(h.resolve([HIGH, None]), Err(Error::WrongDiceCount));
    let settled = h.resolve([None, None]).unwrap();
    assert_eq!(settled.shots, [None, None]);
    assert_eq!(
        settled.reports,
        [Report {
            exposed: 2,
            destroyed: 0,
            surviving: 2,
            surviving_assault: 2,
            dump_remaining: 6,
        }; 2]
    );
}
