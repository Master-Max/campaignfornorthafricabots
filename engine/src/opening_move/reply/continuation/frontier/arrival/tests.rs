//! Real §48 journals and both original supply streams from the paid harness.
use super::*;
use crate::setup::tank_command::Reading;
use arrival::{response as r, Arrival, Clearance, Outcome};
use r::{Choice::*, Declaration::*, Detachment::*, Event, Foot, Window};

const RULINGS: r::Rulings = r::Rulings {
    aresca: Reading::RetainXxi,
    assault: r::Crossing::BorderOnly,
};

impl<'s> Run<'s> {
    fn response(
        &self,
        leader: Parent,
        facts: Facts,
        rulings: r::Rulings,
    ) -> (Window<'s>, Replay<'_, 's>, Clearance) {
        let mut host = self.open(facts);
        let order = self.order(leader);
        host.seat(&self.clock, Commonwealth)
            .unwrap()
            .submit(order)
            .unwrap();
        let mut replay = self.replay(facts);
        replay.attempt = Some((Commonwealth, order));
        let mut paid = Arrival::bind(&host, &replay).unwrap();
        let clearance = Clearance {
            order,
            occupancy: true,
            traffic: true,
            eligible: true,
            first_line_access: true,
            complete: true,
        };
        assert_eq!(
            paid.settle(&self.clock, clearance),
            Ok(Outcome::ReactionPending)
        );
        (
            Window::open(paid, &self.case.setup, rulings).unwrap(),
            replay,
            clearance,
        )
    }
    fn evidence(&self, parent: Parent, detachment: r::Detachment) -> r::Evidence {
        r::Evidence {
            entry: self.order(parent),
            axis_revision: self.repeat.reply.axis.occupancy.revision,
            detachment,
            foot: Foot::Barred,
            no_others: true,
            clear: true,
        }
    }
}

fn elect(host: &mut Window<'_>, clock: &FullClock, actor: Side, choice: r::Choice) {
    let mut seat = host.seat(clock, actor).unwrap();
    let key = seat.key();
    let mut order = r::Order { key, choice };
    order.key.revision += 1;
    assert_eq!(seat.submit(order), Err(Reject));
    order.key = key;
    order.key.occupancy_revision += 1;
    assert_eq!(seat.submit(order), Err(Reject));
    order.key = key;
    order.key.leader = key.leader.other();
    assert_eq!(seat.submit(order), Err(Reject));
    order.key = key;
    order.key.vi_adjacent = !key.vi_adjacent;
    assert_eq!(seat.submit(order), Err(Reject));
    order.key = key;
    assert_eq!(
        seat.submit(r::Order {
            key,
            choice: if actor == Axis {
                Declare(Omit)
            } else {
                IxTrack
            }
        }),
        Err(Reject)
    );
    seat.submit(order).unwrap();
    assert_eq!(seat.submit(order), Err(Reject));
    assert!(host.seat(clock, actor).is_none());
}

