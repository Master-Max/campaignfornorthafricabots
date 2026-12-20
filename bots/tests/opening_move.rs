//! Full §64, engine/fixtures/opening-stack.md and opening-funding.md.
#[path = "opening_move/ammo.rs"]
mod ammo;
#[path = "../examples/opening_move.rs"]
mod demo;
#[path = "opening_move/frontier.rs"]
mod frontier;
#[path = "opening_move/repeat.rs"]
mod repeat;
#[path = "opening_move/stage.rs"]
mod stage;
#[path = "opening_move/tanks.rs"]
mod tanks;

use cna_engine::{
    allowance::{Action, Allowance},
    full_clock::{FullClock, Input, Required, Work},
    occupancy::Member,
    opening_move::{
        Approach::{Bypass, Track},
        Error, Facts, NoDraw,
        Parent::{Rha, Rnf},
        Record, Reject, TruckFinding,
    },
    setup::{libyan_deployment as libya, strength::Duty, tank_command::Reading, Placement, Setup},
    stacking::{
        Occupant,
        Position::{OffRoute, OnRoute},
        Unit,
    },
    trucks::Truck::{Light, Medium},
    Side::{self, Axis, Commonwealth},
};
use demo::{
    facts,
    handoff::{Continuity, Provision, Run, Saved},
    points,
    policy::{self, DeploymentGoal, Focus, Goal},
    DutyGoal, Opening,
};

const BOTH: Goal = Goal {
    try_both: true,
    priority: Rha,
    allow_bypass: true,
    keep_fp: 0,
};
const GUNS: Goal = Goal {
    try_both: false,
    ..BOTH
};
const INFANTRY: Goal = Goal {
    priority: Rnf,
    ..GUNS
};

const KEEP: DeploymentGoal = DeploymentGoal {
    minimum_third_toe: 15,
    seek_foot: true,
};
const SPLIT: DeploymentGoal = DeploymentGoal {
    minimum_third_toe: 10,
    seek_foot: true,
};

fn mounted() -> Opening {
    deploy(KEEP)
}

fn deploy(goal: DeploymentGoal) -> Opening {
    Opening::prepare(
        points(5, 5),
        DutyGoal::Lift {
            keep_empty: points(5, 2),
        },
        goal,
        Reading::RetainXxi,
        Continuity::UNCHANGED,
    )
    .unwrap()
}

// One shot per opportunity, including the cases where the bot abstains.
fn practice(opening: &Opening, f: Facts, goal: Goal) -> Option<Record> {
    let mut host = opening.open(f.clone(), Provision::EMPTY).unwrap();
    let mut clock = host.initial_clock();
    assert!(host.seat(&mut clock, Axis).is_none());
    let seat = host.seat(&mut clock, Commonwealth).unwrap();
    let before = seat.view().clone();
    let result = policy::act(seat, goal).unwrap();
    let seat = host.seat(&mut clock, Commonwealth).unwrap();
    if let Some(receipt) = result {
        assert_eq!(seat.view(), &receipt.after);
        assert!(receipt.after.closed);
        assert_eq!(policy::choose(seat.view(), BOTH), None);
        assert_eq!(clock.view().required, Required::Joint(Work::Breakdown));
        let record = host.record().unwrap();
        assert_eq!(record.before, before);
        assert_eq!(record.receipt, receipt);
        assert_eq!(record.departures.len(), 1 + usize::from(record.order.both));
        assert_eq!(
            host.restore(&host.save(&clock).unwrap(), &clock).unwrap().1,
            clock
        );
        Some(record.clone())
    } else {
        assert_eq!(seat.view(), &before);
        assert_eq!(clock, host.initial_clock());
        assert!(matches!(
            clock.view().required,
            Required::Host(Work::Movement { .. })
        ));
        assert_no_stop(&mut host, &mut clock);
        None
    }
}

fn traffic(count: usize) -> Vec<Member> {
    (0..count)
        .map(|i| Member {
            id: format!("friendly-{i}"),
            hex: "C3821".into(),
            occupant: Occupant {
                unit: Unit::Battalion,
                position: if i < 5 { OnRoute } else { OffRoute },
            },
        })
        .collect()
}

#[test]
fn joint_track_stop_charges_every_truck_and_six_guns_once() {
    let start = mounted();
    assert!(start
        .open(facts(Rnf, 11, 6), Provision::EMPTY)
        .unwrap()
        .prefix()
        .steps
        .iter()
        .any(|(_, i)| *i == Input::Complete(Work::OpeningMaintenanceProhibited)));
    let r = practice(&start, facts(Rnf, 11, 6), BOTH).unwrap();
    assert_eq!(
        (r.order.first, r.order.both, r.order.approach),
        (Rha, true, Track)
    );
    assert_eq!(
        (r.before.hex(Rnf), r.before.hex(Rha)),
        (Some("C3721"), Some("C3721"))
    );
    assert_eq!(r.before.fuel.unwrap().points, 19);
    let v = &r.receipt.after;
    assert_eq!((v.hex(Rnf), v.hex(Rha)), (Some("C3821"), Some("C3821")));
    assert_eq!(v.occupancy.members.len(), 2);
    assert_eq!(v.rnf.assigned, points(5, 5));
    assert_eq!(v.rnf.carrying_rnf, points(0, 3));
    assert_eq!(
        (v.rha.spent_fp, v.rnf.spent_fp, r.receipt.spent_fp),
        (6, 10, 16)
    );
    assert_eq!((v.fuel.unwrap().points, v.water.points), (3, 2));
    assert_eq!(v.water, r.before.water);
    assert_eq!((v.rnf.water_required, v.rha.water_required), (11, 6));
    assert_eq!(
        (
            v.rnf.allowance.remaining_half_cp(),
            v.rha.allowance.remaining_half_cp()
        ),
        (38, 28)
    );
    assert_eq!((v.rha.lights, v.rha.mediums), (None, None));
    for (group, bp) in [(v.rnf.lights.unwrap(), 6), (v.rnf.mediums.unwrap(), 4)] {
        assert_eq!(group.stage.mobile(), 5);
        assert_eq!(group.stage.half_bp(), bp);
        assert_eq!(group.allowance.spent_half_cp(), 2);
    }
}

#[test]
fn split_reverses_departures_and_respects_passenger_capacity() {
    let lift = DutyGoal::Lift {
        keep_empty: points(0, 0),
    };
    assert!(Opening::prepare(
        points(0, 2),
        lift,
        KEEP,
        Reading::RetainXxi,
        Continuity::UNCHANGED
    )
    .is_none());
    assert!(Opening::prepare(
        points(5, 0),
        lift,
        KEEP,
        Reading::RetainXxi,
        Continuity::UNCHANGED
    )
    .is_none());
    let split = Opening::prepare(
        points(0, 3),
        lift,
        KEEP,
        Reading::RetainXxi,
        Continuity::UNCHANGED,
    )
    .unwrap();
    assert_eq!(
        split.duties(),
        [(Commonwealth, Duty::CarryRnf(points(0, 3)))]
    );
    let r = practice(&split, facts(Rha, 4, 13), BOTH).unwrap();
    assert_eq!((r.order.first, r.order.both), (Rnf, true));
    let v = &r.receipt.after;
    assert_eq!((v.rnf.spent_fp, v.rha.spent_fp), (3, 13));
    assert_eq!(v.rha.assigned, points(5, 2));
    assert_eq!(v.fuel.unwrap().points, 3);
    assert_eq!(v.hex(v.water.parent), Some("C3821"));
    let mixed = Opening::prepare(
        points(2, 2),
        lift,
        KEEP,
        Reading::RetainXxi,
        Continuity::UNCHANGED,
    )
    .unwrap();
    let r = practice(&mixed, facts(Rha, 5, 12), BOTH).unwrap();
    assert_eq!(r.receipt.after.rnf.carrying_rnf, points(2, 2));
    assert_eq!(r.receipt.spent_fp, 16);
    // A full lift that leaves too few Lights for the certified loads
    // cannot turn passenger places into extra supply capacity.
    let mixed = Opening::prepare(
        points(4, 1),
        lift,
        KEEP,
        Reading::RetainXxi,
        Continuity::UNCHANGED,
    )
    .unwrap();
    assert_eq!(
        mixed.duties(),
        [(Commonwealth, Duty::CarryRnf(points(4, 1)))]
    );
    assert!(matches!(
        mixed.open(facts(Rha, 6, 11), Provision::EMPTY),
        Err(Error::InvalidSetup)
    ));
}

