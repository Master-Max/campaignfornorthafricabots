//! §§6.26, 8.51, 10.16 and 48–50. Private certificates are for the
//! specific histories in opening-repeat.md and frontier-ammo.md only.
use super::*;
use cna_engine::{
    libyan_supply::Access,
    opening_move::reply::continuation::frontier::{
        arrival::{Answer, Clearance},
        Order,
    },
};

pub(super) fn clear(order: Order) -> Clearance {
    Clearance {
        order,
        occupancy: true,
        traffic: true,
        eligible: true,
        first_line_access: true,
        complete: true,
    }
}

fn attempt(host: &mut Approach<'_, '_>, goal: Aim) -> Clearance {
    let seat = host.seat(Commonwealth).unwrap();
    // A later reserve policy would abstain. Recovery must use the receipt.
    assert_eq!(
        choose(
            &seat,
            Aim {
                keep_fp: 17,
                ..goal
            }
        ),
        None
    );
    let order = act(seat, goal).unwrap().unwrap();
    let saved = host.save();
    assert_eq!(saved.attempt, Some((Commonwealth, order)));
    host.restore(&saved).unwrap();
    clear(order)
}

#[test]
fn one_paid_leader_moves_its_actual_duties_before_the_axis_inquiry() {
    let all = deploy(SPLIT);
    let split = Opening::prepare(
        points(0, 3),
        DutyGoal::Lift {
            keep_empty: points(0, 0),
        },
        SPLIT,
        Reading::RetainXxi,
        Continuity::UNCHANGED,
    )
    .unwrap();
    // §49.16 whole five-CP blocks per segment, same-hex first line.
    for (carrier, load, leader, minimum, bill, lights, mediums) in [
        (Rnf, Retain, Rnf, 28, 10, 5, 5),
        (Rnf, AntiArmor, Rha, 24, 6, 0, 0),
        (Rha, BothClose, Rnf, 20, 3, 0, 3),
        (Rha, Retain, Rha, 31, 13, 5, 2),
    ] {
        for fuel in [minimum, 35] {
            let (opening, mut f) = if carrier == Rnf {
                (&all, loads(fuel))
            } else {
                (&split, facts(Rha, 4, 13))
            };
            f.loads.fuel.as_mut().unwrap().points = fuel;
            let issue = if fuel == minimum {
                Issue::Screen
            } else {
                Issue::ThirdRegiment
            };
            let combat = funded(opening, &f, issue, load);
            let mut host = open(&combat, BORDER);
            let initial = host.view(Commonwealth);
            let before = initial.board.commonwealth.unwrap().clone();
            let ammo = initial.ammunition.unwrap().clone();
            let mut counters = initial.board.counters;
            let clearance = attempt(&mut host, ARMED);
            assert_eq!(clearance.order.parent, leader);
            let submitted = host.save();
            assert_eq!(host.settle(&submitted, clearance), Ok(ReactionPending));
            let paid = host.save();
            assert_eq!(paid.clearance, Some(clearance));
            assert!(host.restore(&submitted).is_none());
            let waiting = if leader == Rnf { Rha } else { Rnf };
            counters
                .iter_mut()
                .find(|c| c.front == before.unit(leader).front)
                .unwrap()
                .hex = "C3820".into();
            for replay in [false, true] {
                if replay {
                    host.restore(&paid).unwrap();
                }
                assert_eq!(host.settle(&paid, clearance), Err(Error::WrongWindow));
                assert_eq!(host.save(), paid);
                for side in [Axis, Commonwealth] {
                    assert!(host.seat(side).is_none());
                }
                let cw = host.view(Commonwealth);
                let axis = host.view(Axis);
                for seat in [&axis, &cw] {
                    assert_eq!(seat.board.counters, counters);
                    assert_eq!(seat.board.clock, paid.prefix.terminal.view());
                    assert_eq!(seat.board.clock.cycle, Some(2));
                    assert_eq!(
                        seat.board.clock.required,
                        Required::Host(Work::Movement { reacting: Axis })
                    );
                }
                assert!(axis.ammunition.is_none() && axis.board.commonwealth.is_none());
                assert!(axis.answers.is_empty() && axis.own_dump.is_none());
                assert!(cw.board.axis.is_none() && cw.italian.is_none());
                assert_eq!(axis.italian, combat.division_supply(Axis));
                assert_eq!(axis.italian.unwrap().tank_fuel, [1; 9]);
                let own = cw.board.commonwealth.unwrap();
                assert_eq!(own.occupancy.revision, before.occupancy.revision + 1);
                assert_eq!(own.water, before.water);
                assert_eq!(own.hex(waiting), Some("C3821"));
                assert_eq!(own.unit(waiting), before.unit(waiting));
                let moved = own.unit(leader);
                assert_eq!(moved.assigned, points(lights, mediums));
                assert_eq!(moved.carrying_rnf, before.unit(leader).carrying_rnf);
                assert_eq!(moved.spent_fp, bill * 2);
                assert_eq!(moved.allowance.spent_half_cp(), 6);
                let member = own
                    .occupancy
                    .members
                    .iter()
                    .find(|m| m.id == moved.front)
                    .unwrap();
                assert_eq!(member.hex, "C3820");
                assert_eq!(member.occupant.position, OffRoute);
                for (group, count, bp) in [(moved.lights, lights, 16), (moved.mediums, mediums, 12)]
                {
                    assert_eq!(group.is_some(), count > 0);
                    if let Some(g) = group {
                        assert_eq!(g.allowance.spent_half_cp(), 6);
                        assert_eq!(g.stage.half_bp(), bp);
                    }
                }
                let fp = own.fuel.unwrap();
                assert_eq!(fp.parent, carrier);
                assert_eq!(fp.points, if fuel == minimum { 0 } else { 16 - bill });
                let stock = cw.ammunition.unwrap();
                assert_eq!(stock.personal, ammo.personal);
                assert_eq!(stock.lights, ammo.lights);
                assert_eq!(stock.clock, cw.board.clock);
                assert_eq!(stock.hex(leader), "C3820");
                assert_eq!(stock.hex(waiting), "C3821");
                for l in stock.lights.unwrap() {
                    assert_eq!(stock.hex(l.parent), own.hex(carrier).unwrap());
                }

                let inquiry = host.reaction().unwrap();
                assert_eq!(
                    (inquiry.responding, inquiry.at, inquiry.entered),
                    (Axis, "C3920", "C3820")
                );
                assert_eq!(inquiry.leader, moved);
                assert_eq!(inquiry.commands, paid.prefix.commands);
                assert_eq!(
                    FullClock::replay(paid.prefix.combat.position.prefix.rules, inquiry.history)
                        .unwrap(),
                    paid.prefix.terminal
                );
                assert_eq!(inquiry.attached_ix.attached_to, Some(inquiry.division.name));
                let foot = axis.board.axis.unwrap().foot.unwrap();
                let stayed = fuel == minimum;
                assert_eq!(foot.allowance.spent_half_cp(), if stayed { 0 } else { 2 });
                assert_eq!(inquiry.adjacent_vi, stayed.then_some(foot));
                let mut expected = vec![Answer {
                    front: "s02-r03-c05",
                    projects: true,
                }];
                if stayed {
                    expected.push(Answer {
                        front: foot.front,
                        projects: true,
                    });
                }
                assert_eq!(cw.answers, expected);
            }
        }
    }
}

