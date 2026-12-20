use super::*;
use arrival::{Answer, Arrival, Clearance, Outcome};

fn clearance(order: Order) -> Clearance {
    Clearance {
        order,
        occupancy: true,
        traffic: true,
        eligible: true,
        first_line_access: true,
        complete: true,
    }
}

impl<'s> Run<'s> {
    fn attempted(&self, facts: Facts, leader: Parent) -> (Frontier<'s>, Replay<'_, 's>) {
        let mut host = self.open(facts);
        let mut replay = self.replay(facts);
        let order = self.order(leader);
        host.seat(&self.clock, Commonwealth)
            .unwrap()
            .submit(order)
            .unwrap();
        replay.attempt = Some((Commonwealth, order));
        (host, replay)
    }

    fn paid(&self, facts: Facts, leader: Parent) -> Arrival<'s> {
        let (original, replay) = self.attempted(facts, leader);
        let mut host = Arrival::bind(&original, &replay).unwrap();
        let evidence = clearance(self.order(leader));
        assert_eq!(
            host.settle(&self.clock, evidence),
            Ok(Outcome::ReactionPending)
        );
        assert_eq!(host.original(), &original);
        assert_eq!(host.recover(&replay, evidence).unwrap(), host);
        host
    }
}

#[test]
fn one_debit_and_actual_assigned_groups_on_either_carrier_and_leader() {
    for (carrier, leader, bill, minimum, light, medium) in [
        (Rnf, Rnf, 10, 28, 5, 5),
        (Rnf, Rha, 6, 24, 0, 0),
        (Rha, Rnf, 3, 20, 0, 3),
        (Rha, Rha, 13, 31, 5, 2),
    ] {
        let case = Case::new(carrier);
        for fuel in [minimum, 35] {
            let mut p = Plan {
                fuel,
                ..Plan::default()
            };
            if leader != carrier {
                match leader {
                    Rnf => p.issue.rnf[0] = [2, 0],
                    Rha => p.issue.rha[2] = [2, 1],
                }
            }
            let run = case.run(p);
            let live = run.paid(BORDER, leader);
            let receipt = live.receipt().unwrap();
            assert!(receipt.mandatory_stop);
            assert_eq!(receipt.stop.fuel, bill);
            let before = &run.repeat.own;
            let now = &receipt.stop.after;
            let moved = now.unit(leader);
            let waiting = leader.other();
            assert_eq!(now.revision, run.clock.view().revision);
            assert_eq!(now.occupancy.revision, before.occupancy.revision + 1);
            assert_eq!(now.hex(leader), Some(TARGET));
            assert_eq!(now.hex(waiting), Some(ROUTE[0]));
            assert_eq!(now.unit(waiting), before.unit(waiting));
            assert_eq!(now.water, before.water);
            let source = now.fuel.unwrap();
            assert_eq!(source.parent, carrier);
            assert_eq!(source.points, if fuel == minimum { 0 } else { 16 - bill });
            assert_eq!(moved.assigned, before.unit(leader).assigned);
            assert_eq!(moved.carrying_rnf, before.unit(leader).carrying_rnf);
            assert_eq!(moved.allowance.spent_half_cp(), 6);
            assert_eq!(
                moved.allowance.basic_cp(),
                if leader == Rnf { 20 } else { 15 }
            );
            assert_eq!(moved.spent_fp, 2 * bill);
            let member = now
                .occupancy
                .members
                .iter()
                .find(|m| m.id == moved.front)
                .unwrap();
            assert_eq!(member.occupant.position, Position::OffRoute);
            let mut expected = vec![];
            for (size, group, points, half_bp) in [
                (Truck::Light, moved.lights, light, 16),
                (Truck::Medium, moved.mediums, medium, 12),
            ] {
                if points == 0 {
                    assert!(group.is_none());
                } else {
                    let group = group.unwrap();
                    assert_eq!(group.allowance.spent_half_cp(), 6);
                    assert_eq!(group.stage.half_bp(), half_bp);
                    expected.push(TruckFinding {
                        parent: leader,
                        size,
                        points,
                        half_bp,
                        reason: opening::NoDraw::BelowTable,
                    });
                }
            }
            assert_eq!(receipt.stop.trucks, expected);
            let ammo = &receipt.ammunition;
            assert_eq!(ammo.clock, run.clock.view());
            assert_eq!(ammo.personal, Some(p.issue));
            assert_eq!(ammo.lights, run.first_stop.lights);
            assert_eq!(ammo.hex(leader), TARGET);
            assert_eq!(ammo.hex(waiting), ROUTE[0]);
            for l in ammo.lights.unwrap() {
                assert_eq!(ammo.hex(l.parent), now.hex(carrier).unwrap());
            }
            assert_eq!(live.original().first_stop, run.first_stop);
            assert_eq!(live.original().repeat, run.repeat);
        }
    }
}

