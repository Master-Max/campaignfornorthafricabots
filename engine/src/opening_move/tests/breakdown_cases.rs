//! Independent H.2 cases in fixtures/opening-response.md.
use super::*;
use NoDraw::{AtMostThree, BelowTable};
use Truck::{Light, Medium};

fn decline(host: &mut OpeningMove<'_>, c: &mut FullClock, side: Side, revision: u64, clear: bool) {
    let original = *c;
    let before = host.journal().cloned();
    assert!(host.confirm_breakdown(c, side, revision, clear).is_err());
    assert_eq!(*c, original);
    assert_eq!(host.journal(), before.as_ref());
}

#[test]
fn both_seal_orders_hide_the_first_and_keep_each_history_exactly_once() {
    let opening = Opening::new(points(2, 2), Some(points(2, 2)));
    for (approach, light, medium, reason) in
        [(Track, 6, 4, AtMostThree), (Bypass, 10, 8, BelowTable)]
    {
        let mut result = None;
        for first in [Axis, Commonwealth] {
            let mut c = clock(Decision::Second);
            let mut f = facts(Rha, 5, 12);
            if approach == Bypass {
                f.destination = blockers(4);
            }
            let mut host = opening.open(&c, f).unwrap();
            let pay = order(&c, Rnf, true, approach);
            let receipt = host
                .seat(&mut c, Commonwealth)
                .unwrap()
                .submit(pay)
                .unwrap();
            let public = c.view();
            let rev = public.revision;
            for sealed in [false, true] {
                let axis = host.breakdown_view(&c, Axis).unwrap();
                assert_eq!(
                    axis,
                    BreakdownView {
                        clock: public,
                        own: None,
                        trucks: None
                    }
                );
                let owner = host.breakdown_view(&c, Commonwealth).unwrap();
                assert_eq!(
                    owner,
                    BreakdownView {
                        clock: public,
                        own: Some(&receipt.after),
                        trucks: None
                    }
                );
                assert!(host.journal().unwrap().settlement.is_none());
                if !sealed {
                    host.confirm_breakdown(&mut c, first, rev, true).unwrap();
                }
            }
            decline(&mut host, &mut c, first, rev, true);
            decline(&mut host, &mut c, first.other(), rev, false);
            host.confirm_breakdown(&mut c, first.other(), rev, true)
                .unwrap();
            assert_eq!(c.view().required, Required::Joint(Work::Position));
            assert_eq!(c.view().revision, rev + 1);
            assert_eq!(host.record().unwrap().receipt, receipt);
            let mut expected = receipt.after;
            expected.revision += 1;
            assert_eq!(host.seat(&mut c, Commonwealth).unwrap().view(), &expected);
            let owner = host.breakdown_view(&c, Commonwealth).unwrap();
            assert_eq!(owner.own, Some(&expected));
            let findings: Vec<_> = owner
                .trucks
                .unwrap()
                .iter()
                .map(|t| (t.parent, t.size, t.points, t.half_bp, t.reason))
                .collect();
            assert_eq!(
                findings,
                [
                    (Rnf, Light, 2, light, reason),
                    (Rnf, Medium, 2, medium, reason),
                    (Rha, Light, 3, light, reason),
                    (Rha, Medium, 3, medium, reason),
                ]
            );
            assert_eq!(
                host.breakdown_view(&c, Axis).unwrap(),
                BreakdownView {
                    clock: c.view(),
                    own: None,
                    trucks: None,
                }
            );
            let settlement = host.journal().unwrap().settlement.clone();
            if let Some(previous) = result {
                assert_eq!(settlement, previous);
            }
            result = Some(settlement);
            decline(&mut host, &mut c, first, rev + 1, true);
            reject(&mut host, &mut c, pay);
        }
    }
}

#[test]
fn foot_towed_guns_and_standing_trucks_have_no_checks_but_empty_moving_trucks_do() {
    for (assigned, lift, loads, mover, expected) in [
        (points(0, 0), None, facts(Rha, 1, 0), Rnf, vec![]),
        (points(5, 5), None, facts(Rnf, 1, 6), Rha, vec![]),
        (
            points(1, 0),
            None,
            facts(Rha, 2, 0),
            Rnf,
            vec![(Light, 1, 6)],
        ),
        (
            points(5, 4),
            None,
            facts(Rnf, 1, 7),
            Rha,
            vec![(Medium, 1, 4)],
        ),
        (
            points(0, 3),
            Some(points(0, 3)),
            facts(Rha, 4, 0),
            Rnf,
            vec![(Medium, 3, 4)],
        ),
    ] {
        let opening = Opening::new(assigned, lift);
        let mut c = clock(Decision::Second);
        let mut host = opening.open(&c, loads).unwrap();
        let pay = order(&c, mover, false, Track);
        let before = host
            .seat(&mut c, Commonwealth)
            .unwrap()
            .submit(pay)
            .unwrap()
            .after;
        for side in [Axis, Commonwealth] {
            host.confirm_breakdown(&mut c, side, before.revision, true)
                .unwrap();
        }
        let owner = host.breakdown_view(&c, Commonwealth).unwrap();
        let actual: Vec<_> = owner
            .trucks
            .unwrap()
            .iter()
            .map(|t| {
                assert_eq!((t.parent, t.reason), (mover, AtMostThree));
                (t.size, t.points, t.half_bp)
            })
            .collect();
        assert_eq!(actual, expected);
        assert_eq!(
            owner.own.unwrap().unit(mover.other()),
            before.unit(mover.other())
        );
    }
}

