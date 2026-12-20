//! GT1/1 §§8, 13, 48–53, 60.31 and 64.3–4. Expected amounts from
//! opening-handover.md, including the mounted RNF and separate BP histories.
use super::*;
use cna_engine::{
    full_clock::Stage,
    libyan_supply::VI,
    opening_move::reply::continuation::handover::{
        stage, Action as A, Clearance as C, Command as Log, Order as Ticket, Patrol,
    },
};
use demo::{
    ammo::Goal::{self as Loads, AntiArmor, BothClose},
    handoff::{Exchange, StageClose},
    handover::{step, Findings, Goal as Aim},
    libyan::{Goal as Issue, STATIONARY},
};

const NORMAL: Findings = Findings {
    outside_complete: true,
    retreat_permitted: true,
    movement_permitted: true,
    patrol: Patrol::NoCombatAnywhere,
};
const WEST: Aim = Aim {
    objective: "C3818",
    reserve_cp: 0,
};
const FULL: Eligibility = Eligibility {
    placements: &[
        "s02-r07-c08",
        "s02-r07-c09",
        "s02-r07-c10",
        "s02-r08-c01",
        "s02-r06-c12",
    ],
    ..Eligibility::CLEAR
};

fn funded<'a>(
    opening: &'a Opening,
    loads: &'a Facts,
    issue: Issue,
    ammo: Loads,
    eligibility: Eligibility,
) -> Combat<'a> {
    let run = opening
        .open_funded(loads, STATIONARY, issue, ammo, Commonwealth)
        .unwrap();
    let mut combat = reply_host::window_from_run(run, eligibility, Axis, BOTH);
    policy::respond(combat.seat(Axis).unwrap(), ReplyGoal { reserve_cp: 9 }).unwrap();
    combat
}

fn advance<'h, 'a>(combat: &'h Combat<'a>, goal: RepeatGoal) -> FollowUp<'h, 'a> {
    let mut host = combat.follow_up(&combat.save(), QUIET).unwrap();
    choose_cycle(&mut host);
    while let Some(seat) = host.seat(Commonwealth) {
        policy::follow(seat, goal).unwrap();
    }
    if let Required::Host(work @ Work::Movement { .. }) = host.clock().required {
        certify(&mut host, Input::Complete(work));
    }
    host
}

fn begin<'h, 'a>(combat: &'h Combat<'a>, goal: RepeatGoal) -> Exchange<'h, 'a> {
    let host = advance(combat, goal);
    host.handover(&host.save(), true, false).unwrap()
}

fn resume_exchange(host: &mut Exchange<'_, '_>) {
    let saved = host.save();
    let copy = host.restore(&saved).unwrap();
    assert_eq!(copy.save(), saved);
    assert_eq!(copy.audit(), host.audit());
    assert_eq!(
        FullClock::replay(
            saved.prefix.combat.position.prefix.rules,
            copy.audit().history()
        ),
        Ok(saved.terminal)
    );
    for side in [Axis, Commonwealth] {
        assert_eq!(copy.view(side), host.view(side));
        assert_eq!(copy.division_supply(side), host.division_supply(side));
        for p in [Rha, Rnf] {
            assert_eq!(copy.current_ammo(side, p), host.current_ammo(side, p));
        }
    }
    *host = copy;
}

fn check_views(host: &Exchange<'_, '_>) {
    let cw = host.view(Commonwealth);
    let ax = host.view(Axis);
    assert_eq!(cw.clock, ax.clock);
    assert_eq!(cw.clock.date.turn(), 1);
    assert_eq!(cw.clock.stage, Some(Stage::First));
    assert_eq!(cw.clock.initiative, Some(Axis));
    assert_eq!(cw.clock.first, Some(Commonwealth));
    assert_eq!(cw.counters, ax.counters);
    assert!(cw.axis.is_none() && ax.commonwealth.is_none());
    assert!(host.division_supply(Commonwealth).is_none());
    let italian = ax.axis.unwrap();
    let vi = italian.foot;
    let stock = host.division_supply(Axis).unwrap();
    assert_eq!(vi.ammo, stock.personal[VI]);
    assert_eq!((vi.stores_issued, vi.water_issued), (20, 1));
    for m in &italian.state.occupancy.members {
        assert!(cw
            .counters
            .iter()
            .any(|c| c.front == m.id && c.hex == m.hex));
    }
    let british = cw.commonwealth.unwrap();
    for p in [Rnf, Rha] {
        let hex = british.hex(p).unwrap();
        assert!(ax
            .counters
            .iter()
            .any(|c| c.front == british.unit(p).front && c.hex == hex));
        assert!(host.current_ammo(Axis, p).is_none());
        assert_eq!(host.current_ammo(Commonwealth, p).unwrap().hex, hex);
    }
}

