//! §§6, 7, 29, 48, 51–52, 60.6, 64.2–4. Conditional controls from
//! opening-stage-close.md and opening-water.md. No Stage 2 supply authority.
use super::*;
use cna_engine::{
    full_clock::{Segment, Stage},
    libyan_supply::{Access::AttachedOnly, Facts as Manifest, VI},
    opening_move::reply::continuation::{
        self,
        handover::{
            stage::{Action as A, Certification as Cert, Command, Order},
            Patrol,
        },
    },
    weather::{self, Weather},
};
use demo::{
    ammo::Goal::AntiArmor,
    handoff::{Combat, Eligibility, Exchange, StageClose},
    handover,
    libyan::{Goal::Screen, STATIONARY},
    policy::{RepeatGoal, ReplyGoal},
    stage::{step, Goal as Aim},
};

const WEST: Aim = Aim {
    objective: "C3818",
    minimum_cohesion: -2,
};

fn loads() -> Facts {
    let mut f = facts(Rnf, 11, 6);
    f.loads.fuel.as_mut().unwrap().points = 35;
    f
}

fn start<'a>(opening: &'a Opening, loads: &'a Facts, manifest: Manifest) -> Combat<'a> {
    let run = opening
        .open_funded(loads, manifest, Screen, AntiArmor, Commonwealth)
        .unwrap();
    let mut combat = reply_host::window_from_run(run, Eligibility::CLEAR, Axis, BOTH);
    policy::respond(combat.seat(Axis).unwrap(), ReplyGoal { reserve_cp: 9 }).unwrap();
    combat
}

fn exchange<'h, 'a>(
    combat: &'h Combat<'a>,
    repeat: RepeatGoal,
    aim: handover::Goal,
) -> Exchange<'h, 'a> {
    let mut host = combat
        .follow_up(
            &combat.save(),
            continuation::Facts {
                quiet_and_unchanged: true,
                clear_route: true,
            },
        )
        .unwrap();
    for work in [Work::ForceAssignment, Work::AntiArmorFire] {
        for side in [Commonwealth, Axis] {
            host.certify((host.clock().revision, Input::Seal(side, work)), true)
                .unwrap();
        }
    }
    for work in [
        Work::AntiArmorLosses,
        Work::CloseAssault,
        Work::ReserveRelease,
    ] {
        host.certify((host.clock().revision, Input::Complete(work)), true)
            .unwrap();
    }
    while let Some(seat) = host.seat(Commonwealth) {
        policy::follow(seat, repeat).unwrap();
    }
    if let Required::Host(work @ Work::Movement { .. }) = host.clock().required {
        host.certify((host.clock().revision, Input::Complete(work)), true)
            .unwrap();
    }
    let mut host = host.handover(&host.save(), true, false).unwrap();
    while host.audit().finish().is_none() {
        handover::step(
            &mut host,
            handover::Findings {
                outside_complete: true,
                retreat_permitted: true,
                movement_permitted: true,
                patrol: Patrol::NoCombatAnywhere,
            },
            aim,
        )
        .unwrap();
    }
    host
}

const BOTH_AGAIN: RepeatGoal = RepeatGoal {
    only: None,
    keep_fp: 0,
};
const MARCH: handover::Goal = handover::Goal {
    objective: "C3818",
    reserve_cp: 0,
};

fn resume(host: &mut StageClose<'_, '_>) {
    let saved = host.save();
    let copy = host.restore(&saved).unwrap();
    assert_eq!(copy.save(), saved);
    assert_eq!(copy.audit(), host.audit());
    assert_eq!(
        FullClock::replay(
            saved.prefix.prefix.combat.position.prefix.rules,
            copy.audit().history()
        ),
        Ok(saved.terminal)
    );
    for side in [Axis, Commonwealth] {
        let v = copy.view(side);
        assert_eq!(host.view(side), v);
        assert_eq!(v.axis.is_some(), side == Axis);
        assert_eq!(v.commonwealth.is_some(), side == Commonwealth);
    }
    *host = copy;
}

fn weather(dice: [u8; 2]) -> Cert {
    Cert::Weather {
        reading: weather::Reading::Clarification063,
        dice,
    }
}