#[test]
fn paid_track_preserves_original_ledgers_and_replays_every_prefix() {
    for (leader, decision, payer, parent_cp) in
        [(Rnf, Stayed, BothPay, 1), (Rha, Retreated, IxOnly, 0)]
    {
        let case = Case::new(leader);
        let run = case.run(Plan {
            decision,
            ..Plan::default()
        });
        let clock = &run.clock;
        let (mut host, replay, clearance) = run.response(leader, BORDER, RULINGS);
        let verify = |w: &Window<'_>| {
            let rebuilt = w.recover(&replay, clearance, RULINGS, w.events()).unwrap();
            assert_eq!(&rebuilt, w);
        };
        verify(&host);
        let evidence = run.evidence(leader, payer);
        assert!(host.seat(clock, Axis).is_none());
        assert!(host.review(clock, evidence).is_err());
        assert!(host.settle(clock).is_err());
        elect(&mut host, clock, Commonwealth, Declare(Omit));
        verify(&host);
        host.review(clock, evidence).unwrap();
        verify(&host);
        assert!(host.review(clock, evidence).is_err());
        assert!(host.settle(clock).is_err());
        elect(&mut host, clock, Axis, IxTrack);
        verify(&host);
        assert!(host.handoff(clock).is_none());
        assert_eq!(
            host.view(clock, Axis)
                .unwrap()
                .live
                .italian
                .unwrap()
                .tank_fuel,
            [1; 9]
        );
        host.settle(clock).unwrap();
        verify(&host);
        assert!(host.settle(clock).is_err());
        assert!(host.seat(clock, Axis).is_none());
        let result = host.handoff(clock).unwrap();
        assert_eq!(result.clock, clock);
        assert!(
            result.mandatory_stop
                && result.control.division_projects
                && !result.control.reverse_control
        );
        assert!(!result.control.ix_attached);
        assert_eq!(
            result.control.stacking,
            if decision == Stayed { 6 } else { 5 }
        );
        assert_eq!(
            result.control.funded_raw,
            if decision == Stayed { 15 } else { 10 }
        );
        let paid = host.original().receipt().unwrap();
        assert_eq!(result.commonwealth, &paid.stop.after);
        assert_eq!(result.ammunition, &paid.ammunition);
        let original = &run.repeat.reply.axis;
        assert_eq!(result.axis.division_trucks, original.division_trucks);
        assert_eq!(result.axis.aresca_trucks, original.aresca_trucks);
        let mut expected = original.roster.clone();
        let ix = expected.iter_mut().find(|r| r.code == Some("k")).unwrap();
        assert_eq!(ix.formation, Some("Trvli/LTC"));
        ix.attached_to = None;
        ix.placement = Placement::Hex(TO);
        assert_eq!(result.axis.roster, expected);
        let mut board = original.occupancy.clone();
        board.revision += 1;
        board.members.push(Member {
            id: "s02-r06-c10".into(),
            hex: TO.into(),
            occupant: Occupant {
                unit: Unit::Battalion,
                position: Position::OnRoute,
            },
        });
        assert_eq!(result.axis.occupancy, board);
        assert_eq!(result.vi, run.repeat.reply.settled.as_ref().unwrap().after);
        let accounts = result.accounts;
        assert!(accounts.parent_stopped);
        assert_eq!(accounts.division.spent_half_cp(), parent_cp * 2);
        assert_eq!(accounts.ix.basic_cp(), 25);
        assert_eq!(accounts.ix.spent_half_cp(), 4);
        assert_eq!(accounts.stage.half_bp(), 4);
        assert_eq!(accounts.stage.mobile(), 9);
        assert_eq!(accounts.fuel_spent, 9);
        let mut stock = run.closed.audit().after;
        stock.tank_fuel = [0; 9];
        assert_eq!(result.italian, stock);
        let mover = host.view(clock, Commonwealth).unwrap();
        let defender = host.view(clock, Axis).unwrap();
        assert!(
            mover.resumed
                && mover.accounts.is_none()
                && mover.live.italian.is_none()
                && mover.live.board.axis.is_none()
        );
        assert!(defender.live.ammunition.is_none() && defender.live.board.commonwealth.is_none());
        assert_eq!(mover.live.board.counters, defender.live.board.counters);
        assert_eq!(
            mover.live.board.counters.last().unwrap().front,
            "s02-r06-c10"
        );
        assert_eq!(mover.live.board.counters.last().unwrap().hex, TO);
        assert_eq!(mover.live.answers, paid.answers);
        assert_eq!(defender.live.italian, Some(stock));
        assert_eq!(defender.live.board.axis.unwrap().state, result.axis);
    }
}

#[test]
fn decline_and_ineligibility_are_indistinguishable_even_before_publication() {
    let case = Case::new(Rnf);
    let run = case.run(Plan::default());
    let clock = &run.clock;
    let (mut a, _, _) = run.response(Rnf, BORDER, RULINGS);
    let (mut b, _, _) = run.response(Rnf, BORDER, RULINGS);
    for (host, payer) in [(&mut a, OwnerOnly), (&mut b, BothPay)] {
        elect(host, clock, Commonwealth, Declare(AgainstDivision));
        host.review(clock, run.evidence(Rnf, payer)).unwrap();
        assert!(host.handoff(clock).is_none());
    }
    assert!(a.seat(clock, Axis).is_none());
    assert_eq!(a.view(clock, Commonwealth), b.view(clock, Commonwealth));
    elect(&mut b, clock, Axis, Hold);
    assert_eq!(a.view(clock, Commonwealth), b.view(clock, Commonwealth));
    for w in [&mut a, &mut b] {
        w.settle(clock).unwrap();
        let h = w.handoff(clock).unwrap();
        assert_eq!(h.axis, &run.repeat.reply.axis);
        assert_eq!(h.italian, run.closed.audit().after);
        assert!(!h.accounts.parent_stopped);
        assert_eq!(h.accounts.ix.spent_half_cp(), 0);
        assert_eq!(h.accounts.division.spent_half_cp(), 0);
        assert_eq!(h.accounts.stage.half_bp(), 0);
        assert_eq!(h.declaration, AgainstDivision);
        assert!(!h.vi_pinned);
    }
    assert_ne!(a.events(), b.events());
    assert_eq!(a.view(clock, Commonwealth), b.view(clock, Commonwealth));
}