#[test]
fn track_and_clear_limits_apply_at_each_stop() {
    let start = mounted();
    for (n, approach, cp, pos) in [(4, Track, 2, OnRoute), (5, Bypass, 4, OffRoute)] {
        let mut f = facts(Rnf, 1, 6);
        f.destination = traffic(n);
        let r = practice(&start, f, GUNS).unwrap();
        assert_eq!(r.order.approach, approach);
        let v = &r.receipt.after;
        assert_eq!(v.hex(Rnf), Some("C3721"));
        assert_eq!(v.hex(Rha), Some("C3821"));
        assert_eq!(v.rnf, r.before.rnf);
        assert_eq!(v.rha.allowance.spent_half_cp(), cp);
        assert_eq!(
            v.occupancy
                .members
                .iter()
                .find(|m| m.id == v.rha.front)
                .unwrap()
                .occupant
                .position,
            pos
        );
        assert_eq!((v.fuel.unwrap().points, v.water.points), (13, 12));
        assert_eq!(v.hex(v.fuel.unwrap().parent), Some("C3721"));
    }
    let mut f = facts(Rnf, 11, 6);
    f.destination = traffic(4);
    let joint = practice(&start, f.clone(), BOTH).unwrap();
    assert_eq!((joint.order.both, joint.order.approach), (true, Bypass));
    let v = &joint.receipt.after;
    assert_eq!(v.rnf.lights.unwrap().stage.half_bp(), 10);
    assert_eq!(v.rnf.mediums.unwrap().stage.half_bp(), 8);
    assert_eq!(joint.departures[1].receipt.destination.points, 6);
    let track_only = Goal {
        allow_bypass: false,
        ..BOTH
    };
    let single = practice(&start, f.clone(), track_only).unwrap();
    assert_eq!((single.order.both, single.order.approach), (false, Track));
    f.destination = traffic(5);
    assert!(practice(&start, f.clone(), track_only).is_none());
    f.destination = traffic(6);
    assert!(practice(&start, f, BOTH).is_none());
}

#[test]
fn issued_water_actual_fuel_and_eligibility_constrain_the_priority_goal() {
    let start = mounted();
    let mut f = facts(Rnf, 1, 5);
    f.loads.water.points = 6;
    assert!(practice(&start, f, BOTH).is_none());
    let mut f = facts(Rnf, 11, 6);
    f.loads.fuel.as_mut().unwrap().points = 16; // 15 after IV
    let r = practice(&start, f.clone(), BOTH).unwrap();
    assert_eq!(
        (
            r.order.first,
            r.order.both,
            r.receipt.after.fuel.unwrap().points
        ),
        (Rha, false, 9)
    );
    f.loads.fuel.as_mut().unwrap().points = 5;
    assert!(practice(&start, f, BOTH).is_none());
    let mut f = facts(Rnf, 11, 6);
    f.rnf_eligible = false;
    let r = practice(&start, f.clone(), BOTH).unwrap();
    assert_eq!((r.order.first, r.order.both), (Rha, false));
    f.rha_eligible = false;
    assert!(practice(&start, f, BOTH).is_none());
    let mut blocked = facts(Rnf, 11, 6);
    blocked.clear = false;
    assert!(matches!(
        start.open(blocked, Provision::EMPTY),
        Err(Error::InvalidSetup)
    ));
}

#[test]
fn dry_foot_within_cpa_and_even_one_empty_truck_have_different_limits() {
    let foot = Opening::prepare(
        points(0, 0),
        DutyGoal::Foot,
        KEEP,
        Reading::RetainXxi,
        Continuity::UNCHANGED,
    )
    .unwrap();
    let mut together = facts(Rha, 1, 16);
    together.destination = traffic(4);
    let r = practice(&foot, together, BOTH).unwrap();
    assert_eq!(
        (r.order.first, r.order.both, r.order.approach),
        (Rha, true, Track)
    );
    assert_eq!(r.departures[0].receipt.destination.route_halves, Some(10));
    assert_eq!(r.departures[1].receipt.destination.points, 6);
    let mut f = facts(Rha, 0, 0);
    f.destination = traffic(5);
    f.loads.fuel = None;
    f.loads.water.points = 0;
    let prior = Allowance::new(1, 8, 0).unwrap();
    f.prior_foot = Some(prior.spend(Action::OwnVoluntaryMove, 14).unwrap());
    let r = practice(&foot, f.clone(), INFANTRY).unwrap();
    assert_eq!((r.order.approach, r.receipt.spent_fp), (Track, 0));
    let v = &r.receipt.after;
    assert_eq!(
        (v.rnf.allowance.remaining_half_cp(), v.rnf.water_issued),
        (0, 0)
    );
    assert_eq!(v.rha, r.before.rha);
    f.prior_foot = Some(prior.spend(Action::OwnVoluntaryMove, 16).unwrap());
    assert!(practice(&foot, f, INFANTRY).is_none());

    let one = Opening::prepare(
        points(1, 0),
        DutyGoal::Foot,
        KEEP,
        Reading::RetainXxi,
        Continuity::UNCHANGED,
    )
    .unwrap();
    let mut f = facts(Rha, 2, 0);
    f.destination = traffic(5);
    let r = practice(&one, f, INFANTRY).unwrap();
    assert_eq!((r.order.approach, r.receipt.spent_fp), (Bypass, 1));
    assert_eq!(r.receipt.after.rnf.lights.unwrap().stage.half_bp(), 10);
}

#[test]
fn a_carrier_first_order_fails_atomically_without_retry() {
    let opening = mounted();
    let mut host = opening.open(facts(Rnf, 11, 6), Provision::EMPTY).unwrap();
    let mut clock = host.initial_clock();
    let mut seat = host.seat(&mut clock, Commonwealth).unwrap();
    let before = seat.view().clone();
    let mut wrong = policy::choose(&before, BOTH).unwrap();
    wrong.first = Rnf;
    assert_eq!(seat.submit(wrong), Err(Reject));
    assert_eq!(*seat.view(), before);
    assert_eq!(clock, host.initial_clock());
    assert_no_stop(&mut host, &mut clock);
}

#[test]
fn replay_uses_saved_commands_and_independent_host_evidence() {
    let start = mounted();
    let f = facts(Rnf, 11, 6);
    let r = practice(&start, f.clone(), BOTH).unwrap();
    let changed = Goal { keep_fp: 4, ..BOTH };
    let other = practice(&start, f.clone(), changed).unwrap();
    assert!(!other.order.both);
    assert_ne!(r.order, other.order);
    assert_eq!(practice(&start, f.clone(), BOTH).unwrap(), r);
    let mut host = start.open(f, Provision::EMPTY).unwrap();
    let mut clock = host.initial_clock();
    policy::act(host.seat(&mut clock, Commonwealth).unwrap(), BOTH)
        .unwrap()
        .unwrap();
    let saved = host.save(&clock).unwrap();
    assert_eq!(saved.journal.movement, r);
    assert!(host.restore(&saved, &clock).is_some());
    for change in 0..5 {
        let mut altered = saved.clone();
        match change {
            0 => altered.journal.movement.facts.loads.water.points = 21,
            1 => altered.journal.movement.facts.rha_eligible = false,
            2 => altered.prefix.duties[0].1 = Duty::Empty,
            3 => {
                altered.prefix.steps.pop();
            }
            _ => altered.journal.movement = other.clone(),
        }
        assert!(host.restore(&altered, &clock).is_none());
    }
}