fn run(host: &mut Exchange<'_, '_>, findings: Findings, aim: Aim) {
    let start = host.save();
    let paid = host.view(Commonwealth).commonwealth.unwrap().clone();
    let stock = host.division_supply(Axis);
    let mut windows = vec![];
    loop {
        check_views(host);
        assert_eq!(host.view(Commonwealth).commonwealth, Some(&paid));
        assert_eq!(host.division_supply(Axis), stock);
        if host.audit().finish().is_some() {
            break;
        }
        let v = host.clock();
        if windows.last() != Some(&v.required) {
            windows.push(v.required);
        }
        if let Some(actor) = v.actor() {
            assert!(host.seat(actor.other()).is_none());
        }
        step(host, findings, aim).unwrap();
        resume_exchange(host);
        assert!(host.audit().commands().len() < 40);
    }
    assert_eq!(host.save().prefix, start.prefix);
    let v = host.clock();
    assert_eq!(v.phasing, Some(Axis));
    assert_eq!(v.cycle, Some(1));
    assert_eq!(v.required, Required::Joint(Work::Breakdown));
    assert!(windows.ends_with(&[
        Required::Host(Work::TruckConvoy),
        Required::Host(Work::CommonwealthRail),
        Required::Host(Work::Towing),
        Required::Host(Work::Maintenance),
        Required::Host(Work::PatrolEligibilityAndPatrol),
        Required::Host(Work::ReserveDesignation),
        Required::Host(Work::Movement {
            reacting: Commonwealth
        }),
    ]));
    assert_eq!(step(host, findings, aim), Err(Error::WrongWindow));
    let orders: Vec<_> = host
        .audit()
        .commands()
        .iter()
        .filter_map(|command| match command {
            Log::Ordered(side, order) => Some((*side, order.action)),
            _ => None,
        })
        .collect();
    let mut expected = vec![
        A::DeclineConvoy,
        A::DeclineRail,
        A::DeclineTow,
        A::DeclineMaintenance,
    ];
    if findings.patrol == Patrol::NoCombatAnywhere {
        expected.push(A::DeclinePatrol);
    }
    if !host.audit().original().stops().is_empty() {
        expected.insert(0, A::Finish);
    }
    assert_eq!(
        orders
            .iter()
            .filter_map(|&(s, a)| (s == Commonwealth).then_some(a))
            .collect::<Vec<_>>(),
        expected
    );
    assert_eq!(orders[orders.len() - 2], (Axis, A::NoReserves));
}