#[test]
fn require_feasible_announcement_and_current_clearance_before_any_debit() {
    let case = Case::new(Rnf);
    let run = case.run(Plan::default());
    let clock = &run.clock;
    let (mut host, replay, clearance) = run.response(Rnf, BORDER, RULINGS);
    let wrong = FullClock::new(RULES);
    assert!(host.view(&wrong, Commonwealth).is_none());
    assert!(host.seat(&wrong, Commonwealth).is_none());
    elect(&mut host, clock, Commonwealth, Declare(AgainstVi));
    assert_eq!(
        host.view(clock, Axis).unwrap().announcement,
        Some(AgainstVi)
    );
    let mut proof = run.evidence(Rnf, IxOnly);
    proof.foot = Foot::StackedMayReact;
    for bad in [
        r::Evidence {
            clear: false,
            ..proof
        },
        r::Evidence {
            no_others: false,
            ..proof
        },
        r::Evidence {
            entry: run.order(Rha),
            ..proof
        },
        r::Evidence {
            axis_revision: 1,
            ..proof
        },
        r::Evidence {
            detachment: Unresolved,
            ..proof
        },
    ] {
        assert!(host.review(clock, bad).is_err());
        assert_eq!(host.events().len(), 1);
    }
    host.review(clock, proof).unwrap();
    elect(&mut host, clock, Axis, IxTrack);
    assert!(host.settle(&wrong).is_err());
    host.settle(clock).unwrap();
    assert!(host.handoff(clock).unwrap().vi_pinned);
    assert_eq!(
        host.handoff(clock).unwrap().ammunition,
        &host.original().receipt().unwrap().ammunition
    );
    let events = host.events();
    assert_eq!(
        host.recover(&replay, clearance, RULINGS, events).unwrap(),
        host
    );
    assert!(host
        .recover(&replay, clearance, RULINGS, &events[..3])
        .is_err());
    let mut altered = events.to_vec();
    altered[1] = Event::Reviewed(r::Evidence {
        detachment: BothPay,
        ..proof
    });
    assert!(host.recover(&replay, clearance, RULINGS, &altered).is_err());
    altered[0] = match events[0] {
        Event::Ordered(_, order) => Event::Ordered(Axis, order),
        _ => panic!(),
    };
    assert!(host.recover(&replay, clearance, RULINGS, &altered).is_err());
    assert!(host
        .recover(
            &replay,
            Clearance {
                complete: false,
                ..clearance
            },
            RULINGS,
            events
        )
        .is_err());
    assert!(host
        .recover(
            &replay,
            clearance,
            r::Rulings {
                aresca: Reading::AttachXx,
                ..RULINGS
            },
            events
        )
        .is_err());
}

#[test]
fn do_not_infer_an_assault_from_control_or_one_armed_toe() {
    for (leader, fuel, lights, assault, decision) in [
        (Rnf, 28, [2, 2], r::Crossing::BorderOnly, Stayed),
        (Rnf, 35, [2, 0], r::Crossing::BorderOnly, Stayed),
        (Rha, 35, [2, 2], r::Crossing::BorderOnly, Stayed),
        (Rnf, 35, [2, 2], r::Crossing::Unknown, Stayed),
        (Rnf, 35, [2, 2], r::Crossing::Prohibited, Stayed),
        (Rnf, 35, [2, 2], r::Crossing::BorderOnly, Retreated),
    ] {
        let case = Case::new(leader);
        let run = case.run(Plan {
            fuel,
            lights,
            decision,
            ..Plan::default()
        });
        let clock = &run.clock;
        let (mut host, _, _) = run.response(leader, BORDER, r::Rulings { assault, ..RULINGS });
        let mut seat = host.seat(clock, Commonwealth).unwrap();
        assert!(!seat.can_declare(AgainstVi));
        assert_eq!(seat.can_declare(AgainstDivision), decision == Retreated);
        assert_eq!(
            seat.submit(r::Order {
                key: seat.key(),
                choice: Declare(AgainstVi)
            }),
            Err(Reject)
        );
        elect(&mut host, clock, Commonwealth, Declare(Omit));
        let mut proof = run.evidence(leader, IxOnly);
        proof.foot = Foot::Unresolved;
        if decision == Stayed {
            assert!(host.review(clock, proof).is_err());
            proof.foot = Foot::StackedMayReact;
            assert!(host.review(clock, proof).is_err());
            assert!(host.seat(clock, Axis).is_none());
            assert!(host.handoff(clock).is_none());
        } else {
            host.review(clock, proof).unwrap();
        }
    }
}