#[test]
fn uncertainty_or_possible_surrender_cannot_buy_a_control_answer() {
    let opening = deploy(SPLIT);
    let f = loads(35);
    let mut broken = STATIONARY;
    broken.initial_cohesion = -26;
    let mut pasta = STATIONARY;
    pasta.stores_access = Access::AttachedOnly;
    pasta.initial_cohesion = -9;
    for (manifest, division, projection) in [
        (STATIONARY, Some(0), Projection::Unknown),
        (STATIONARY, None, Projection::Escarpment),
        (STATIONARY, Some(-26), Projection::CannotEnter),
        (broken, Some(0), Projection::BorderAndMayEnter),
        (pasta, Some(0), Projection::Escarpment),
    ] {
        let combat = settle(
            opening
                .open_funded(&f, manifest, Issue::Screen, AntiArmor, Commonwealth)
                .unwrap(),
        );
        let facts = Terrain {
            projection,
            division_cohesion: division,
            ..BORDER
        };
        let mut host = open(&combat, facts);
        let baseline = open(&combat, facts);
        let evidence = attempt(&mut host, ARMED);
        assert!(host.finding().unwrap().vi_adjacent);
        if manifest != STATIONARY {
            assert!(!host.view(Axis).board.axis.unwrap().foot.unwrap().mobile());
        }
        assert_eq!(host.settle(&host.save(), evidence), Ok(Unresolved));
        let saved = host.save();
        host.restore(&saved).unwrap();
        assert!(host.reaction().is_none());
        for side in [Axis, Commonwealth] {
            assert!(host.seat(side).is_none());
            assert_eq!(host.view(side), baseline.view(side));
            assert!(host.view(side).answers.is_empty());
        }
    }
}