#[test]
fn only_actual_fronts_and_directional_answers_before_real_reaction() {
    let case = Case::new(Rha);
    for decision in [Stayed, Retreated] {
        let run = case.run(Plan {
            decision,
            ..Plan::default()
        });
        let host = run.paid(BORDER, Rha);
        let clock = &run.clock;
        let a = host.view(clock, Commonwealth).unwrap();
        let b = host.view(clock, Axis).unwrap();
        assert_eq!(a.board.clock, clock.view());
        assert_eq!(b.board.clock, a.board.clock);
        assert_eq!(a.board.counters, b.board.counters);
        let mut counters = run.repeat.view(clock, Axis).unwrap().counters;
        counters
            .iter_mut()
            .find(|c| c.front == run.repeat.own.rha.front)
            .unwrap()
            .hex = TARGET.into();
        assert_eq!(a.board.counters, counters);
        assert!(a.board.axis.is_none() && a.italian.is_none());
        assert_eq!(a.ammunition, Some(&host.receipt().unwrap().ammunition));
        assert_eq!(
            a.board.commonwealth,
            Some(&host.receipt().unwrap().stop.after)
        );
        assert!(b.answers.is_empty() && b.own_dump.is_none() && b.ammunition.is_none());
        assert!(b.board.commonwealth.is_none());
        assert_eq!(b.italian, run.closed.view(Axis));
        assert_eq!(b.italian.unwrap().tank_fuel, [1; 9]);
        let vi = b.board.axis.unwrap().foot.unwrap();
        assert_eq!(
            vi.allowance.spent_half_cp(),
            if decision == Stayed { 0 } else { 2 }
        );
        let reaction = host.reaction(clock).unwrap();
        assert_eq!(reaction.history, run.repeat.history());
        assert_eq!(reaction.commands, run.repeat.commands());
        assert_eq!(FullClock::replay(RULES, reaction.history).unwrap(), *clock);
        assert_eq!(
            (reaction.responding, reaction.at, reaction.entered),
            (Axis, FROM, TARGET)
        );
        assert_eq!(reaction.leader, a.board.commonwealth.unwrap().unit(Rha));
        assert_eq!(reaction.attached_ix.formation, Some("Trvli/LTC"));
        assert_eq!(
            reaction.attached_ix.attached_to,
            Some(reaction.division.name)
        );
        assert!(!counters
            .iter()
            .any(|c| Some(c.front.as_str()) == reaction.attached_ix.front()));
        assert_eq!(reaction.adjacent_vi, (decision == Stayed).then_some(vi));
        let mut expected = vec![Answer {
            front: "s02-r03-c05",
            projects: true,
        }];
        if decision == Stayed {
            expected.push(Answer {
                front: vi.front,
                projects: true,
            });
        }
        assert_eq!(a.answers, expected);
        assert!(host.view(&FullClock::new(RULES), Axis).is_none());
        assert!(host.reaction(&FullClock::new(RULES)).is_none());
    }
}

