//! Full §64, engine/fixtures/opening-stack.md and opening-funding.md.
#[path = "../examples/opening_move.rs"]
mod demo;

use cna_engine::{
    allowance::{Action, Allowance},
    full_clock::{Input, Required, Work},
    occupancy::Member,
    opening_move::{
        Approach::{Bypass, Track},
        Error, Facts,
        Parent::{Rha, Rnf},
        Record, Reject,
    },
    setup::strength::Duty,
    stacking::{
        Occupant,
        Position::{OffRoute, OnRoute},
        Unit,
    },
    Side::{Axis, Commonwealth},
};
use demo::{
    facts, points,
    policy::{self, Goal},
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
        assert!(host.record().is_none());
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
    assert!(host.record().is_none());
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