#[test]
fn only_the_original_attempt_and_complete_clearance_can_settle_once() {
    let opening = deploy(SPLIT);
    let f = loads(35);
    let combat = funded(&opening, &f, Issue::Screen, BothClose);
    let mut host = open(&combat, BORDER);
    let initial = host.save();
    let evidence = attempt(&mut host, ARMED);
    let submitted = host.save();
    assert_eq!(host.settle(&initial, evidence), Err(Error::ReplayMismatch));
    for change in 0..8 {
        let mut invalid = evidence;
        match change {
            0 => invalid.order.parent = Rnf,
            1 => invalid.order.occupancy_revision += 1,
            2 => invalid.order.revision -= 1,
            3 => invalid.occupancy = false,
            4 => invalid.traffic = false,
            5 => invalid.eligible = false,
            6 => invalid.first_line_access = false,
            _ => invalid.complete = false,
        }
        let error = if change < 3 {
            Error::WrongWindow
        } else {
            Error::Unconfirmed
        };
        assert_eq!(host.settle(&submitted, invalid), Err(error));
        assert_eq!(host.save(), submitted);
        assert!(host.reaction().is_none());
        assert!(host.view(Commonwealth).answers.is_empty());
    }
    let mut altered = submitted.clone();
    altered.attempt.as_mut().unwrap().0 = Axis;
    assert_eq!(host.settle(&altered, evidence), Err(Error::ReplayMismatch));
    assert_eq!(host.settle(&submitted, evidence), Ok(ReactionPending));
    let paid = host.save();
    for change in 0..8 {
        let mut edited = paid.clone();
        match change {
            0 => edited.clearance = None,
            1 => edited.clearance.as_mut().unwrap().first_line_access = false,
            2 => edited.clearance.as_mut().unwrap().order.parent = Rnf,
            3 => edited.attempt.as_mut().unwrap().0 = Axis,
            4 => edited
                .prefix
                .combat
                .position
                .ammunition
                .as_mut()
                .unwrap()
                .events
                .clear(),
            5 => edited.prefix.combat.position.prefix.physical = None,
            6 => edited.prefix.commands.clear(),
            _ => edited.facts.projection = Projection::Escarpment,
        }
        assert!(host.restore(&edited).is_none());
        assert_eq!(host.save(), paid);
    }
    host.restore(&paid).unwrap();
    assert_eq!(
        host.reaction().unwrap().leader.front,
        host.view(Commonwealth)
            .board
            .commonwealth
            .unwrap()
            .rha
            .front
    );
}

#[test]
fn changing_private_fuel_and_issue_leaves_the_same_axis_observation() {
    let opening = deploy(SPLIT);
    let short = loads(24);
    let full = loads(35);
    let a = funded(&opening, &short, Issue::Screen, AntiArmor);
    let b = funded(&opening, &full, Issue::Screen, BothClose);
    let mut low = open(&a, BORDER);
    let mut high = open(&b, BORDER);
    for host in [&mut low, &mut high] {
        let clearance = attempt(host, ARMED);
        assert_eq!(clearance.order.parent, Rha);
        assert_eq!(host.settle(&host.save(), clearance), Ok(ReactionPending));
        host.restore(&host.save()).unwrap();
    }
    assert_eq!(low.view(Axis), high.view(Axis));
    let low = low.view(Commonwealth);
    let high = high.view(Commonwealth);
    assert_eq!(low.answers, high.answers);
    assert_ne!(low.ammunition, high.ammunition);
    assert_eq!(low.board.commonwealth.unwrap().fuel.unwrap().points, 0);
    assert_eq!(high.board.commonwealth.unwrap().fuel.unwrap().points, 10);
}