#[test]
fn paid_stops_survive_the_exchange_and_control_italian_repeat_proximity() {
    let all = deploy(SPLIT);
    let split = Opening::prepare(
        points(0, 3),
        DutyGoal::Lift {
            keep_empty: points(0, 0),
        },
        SPLIT,
        Reading::AttachXx,
        Continuity::UNCHANGED,
    )
    .unwrap();
    for (carrier, fuel, goal, arrivals, left) in [
        (Rnf, 20, PAIR, vec![], 3),
        (Rha, 20, PAIR, vec![Rnf], 0),
        (
            Rnf,
            35,
            RepeatGoal {
                only: Some(Rha),
                ..PAIR
            },
            vec![Rha],
            10,
        ),
        (Rnf, 35, PAIR, vec![Rha, Rnf], 0),
    ] {
        let (opening, mut loads) = if carrier == Rnf {
            (&all, facts(Rnf, 11, 6))
        } else {
            (&split, facts(Rha, 4, 13))
        };
        loads.loads.fuel.as_mut().unwrap().points = fuel;
        let combat = funded(
            opening,
            &loads,
            Issue::Screen,
            AntiArmor,
            Eligibility::CLEAR,
        );
        let mut host = begin(&combat, goal);
        assert_eq!(
            host.clock().required,
            if arrivals.is_empty() {
                Required::Host(Work::TruckConvoy)
            } else {
                Required::Joint(Work::Breakdown)
            }
        );
        run(
            &mut host,
            NORMAL,
            Aim {
                objective: "C3919",
                ..WEST
            },
        );
        let close = host.open_stage(&host.save()).unwrap();
        assert_eq!(close.audit().original(), host.audit());
        assert_eq!(close.audit().history(), host.audit().history());
        assert!(close.audit().commands().is_empty());
        let original = host.audit().original();
        assert_eq!(
            original
                .stops()
                .iter()
                .map(|s| s.parent)
                .collect::<Vec<_>>(),
            arrivals
        );
        assert!(original
            .stops()
            .iter()
            .flat_map(|s| &s.trucks)
            .all(|t| t.reason == NoDraw::BelowTable));
        let own = host.view(Commonwealth).commonwealth.unwrap();
        assert_eq!((own.fuel.unwrap().points, own.water.points), (left, 2));
        for p in [Rha, Rnf] {
            let moved = arrivals.contains(&p);
            let unit = own.unit(p);
            assert_eq!(own.hex(p), Some(if moved { "C3720" } else { "C3821" }));
            assert_eq!(unit.allowance.spent_half_cp(), if moved { 8 } else { 2 });
            assert_eq!(unit.allowance.basic_cp(), if p == Rnf { 20 } else { 15 });
            for (group, first, repeat) in [(unit.lights, 6, 22), (unit.mediums, 4, 16)] {
                if let Some(g) = group {
                    assert_eq!(g.stage.half_bp(), if moved { repeat } else { first });
                    assert_eq!(g.allowance.spent_half_cp(), unit.allowance.spent_half_cp());
                }
            }
            let ammo = host.current_ammo(Commonwealth, p).unwrap();
            assert_eq!(
                ammo.personal.iter().sum::<u8>(),
                if p == Rha { 3 } else { 0 }
            );
            assert_eq!(ammo.lights, [0, 1].map(|n| (p == carrier).then_some(n)));
            assert_eq!(
                combat.save().position.ammunition.unwrap().first_stop.hex(p),
                "C3821"
            );
        }
        let axis = host.view(Axis).axis.unwrap();
        assert_eq!(axis.reading, combat.save().position.prefix.reading);
        assert_eq!(
            (axis.foot.ammo, axis.foot.allowance.spent_half_cp()),
            (5, 2)
        );
        let finish = host.audit().finish().unwrap();
        assert_eq!(finish.hex, "C3919");
        assert_eq!(finish.eligible, !arrivals.is_empty());
        assert_eq!(
            finish.enemies.contains(&"C3720".to_string()),
            !arrivals.is_empty()
        );
    }
}

fn fuelled() -> Facts {
    let mut loads = facts(Rnf, 11, 6);
    loads.loads.fuel.as_mut().unwrap().points = 35;
    loads
}