#[test]
fn clear_entry_still_interrupts_but_cannot_disclose_through_an_escarpment() {
    let case = Case::new(Rnf);
    let mut p = Plan {
        lights: [0; 2],
        ..Plan::default()
    };
    let run = case.run(p);
    for projection in [Projection::Escarpment, Projection::CannotEnter] {
        let live = run.paid(
            Facts {
                projection,
                ..BORDER
            },
            Rha,
        );
        assert!(live
            .view(&run.clock, Commonwealth)
            .unwrap()
            .answers
            .is_empty());
        assert!(!live.receipt().unwrap().mandatory_stop);
        assert!(live.reaction(&run.clock).is_some());
    }
    let dump = Dump::Real { remaining: 2 };
    let live = run.paid(Facts { dump, ..BORDER }, Rha);
    assert_eq!(
        live.view(&run.clock, Commonwealth).unwrap().own_dump,
        Some(dump)
    );
    assert!(live.receipt().unwrap().mandatory_stop);
    p.personal = [0; 6];
    p.italy.cargo.ammo = [0; 8];
    let dry = case.run(p);
    let host = dry.paid(BORDER, Rha);
    assert!(!host.receipt().unwrap().mandatory_stop);
    assert_eq!(
        host.receipt()
            .unwrap()
            .answers
            .iter()
            .map(|a| a.projects)
            .collect::<Vec<_>>(),
        [false, false]
    );
    p.lights = [2, 2];
    p.personal = [5, 0, 5, 0, 0, 0];
    p.italy.cargo.ammo = [2, 2, 2, 2, 2, 0, 0, 0];
    let division_only = case.run(p);
    let host = division_only.paid(BORDER, Rnf);
    assert_eq!(
        host.receipt()
            .unwrap()
            .answers
            .iter()
            .map(|a| a.projects)
            .collect::<Vec<_>>(),
        [true, false]
    );
}

#[test]
fn denial_and_uncertainty_never_create_an_arrival_or_a_report() {
    let case = Case::new(Rha);
    for (facts, fuel, expected) in [
        (BORDER, 35, Outcome::Refused),
        (BORDER, 19, Outcome::Refused),
        (
            Facts {
                projection: Projection::Unknown,
                ..BORDER
            },
            35,
            Outcome::Unresolved,
        ),
        (
            Facts {
                dump: Dump::Unknown,
                ..BORDER
            },
            35,
            Outcome::Unresolved,
        ),
        (
            Facts {
                division_cohesion: None,
                ..BORDER
            },
            35,
            Outcome::Unresolved,
        ),
    ] {
        let run = case.run(Plan {
            fuel,
            ..Plan::default()
        });
        let (original, replay) = run.attempted(facts, Rnf);
        let mut host = Arrival::bind(&original, &replay).unwrap();
        assert_eq!(
            host.settle(&run.clock, clearance(run.order(Rnf))),
            Ok(expected)
        );
        assert_eq!(host, Arrival::bind(&original, &replay).unwrap());
        assert!(host.receipt().is_none() && host.reaction(&run.clock).is_none());
        for actor in [Axis, Commonwealth] {
            assert!(host.view(&run.clock, actor).is_none());
            assert_eq!(
                host.original().view(&run.clock, actor),
                original.view(&run.clock, actor)
            );
        }
    }
}