fn assert_no_stop(host: &mut Run<'_>, clock: &mut FullClock) {
    let before = *clock;
    for side in [Axis, Commonwealth] {
        assert!(host.breakdown_view(clock, side).is_none());
        assert_eq!(
            host.confirm_breakdown(clock, side, before.view().revision, true),
            Err(Error::WrongWindow)
        );
    }
    assert_eq!(*clock, before);
    assert!(host.journal().is_none());
}

// Opening-response and opening-bypass. Run the actual departure policy
// afresh for each seal order. Only the host handles confirmations and replay.
fn settle(opening: &Opening, f: Facts, goal: Goal, first: Side) -> (Saved, FullClock, Run<'_>) {
    let mut host = opening.open(f.clone(), Provision::EMPTY).unwrap();
    let mut clock = host.initial_clock();
    let mut expected = policy::act(host.seat(&mut clock, Commonwealth).unwrap(), goal)
        .unwrap()
        .unwrap()
        .after;
    let pending = clock.view();
    assert_eq!(pending.required, Required::Joint(Work::Breakdown));
    let revision = pending.revision;

    for count in 0..=2 {
        let saved = host.save(&clock).unwrap();
        let journal = &saved.journal;
        assert_eq!(journal.seals.len(), count);
        let (mut recovered, mut end) = host.restore(&saved, &clock).unwrap();
        assert_eq!(end, clock);
        for side in [Axis, Commonwealth] {
            let live = host.breakdown_view(&clock, side).unwrap();
            assert_eq!(live, recovered.breakdown_view(&end, side).unwrap());
            assert_eq!(live.clock, clock.view());
            if side == Axis {
                assert_eq!((live.own, live.trucks), (None, None));
                let axis = recovered.observe(&mut end, Axis).unwrap();
                let owned = policy::inspect(&axis, Focus::Independent);
                assert_eq!(
                    owned.len(),
                    if count == 2 {
                        axis.map[0].fronts.len()
                    } else {
                        0
                    }
                );
            } else {
                // H.2 must never charge H.1 a second time, move a truck,
                // change its duty or consume additional CP, fuel or water.
                expected.revision = live.clock.revision;
                assert_eq!(live.own, Some(&expected));
                assert_eq!(live.trucks.is_some(), count == 2);
                assert_eq!(
                    live.trucks,
                    journal.settlement.as_ref().map(|s| s.trucks.as_slice())
                );
                assert_eq!(policy::choose(live.own.unwrap(), BOTH), None);
            }
        }
        if count == 2 {
            assert_eq!(clock.view().required, Required::Joint(Work::Position));
            assert_eq!(clock.view().revision, revision + 1);
            assert_eq!(
                journal.seals,
                [first, first.other()].map(|s| (revision, Input::Seal(s, Work::Breakdown)))
            );
            break;
        }
        assert_eq!(clock.view(), pending);
        assert!(journal.settlement.is_none());
        let side = if count == 0 { first } else { first.other() };
        assert_eq!(
            recovered.confirm_breakdown(&mut end, side, revision, false),
            Err(Error::Unconfirmed)
        );
        assert_eq!(end, clock);
        assert_eq!(recovered.journal(), Some(journal));
        if count == 1 {
            // Public clocks match even when the private first seal is missing or swapped.
            let mut changed = saved.clone();
            changed.journal.seals[0].1 = Input::Seal(side, Work::Breakdown);
            assert!(host.restore(&changed, &clock).is_none());
            changed.journal.seals.clear();
            assert!(host.restore(&changed, &clock).is_none());
            assert_eq!(
                recovered.confirm_breakdown(&mut end, first, revision, true),
                Err(Error::WrongWindow)
            );
        }
        recovered
            .confirm_breakdown(&mut end, side, revision, true)
            .unwrap();
        host.confirm_breakdown(&mut clock, side, revision, true)
            .unwrap();
        assert_eq!(end, clock);
        assert_eq!(recovered.journal(), host.journal());
    }
    (host.save(&clock).unwrap(), clock, host)
}

#[test]
fn both_seal_orders_preserve_track_and_bypass_balances_without_draws() {
    let start = mounted();
    for (route, reason, light, medium) in [
        (Track, NoDraw::AtMostThree, 6, 4),
        (Bypass, NoDraw::BelowTable, 10, 8),
    ] {
        let mut f = facts(Rnf, 11, 6);
        if route == Bypass {
            // Four battalions and ten stationary convoy points fill the track.
            f.destination = traffic(5);
            f.destination[4].occupant.unit = Unit::Convoy(10);
        }
        let (saved, clock, retained) = settle(&start, f.clone(), BOTH, Axis);
        let (other_saved, other, _) = settle(&start, f.clone(), BOTH, Commonwealth);
        assert_eq!(clock, other);
        assert!(retained.restore(&other_saved, &other).is_none());
        let (a, b) = (&saved.journal, &other_saved.journal);
        assert_ne!(a.seals, b.seals);
        assert_eq!(a.movement, b.movement);
        assert_eq!(a.settlement, b.settlement);
        assert_eq!(a.movement.order.approach, route);
        assert!(a.movement.order.both);
        let result = a.settlement.as_ref().unwrap();
        assert_eq!(
            result.trucks,
            [(Light, light), (Medium, medium)].map(|(size, half_bp)| TruckFinding {
                parent: Rnf,
                size,
                points: 5,
                half_bp,
                reason,
            })
        );
        assert_eq!(
            (result.after.fuel.unwrap().points, result.after.water.points),
            (3, 2)
        );

        let mut corrupt = saved.clone();
        corrupt.journal.settlement.as_mut().unwrap().trucks[0].half_bp += 2;
        assert!(retained.restore(&corrupt, &clock).is_none());
        let mut corrupt = saved;
        corrupt
            .journal
            .settlement
            .as_mut()
            .unwrap()
            .after
            .water
            .points += 1;
        assert!(retained.restore(&corrupt, &clock).is_none());
    }
}

#[test]
fn guns_alone_distinguish_a_settled_empty_report_from_one_empty_light() {
    for lights in [0, 1] {
        let start = Opening::prepare(
            points(5 - lights, 5),
            DutyGoal::Foot,
            KEEP,
            Reading::RetainXxi,
            Continuity::UNCHANGED,
        )
        .unwrap();
        let mut f = facts(Rnf, 11 - lights, 6 + lights);
        f.destination = traffic(5);
        let (saved, _, _) = settle(&start, f, GUNS, Commonwealth);
        let journal = saved.journal;
        let result = journal.settlement.unwrap();
        assert_eq!(result.after.rnf, journal.movement.before.rnf);
        assert_eq!(result.after.rha.spent_fp, u32::from(6 + lights));
        if lights == 0 {
            assert!(result.trucks.is_empty());
        } else {
            assert_eq!(
                result.trucks,
                [TruckFinding {
                    parent: Rha,
                    size: Light,
                    points: 1,
                    half_bp: 10,
                    reason: NoDraw::BelowTable,
                }]
            );
        }
    }
}