#[test]
fn withdrawals_and_italian_orders_share_one_allowance_even_through_a_full_stack() {
    let opening = deploy(SPLIT);
    let loads = fuelled();
    for (eligibility, issue, findings, objective, reserve_cp, prior_cp, end, spent) in [
        (
            Eligibility::CLEAR,
            Issue::ThirdRegiment,
            NORMAL,
            "C3919",
            0,
            2,
            "C3919",
            3,
        ),
        (
            Eligibility::CLEAR,
            Issue::ThirdRegiment,
            NORMAL,
            "C3818",
            9,
            1,
            "C3919",
            1,
        ),
        (
            Eligibility::CLEAR,
            Issue::ThirdRegiment,
            Findings {
                retreat_permitted: false,
                ..NORMAL
            },
            "C3920",
            0,
            1,
            "C3920",
            2,
        ),
        (
            FULL,
            Issue::ThirdRegiment,
            NORMAL,
            "C3920",
            0,
            2,
            "C3920",
            4,
        ),
        (FULL, Issue::Screen, NORMAL, "C3818", 8, 0, "C3818", 2),
        (FULL, Issue::Screen, NORMAL, "C3919", 0, 0, "C3920", 0),
        (
            Eligibility::CLEAR,
            Issue::Screen,
            Findings {
                movement_permitted: false,
                ..NORMAL
            },
            "C3818",
            0,
            0,
            "C3920",
            0,
        ),
    ] {
        let combat = funded(&opening, &loads, issue, AntiArmor, eligibility);
        let mut host = begin(&combat, PAIR);
        let first = combat.save().effect.unwrap();
        let ammo = combat.division_supply(Axis).unwrap().personal[VI];
        assert_eq!(
            first.half_cp,
            if eligibility == FULL || ammo == 5 {
                0
            } else {
                2
            }
        );
        let aim = Aim {
            objective,
            reserve_cp,
        };
        let mut after_retreat = false;
        while host.audit().finish().is_none() {
            let v = host.clock();
            let before = host.save();
            let foot = host.view(Axis).axis.unwrap().foot;
            if matches!(
                v.required,
                Required::Host(Work::RetreatBeforeAssault | Work::Movement { .. })
            ) {
                assert!(host.seat(Commonwealth).is_none());
                if let Some(mut seat) = host.seat(Axis) {
                    let action = if eligibility == FULL {
                        assert!(!seat.can_move_to("C3919"));
                        A::MoveTo("C3919")
                    } else {
                        A::MoveTo("C3819")
                    };
                    for order in [
                        Ticket {
                            revision: v.revision,
                            action,
                        },
                        Ticket {
                            revision: v.revision - 1,
                            action: A::Hold,
                        },
                    ] {
                        assert_eq!(seat.submit(order), Err(Reject));
                    }
                    assert_eq!(host.save(), before);
                    assert_eq!(host.view(Axis).axis.unwrap().foot, foot);
                    resume_exchange(&mut host);
                }
            }
            if v.phasing == Some(Axis) {
                assert_eq!(foot.allowance.spent_half_cp(), prior_cp * 2);
                assert!(host.view(Axis).axis.unwrap().restriction.is_none());
            }
            step(&mut host, findings, aim).unwrap();
            check_views(&host);
            if v.required == Required::Host(Work::RetreatBeforeAssault)
                && host.clock().required == Required::Joint(Work::ForceAssignment)
            {
                after_retreat = true;
                let own = host.view(Axis).axis.unwrap();
                assert_eq!(own.restriction.is_some(), prior_cp * 2 > first.half_cp);
                assert_eq!(own.foot.allowance.spent_half_cp(), prior_cp * 2);
                resume_exchange(&mut host);
            }
        }
        assert!(after_retreat);
        resume_exchange(&mut host);
        let finish = host.audit().finish().unwrap();
        assert_eq!(finish.hex, end);
        assert_eq!(finish.eligible, findings.movement_permitted);
        let own = host.view(Axis).axis.unwrap();
        assert_eq!(own.foot.ammo, ammo);
        assert_eq!(own.foot.allowance.spent_half_cp(), spent * 2);
        assert_eq!(own.foot.allowance.remaining_half_cp(), 20 - spent * 2);
        if eligibility == FULL {
            assert_eq!(
                host.view(Commonwealth)
                    .counters
                    .iter()
                    .filter(|m| m.hex == "C3919")
                    .count(),
                6
            );
        }
    }
}