fn close<'h, 'a>(exchange: &Exchange<'h, 'a>) -> StageClose<'h, 'a> {
    let mut host = exchange.open_stage(&exchange.save()).unwrap();
    while host.clock().required != Required::ChooseOrder(Axis) {
        let before = host.save();
        assert_eq!(step(&mut host, false, WEST), Err(Error::Unconfirmed));
        assert_eq!(host.save(), before);
        if let Some(side) = host.clock().actor() {
            assert!(host.seat(side.other()).is_none());
        }
        step(&mut host, true, WEST).unwrap();
        assert_eq!(host.audit().commands().len(), before.commands.len() + 1);
        resume(&mut host);
    }
    assert_eq!(host.clock().stage, Some(Stage::Second));
    assert_eq!(host.clock().first, None);
    assert_eq!(host.view(Axis).weather, None);
    assert_eq!(host.view(Axis).axis.unwrap().water_due, None);
    assert_eq!(
        host.view(Commonwealth)
            .commonwealth
            .unwrap()
            .active_water_due,
        None
    );
    host
}

fn declare(host: &mut StageClose<'_, '_>, goal: Aim, first: Side) {
    let before = host.save();
    let rev = host.clock().revision;
    assert!(host.seat(Commonwealth).is_none());
    assert!(host.certify(rev, weather([1, 1]), true).is_err());
    assert!(host.certify(rev, Cert::Close, true).is_err());
    let mut seat = host.seat(Axis).unwrap();
    for (revision, action) in [(rev - 1, A::First), (rev, A::Finish)] {
        assert_eq!(seat.submit(Order { revision, action }), Err(Reject));
    }
    assert_eq!(host.save(), before);
    step(host, true, goal).unwrap();
    assert_eq!(host.clock().required, Required::Host(Work::Weather));
    assert_eq!(host.clock().first, Some(first));
    assert_eq!(host.clock().actor(), Some(Axis));
    assert!(host.seat(Axis).is_none());
    assert_eq!(host.view(Axis).weather, None);
    let orders: Vec<_> = host
        .audit()
        .commands()
        .iter()
        .filter_map(|c| match c {
            Command::Ordered(side, order) => Some((*side, order.action)),
            _ => None,
        })
        .collect();
    assert_eq!(
        orders,
        [
            (Commonwealth, A::DeclineRetreat),
            (Axis, A::Finish),
            (Axis, A::DeclineConvoy),
            (Axis, A::DeclineTow),
            (Axis, A::DeclineMaintenance),
            (Axis, A::DeclinePatrol),
            (Axis, if first == Axis { A::First } else { A::Second }),
        ]
    );
    resume(host);
}

fn water(host: &mut StageClose<'_, '_>, dice: [u8; 2]) {
    for cert in [weather(dice), Cert::Arrange(Segment::PRINTED)] {
        host.certify(host.clock().revision, cert, true).unwrap();
        resume(host);
    }
    assert_eq!(host.clock().required, Required::Joint(Work::Water));
    assert_eq!(host.view(Axis).weather, Some(Weather::Normal));
    let before = host.save();
    assert_eq!(step(host, true, WEST), Err(Error::WrongWindow));
    for side in [Commonwealth, Axis] {
        assert!(host.seat(side).is_none());
        assert!(host
            .certify(
                host.clock().revision,
                Cert::Work(Input::Seal(side, Work::Water)),
                true
            )
            .is_err());
    }
    assert_eq!(host.save(), before);
}

