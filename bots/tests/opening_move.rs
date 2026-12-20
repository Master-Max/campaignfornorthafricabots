//! Full §64, engine/fixtures/opening-stack.md and opening-funding.md.
#[path = "../examples/opening_move.rs"]
mod demo;

use cna_engine::{
    allowance::{Action, Allowance},
    full_clock::{FullClock, Input, Required, Work},
    occupancy::Member,
    opening_move::{
        Approach::{Bypass, Track},
        Error, Facts, Journal, NoDraw, OpeningMove,
        Parent::{Rha, Rnf},
        Record, Reject, TruckFinding,
    },
    setup::strength::Duty,
    stacking::{
        Occupant,
        Position::{OffRoute, OnRoute},
        Unit,
    },
    trucks::Truck::{Light, Medium},
    Side::{self, Axis, Commonwealth},
};
use demo::{
    facts, points,
    policy::{self, Focus, Goal},
    replay, DutyGoal, Opening, Prefix,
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

fn mounted() -> (Opening, Prefix) {
    Opening::prepare(
        points(5, 5),
        DutyGoal::Lift {
            keep_empty: points(5, 2),
        },
    )
    .unwrap()
}

// One shot per opportunity, including the cases where the bot abstains.
fn practice((opening, prefix): &(Opening, Prefix), f: Facts, goal: Goal) -> Option<Record> {
    let mut clock = opening.clock;
    let mut host = opening.open(f.clone()).unwrap();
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
        assert_eq!(replay(prefix, f, record), Some(clock));
        Some(record.clone())
    } else {
        assert_eq!(seat.view(), &before);
        assert_eq!(clock, opening.clock);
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
        .1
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
    assert!(Opening::prepare(points(0, 2), lift).is_none());
    assert!(Opening::prepare(points(5, 0), lift).is_none());
    let split = Opening::prepare(points(0, 3), lift).unwrap();
    assert_eq!(
        split.1.duties,
        [(Commonwealth, Duty::CarryRnf(points(0, 3)))]
    );
    let r = practice(&split, facts(Rha, 4, 13), BOTH).unwrap();
    assert_eq!((r.order.first, r.order.both), (Rnf, true));
    let v = &r.receipt.after;
    assert_eq!((v.rnf.spent_fp, v.rha.spent_fp), (3, 13));
    assert_eq!(v.rha.assigned, points(5, 2));
    assert_eq!(v.fuel.unwrap().points, 3);
    assert_eq!(v.hex(v.water.parent), Some("C3821"));
    let mixed = Opening::prepare(points(2, 2), lift).unwrap();
    let r = practice(&mixed, facts(Rha, 5, 12), BOTH).unwrap();
    assert_eq!(r.receipt.after.rnf.carrying_rnf, points(2, 2));
    assert_eq!(r.receipt.spent_fp, 16);
    // A full lift that leaves too few Lights for the certified loads
    // cannot turn passenger places into extra supply capacity.
    let mixed = Opening::prepare(points(4, 1), lift).unwrap();
    assert_eq!(
        mixed.1.duties,
        [(Commonwealth, Duty::CarryRnf(points(4, 1)))]
    );
    assert!(matches!(
        mixed.0.open(facts(Rha, 6, 11)),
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
    assert!(matches!(start.0.open(blocked), Err(Error::InvalidSetup)));
}

#[test]
fn dry_foot_within_cpa_and_even_one_empty_truck_have_different_limits() {
    let foot = Opening::prepare(points(0, 0), DutyGoal::Foot).unwrap();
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

    let one = Opening::prepare(points(1, 0), DutyGoal::Foot).unwrap();
    let mut f = facts(Rha, 2, 0);
    f.destination = traffic(5);
    let r = practice(&one, f, INFANTRY).unwrap();
    assert_eq!((r.order.approach, r.receipt.spent_fp), (Bypass, 1));
    assert_eq!(r.receipt.after.rnf.lights.unwrap().stage.half_bp(), 10);
}

#[test]
fn a_carrier_first_order_fails_atomically_without_retry() {
    let (opening, _) = mounted();
    let mut host = opening.open(facts(Rnf, 11, 6)).unwrap();
    let mut clock = opening.clock;
    let mut seat = host.seat(&mut clock, Commonwealth).unwrap();
    let before = seat.view().clone();
    let mut wrong = policy::choose(&before, BOTH).unwrap();
    wrong.first = Rnf;
    assert_eq!(seat.submit(wrong), Err(Reject));
    assert_eq!(*seat.view(), before);
    assert_eq!(clock, opening.clock);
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
    assert!(replay(&start.1, f.clone(), &r).is_some());
    let mut different_load = f.clone();
    different_load.loads.water.points = 21;
    assert!(replay(&start.1, different_load, &r).is_none());
    let mut altered = r.clone();
    altered.facts.rha_eligible = false;
    assert!(replay(&start.1, f.clone(), &altered).is_none());
    let mut prefix = start.1.clone();
    prefix.duties[0].1 = Duty::Empty;
    assert!(replay(&prefix, f.clone(), &r).is_none());
    let mut prefix = start.1.clone();
    prefix.steps.pop();
    assert!(replay(&prefix, f, &r).is_none());
}

fn assert_no_stop(host: &mut OpeningMove<'_>, clock: &mut FullClock) {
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
fn settle(
    (opening, prefix): &(Opening, Prefix),
    f: Facts,
    goal: Goal,
    first: Side,
) -> (Journal, FullClock) {
    let mut clock = opening.clock;
    let mut host = opening.open(f.clone()).unwrap();
    let mut expected = policy::act(host.seat(&mut clock, Commonwealth).unwrap(), goal)
        .unwrap()
        .unwrap()
        .after;
    let pending = clock.view();
    assert_eq!(pending.required, Required::Joint(Work::Breakdown));
    let revision = pending.revision;
    let restored = Opening::from_prefix(prefix).unwrap();
    for count in 0..=2 {
        let journal = host.journal().unwrap();
        assert_eq!(journal.seals.len(), count);
        let (mut recovered, mut end) = restored.recover(f.clone(), journal, &clock).unwrap();
        assert_eq!(end, clock);
        for side in [Axis, Commonwealth] {
            let live = host.breakdown_view(&clock, side).unwrap();
            assert_eq!(live, recovered.breakdown_view(&end, side).unwrap());
            assert_eq!(live.clock, clock.view());
            if side == Axis {
                assert_eq!((live.own, live.trucks), (None, None));
                let owned =
                    policy::inspect(live.clock, opening.setup.seat(Axis), Focus::Independent);
                assert_eq!(owned.len(), usize::from(count == 2));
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
            let mut changed = journal.clone();
            changed.seals[0].1 = Input::Seal(side, Work::Breakdown);
            assert!(restored.recover(f.clone(), &changed, &clock).is_none());
            changed.seals.clear();
            assert!(restored.recover(f.clone(), &changed, &clock).is_none());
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
    (host.journal().unwrap().clone(), clock)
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
        let (a, clock) = settle(&start, f.clone(), BOTH, Axis);
        let (b, other) = settle(&start, f.clone(), BOTH, Commonwealth);
        assert_eq!(clock, other);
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
        let restored = Opening::from_prefix(&start.1).unwrap();
        let mut corrupt = a.clone();
        corrupt.settlement.as_mut().unwrap().trucks[0].half_bp += 2;
        assert!(restored.recover(f.clone(), &corrupt, &clock).is_none());
        let mut corrupt = a;
        corrupt.settlement.as_mut().unwrap().after.water.points += 1;
        assert!(restored.recover(f, &corrupt, &clock).is_none());
    }
}

#[test]
fn guns_alone_distinguish_a_settled_empty_report_from_one_empty_light() {
    for lights in [0, 1] {
        let start = Opening::prepare(points(5 - lights, 5), DutyGoal::Foot).unwrap();
        let mut f = facts(Rnf, 11 - lights, 6 + lights);
        f.destination = traffic(5);
        let (journal, _) = settle(&start, f, GUNS, Commonwealth);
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
    let (journal, terminal) = settle(&start, f.clone(), BOTH, Axis);
    let restored = Opening::from_prefix(&start.1).unwrap();
    let (host, clock) = restored.recover(f, &journal, &terminal).unwrap();
    let public = host.breakdown_view(&clock, Axis).unwrap().clock;
    let inspect = |goal| policy::inspect(public, restored.setup.seat(Axis), goal);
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
    let other = restored.setup.seat(Commonwealth);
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
    assert!(policy::inspect(public, other, Independent).is_empty());
    assert_eq!(host.journal(), Some(&journal));
    assert_eq!(clock, terminal);
}