#[test]
fn partial_seals_and_patrol_facts_are_private_and_unknown_work_cannot_advance() {
    let opening = deploy(SPLIT);
    let loads = fuelled();
    let combat = funded(
        &opening,
        &loads,
        Issue::ThirdRegiment,
        AntiArmor,
        Eligibility::CLEAR,
    );
    let follow = advance(&combat, PAIR);
    let start = follow.save();
    for (quiet, pinned) in [(false, false), (true, true)] {
        assert!(matches!(
            follow.handover(&start, quiet, pinned),
            Err(Error::Unconfirmed)
        ));
    }
    let mut host = begin(&combat, PAIR);
    let mut other = begin(&combat, PAIR);
    let rev = host.clock().revision;
    let saved = host.save();
    assert_eq!(
        step(
            &mut host,
            Findings {
                outside_complete: false,
                ..NORMAL
            },
            WEST
        ),
        Err(Error::Unconfirmed)
    );
    assert_eq!(host.save(), saved);
    assert_eq!(
        host.certify((rev, Input::Seal(Axis, Work::Breakdown)), false),
        Err(Error::Unconfirmed)
    );
    assert_eq!(host.save(), saved);
    for (game, side) in [(&mut host, Axis), (&mut other, Commonwealth)] {
        game.certify((rev, Input::Seal(side, Work::Breakdown)), true)
            .unwrap();
        resume_exchange(game);
    }
    assert_eq!(host.clock(), other.clock());
    for side in [Axis, Commonwealth] {
        assert_eq!(host.view(side), other.view(side));
    }
    assert!(host.restore(&other.save()).is_none());
    assert!(host.restore(&saved).is_none());
    while host.clock().required != Required::Host(Work::PatrolEligibilityAndPatrol) {
        step(&mut host, NORMAL, WEST).unwrap();
    }
    let before = host.save();
    let rev = host.clock().revision;
    assert_eq!(
        step(
            &mut host,
            Findings {
                patrol: Patrol::Unresolved,
                ..NORMAL
            },
            WEST
        ),
        Err(Error::Unconfirmed)
    );
    assert_eq!(
        host.clear(rev, C::Patrol(Patrol::NoCombatAnywhere), false),
        Err(Error::Unconfirmed)
    );
    assert!(host.seat(Commonwealth).is_none());
    assert_eq!(host.save(), before);
    step(&mut host, NORMAL, WEST).unwrap();
    assert_eq!(host.save().terminal, before.terminal);
    assert!(host.restore(&before).is_none());
    let cleared = host.save();
    assert_eq!(
        host.seat(Commonwealth).unwrap().submit(Ticket {
            revision: rev,
            action: A::DeclineRail
        }),
        Err(Reject)
    );
    assert_eq!(host.save(), cleared);
    resume_exchange(&mut host);
    step(&mut host, NORMAL, WEST).unwrap();
    assert_eq!(host.clock().phasing, Some(Axis));
    let barred = Findings {
        patrol: Patrol::CommonwealthAntiArmorOrCloseAssault,
        ..NORMAL
    };
    let mut other = begin(&combat, PAIR);
    run(&mut other, barred, WEST);
    assert!(!other.audit().commands().iter().any(|c| matches!(
        c,
        Log::Ordered(
            _,
            Ticket {
                action: A::DeclinePatrol,
                ..
            }
        )
    )));
    while host.audit().finish().is_none() {
        step(&mut host, NORMAL, WEST).unwrap();
    }
    assert_eq!(host.save().terminal, other.save().terminal);
    assert!(host.restore(&other.save()).is_none());
}

#[test]
fn optional_fronts_are_public_before_role_exchange_and_survive_replay() {
    let opening = deploy(SPLIT);
    let loads = fuelled();
    let combat = funded(&opening, &loads, Issue::ThirdRegiment, AntiArmor, FULL);
    let follow = advance(&combat, PAIR);
    let exchange = follow.handover(&follow.save(), true, false).unwrap();
    let restored = exchange.restore(&exchange.save()).unwrap();
    for side in [Commonwealth, Axis] {
        let before = combat.view(side).counters;
        for &front in FULL.placements {
            assert!(before.iter().any(|c| c.front == front && c.hex == "C3919"));
        }
        let at_exchange = follow.view(side).counters;
        assert_eq!(at_exchange, exchange.view(side).counters);
        assert_eq!(at_exchange, restored.view(side).counters);
    }
}