#[test]
fn position_inventory_keeps_one_counter_nested_parents_and_the_tank_assignment() {
    use Focus::*;
    let start = mounted();
    let f = facts(Rnf, 11, 6);
    let (saved, terminal, retained) = settle(&start, f.clone(), BOTH, Axis);

    let (mut host, mut clock) = retained.restore(&saved, &terminal).unwrap();
    let axis = host.observe(&mut clock, Axis).unwrap();
    let inspect = |goal| policy::inspect(&axis, goal);
    let independent = inspect(Independent);
    let [division] = independent.as_slice() else {
        panic!("expected one division")
    };
    assert_eq!(division.front(), Some("s02-r03-c05"));
    assert_eq!(division.attached_to, None);
    let guns = inspect(Guns);
    assert_eq!(
        guns.iter()
            .map(|r| (r.front().unwrap(), r.deployed_toe.unwrap()))
            .collect::<Vec<_>>(),
        [("s02-r03-c06", 1), ("s02-r03-c07", 1), ("s02-r04-c04", 12)]
    );
    assert!(guns.iter().all(|r| r.attached_to == Some(division.name)));
    assert_eq!(division.label, guns[2].label); // "2 Libyan" is not a unique identifier
    let infantry = inspect(InfantryBattalions);
    assert_eq!(
        infantry
            .iter()
            .map(|r| r.front().unwrap())
            .collect::<Vec<_>>(),
        [
            "s02-r03-c08",
            "s02-r03-c09",
            "s02-r03-c10",
            "s02-r04-c01",
            "s02-r04-c02",
            "s02-r04-c03"
        ]
    );
    for (i, r) in infantry.iter().enumerate() {
        assert_eq!(r.deployed_toe, Some(5));
        assert_eq!(r.attached_to, Some(guns[i / 3].name));
        assert_eq!(r.formation, r.attached_to);
    }
    assert_eq!(infantry[1].label, Some("VI/3L")); // still attached
    let armor = inspect(Armor);
    assert_eq!(armor.len(), 1);
    let tank = armor[0];
    assert_eq!(
        (tank.front(), tank.deployed_toe),
        (Some("s02-r06-c10"), Some(9))
    );
    assert_eq!(
        (tank.formation, tank.attached_to),
        (Some("Trvli/LTC"), Some(division.name))
    );
    assert!(tank.source.contains("+catalog+"));
    let setup = Setup::opening().unwrap();
    let other = setup.seat(Commonwealth);
    for r in independent
        .iter()
        .chain(&guns)
        .chain(&infantry)
        .chain(&armor)
    {
        let id = r.front().unwrap();
        assert_ne!(id, "s02-r02-c06"); // Sibille's regimental HQ, not Pescatori
        assert!(other.find(id).is_err());
    }
    let cw = host.observe(&mut clock, Commonwealth).unwrap();
    assert!(policy::inspect(&cw, Independent).is_empty());
    assert_eq!(host.journal(), Some(&saved.journal));
    assert_eq!(clock, terminal);
}

#[test]
fn third_regiment_strength_has_priority_over_a_separate_foot_counter() {
    use libya::{Choice::*, Error as E, Ledger, Order};
    let setup = Setup::opening().unwrap();
    let mut ledger = Ledger::opening(&setup).unwrap();
    assert!(matches!(ledger.seat(Commonwealth), Err(E::Unavailable)));
    let mut axis = ledger.seat(Axis).unwrap();
    let draft = axis.view().clone();
    for (minimum_third_toe, seek_foot, expected) in [
        (16, true, None),
        (15, true, Some(Intact)),
        (11, true, Some(Intact)),
        (10, true, Some(SeparateViOnFoot)),
        (10, false, Some(Intact)),
    ] {
        let goal = DeploymentGoal {
            minimum_third_toe,
            seek_foot,
        };
        assert_eq!(
            policy::deployment(axis.view(), goal),
            expected.map(|choice| Order {
                choice,
                revision: 0
            })
        );
    }
    let split = policy::deployment(axis.view(), SPLIT).unwrap();
    assert_eq!(
        axis.submit(Order {
            revision: 1,
            ..split
        }),
        Err(E::Stale)
    );
    assert_eq!(axis.view(), &draft);
    policy::deploy(axis, KEEP).unwrap();
    let mut axis = ledger.seat(Axis).unwrap();
    let sealed = axis.view().clone();
    assert_eq!(policy::deployment(axis.view(), SPLIT), None);
    assert_eq!(axis.submit(split), Err(E::Stale));
    assert_eq!(
        axis.submit(Order {
            revision: 1,
            ..split
        }),
        Err(E::Finalized)
    );
    assert_eq!(axis.view(), &sealed);
    assert_eq!(ledger.journal().len(), 1);
    assert!(ledger.completed().unwrap().separate_foot().is_none());
}

#[test]
fn missing_or_altered_setup_and_unconfirmed_intervening_work_block_the_join() {
    let opening = deploy(SPLIT);
    let (saved, terminal, retained) = settle(&opening, facts(Rnf, 11, 6), BOTH, Axis);
    let prefix = &saved.prefix;
    for change in 0..9 {
        let mut bad = prefix.clone();
        match change {
            0 => bad.deployment.clear(),
            1 => bad.deployment.push(bad.deployment[0]),
            2 => bad.deployment[0].0 = Commonwealth,
            3 => bad.deployment[0].1.revision = 1,
            4 => bad.deployment[0].1.choice = libya::Choice::Intact,
            5 => bad.frozen.roster[0].deployed_toe = None,
            6 => bad
                .steps
                .retain(|(_, i)| *i != Input::Seal(Axis, Work::Reorganization)),
            7 => bad
                .steps
                .retain(|(_, i)| *i != Input::Complete(Work::MissionCompletion)),
            _ => bad.duties.clear(),
        }
        assert!(
            retained
                .restore(
                    &Saved {
                        prefix: bad,
                        ..saved.clone()
                    },
                    &terminal
                )
                .is_none(),
            "change {change}"
        );
    }
    for continuity in [
        Continuity {
            organization_preserved: false,
            ..Continuity::UNCHANGED
        },
        Continuity {
            locations_and_trucks_preserved: false,
            ..Continuity::UNCHANGED
        },
        Continuity {
            no_attrition_or_air_losses: false,
            ..Continuity::UNCHANGED
        },
        Continuity {
            other_forces_unchanged: false,
            ..Continuity::UNCHANGED
        },
    ] {
        assert!(Opening::prepare(
            points(5, 5),
            DutyGoal::Foot,
            SPLIT,
            Reading::RetainXxi,
            continuity
        )
        .is_none());
        let mut bad = prefix.clone();
        bad.continuity = continuity;
        assert!(retained
            .restore(
                &Saved {
                    prefix: bad,
                    ..saved.clone()
                },
                &terminal
            )
            .is_none());
    }
}

#[test]
fn sealed_opening_cannot_be_replaced_by_a_different_clock_or_city_plan() {
    let opening = deploy(SPLIT);
    let mut run = opening.open(facts(Rnf, 11, 6), Provision::EMPTY).unwrap();
    let prefix = run.prefix().clone();
    let mut other_rules = prefix.rules;
    other_rules.reaction = cna_engine::full_clock::Reaction::PrintedA;
    let mut other_clock = FullClock::replay(other_rules, &prefix.steps).unwrap();
    assert!(run.seat(&mut other_clock, Commonwealth).is_none());
    assert!(run.observe(&mut other_clock, Axis).is_none());
    assert_eq!(
        run.initial_clock(),
        FullClock::replay(prefix.rules, &prefix.steps).unwrap()
    );

    let mut separate_setup = Setup::opening().unwrap();
    let id = "s05-r05-c11";
    separate_setup
        .city_planner(Commonwealth)
        .propose(id, "E3613")
        .unwrap();
    assert_eq!(
        separate_setup.seat(Commonwealth).proposed_city(id),
        Ok(Some("E3613"))
    );
    assert_eq!(opening.printed(Commonwealth).proposed_city(id), Ok(None));
    let mut clock = run.initial_clock();
    policy::act(run.seat(&mut clock, Commonwealth).unwrap(), BOTH)
        .unwrap()
        .unwrap();
    let (restored, _) = run.restore(&run.save(&clock).unwrap(), &clock).unwrap();
    assert_eq!(restored.prefix(), &prefix);
    assert_eq!(opening.printed(Commonwealth).proposed_city(id), Ok(None));
}