#[test]
fn only_zero_cp_rests_and_the_same_policy_changes_order_with_actual_readiness() {
    let opening = deploy(SPLIT);
    let loads = loads();
    // -7 is a boundary control, not printed opening cohesion.
    let tired = Manifest {
        initial_cohesion: -7,
        ..STATIONARY
    };
    let home = Aim {
        objective: "C3920",
        ..WEST
    };
    for (manifest, aim, repeat, hex, spent, recovered, first) in [
        (
            tired,
            handover::Goal {
                objective: "C3920",
                ..MARCH
            },
            BOTH_AGAIN,
            "C3920",
            0,
            -2,
            Axis,
        ),
        // Same position, receipts and zero CP, but one less point of
        // natural cohesion leaves VI below the bot's recovery threshold.
        (
            Manifest {
                initial_cohesion: -8,
                ..tired
            },
            handover::Goal {
                objective: "C3920",
                ..MARCH
            },
            BOTH_AGAIN,
            "C3920",
            0,
            -3,
            Commonwealth,
        ),
        (
            tired,
            MARCH,
            RepeatGoal {
                only: Some(Rha),
                ..BOTH_AGAIN
            },
            "C3818",
            2,
            -7,
            Commonwealth,
        ),
        // A single earlier withdrawal and no phasing CP still prevent rest.
        (
            Manifest {
                water_access: AttachedOnly,
                ..tired
            },
            handover::Goal {
                reserve_cp: 9,
                ..MARCH
            },
            BOTH_AGAIN,
            "C3919",
            1,
            -7,
            Commonwealth,
        ),
        // Two withdrawals and a return home leave no visible displacement.
        (
            Manifest {
                water_access: AttachedOnly,
                ..tired
            },
            handover::Goal {
                objective: "C3920",
                ..MARCH
            },
            BOTH_AGAIN,
            "C3920",
            4,
            -7,
            Commonwealth,
        ),
    ] {
        let combat = start(&opening, &loads, manifest);
        let exchange = exchange(&combat, repeat, aim);
        let mut host = close(&exchange);
        declare(&mut host, home, first);
        water(&mut host, [1, 1]);
        assert_eq!(host.save().prefix, exchange.save());
        let view = host.view(Axis);
        assert_eq!(view.counters, exchange.view(Axis).counters);
        let vi = view.axis.unwrap();
        assert_eq!(
            view.counters
                .iter()
                .find(|c| c.front == vi.closing.front)
                .unwrap()
                .hex,
            hex
        );
        assert_eq!(vi.closing, exchange.view(Axis).axis.unwrap().foot);
        assert_eq!(vi.closing.allowance.spent_half_cp(), 2 * spent);
        assert_eq!(vi.allowance, Allowance::new(2, 10, recovered).unwrap());
        assert_eq!(vi.division, combat.division_supply(Axis).unwrap());
        assert_eq!(vi.division.personal[VI], vi.closing.ammo);
        assert_eq!(vi.water_due, Some(1));
        let cw = host.view(Commonwealth).commonwealth.unwrap();
        let original = combat.save().position.ammunition.unwrap().first_stop;
        assert_eq!(cw.ammunition.personal, original.personal.unwrap());
        assert_eq!(cw.ammunition.lights, original.lights.unwrap());
        assert_eq!(
            cw.closing,
            exchange.view(Commonwealth).commonwealth.unwrap()
        );
        assert_eq!(cw.current.water, cw.closing.water);
        assert_eq!((cw.current.water.points, cw.current.water.parent), (2, Rnf));
        assert_eq!(cw.current.fuel, cw.closing.fuel);
        assert_eq!(
            cw.current.fuel.unwrap().points,
            if repeat.only.is_some() { 10 } else { 0 }
        );
        assert_eq!(cw.active_water_due, Some([11, 6]));
        for (parent, cp) in [(Rnf, 20), (Rha, 15)] {
            let moved = parent == Rha || repeat.only.is_none();
            let old = cw.closing.unit(parent);
            let new = cw.current.unit(parent);
            assert_eq!(
                cw.current.hex(parent),
                Some(if moved { "C3720" } else { "C3821" })
            );
            assert_eq!(old.allowance.spent_half_cp(), if moved { 8 } else { 2 });
            assert_eq!(new.allowance, Allowance::new(2, cp, 0).unwrap());
            assert_eq!(
                (new.water_issued, new.spent_fp, new.eligible),
                (0, 0, false)
            );
            assert_eq!(new.assigned, old.assigned);
            assert_eq!(new.carrying_rnf, old.carrying_rnf);
            for (a, b) in [(old.lights, new.lights), (old.mediums, new.mediums)] {
                assert_eq!(a.is_some(), b.is_some());
                if let (Some(a), Some(b)) = (a, b) {
                    assert!(a.stage.half_bp() > 0);
                    assert_eq!(b.stage.half_bp(), 0);
                    assert_eq!(a.stage.mobile(), b.stage.mobile());
                    assert_eq!(b.allowance.spent_half_cp(), 0);
                }
            }
        }
    }
}