#[test]
fn neither_equal_vi_receipts_nor_matching_clocks_authenticate_a_different_game() {
    let base = deploy(SPLIT);
    let alternate = Opening::prepare(
        points(5, 5),
        DutyGoal::Lift {
            keep_empty: points(5, 2),
        },
        SPLIT,
        Reading::AttachXx,
        Continuity::UNCHANGED,
    )
    .unwrap();
    let loads = fuelled();
    let original = funded(&base, &loads, Issue::ThirdRegiment, AntiArmor, FULL);
    let mut host = begin(&original, PAIR);
    run(&mut host, NORMAL, WEST);
    let saved = host.save();
    for (opening, issue, ammo, eligibility, goal) in [
        (&base, Issue::FourthRegiment, AntiArmor, FULL, PAIR),
        (&base, Issue::ThirdRegiment, BothClose, FULL, PAIR),
        (&alternate, Issue::ThirdRegiment, AntiArmor, FULL, PAIR),
        (
            &base,
            Issue::ThirdRegiment,
            AntiArmor,
            FULL,
            RepeatGoal {
                only: Some(Rnf),
                ..PAIR
            },
        ),
        (
            &base,
            Issue::ThirdRegiment,
            AntiArmor,
            Eligibility {
                placements: &[
                    "s02-r07-c09",
                    "s02-r07-c08",
                    "s02-r07-c10",
                    "s02-r08-c01",
                    "s02-r06-c12",
                ],
                ..FULL
            },
            PAIR,
        ),
    ] {
        let combat = funded(opening, &loads, issue, ammo, eligibility);
        let mut other = begin(&combat, goal);
        while other.audit().finish().is_none() {
            step(&mut other, NORMAL, WEST).unwrap();
        }
        let foreign = other.save();
        assert_eq!(saved.terminal, foreign.terminal);
        assert_eq!(
            saved.prefix.combat.facts.supply,
            foreign.prefix.combat.facts.supply
        );
        assert_ne!(saved, foreign);
        assert!(host.restore(&foreign).is_none());
        assert!(host.open_stage(&foreign).is_err());
        assert!(other.open_stage(&foreign).is_ok());
        if host.division_supply(Axis) != other.division_supply(Axis) {
            assert_eq!(host.view(Commonwealth), other.view(Commonwealth));
        }
        if saved
            .prefix
            .combat
            .position
            .ammunition
            .as_ref()
            .unwrap()
            .events
            != foreign
                .prefix
                .combat
                .position
                .ammunition
                .as_ref()
                .unwrap()
                .events
        {
            assert_eq!(host.view(Axis), other.view(Axis));
            assert_ne!(
                host.current_ammo(Commonwealth, Rha),
                other.current_ammo(Commonwealth, Rha)
            );
        }
    }
    for edit in 0..7 {
        let mut bad = saved.clone();
        match edit {
            0 => bad.prefix.combat = reply_host::equivalent_grants(&saved.prefix.combat),
            1 => bad.prefix.combat.position.ammunition = None,
            2 => {
                bad.prefix
                    .combat
                    .position
                    .prefix
                    .physical
                    .as_mut()
                    .unwrap()
                    .audit
                    .after
                    .cargo
                    .fuel += 1
            }
            3 => bad.prefix.combat.position.journal.seals.reverse(),
            4 => bad.facts.extras.swap(0, 1),
            5 => bad.prefix.commands.swap(0, 1),
            _ => bad.facts.reading = Reading::AttachXx,
        }
        assert!(host.restore(&bad).is_none());
        assert!(host.open_stage(&bad).is_err());
    }
    assert_eq!(host.save(), saved);
    resume_exchange(&mut host);
    let probe = funded(
        &base,
        &loads,
        Issue::Screen,
        AntiArmor,
        Eligibility {
            extra_battalions: 5,
            ..Eligibility::CLEAR
        },
    );
    let follow = advance(&probe, PAIR);
    assert!(matches!(
        follow.handover(&follow.save(), true, false),
        Err(Error::Unconfirmed)
    ));
    let fixture = settled(&base, Rnf, 35, Provision::DivisionFirstLine);
    let follow = advance(&fixture, PAIR);
    assert!(matches!(
        follow.handover(&follow.save(), true, false),
        Err(Error::InvalidSetup)
    ));
}