#[test]
fn both_deployments_follow_the_same_clock_and_only_map_fronts_cross_seats() {
    const DIV: &str = "s02-r03-c05";
    const VI: &str = "s02-r03-c09";
    const RNF: &str = "s07-r06-c15";
    const RHA: &str = "s07-r04-c08";
    for (goal, split) in [(KEEP, false), (SPLIT, true)] {
        for (move_goal, first) in [(GUNS, Commonwealth), (BOTH, Axis)] {
            let opening = deploy(goal);
            let f = facts(Rnf, 11, 6);
            let mut host = opening.open(f.clone(), Provision::EMPTY).unwrap();
            let prefix = host.prefix().clone();
            let mut clock = host.initial_clock();
            let mut expected = vec![DIV];
            if split {
                expected.push(VI);
            }
            for phase in 0..=3 {
                let position = phase == 3;
                let axis = host.observe(&mut clock, Axis).unwrap();
                let map = axis.map.clone();
                assert_eq!(map.len(), 3);
                assert_eq!((map[0].hex, &map[0].fronts), ("C3920", &expected));
                assert_eq!((map[1].hex, map[2].hex), ("C3721", "C3821"));
                let (here, there) = if phase == 0 {
                    (vec![RNF, RHA], vec![])
                } else if move_goal.try_both {
                    (vec![], vec![RNF, RHA])
                } else {
                    (vec![RNF], vec![RHA])
                };
                assert_eq!(map[1].fronts, here);
                assert_eq!(map[2].fronts, there);
                assert_eq!(
                    (axis.commonwealth.as_ref(), axis.receipt, axis.trucks),
                    (None, None, None)
                );
                let own = axis.axis.unwrap();
                assert_eq!(own, &prefix.frozen);
                assert!(own.choices().is_empty());
                assert_eq!(own.stacking.points, if split { 6 } else { 5 });
                assert_eq!(own.truck_recipient, DIV);
                assert_eq!(
                    (
                        own.first_line.light,
                        own.first_line.medium,
                        own.first_line.heavy
                    ),
                    (15, 15, 0)
                );
                let vi = own.roster.iter().find(|r| r.front() == Some(VI)).unwrap();
                assert_eq!(
                    (vi.formation, vi.deployed_toe),
                    (Some("3rd Libyan Regt HQ"), Some(5))
                );
                assert_eq!(vi.attached_to, if split { None } else { vi.formation });
                assert_eq!(
                    policy::foot_candidate(&axis),
                    (split && position).then_some(vi)
                );
                if position {
                    assert_eq!(
                        policy::inspect(&axis, Focus::Independent)
                            .iter()
                            .map(|r| r.front().unwrap())
                            .collect::<Vec<_>>(),
                        expected
                    );
                    assert_eq!(policy::inspect(&axis, Focus::InfantryBattalions).len(), 6);
                    assert_eq!(
                        policy::inspect(&axis, Focus::Armor)[0].attached_to,
                        Some(
                            own.roster
                                .iter()
                                .find(|r| r.front() == Some(DIV))
                                .unwrap()
                                .name
                        )
                    );
                }
                let cw = host.observe(&mut clock, Commonwealth).unwrap();
                assert_eq!(cw.map, map);
                assert!(cw.axis.is_none());
                assert!(cw.separate_foot.is_none());
                assert!(policy::foot_candidate(&cw).is_none());
                assert!(cw.commonwealth.is_some());
                assert_eq!(cw.receipt.is_some(), phase > 0);
                assert_eq!(cw.trucks.is_some(), position);
                if phase == 0 {
                    policy::act(host.seat(&mut clock, Commonwealth).unwrap(), move_goal)
                        .unwrap()
                        .unwrap();
                } else {
                    let saved = host.save(&clock).unwrap();
                    assert_eq!(
                        FullClock::replay(prefix.rules, &saved.steps).unwrap(),
                        clock
                    );
                    assert_eq!(saved.steps.len(), prefix.steps.len() + phase);

                    let (mut run, mut end) = host.restore(&saved, &clock).unwrap();
                    for side in [Axis, Commonwealth] {
                        assert_eq!(host.observe(&mut clock, side), run.observe(&mut end, side));
                    }
                    if !position {
                        let side = if phase == 1 { first } else { first.other() };
                        let revision = clock.view().revision;
                        host.confirm_breakdown(&mut clock, side, revision, true)
                            .unwrap();
                    }
                }
            }
            assert_eq!(clock.view().required, Required::Joint(Work::Position));
        }
    }
}

#[test]
fn only_vi_changes_attachment_and_aresca_stays_unresolved() {
    let printed = Setup::opening().unwrap();
    for (goal, split) in [(KEEP, false), (SPLIT, true)] {
        let start = deploy(goal);
        let f = facts(Rnf, 11, 6);
        let (saved, mut clock, retained) = settle(&start, f.clone(), BOTH, Commonwealth);

        let (mut run, _) = retained.restore(&saved, &clock).unwrap();
        let seat = run.observe(&mut clock, Axis).unwrap();
        let frozen = seat.axis.unwrap();
        let axis = start.printed(Axis);
        let source = printed.seat(Axis);
        assert!(axis.first_line().eq(source.first_line()));
        let mut expected = source.owned().cloned().collect::<Vec<_>>();
        if split {
            expected
                .iter_mut()
                .find(|r| r.front() == Some("s02-r03-c09"))
                .unwrap()
                .attached_to = None;
        }
        let live = axis.owned().map(|r| {
            if r.placement == Placement::Hex("C3920") {
                frozen
                    .roster
                    .iter()
                    .find(|live| live.front() == r.front())
                    .unwrap()
            } else {
                r
            }
        });
        assert!(live.eq(&expected));
        // §60.31 says XX, p.149 puts XXI under Aresca. A physical
        // regimental counter does not settle its contents or stacking.
        let here: Vec<_> = axis
            .owned()
            .filter(|r| r.placement == Placement::Hex("C3919"))
            .collect();
        assert_eq!(here.len(), 1);
        assert_eq!(
            (here[0].front(), here[0].deployed_toe),
            (Some("s02-r05-c10"), None)
        );
        assert!(axis.owned().all(|r| r.attached_to != Some(here[0].name)));
        assert!(axis
            .owned()
            .any(|r| r.placement == Placement::Hex("C4020") && r.front().is_none()));
    }
}

#[test]
fn recovery_binds_the_frozen_choice_and_ordered_inputs_without_reconsulting_either_bot() {
    let start = deploy(SPLIT);
    let f = facts(Rnf, 11, 6);
    let (saved, terminal, retained) = settle(&start, f.clone(), BOTH, Axis);
    let journal = &saved.journal;
    let other = deploy(KEEP);
    let (different, same_time, other_run) = settle(&other, f.clone(), GUNS, Commonwealth);
    assert_eq!(terminal, same_time);
    assert_ne!(journal.movement.order, different.journal.movement.order);
    assert_ne!(saved.prefix.deployment, different.prefix.deployment);
    assert!(other_run.restore(&saved, &terminal).is_none());

    let (run, end) = retained.restore(&saved, &terminal).unwrap();
    assert_eq!(run.save(&end).unwrap(), saved);
    assert_eq!(
        &saved.steps[..saved.prefix.steps.len()],
        &saved.prefix.steps
    );
    assert_eq!(saved.steps[saved.prefix.steps.len()], journal.movement.step);
    assert_eq!(&saved.steps[saved.prefix.steps.len() + 1..], &journal.seals);
    for change in 0..6 {
        let mut bad = saved.clone();
        match change {
            0 => bad.prefix = different.prefix.clone(),
            1 => bad.journal.seals.reverse(),
            2 => bad.steps[saved.prefix.steps.len() + 1..].reverse(),
            3 => bad.steps[0].0 += 1,
            4 => {
                bad.steps.remove(saved.prefix.steps.len());
            }
            _ => {
                // Both joint orders are legal, and converge to the same
                // clock. The original prefix must still match exactly.
                let i = bad
                    .steps
                    .iter()
                    .position(|(_, input)| *input == Input::Seal(Axis, Work::Reorganization))
                    .unwrap();
                bad.steps.swap(i, i + 1);
                bad.prefix.steps.swap(i, i + 1);
                assert_eq!(
                    FullClock::replay(bad.prefix.rules, &bad.steps).unwrap(),
                    terminal
                );
            }
        }
        assert!(
            retained.restore(&bad, &terminal).is_none(),
            "change {change}"
        );
    }
}