#[test]
fn missing_movement_uncertified_work_and_mismatched_private_clock_never_seal() {
    let opening = Opening::new(points(5, 5), None);
    let mut c = clock(Decision::Second);
    let mut host = opening.open(&c, facts(Rnf, 1, 6)).unwrap();
    let denied = order(&c, Rnf, false, Track);
    reject(&mut host, &mut c, denied);
    decline(&mut host, &mut c, Axis, denied.revision, true);
    assert!(host.breakdown_view(&c, Commonwealth).is_none());
    let pay = order(&c, Rha, false, Track);
    host.seat(&mut c, Commonwealth)
        .unwrap()
        .submit(pay)
        .unwrap();
    let rev = c.view().revision;
    decline(&mut host, &mut c, Axis, rev - 1, true);
    decline(&mut host, &mut c, Commonwealth, rev, false);
    let mut wrong = c;
    wrong
        .apply(rev, Input::Seal(Axis, Work::Breakdown))
        .unwrap();
    assert_eq!(wrong.view(), c.view());
    assert!(host.breakdown_view(&wrong, Axis).is_none());
    decline(&mut host, &mut wrong, Commonwealth, rev, true);
    assert!(host.journal().unwrap().seals.is_empty());
}

#[test]
fn replay_binds_the_partial_seal_and_checks_completed_receipts_and_terminal_clock() {
    let opening = Opening::new(points(5, 5), Some(points(0, 3)));
    let initial = clock(Decision::Second);
    let f = facts(Rnf, 11, 6);
    let replay = |c: &mut FullClock, j: &Journal, terminal: &FullClock| {
        OpeningMove::replay_through_breakdown(
            &opening.setup,
            c,
            &opening.ledger,
            &opening.strength,
            f.clone(),
            j,
            terminal,
        )
    };
    for first in [Commonwealth, Axis] {
        let mut c = initial;
        let mut host = opening.open(&c, f.clone()).unwrap();
        let pay = order(&c, Rha, true, Bypass);
        host.seat(&mut c, Commonwealth)
            .unwrap()
            .submit(pay)
            .unwrap();
        let rev = c.view().revision;
        let unsealed = c;
        host.confirm_breakdown(&mut c, first, rev, true).unwrap();
        let partial = host.journal().unwrap().clone();
        let mut recovery = initial;
        assert!(replay(&mut recovery, &partial, &unsealed).is_err());
        assert_eq!(recovery, initial);
        let mut swapped = partial.clone();
        swapped.seals[0].1 = Input::Seal(first.other(), Work::Breakdown);
        assert!(replay(&mut recovery, &swapped, &c).is_err());
        assert_eq!(recovery, initial);
        let mut recovered = replay(&mut recovery, &partial, &c).unwrap();
        assert_eq!(recovery, c);
        decline(&mut recovered, &mut recovery, first, rev, true);
        recovered
            .confirm_breakdown(&mut recovery, first.other(), rev, true)
            .unwrap();
        host.confirm_breakdown(&mut c, first.other(), rev, true)
            .unwrap();
        assert_eq!(recovery, c);
        assert_eq!(recovered.journal(), host.journal());
        let journal = host.journal().unwrap();
        let mut draft = initial;
        for case in 0..8 {
            let mut bad = journal.clone();
            let result = bad.settlement.as_mut().unwrap();
            match case {
                0 => result.trucks[0].reason = AtMostThree,
                1 => result.trucks.clear(),
                2 => result.after.fuel.as_mut().unwrap().points += 1,
                3 => bad.seals[1].1 = Input::Seal(first, Work::Breakdown),
                4 => bad.seals[1].1 = Input::Complete(Work::Position),
                5 => bad.seals[0].0 += 1,
                6 => bad.movement.departures[0].receipt.base.half_bp += 2,
                _ => bad = partial.clone(),
            }
            assert!(matches!(
                replay(&mut draft, &bad, &c),
                Err(Error::ReplayMismatch)
            ));
            assert_eq!(draft, initial);
        }
        let complete = replay(&mut draft, journal, &c).unwrap();
        assert_eq!(complete.journal(), Some(journal));
        assert_eq!(draft, c);
    }
}

#[test]
fn a_payable_column_cannot_be_certified_as_no_draw() {
    // Boundary probe only, never an extra route from C3721. At 20 BP
    // 2L is still below the table. At 21 it would require the 4–10 roll.
    let stage =
        breakdown::Stage::new(breakdown::Vehicle::Trucks, breakdown::Weather::Normal, 5).unwrap();
    let cost = EntryCost {
        half_cp: 2,
        half_bp: 40,
    };
    assert_eq!(
        settlement::truck_stop(stage, Medium, cost).unwrap().1,
        BelowTable
    );
    assert_eq!(
        settlement::truck_stop(stage, Light, cost),
        Err(Error::DrawRequired)
    );
}