#[test]
fn water_is_prepaid_not_inferred_from_unspent_cargo_or_tank_fuel() {
    for (tanks, payer, supported) in [
        (8, BothPay, false),
        (8, IxOnly, false),
        (9, BothPay, false),
        (9, IxOnly, true),
    ] {
        let case = Case::new(Rnf);
        let mut plan = Plan::default();
        plan.italy.users.tanks = tanks;
        plan.italy.users.light = 14;
        let run = case.run(plan);
        let clock = &run.clock;
        let (mut host, _, _) = run.response(Rnf, BORDER, RULINGS);
        elect(&mut host, clock, Commonwealth, Declare(Omit));
        let proof = run.evidence(Rnf, payer);
        assert_eq!(host.review(clock, proof).is_ok(), supported);
        assert_eq!(
            host.view(clock, Axis).unwrap().live.italian,
            run.closed.view(Axis)
        );
        assert_eq!(host.seat(clock, Axis).is_some(), supported);
        assert!(host.settle(clock).is_err());
    }
}

#[test]
fn actual_optional_artillery_and_withdrawn_vi_share_both_stop_limits() {
    let case = Case::new(Rnf);
    for (decision, count, allowed) in [
        (Stayed, 4, true),
        (Retreated, 3, true),
        (Retreated, 4, false),
    ] {
        let mut run = case.run(Plan {
            decision,
            ..Plan::default()
        });
        // Rebuild from the original Position inputs. No occupancy edits
        // after the fact. Aresca stays off-route and counts a ground SP.
        let mut facts = run.repeat.reply.facts.clone();
        facts.extras = ["s02-r07-c08", "s02-r07-c09", "s02-r07-c10", "s02-r08-c01"]
            .into_iter()
            .take(count)
            .map(|id| Member {
                id: id.into(),
                hex: TO.into(),
                occupant: Occupant {
                    unit: Unit::Battalion,
                    position: Position::OnRoute,
                },
            })
            .collect();
        let mut original = run.replay(BORDER).repeat.reply;
        original.facts = &facts;
        run.repeat.reply = original.rebuild().unwrap();
        let clock = &run.clock;
        let (mut host, replay, clearance) = run.response(Rnf, BORDER, RULINGS);
        elect(&mut host, clock, Commonwealth, Declare(Omit));
        let review = host.review(clock, run.evidence(Rnf, BothPay));
        if allowed {
            review.unwrap();
            elect(&mut host, clock, Axis, IxTrack);
            host.settle(clock).unwrap();
            assert_eq!(
                host.handoff(clock)
                    .unwrap()
                    .axis
                    .occupancy
                    .members
                    .iter()
                    .filter(|m| m.hex == TO)
                    .count(),
                6
            );
        } else {
            assert_eq!(review, Err(Error::Unconfirmed));
            assert!(host.seat(clock, Axis).is_none());
            assert!(host.settle(clock).is_err());
            assert_eq!(
                host.view(clock, Axis).unwrap().live.italian,
                run.closed.view(Axis)
            );
        }
        assert_eq!(
            host.recover(&replay, clearance, RULINGS, host.events())
                .unwrap(),
            host
        );
    }
}

#[test]
fn adjacency_alone_opens_response_and_recovery_rechecks_both_supply_archives() {
    let case = Case::new(Rnf);
    let run = case.run(Plan::default());
    let clock = &run.clock;
    let facts = Facts {
        projection: Projection::Escarpment,
        ..BORDER
    };
    let rulings = r::Rulings {
        assault: r::Crossing::Prohibited,
        ..RULINGS
    };
    let (mut host, mut replay, clearance) = run.response(Rnf, facts, rulings);
    elect(&mut host, clock, Commonwealth, Declare(Omit));
    host.review(clock, run.evidence(Rnf, IxOnly)).unwrap();
    elect(&mut host, clock, Axis, IxTrack);
    host.settle(clock).unwrap();
    let result = host.handoff(clock).unwrap();
    assert!(!result.mandatory_stop && !result.control.division_projects);
    assert!(host
        .view(clock, Commonwealth)
        .unwrap()
        .live
        .answers
        .is_empty());
    assert_eq!(
        host.recover(&replay, clearance, rulings, host.events())
            .unwrap(),
        host
    );
    let mut altered = Plan::default();
    altered.italy.users.tanks = 8;
    let other = case.run(altered);
    replay.archive.italian_order = &other.journal;
    replay.archive.closed = &other.closed;
    assert!(host
        .recover(&replay, clearance, rulings, host.events())
        .is_err());
    replay.archive = run.replay(facts).archive;
    replay.archive.events = &run.events[1..];
    assert!(host
        .recover(&replay, clearance, rulings, host.events())
        .is_err());
}