#[test]
fn adjacency_requires_effective_cohesion_even_without_projection() {
    let case = Case::new(Rha);
    let mut disorganized = Plan::default();
    disorganized.italy.initial_cohesion = -26;
    let mut missed = Plan::default();
    missed.italy.stores_access = italy::Access::AttachedOnly;
    missed.italy.initial_cohesion = -9; // Stores DP to −10, missed pasta to −26.
    for (plan, division) in [
        (Plan::default(), None),
        (Plan::default(), Some(-26)),
        (
            Plan {
                decision: Retreated,
                ..Plan::default()
            },
            Some(-27),
        ),
        (disorganized, Some(0)),
        (missed, Some(0)),
    ] {
        let run = case.run(plan);
        for projection in [
            Projection::BorderAndMayEnter,
            Projection::Escarpment,
            Projection::CannotEnter,
        ] {
            let facts = Facts {
                projection,
                division_cohesion: division,
                ..BORDER
            };
            let (original, replay) = run.attempted(facts, Rha);
            if projection != Projection::BorderAndMayEnter {
                assert_eq!(original.finding().unwrap().entry, CLEAR);
            }
            let mut host = Arrival::bind(&original, &replay).unwrap();
            assert_eq!(
                host.settle(&run.clock, clearance(run.order(Rha))),
                Ok(Outcome::Unresolved)
            );
            assert_eq!(host, Arrival::bind(&original, &replay).unwrap());
            assert!(host.receipt().is_none() && host.reaction(&run.clock).is_none());
            for actor in [Axis, Commonwealth] {
                assert!(host.view(&run.clock, actor).is_none());
                assert_eq!(
                    host.original().view(&run.clock, actor),
                    original.view(&run.clock, actor)
                );
            }
        }
    }
}

#[test]
fn both_present_fronts_at_minus_25_still_allow_paid_arrival() {
    let case = Case::new(Rha);
    let mut plan = Plan::default();
    plan.italy.initial_cohesion = -25;
    let run = case.run(plan);
    for projection in [Projection::BorderAndMayEnter, Projection::Escarpment] {
        let live = run.paid(
            Facts {
                projection,
                division_cohesion: Some(-25),
                ..BORDER
            },
            Rha,
        );
        let vi = live.reaction(&run.clock).unwrap().adjacent_vi.unwrap();
        assert_eq!(vi.effective_cohesion(), -25);
        assert_eq!(
            live.receipt().unwrap().mandatory_stop,
            projection == Projection::BorderAndMayEnter
        );
    }
}

#[test]
fn rejected_clearances_are_atomic_and_single_payment_survives_recovery() {
    let case = Case::new(Rha);
    let mut p = Plan::default();
    p.issue.rnf[0] = [2, 0];
    let run = case.run(p);
    let (original, replay) = run.attempted(BORDER, Rnf);
    let mut host = Arrival::bind(&original, &replay).unwrap();
    let c = clearance(run.order(Rnf));
    for missing in [
        Clearance {
            occupancy: false,
            ..c
        },
        Clearance {
            traffic: false,
            ..c
        },
        Clearance {
            eligible: false,
            ..c
        },
        Clearance {
            complete: false,
            ..c
        },
        Clearance {
            first_line_access: false,
            ..c
        },
    ] {
        assert_eq!(host.settle(&run.clock, missing), Err(Error::Unconfirmed));
    }
    for order in [
        run.order(Rha),
        Order {
            occupancy_revision: 0,
            ..c.order
        },
        Order {
            revision: 0,
            ..c.order
        },
    ] {
        assert_eq!(
            host.settle(&run.clock, clearance(order)),
            Err(Error::WrongWindow)
        );
    }
    assert_eq!(
        host.settle(&FullClock::new(RULES), c),
        Err(Error::WrongWindow)
    );
    assert_eq!(host, Arrival::bind(&original, &replay).unwrap());
    assert_eq!(host.settle(&run.clock, c), Ok(Outcome::ReactionPending));
    let mut recovered = host.recover(&replay, c).unwrap();
    for live in [&mut recovered, &mut host] {
        assert_eq!(live.settle(&run.clock, c), Err(Error::WrongWindow));
        assert_eq!(live.receipt().unwrap().stop.after.fuel.unwrap().points, 13);
        assert!(live
            .recover(
                &replay,
                Clearance {
                    traffic: false,
                    ..c
                }
            )
            .is_err());
    }
    assert_eq!(host, recovered);
}