#[test]
fn immediate_j_preserves_the_first_withdrawal_and_an_air_pin_blocks_both_withdrawals() {
    let opening = deploy(SPLIT);
    let loads = facts(Rnf, 11, 6);
    let combat = funded(
        &opening,
        &loads,
        Issue::ThirdRegiment,
        AntiArmor,
        Eligibility::CLEAR,
    );
    assert_eq!(combat.save().effect.unwrap().order.decision, Retreated);
    for (objective, eligible) in [("C3818", false), ("C3920", true)] {
        let mut host = begin(&combat, PAIR);
        run(&mut host, NORMAL, Aim { objective, ..WEST });
        let end = host.audit().finish().unwrap();
        assert_eq!((end.hex, end.eligible), (objective, eligible));
        let vi = host.view(Axis).axis.unwrap().foot;
        assert_eq!((vi.ammo, vi.allowance.spent_half_cp()), (0, 4));
    }

    let loads = fuelled();
    let combat = funded(
        &opening,
        &loads,
        Issue::ThirdRegiment,
        AntiArmor,
        Eligibility {
            pinned: true,
            ..Eligibility::CLEAR
        },
    );
    assert_eq!(combat.save().effect.unwrap().order.decision, Stayed);
    let follow = advance(&combat, PAIR);
    let mut host = follow.handover(&follow.save(), true, true).unwrap();
    run(
        &mut host,
        Findings {
            patrol: Patrol::CommonwealthAntiArmorOrCloseAssault,
            ..NORMAL
        },
        WEST,
    );
    let orders: Vec<_> = host
        .audit()
        .commands()
        .iter()
        .filter_map(|c| match c {
            Log::Ordered(Axis, ticket) => Some(ticket.action),
            _ => None,
        })
        .collect();
    assert_eq!(orders, [A::Hold, A::NoReserves, A::MoveTo("C3818")]);
    let own = host.view(Axis).axis.unwrap();
    assert!(own.air_pinned);
    assert_eq!(own.foot.allowance.spent_half_cp(), 4);
}

fn resume_stage(host: &mut StageClose<'_, '_>) {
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
        assert_eq!(copy.view(side), host.view(side));
    }
    *host = copy;
}

fn confirm(host: &mut StageClose<'_, '_>, c: stage::Certification) {
    host.certify(host.clock().revision, c, true).unwrap();
    resume_stage(host);
}

fn order(host: &mut StageClose<'_, '_>, side: Side, action: stage::Action) {
    let revision = host.clock().revision;
    assert!(host.seat(side.other()).is_none());
    let mut seat = host.seat(side).unwrap();
    assert_eq!(seat.view().axis.is_some(), side == Axis);
    assert_eq!(seat.view().commonwealth.is_some(), side == Commonwealth);
    let order = stage::Order { revision, action };
    seat.submit(order).unwrap();
    assert_eq!(seat.submit(order), Err(Reject));
    resume_stage(host);
}