#[test]
fn same_position_different_receipts_change_the_declaration_without_disclosing_stocks() {
    let opening = deploy(SPLIT);
    let loads = loads();
    let supplied = start(&opening, &loads, STATIONARY);
    let deprived = start(
        &opening,
        &loads,
        Manifest {
            stores_access: AttachedOnly,
            water_access: AttachedOnly,
            ..STATIONARY
        },
    );
    let wet = exchange(&supplied, BOTH_AGAIN, MARCH);
    let dry = exchange(&deprived, BOTH_AGAIN, MARCH);
    let mut a = close(&wet);
    let mut b = close(&dry);
    // VI reached C3818 in H.1 or via two withdrawals. Both paid 2 CP.
    assert_eq!(a.view(Commonwealth), b.view(Commonwealth));
    assert_ne!(a.view(Axis), b.view(Axis));
    assert!(a.restore(&b.save()).is_none());
    declare(&mut a, WEST, Axis);
    declare(&mut b, WEST, Commonwealth);
    // Both Lights lose 2 each. L1 bears pasta (8 or 7) and water (6 or 5).
    for (host, missing, stock) in [(&mut a, 0, [24, 38]), (&mut b, 1, [26, 38])] {
        water(host, [1, 1]);
        let vi = host.view(Axis).axis.unwrap();
        assert_eq!(vi.closing.allowance.spent_half_cp(), 4);
        assert_eq!(vi.closing.short_turns(), missing);
        assert_eq!(vi.closing.dry_stages(), missing);
        assert_eq!(vi.allowance.cohesion(), -i64::from(missing));
        assert_eq!(vi.closing.toe, 5);
        assert_eq!(vi.water_due, Some(1));
        // C3920 cargo remains at the division, even when VI lacked both
        // issues. No implied access from C3818, no Stage 2 issue or loss.
        assert_eq!(vi.division.cargo.water, stock);
    }
    assert_eq!(
        a.view(Commonwealth).commonwealth,
        b.view(Commonwealth).commonwealth
    );
}

#[test]
fn replay_uses_orders_and_private_weather_even_after_changing_the_goal() {
    let opening = deploy(SPLIT);
    let loads = loads();
    let combat = start(&opening, &loads, STATIONARY);
    let exchange = exchange(&combat, BOTH_AGAIN, MARCH);
    let mut live = close(&exchange);
    let mut changed = live.restore(&live.save()).unwrap();
    let mut storm = live.restore(&live.save()).unwrap();
    declare(&mut live, WEST, Axis);
    declare(&mut storm, WEST, Axis);
    let mut other_roll = live.restore(&live.save()).unwrap();
    water(&mut live, [1, 1]);
    let original = live.save();
    declare(
        &mut changed,
        Aim {
            objective: "C3920",
            ..WEST
        },
        Commonwealth,
    );
    water(&mut changed, [1, 1]);
    assert_eq!(changed.view(Axis).axis, live.view(Axis).axis);
    assert_eq!(
        changed.view(Commonwealth).commonwealth,
        live.view(Commonwealth).commonwealth
    );
    assert!(live.restore(&changed.save()).is_none());
    let restored = live.restore(&original).unwrap();
    assert_eq!(restored.clock().first, Some(Axis));
    assert_eq!(restored.save(), original);
    water(&mut other_roll, [1, 2]);
    for side in [Axis, Commonwealth] {
        assert_eq!(other_roll.view(side), live.view(side));
    }
    assert_ne!(other_roll.save().commands, original.commands);
    assert!(live.restore(&other_roll.save()).is_none());

    // 56 requires a location die even across the disputed GT1 seasons.
    let before = storm.save();
    let rev = storm.clock().revision;
    storm.certify(rev, weather([5, 6]), true).unwrap();
    resume(&mut storm);
    assert!(storm.audit().blocked());
    assert_eq!(storm.save().terminal, before.terminal);
    assert!(storm.restore(&before).is_none());
    assert_eq!(storm.view(Axis).weather, None);
    assert_eq!(storm.view(Axis).axis.unwrap().water_due, None);
    assert_eq!(
        storm
            .view(Commonwealth)
            .commonwealth
            .unwrap()
            .active_water_due,
        None
    );
    let pending = storm.save();
    for cert in [weather([1, 1]), Cert::Arrange(Segment::PRINTED)] {
        assert!(storm.certify(rev, cert, true).is_err());
        assert_eq!(storm.save(), pending);
    }
}

#[path = "water.rs"]
mod distribution;
