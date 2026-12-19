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
        h.resolve([HIGH, HIGH]).unwrap();
        let result = h.settlement().unwrap();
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
        h.resolve([HIGH, None]).unwrap();
        let lost = h.settlement().unwrap().reports[1].destroyed;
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
            strength: StrengthDisclosure::Disputed,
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
        h.resolve([HIGH, None]).unwrap();
        let s = h.settlement().unwrap();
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
fn valentine_return_fire_and_owner_loss_choice() {
    for remaining in 0..=2 {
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
        submit(&mut h, 1, order(5, 2));
        h.resolve([HIGH, Some([5, 5])]).unwrap();
        let mut owner = h.seat("y").unwrap();
        assert_eq!(owner.view().allocate, Some(2));
        owner.allocate(loss(remaining, 2 - remaining)).unwrap();
        let s = h.settlement().unwrap();
        assert_eq!(s.combat_hex, "B1219");
        assert_eq!(s.shots.map(|s| s.unwrap().damage), [9, 4]);
        assert_eq!(s.reports.map(|r| r.destroyed), [2, 2]);
        assert_eq!(s.reports[1].surviving_assault, remaining);
        assert_eq!(s.shots[1].unwrap().actual, 2);
        assert_eq!(
            h.seat("x").unwrap().view().result.unwrap().1.strength,
            StrengthDisclosure::Disputed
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
    h.resolve([HIGH, HIGH]).unwrap();
    let s = h.settlement().unwrap();
    assert_eq!(s.reports.map(|r| r.dump_remaining), [2, 3]);
    assert_eq!(s.reports.map(|r| r.destroyed), [1, 1]);
    assert_eq!(s.shots[1].unwrap().actual, 0);
    assert_eq!(
        views(&mut h)[0].result.as_ref().unwrap().1.strength,
        StrengthDisclosure::Disputed
    );
}

#[test]
fn assault_only_preserves_ammunition_and_needs_no_dice() {
    let mut h = game(groups());
    for i in 0..2 {
        submit(&mut h, i, order(0, 2));
    }
    assert_eq!(h.rolls_required(), Ok([false, false]));
    assert_eq!(h.resolve([HIGH, None]), Err(Error::WrongDiceCount));
    h.resolve([None, None]).unwrap();
    let settled = h.settlement().unwrap();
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

fn loss(fire: u8, assault: u8) -> Allocation {
    Allocation {
        serial: 7,
        fire,
        assault,
    }
}

fn churchill() -> [Tanks; 2] {
    let mut t = groups();
    t[0].toe = 4;
    t[1].equipment = "Churchill II".into();
    t[1].protection = 7;
    t[1].anti_armor = 6;
    t[1].toe = 3;
    t[1].dump = 9;
    t
}

fn incoming_four() -> Exchange {
    let mut h = game(churchill());
    submit(&mut h, 0, order(2, 2));
    submit(&mut h, 1, order(3, 0));
    h.resolve([HIGH, Some([5, 1])]).unwrap();
    h
}

#[test]
fn churchill_51_allows_every_split_after_both_shots_and_never_reveals_it() {
    // Non-phasing 3 × 6 = 18 raw, column 2, 51 → 4 damage.
    // Protection 3 needs two whole TOE. Each owner sees only own losses.
    let mut enemy_view = None;
    for firing_losses in 0..=2 {
        let mut h = incoming_four();
        assert!(h.settlement().is_none());
        assert!(h.audit().is_none());
        let enemy = h.seat("y").unwrap().view();
        assert_eq!(enemy.allocate, None);
        assert_eq!(enemy.result.as_ref().unwrap().0.destroyed, 1);
        assert_eq!(enemy_view.get_or_insert_with(|| enemy.clone()), &enemy);
        let mut owner = h.seat("x").unwrap();
        assert_eq!(owner.view().allocate, Some(2));
        assert!(owner.view().result.is_none());
        let answer = loss(firing_losses, 2 - firing_losses);
        owner.allocate(answer).unwrap();
        assert_eq!(owner.view().allocate, None);
        assert_eq!(owner.allocate(answer), Err(Error::Closed));
        assert_eq!(h.seat("y").unwrap().view(), enemy);
        let r = h.audit().unwrap();
        assert_eq!(r.allocations, [Some(answer), None]);
        assert_eq!(r.outcome.shots.map(|s| s.unwrap().raw), [8, 18]);
        assert_eq!(r.outcome.shots.map(|s| s.unwrap().damage), [4, 4]);
        assert_eq!(r.outcome.reports.map(|r| r.dump_remaining), [0, 0]);
        let pz = r.outcome.reports[0];
        assert_eq!(
            (pz.destroyed, pz.surviving, pz.surviving_assault),
            (2, 2, firing_losses)
        );
        let mut replay = game(churchill()).replay(&r).unwrap();
        assert_eq!(replay.audit(), Some(r));
        for actor in ACTORS {
            assert_eq!(
                h.seat(actor).unwrap().view(),
                replay.seat(actor).unwrap().view()
            );
        }
    }
}

#[test]
fn invalid_private_losses_do_not_reopen_committed_inputs_or_spend_twice() {
    let mut h = game(churchill());
    for actor in ACTORS {
        assert_eq!(
            h.seat(actor).unwrap().allocate(loss(1, 1)),
            Err(Error::Closed)
        );
    }
    submit(&mut h, 0, order(1, 3));
    submit(&mut h, 1, order(3, 0));
    assert_eq!(
        h.seat("x").unwrap().allocate(loss(1, 1)),
        Err(Error::Closed)
    );
    h.resolve([HIGH, Some([5, 1])]).unwrap();
    let views = |h: &mut Exchange| ACTORS.map(|a| h.seat(a).unwrap().view());
    let before = views(&mut h);
    assert_eq!(
        h.seat("y").unwrap().allocate(loss(1, 1)),
        Err(Error::Closed)
    );
    assert_eq!(h.resolve([HIGH, HIGH]), Err(Error::Closed));
    assert_eq!(h.rolls_required(), Err(Error::Closed));
    assert_eq!(h.seat("x").unwrap().submit(order(2, 2)), Err(Error::Closed));
    assert_eq!(
        h.seat("x").unwrap().allocate(Allocation {
            serial: 6,
            ..loss(1, 1)
        }),
        Err(Error::Stale)
    );
    for bad in [loss(2, 0), loss(0, 0), loss(0, 1), loss(0, 3), loss(255, 3)] {
        assert_eq!(
            h.seat("x").unwrap().allocate(bad),
            Err(Error::InvalidAllocation)
        );
        assert_eq!(views(&mut h), before);
        assert!(h.settlement().is_none());
    }
    h.seat("x").unwrap().allocate(loss(1, 1)).unwrap();
    let done = h.settlement().unwrap();
    assert_eq!(done.reports[0].dump_remaining, 3);
    assert_eq!(done.reports[0].surviving_assault, 2);
    assert_eq!(
        h.seat("x").unwrap().allocate(loss(0, 2)),
        Err(Error::Closed)
    );
    assert_eq!(h.settlement(), Some(done));
}

#[test]
fn one_and_two_firing_panzer_points_share_the_same_opposing_view_on_a_miss() {
    // §11.36 vs §3.62. Publishing 0* rather than column 1 would distinguish
    // these worlds even though the target suffers no casualty in either.
    let run = |fire| {
        let mut t = groups();
        t[0].toe = fire;
        let mut h = game(t);
        submit(&mut h, 0, order(fire, 0));
        submit(&mut h, 1, order(0, 2));
        h.resolve([Some([1, 1]), None]).unwrap();
        let actual = h.settlement().unwrap().shots[0].unwrap().actual;
        (h.seat("y").unwrap().view(), actual)
    };
    let (a, zero) = run(1);
    let (b, one) = run(2);
    assert_eq!((zero, one), (0, 1));
    assert_eq!(a, b);
    assert_eq!(
        a.result.unwrap().1,
        Announcement {
            equipment: Some("Pz III E".into()),
            strength: StrengthDisclosure::Disputed,
        }
    );
}

#[test]
fn replay_requires_the_actual_allocation_setup_draws_and_outcome() {
    let mut h = incoming_four();
    h.seat("x").unwrap().allocate(loss(1, 1)).unwrap();
    let record = h.audit().unwrap();
    for mutate in [
        (|a: &mut Audit| a.allocations[0] = None) as fn(&mut Audit),
        |a| a.allocations[0] = Some(loss(2, 0)),
        |a| a.allocations[1] = Some(loss(1, 0)),
        |a| a.dice[1] = None,
        |a| a.dice[1] = Some([5, 2]),
        |a| a.orders[0] = order(1, 2),
        |a| a.outcome.reports[0].dump_remaining = 6,
        |a| a.actors.swap(0, 1),
        |a| a.tanks[0].unit = "changed".into(),
    ] {
        let mut altered = record.clone();
        mutate(&mut altered);
        assert!(game(churchill()).replay(&altered).is_err());
    }
    assert!(h.replay(&record).is_err());
}

#[test]
fn simultaneous_private_choices_hide_even_whether_the_opponent_must_choose() {
    let opening = || {
        let mut t = groups();
        for tank in &mut t {
            tank.toe = 4;
        }
        game(t)
    };
    let start = |other_assault| {
        let mut h = opening();
        submit(&mut h, 1, order(2, 2));
        submit(&mut h, 0, order(2, other_assault));
        h.resolve([HIGH, HIGH]).unwrap();
        h
    };
    // Same two Axis firing points. The rest assault or are withheld.
    // The Commonwealth must choose in either case. Only the host knows
    // whether the opposing losses are forced.
    let mut split = start(2);
    let mut forced = start(0);
    let y = |h: &mut Exchange| h.seat("y").unwrap().view();
    assert_eq!(y(&mut split).allocate, Some(2));
    assert_eq!(y(&mut split), y(&mut forced));
    let x_before = split.seat("x").unwrap().view();
    for host in [&mut split, &mut forced] {
        host.seat("y").unwrap().allocate(loss(1, 1)).unwrap();
    }
    assert_eq!(x_before, split.seat("x").unwrap().view());
    assert!(split.settlement().is_none());
    assert!(forced.settlement().is_some());
    assert_eq!(y(&mut split), y(&mut forced));
    split.seat("x").unwrap().allocate(loss(0, 2)).unwrap();
    assert_eq!(y(&mut split), y(&mut forced));
    let audit = split.audit().unwrap();
    assert_eq!(audit.allocations, [Some(loss(0, 2)), Some(loss(1, 1))]);
    assert_eq!(audit.outcome.reports.map(|r| r.surviving_assault), [0, 1]);
    assert_eq!(
        opening().replay(&audit).unwrap().audit().as_ref(),
        Some(&audit)
    );
}