#[test]
fn original_attempt_and_both_exact_receipts_bind_the_paid_history() {
    let case = Case::new(Rha);
    let mut p = Plan::default();
    p.issue.rnf[0] = [2, 0];
    let run = case.run(p);
    let order = run.order(Rnf);
    let c = clearance(order);
    let (original, mut replay) = run.attempted(BORDER, Rnf);
    let live = run.paid(BORDER, Rnf);
    assert!(Arrival::bind(&run.open(BORDER), &run.replay(BORDER)).is_err());
    for attempt in [
        None,
        Some((Axis, order)),
        Some((Commonwealth, run.order(Rha))),
    ] {
        replay.attempt = attempt;
        assert!(Arrival::bind(&original, &replay).is_err());
        assert!(live.recover(&replay, c).is_err());
    }
    replay.attempt = Some((Commonwealth, order));
    // Same ruling and bill but a different historical certificate.
    replay.facts.division_cohesion = Some(1);
    assert!(live.recover(&replay, c).is_err());
    replay.facts = BORDER;
    let mut swapped = run.repeat.commands.clone();
    swapped.swap(0, 1);
    replay.repeat.commands = &swapped;
    assert!(live.recover(&replay, c).is_err());
    replay.repeat.commands = run.repeat.commands();
    // Same C.6 net issues, fuel, counter locations, and terminal clock.
    // The particular British TOE and Italian battalions are different.
    let mut alternate = p;
    alternate.issue.rnf.swap(0, 1);
    let other = case.run(alternate);
    assert_eq!(run.clock, other.clock);
    assert_eq!(run.first_stop.lights, other.first_stop.lights);
    replay.archive.events = &other.events;
    replay.archive.first_stop = &other.first_stop;
    assert!(live.recover(&replay, c).is_err());
    replay.archive = run.replay(BORDER).archive;
    let other = case.run(Plan {
        personal: [5, 5, 0, 5, 0, 0],
        ..p
    });
    assert_eq!(run.closed.evidence(), other.closed.evidence());
    assert_eq!(run.clock, other.clock);
    replay.archive.italian_order = &other.journal;
    replay.archive.closed = &other.closed;
    assert!(live.recover(&replay, c).is_err());
    // No extra information through the limited intelligence projections.
    let other_live = other.paid(BORDER, Rnf);
    assert_eq!(
        live.view(&run.clock, Commonwealth),
        other_live.view(&other.clock, Commonwealth)
    );
    assert_ne!(
        live.view(&run.clock, Axis),
        other_live.view(&other.clock, Axis)
    );
    let other = case.run(Plan {
        fuel: 20,
        lights: [2, 0],
        ..p
    });
    let other_live = other.paid(BORDER, Rnf);
    assert_eq!(
        live.view(&run.clock, Axis),
        other_live.view(&other.clock, Axis)
    );
    assert_ne!(
        live.view(&run.clock, Commonwealth),
        other_live.view(&other.clock, Commonwealth)
    );
}

#[test]
fn missing_per_front_evidence_never_commits_the_staged_payment() {
    let case = Case::new(Rha);
    let mut dry = Plan {
        personal: [0; 6],
        ..Plan::default()
    };
    dry.italy.cargo.ammo = [0; 8];
    // Either the edge is unknown despite a dry stack, or the division
    // projects but a dry VI has possible access to unallocated ammunition.
    for (p, facts) in [
        (
            Plan::default(),
            Facts {
                division_cohesion: Some(11),
                ..BORDER
            },
        ),
        (
            dry,
            Facts {
                projection: Projection::Unknown,
                ..BORDER
            },
        ),
        (
            Plan {
                personal: [5, 0, 5, 0, 0, 0],
                ..Plan::default()
            },
            BORDER,
        ),
    ] {
        let run = case.run(p);
        let (original, replay) = run.attempted(facts, Rha);
        let mut host = Arrival::bind(&original, &replay).unwrap();
        assert!(matches!(
            original.finding().unwrap().entry,
            Entry::RequiresReactionCheck { .. }
        ));
        assert_eq!(
            host.settle(&run.clock, clearance(run.order(Rha))),
            Err(Error::Unconfirmed)
        );
        assert_eq!(host, Arrival::bind(&original, &replay).unwrap());
        assert!(host.view(&run.clock, Commonwealth).is_none());
        assert!(host.reaction(&run.clock).is_none());
    }
}