mod reply_host {
    use super::*;
    use cna_engine::{
        foot_supply::{self, Defense, Issue, Pasta, Ration, Stock, WithoutStores},
        opening_move::reply::Order,
        retreat::Decision::{self, Retreated, Stayed},
        setup::first_line::{self, FirstLineLedger},
    };
    use demo::handoff::{Combat, Eligibility, Recorded};
    use policy::ReplyGoal;

    fn recover<'a>(host: &Combat<'a>) -> Combat<'a> {
        let saved = host.save();
        let replayed = host.restore(&saved).unwrap();
        assert_eq!(saved, replayed.save());
        for side in [Axis, Commonwealth] {
            assert_eq!(host.view(side), replayed.view(side));
        }
        replayed
    }

    // Resume at each private seal and use the reconstructed state for the
    // next operation. There are no default Position or Barrage choices.
    fn window(
        opening: &Opening,
        provision: Provision,
        eligibility: Eligibility,
        first: Side,
        goal: Goal,
    ) -> Combat<'_> {
        window_with_load(
            opening,
            provision,
            eligibility,
            first,
            goal,
            facts(Rnf, 11, 6),
        )
    }

    pub(super) fn window_with_load(
        opening: &Opening,
        provision: Provision,
        eligibility: Eligibility,
        first: Side,
        goal: Goal,
        loads: Facts,
    ) -> Combat<'_> {
        window_from_run(
            opening.open(loads, provision).unwrap(),
            eligibility,
            first,
            goal,
        )
    }

    pub(super) fn window_from_run(
        mut run: Run<'_>,
        eligibility: Eligibility,
        first: Side,
        goal: Goal,
    ) -> Combat<'_> {
        let mut clock = run.initial_clock();
        policy::act(run.seat(&mut clock, Commonwealth).unwrap(), goal)
            .unwrap()
            .unwrap();
        let rev = clock.view().revision;
        for side in [first, first.other()] {
            let saved = run.save(&clock).unwrap();
            let (pending, end) = run.restore(&saved, &clock).unwrap();
            assert!(matches!(
                pending.into_reply(end, eligibility),
                Err(Error::WrongWindow)
            ));
            run.confirm_breakdown(&mut clock, side, rev, true).unwrap();
        }
        let mut host = run.into_reply(clock, eligibility).unwrap();
        let position = host.save().position;
        assert_eq!(
            position.journal.seals,
            [first, first.other()].map(|side| (rev, Input::Seal(side, Work::Breakdown)))
        );
        assert!(position.steps.ends_with(&position.journal.seals));
        assert_eq!(position.journal.movement.actor, Commonwealth);
        for work in [Work::Position, Work::BarragePlot] {
            let before = host.clock();
            assert_eq!(before.required, Required::Joint(work));
            assert!(host.seat(Axis).is_none());
            assert!(policy::choose_reply(&host.view(Axis), SHELTER).is_none());
            for side in [first.other(), first] {
                host = recover(&host);
                let previous = host.save();
                assert_eq!(
                    host.seal(side, before.revision, work, false),
                    Err(Error::Unconfirmed)
                );
                assert_eq!(host.save(), previous);
                host.seal(side, before.revision, work, true).unwrap();
                if side != first {
                    assert_eq!(host.clock(), before);
                    // Both private pending seals have the same public view.
                    let mut other = host.save();
                    other.steps.last_mut().unwrap().1 = Input::Seal(first, work);
                    other.terminal =
                        FullClock::replay(other.position.prefix.rules, &other.steps).unwrap();
                    assert_eq!(other.terminal.view(), before);
                    assert_ne!(other.terminal, host.save().terminal);
                    assert!(host.restore(&other).is_none());
                }
            }
        }
        let mut host = recover(&host);
        let revision = host.clock().revision;
        assert_eq!(host.resolve(revision, false), Err(Error::Unconfirmed));
        host.resolve(revision, true).unwrap();
        assert_eq!(
            host.clock().required,
            Required::Host(Work::RetreatBeforeAssault)
        );
        assert!(host.seat(Commonwealth).is_none());
        recover(&host)
    }

    fn decide(host: &mut Combat<'_>, decision: Decision) {
        let mut seat = host.seat(Axis).unwrap();
        let revision = seat.view().clock.revision;
        let order = Order { revision, decision };
        seat.submit(order).unwrap();
        assert_eq!(seat.submit(order), Err(Reject));
        assert!(host.seat(Axis).is_none());
        assert_eq!(
            host.clock().required,
            Required::Joint(Work::ForceAssignment)
        );
    }

    const SHELTER: ReplyGoal = ReplyGoal { reserve_cp: 9 };
    const SAVE_CP: ReplyGoal = ReplyGoal { reserve_cp: 10 };

    // A separate negative regression. Never use a rejected proposal as
    // input to the policy or retry it on the live path.
    fn denied(host: &Combat<'_>, order: Order) {
        let mut copy = recover(host);
        assert_eq!(copy.seat(Axis).unwrap().submit(order), Err(Reject));
        assert_eq!(copy.save(), host.save());
        assert_eq!(copy.audit(), host.audit());
        for side in [Axis, Commonwealth] {
            assert_eq!(copy.view(side), host.view(side));
        }
    }

    fn play(host: &mut Combat<'_>, goal: ReplyGoal, expected: Decision) {
        let before = host.save();
        let audit = host.audit().cloned();
        let cw = host.view(Commonwealth);
        assert!(cw.axis.is_none());
        assert!(policy::choose_reply(&cw, goal).is_none());
        let balances = cw.commonwealth.unwrap().clone();
        let axis = host.view(Axis);
        assert_eq!(cw.counters, axis.counters);
        assert!(axis.commonwealth.is_none());
        let own = axis.axis.unwrap();
        let foot = own.foot;
        let order = Order {
            revision: axis.clock.revision,
            decision: expected,
        };
        assert_eq!(policy::choose_reply(&axis, goal), Some(order));
        if !own.can_retreat {
            denied(
                host,
                Order {
                    decision: Retreated,
                    ..order
                },
            );
        }
        assert_eq!(policy::respond(host.seat(Axis).unwrap(), goal), Ok(order));
        assert!(host.seat(Axis).is_none());
        assert_eq!(
            host.clock().required,
            Required::Joint(Work::ForceAssignment)
        );
        let replay = recover(host);
        let saved = replay.save();
        assert_eq!(saved.position, before.position);
        assert_eq!(saved.facts, before.facts);
        assert_eq!(replay.audit(), audit.as_ref());
        let cw = replay.view(Commonwealth);
        let axis = replay.view(Axis);
        assert!(cw.axis.is_none() && axis.commonwealth.is_none());
        assert_eq!(cw.counters, axis.counters);
        assert_eq!(cw.commonwealth, Some(&balances));
        assert_eq!(balances, saved.position.journal.settlement.unwrap().after);
        assert_eq!(
            (balances.fuel.unwrap().points, balances.water.points),
            (3, 2)
        );
        assert!(policy::choose_reply(&axis, goal).is_none());
        let own = axis.axis.unwrap();
        let moved = expected == Retreated;
        let restriction = moved.then_some(cna_engine::retreat::Combat {
            may_fire_anti_armor: false,
            may_withhold_from_anti_armor_effects: false,
            offensive_rating: 0,
            defensive_rating: 0,
            include_in_loss_base: true,
        });
        let effect = saved.effect.unwrap();
        assert_eq!((effect.actor, effect.order), (Axis, order));
        assert_eq!(effect.half_cp, if moved { 2 } else { 0 });
        assert_eq!(effect.route, moved.then_some(["C3920", "C3919"]));
        assert_eq!(effect.after, own.foot);
        assert_eq!(effect.restriction, restriction);
        assert_eq!(own.decision, Some(expected));
        assert_eq!(own.restriction, restriction);
        check_foot(&axis, foot, moved);
    }

    fn check_foot(
        axis: &cna_engine::opening_move::reply::View<'_>,
        foot: Option<foot_supply::View>,
        moved: bool,
    ) {
        let own = axis.axis.unwrap();
        let vi = axis.counters.iter().find(|c| c.front == "s02-r03-c09");
        assert_eq!(vi.is_some(), foot.is_some());
        assert_eq!(own.foot.is_some(), foot.is_some());
        if let Some(mut prior) = foot {
            let hex = if moved { "C3919" } else { "C3920" };
            assert_eq!(vi.unwrap().hex, hex);
            assert_eq!(
                own.state
                    .roster
                    .iter()
                    .find(|r| r.front() == Some(prior.front))
                    .unwrap()
                    .placement,
                Placement::Hex(hex)
            );
            assert_eq!(prior.allowance.remaining_half_cp(), 20);
            if moved {
                prior.allowance = prior.allowance.spend(Action::ExemptMove, 2).unwrap();
            }
            let after = own.foot.unwrap();
            assert_eq!(after, prior);
            let remaining = if moved { 18 } else { 20 };
            assert_eq!(after.allowance.remaining_half_cp(), remaining);
            // A projection only. No H.4 or later portion in this rehearsal.
            if after.mobile() {
                assert!(after.project_own_move(remaining).is_ok());
                let extra = after.project_own_move(remaining + 2);
                if after.capped_at_cpa() {
                    assert_eq!(extra, Err(foot_supply::Error::RationLimit));
                } else {
                    assert_eq!(
                        extra.unwrap().allowance.cohesion(),
                        after.allowance.cohesion() - 1
                    );
                }
            } else {
                assert_eq!(
                    after.project_own_move(2),
                    Err(foot_supply::Error::Disorganized)
                );
            }
        }
    }

    #[test]
    fn actual_distributions_and_cp_goal_change_the_reply() {
        for (goal, provision, reserve, decision, first) in [
            (KEEP, Provision::EMPTY, SHELTER, Stayed, Axis),
            (SPLIT, Provision::EMPTY, SAVE_CP, Stayed, Commonwealth),
            (SPLIT, Provision::EMPTY, SHELTER, Retreated, Axis),
            (
                SPLIT,
                Provision::DivisionFirstLine,
                SHELTER,
                Stayed,
                Commonwealth,
            ),
        ] {
            let opening = deploy(goal);
            let mut host = window(&opening, provision, Eligibility::CLEAR, first, BOTH);
            let own = host.view(Axis).axis.unwrap();
            let saved = host.save();
            let prefix = &saved.position.prefix;
            assert_eq!(prefix.supply, saved.facts.supply);
            assert_eq!(own.can_retreat, goal.minimum_third_toe == 10);
            if let Some(foot) = own.foot {
                let paid = provision == Provision::DivisionFirstLine;
                let n = u32::from(paid);
                assert_eq!((foot.toe, foot.stores_due), (5, 20));
                assert_eq!(
                    (foot.stores_issued, foot.water_issued, foot.ammo),
                    (20 * n, n, 5 * n)
                );
                assert_eq!(foot.pasta, if paid { Pasta::Paid } else { Pasta::Missed });
                assert_eq!(
                    foot.defense(),
                    if paid { Defense::Full } else { Defense::None }
                );
                assert_eq!(foot.capped_at_cpa(), !paid);
                assert_eq!(foot.allowance.cohesion(), if paid { 0 } else { -1 });
                let audit = host.audit().unwrap();
                assert_eq!(Some(&audit.evidence), prefix.supply.as_ref());
                assert_eq!(
                    audit.evidence.source,
                    if paid {
                        foot_supply::Source::DivisionFirstLine(Stock {
                            stores: 20,
                            water: 40,
                            ammo: 5,
                        })
                    } else {
                        foot_supply::Source::NoAccess
                    }
                );
                assert_eq!(audit.water_loss, 2 * n);
                assert_eq!(
                    audit.remaining,
                    Stock {
                        stores: 0,
                        water: 36 * n,
                        ammo: 0
                    }
                );
                let receipts = &audit.evidence.receipts;
                assert_eq!(receipts.len(), 3);
                for (r, (work, issue)) in receipts.iter().zip([
                    (
                        Work::Stores,
                        Issue::Stores {
                            ration: Ration::Full,
                            points: 20 * n,
                            pasta: n,
                        },
                    ),
                    (Work::Supply, Issue::CarryAmmo(5 * n)),
                    (Work::Water, Issue::Water(n)),
                ]) {
                    assert_eq!(r.issue, issue);
                    assert!(prefix
                        .steps
                        .contains(&(r.revision, Input::Seal(Axis, work))));
                }
            } else {
                assert_eq!(goal.minimum_third_toe, 15);
                assert!(prefix.supply.is_none() && host.audit().is_none());
            }
            play(&mut host, reserve, decision);
        }
    }

    #[test]
    fn unavailable_moves_and_voluntary_holds_disclose_the_same_counters() {
        let opening = deploy(SPLIT);
        let clear = Eligibility::CLEAR;
        let mut voluntary = window(&opening, Provision::EMPTY, clear, Axis, BOTH);
        play(&mut voluntary, SAVE_CP, Stayed);
        for eligibility in [
            Eligibility {
                pinned: true,
                ..clear
            },
            Eligibility {
                locked: true,
                ..clear
            },
            Eligibility {
                permitted: false,
                ..clear
            },
            Eligibility {
                extra_battalions: 5,
                ..clear
            },
            Eligibility {
                extra_battalions: 4,
                ..clear
            },
        ] {
            let mut host = window(&opening, Provision::EMPTY, eligibility, Axis, BOTH);
            let allowed = eligibility.extra_battalions == 4;
            let own = host.view(Axis).axis.unwrap();
            assert_eq!(own.can_retreat, allowed);
            assert_eq!(
                own.state
                    .occupancy
                    .members
                    .iter()
                    .filter(|m| m.hex == "C3919")
                    .count(),
                1 + usize::from(eligibility.extra_battalions)
            );
            play(&mut host, SHELTER, if allowed { Retreated } else { Stayed });
            if !allowed {
                assert_eq!(host.view(Commonwealth), voluntary.view(Commonwealth));
            }
            assert!(host
                .view(Commonwealth)
                .counters
                .iter()
                .all(|c| !c.front.starts_with("aresca-extra-")));
        }
    }

    #[test]
    fn missing_stores_at_minus_nine_preserves_both_pasta_readings() {
        let opening = deploy(SPLIT);
        let mut missed = None;
        for (without_stores, pasta, effective, expected) in [
            (WithoutStores::MissPasta, Pasta::Missed, -26, Stayed),
            (WithoutStores::NoPastaDue, Pasta::NotDue, -10, Retreated),
        ] {
            let provision = Provision::NoAccess {
                initial_cohesion: -9,
                without_stores,
            };
            let mut host = window(&opening, provision, Eligibility::CLEAR, Axis, BOTH);
            let own = host.view(Axis).axis.unwrap();
            let foot = own.foot.unwrap();
            assert_eq!((foot.short_turns(), foot.dry_stages(), foot.toe), (1, 1, 5));
            assert_eq!(foot.allowance.cohesion(), -10);
            assert_eq!((foot.pasta, foot.effective_cohesion()), (pasta, effective));
            assert_eq!(own.can_retreat, expected == Retreated);
            assert!(foot.capped_at_cpa());
            if let Some(other) = &missed {
                assert!(host.restore(other).is_none());
            } else {
                missed = Some(host.save());
            }
            play(&mut host, SHELTER, expected);
        }
    }

    #[test]
    fn replay_after_changing_both_goals_uses_only_the_recorded_orders() {
        let opening = deploy(SPLIT);
        let mut host = window(
            &opening,
            Provision::EMPTY,
            Eligibility::CLEAR,
            Commonwealth,
            BOTH,
        );
        let mut alternative = recover(&host);
        denied(
            &host,
            Order {
                revision: host.clock().revision - 1,
                decision: Stayed,
            },
        );
        play(&mut host, SHELTER, Retreated);
        let saved = host.save();
        play(&mut alternative, SAVE_CP, Stayed);
        assert_eq!(saved.terminal, alternative.save().terminal);
        assert!(host.restore(&alternative.save()).is_none());
        let changed = window(
            &opening,
            Provision::EMPTY,
            Eligibility::CLEAR,
            Commonwealth,
            GUNS,
        );
        assert_ne!(
            changed.save().position.journal.movement.order,
            saved.position.journal.movement.order
        );
        let mut missing = saved.clone();
        missing.facts.supply.as_mut().unwrap().receipts.clear();
        missing.position.prefix.supply = missing.facts.supply.clone();
        assert!(host.restore(&missing).is_none());
        let restored = host.restore(&saved).unwrap();
        assert_eq!(restored.save(), saved);
        for side in [Axis, Commonwealth] {
            assert_eq!(restored.view(side), host.view(side));
        }
    }

    #[test]
    fn equal_clocks_cannot_replace_the_live_opening_or_private_decision() {
        let split = deploy(SPLIT);
        let intact = deploy(KEEP);
        assert!(matches!(
            intact.open(facts(Rnf, 11, 6), Provision::DivisionFirstLine),
            Err(Error::InvalidSetup)
        ));
        let foot = Opening::prepare(
            points(5, 5),
            DutyGoal::Foot,
            SPLIT,
            Reading::RetainXxi,
            Continuity::UNCHANGED,
        )
        .unwrap();
        let clear = Eligibility::CLEAR;
        let empty = Provision::EMPTY;
        let mut actual = window(&split, empty, clear, Axis, BOTH);
        decide(&mut actual, Stayed);
        let original = actual.save();
        for (opening, stock, findings, first, goal, order) in [
            (&intact, empty, clear, Axis, BOTH, Stayed),
            (&foot, empty, clear, Axis, BOTH, Stayed),
            (
                &split,
                Provision::DivisionFirstLine,
                clear,
                Axis,
                BOTH,
                Stayed,
            ),
            (
                &split,
                empty,
                Eligibility {
                    pinned: true,
                    ..clear
                },
                Axis,
                BOTH,
                Stayed,
            ),
            (&split, empty, clear, Commonwealth, BOTH, Stayed),
            (&split, empty, clear, Axis, GUNS, Stayed),
            (&split, empty, clear, Axis, BOTH, Retreated),
        ] {
            let mut alternate = window(opening, stock, findings, first, goal);
            if findings.pinned {
                assert!(!alternate.view(Axis).axis.unwrap().can_retreat);
            }
            decide(&mut alternate, order);
            if findings.pinned || stock == Provision::DivisionFirstLine {
                // Neither eligibility nor the reason for a hold is public.
                assert_eq!(actual.view(Commonwealth), alternate.view(Commonwealth));
                if stock == Provision::DivisionFirstLine {
                    assert_ne!(actual.view(Axis), alternate.view(Axis));
                }
            }
            let saved = recover(&alternate).save();
            assert_eq!(saved.terminal, original.terminal);
            assert_ne!(saved, original);
            assert!(actual.restore(&saved).is_none());
            assert_eq!(actual.save(), original);
        }
    }

    pub(super) fn equivalent_grants(original: &Recorded) -> Recorded {
        // Two credits to the same front in place of one. The final grant
        // and legal duty are identical. Even the onward order can match.
        let mut other = original.clone();
        let grants = &mut other.position.prefix.grants;
        let (side, mut credit) = grants[0].clone();
        let first_line::Action::Assign(shares) = &mut credit.action else {
            panic!()
        };
        shares[0].points = points(1, 1);
        let first_line::Action::Assign(shares) = &mut grants[0].1.action else {
            panic!()
        };
        shares[0].points = points(4, 4);
        grants.insert(0, (side, credit));
        for (i, (_, order)) in grants.iter_mut().enumerate() {
            order.revision = i;
        }
        let setup = Setup::opening().unwrap();
        let ledger = FirstLineLedger::replay(&setup, grants).unwrap();
        let prior = FirstLineLedger::replay(&setup, &original.position.prefix.grants).unwrap();
        assert_eq!(
            ledger.completed().unwrap().assigned,
            prior.completed().unwrap().assigned
        );
        other
    }

    #[test]
    fn even_consistently_rewritten_journals_must_match_the_retained_run() {
        let opening = deploy(SPLIT);
        let mut host = window(
            &opening,
            Provision::DivisionFirstLine,
            Eligibility::CLEAR,
            Axis,
            BOTH,
        );
        // Retain the paid retreat regression even though the policy would
        // keep this fully supplied battalion in the forward position.
        let before = host.view(Axis).axis.unwrap().foot;
        let audit = host.audit().cloned();
        decide(&mut host, Retreated);
        check_foot(&host.view(Axis), before, true);
        assert_eq!(host.audit(), audit.as_ref());
        let original = host.save();
        for work in [
            Work::Designation,
            Work::Breakdown,
            Work::Position,
            Work::BarragePlot,
        ] {
            let mut other = original.clone();
            let i = other
                .steps
                .iter()
                .position(|&(_, input)| matches!(input, Input::Seal(_, w) if w == work))
                .unwrap();
            other.steps.swap(i, i + 1);
            if work == Work::Designation {
                other.position.prefix.steps.swap(i, i + 1);
                other.position.steps.swap(i, i + 1);
            } else if work == Work::Breakdown {
                other.position.journal.seals.reverse();
                other.position.steps.swap(i, i + 1);
            }
            assert_eq!(
                FullClock::replay(other.position.prefix.rules, &other.steps).unwrap(),
                original.terminal
            );
            assert!(host.restore(&other).is_none());
        }

        let other = equivalent_grants(&original);
        assert!(host.restore(&other).is_none());
        let facts = cna_engine::opening_move::reply::continuation::Facts {
            quiet_and_unchanged: true,
            clear_route: true,
        };
        assert!(matches!(
            host.follow_up(&other, facts),
            Err(Error::ReplayMismatch)
        ));
        let next = host.follow_up(&original, facts).unwrap();
        assert_eq!(next.save().terminal, original.terminal);
        assert!(next.save().commands.is_empty());

        for change in 0..8 {
            let mut bad = original.clone();
            match change {
                0 => bad
                    .position
                    .prefix
                    .duties
                    .push(bad.position.prefix.duties[0]),
                1 => bad.position.journal.movement.facts.rnf_eligible = false,
                2 => bad.position.journal.movement.receipt.after.water.points += 1,
                3 => bad.facts.permitted = false,
                4 => {
                    bad.facts.supply.as_mut().unwrap().receipts.reverse();
                    bad.position.prefix.supply = bad.facts.supply.clone();
                }
                5 => bad.effect.as_mut().unwrap().half_cp = 0,
                6 => bad.effect = None,
                _ => bad.terminal = original.position.journal.movement.opening,
            }
            assert!(host.restore(&bad).is_none(), "change {change}");
        }
        assert_eq!(recover(&host).save(), original);
    }
}