#[test]
fn authenticated_exchange_through_water_replays_every_seal_and_carries_each_load_once() {
    use cna_engine::{full_clock::Segment, weather};
    use stage::{
        Action as Act,
        Certification::{self as Cert, Clear, Work as W},
        Clearance as Check,
    };
    use Work::*;

    let opening = deploy(SPLIT);
    let loads = fuelled();
    let combat = funded(
        &opening,
        &loads,
        Issue::Screen,
        AntiArmor,
        Eligibility::CLEAR,
    );
    let mut exchange = begin(&combat, PAIR);
    assert!(matches!(
        exchange.open_stage(&exchange.save()),
        Err(Error::WrongWindow)
    ));
    run(&mut exchange, NORMAL, WEST);
    let saved = exchange.save();
    let mut host = exchange.open_stage(&saved).unwrap();
    let mut other = exchange.open_stage(&saved).unwrap();
    let initial = host.save();
    resume_stage(&mut host);
    for (game, side) in [(&mut host, Axis), (&mut other, Commonwealth)] {
        confirm(game, W(Input::Seal(side, Breakdown)));
        assert_eq!(game.clock(), exchange.clock());
        assert!(game.restore(&initial).is_none());
        assert!(game
            .certify(game.clock().revision, W(Input::Seal(side, Breakdown)), true)
            .is_err());
        assert_eq!(game.audit().commands().len(), 1);
    }
    for side in [Axis, Commonwealth] {
        assert_eq!(host.view(side), other.view(side));
    }
    assert!(host.restore(&other.save()).is_none());
    confirm(&mut host, W(Input::Seal(Commonwealth, Breakdown)));
    confirm(&mut other, W(Input::Seal(Axis, Breakdown)));
    assert_eq!(host.save().terminal, other.save().terminal);
    assert!(host.restore(&other.save()).is_none());

    for work in [Position, BarragePlot] {
        for side in [Commonwealth, Axis] {
            confirm(&mut host, W(Input::Seal(side, work)));
        }
    }
    confirm(&mut host, W(Input::Complete(BarrageResolution)));
    let pending = host.save();
    confirm(&mut host, Clear(Check::Retreat));
    assert!(host.restore(&pending).is_none());
    order(&mut host, Commonwealth, Act::DeclineRetreat);
    for work in [ForceAssignment, AntiArmorFire] {
        for side in [Axis, Commonwealth] {
            confirm(&mut host, W(Input::Seal(side, work)));
        }
    }
    for work in [AntiArmorLosses, CloseAssault, ReserveRelease] {
        confirm(&mut host, W(Input::Complete(work)));
    }
    order(&mut host, Axis, Act::Finish);
    confirm(
        &mut host,
        Clear(Check::Convoy {
            forward_replacements_accounted: true,
        }),
    );
    order(&mut host, Axis, Act::DeclineConvoy);
    confirm(&mut host, W(Input::Complete(AxisRail)));
    for (check, action) in [
        (Check::Tow, Act::DeclineTow),
        (Check::Maintenance, Act::DeclineMaintenance),
        (Check::Patrol(Patrol::NoCombatAnywhere), Act::DeclinePatrol),
    ] {
        confirm(&mut host, Clear(check));
        order(&mut host, Axis, action);
    }
    confirm(&mut host, Cert::Close);
    assert!(host
        .certify(host.clock().revision, Cert::Close, true)
        .is_err());
    order(&mut host, Axis, Act::First);
    confirm(
        &mut host,
        Cert::Weather {
            reading: weather::Reading::Clarification063,
            dice: [1, 1],
        },
    );
    confirm(&mut host, Cert::Arrange(Segment::PRINTED));
    assert_eq!(host.clock().required, Required::Joint(Water));
    assert_eq!(host.clock().stage, Some(Stage::Second));
    assert_eq!(host.clock().first, Some(Axis));
    assert_eq!(host.save().prefix, saved);
    let axis = host.view(Axis).axis.unwrap();
    assert_eq!(axis.closing, exchange.view(Axis).axis.unwrap().foot);
    assert_eq!(axis.division, exchange.division_supply(Axis).unwrap());
    assert_eq!(axis.allowance.spent_half_cp(), 0);
    assert_eq!(axis.water_due, Some(1));
    let cw = host.view(Commonwealth).commonwealth.unwrap();
    assert_eq!(
        cw.closing,
        exchange.view(Commonwealth).commonwealth.unwrap()
    );
    assert_eq!(cw.active_water_due, Some([11, 6]));
    assert_eq!(cw.current.fuel.unwrap().points, 0);
    assert_eq!(cw.current.water.points, 2);
    assert_eq!(cw.ammunition.lights.map(|l| l.points), [0, 1]);
    assert_eq!(cw.ammunition.personal.rha[0], [2, 1]);
    for p in [Rnf, Rha] {
        assert_eq!(cw.current.hex(p), Some("C3720"));
        assert_eq!(cw.current.unit(p).water_issued, 0);
        assert_eq!(cw.current.unit(p).allowance.spent_half_cp(), 0);
    }
    let mut bad = host.save();
    bad.prefix.prefix.combat.position.ammunition = None;
    assert!(host.restore(&bad).is_none());
    let mut bad = host.save();
    bad.prefix.commands.pop();
    assert!(host.restore(&bad).is_none());
    let mut bad = host.save();
    bad.commands.push(*bad.commands.last().unwrap());
    assert!(host.restore(&bad).is_none());
    resume_stage(&mut host);
}
