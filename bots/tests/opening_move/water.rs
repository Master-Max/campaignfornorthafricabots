//! §48 VI.C.1–3, §§51–53, 6.26 and addenda 3.61–62. See opening-water.md.
//! Use the funded movement and both actual portions from the stage tests.
use super::*;
use cna_engine::{
    foot_supply::{Defense, Pasta},
    libyan_supply::Access::SameHex,
    opening_move::reply::continuation::handover::stage::water::{
        Aresca,
        Carrier::*,
        Command as Entry, Effect, Facts as Evidence,
        Group::*,
        Issue, Local, Order as Allocation,
        Recipient::{self, Libyan, Vehicles},
    },
};
use demo::{handoff::Water, water as bot};

const FOOT: Recipient = Libyan("VI/3L");
const RNF: Recipient = Recipient::Rnf;
const GUNS_FIRST: [Recipient; 4] = [
    Vehicles(RhaGuns),
    RNF,
    Vehicles(Trucks(Rnf)),
    Vehicles(Trucks(Rha)),
];

fn evidence() -> Evidence {
    Evidence {
        complete: true,
        commonwealth_access: SameHex,
        axis_access: SameHex,
        rnf_active: false,
        rha_active: false,
        division: STATIONARY.users,
        aresca: Aresca {
            reading: Reading::RetainXxi,
            water: Local::CertifiedEmpty,
            battalion: 0,
            hq: false,
            medium: 0,
            heavy: 0,
        },
    }
}

fn ready<'h, 'a>(
    game: &'h Combat<'a>,
    repeat: RepeatGoal,
    objective: &'static str,
    first: Side,
) -> StageClose<'h, 'a> {
    let exchange = exchange(game, repeat, handover::Goal { objective, ..MARCH });
    let mut close = exchange.open_stage(&exchange.save()).unwrap();
    let aim = Aim {
        objective: if first == Axis {
            objective
        } else if objective == "C3920" {
            "C3818"
        } else {
            "C3920"
        },
        ..WEST
    };
    while close.clock().required != Required::Host(Work::Weather) {
        step(&mut close, true, aim).unwrap();
    }
    assert_eq!(close.clock().first, Some(first));
    for cert in [weather([1, 1]), Cert::Arrange(Segment::PRINTED)] {
        close.certify(close.clock().revision, cert, true).unwrap();
    }
    close
}

fn replay(host: &mut Water<'_, '_>) {
    let record = host.save();
    let books = [Axis, Commonwealth].map(|s| host.view(s).book.clone());
    host.restore(&record).unwrap();
    assert_eq!(host.save(), record);
    for (side, before) in [Axis, Commonwealth].into_iter().zip(books) {
        let v = host.view(side);
        assert_eq!(*v.book, before);
        assert_eq!(v.opening.axis.is_some(), side == Axis);
        assert_eq!(v.opening.commonwealth.is_some(), side == Commonwealth);
        assert_eq!(v.clock, record.terminal.view());
    }
}

fn issue(host: &mut Water<'_, '_>, side: Side, priorities: &[Recipient]) {
    let order = bot::choose(&host.view(side), priorities).unwrap();
    bot::act(host.seat(side).unwrap(), priorities).unwrap();
    assert_eq!(
        host.save().commands.last(),
        Some(&Entry::Ordered(side, order))
    );
    assert!(host.seat(side).is_none());
    assert!(bot::choose(&host.view(side), priorities).is_none());
    replay(host);
}

fn finish(host: &mut Water<'_, '_>) {
    let prior = host.view(Axis).book.vi.unwrap();
    assert_eq!(prior.toe, 5);
    for work in [Work::Reorganization, Work::Attrition] {
        let v = host.view(Axis).clock;
        assert_eq!(v.required, Required::Joint(work));
        let before = host.save();
        assert_eq!(
            host.certify(v.revision, Axis, work, false),
            Err(Error::Unconfirmed)
        );
        assert_eq!(host.save(), before);
        host.certify(v.revision, Axis, work, true).unwrap();
        replay(host);
        assert_eq!(host.view(Axis).book.vi, Some(prior));
        assert_eq!(bot::outcome(&host.view(Axis), FOOT), None);
        assert!(host.certify(v.revision, Axis, work, true).is_err());
        host.certify(v.revision, Commonwealth, work, true).unwrap();
        replay(host);
    }
    let done = host.save();
    let v = host.view(Axis);
    assert!(v.complete);
    let toe = if prior.dry_stages == 2 { 4 } else { 5 };
    assert_eq!(v.book.vi.unwrap().toe, toe);
    assert_eq!(
        bot::outcome(&v, FOOT),
        Some(Effect::Infantry {
            dry_stages: prior.dry_stages,
            toe
        })
    );
    assert!(host
        .certify(v.clock.revision, Axis, Work::Attrition, true)
        .is_err());
    assert_eq!(host.save(), done);
    replay(host);
}

#[test]
fn same_two_on_light_two_idle_active_and_changed_priority_under_both_declarations() {
    let opening = deploy(SPLIT);
    let loads = loads();
    let game = start(&opening, &loads, STATIONARY);
    for first in [Axis, Commonwealth] {
        let close = ready(&game, BOTH_AGAIN, "C3818", first);
        let open = |active| {
            close
                .restore(&close.save())
                .unwrap()
                .into_water(Evidence {
                    rnf_active: active,
                    rha_active: active,
                    ..evidence()
                })
                .unwrap()
        };
        let mut active = open(true);
        let mut idle = open(false);
        let mut guns = open(true);
        assert_eq!(idle.view(Axis), active.view(Axis));
        for (host, priorities, demand, pending, reserved) in [
            (&mut idle, &bot::ESCORT, 1, 1, 0),
            (&mut active, &bot::ESCORT, 17, 1, 1),
            (&mut guns, &GUNS_FIRST, 17, 0, 2),
        ] {
            let cw = host.view(Commonwealth);
            assert_eq!(cw.book.claims.iter().map(|c| c.demand).sum::<u32>(), demand);
            let load = cw.book.loads[0];
            assert_eq!(
                (load.carrier, load.hex, load.free()),
                (LightTwo(Rnf), "C3720", 2)
            );
            let clock = cw.clock;
            issue(host, Commonwealth, priorities);
            assert_eq!(host.view(Axis).clock, clock);
            let load = host.view(Commonwealth).book.loads[0];
            assert_eq!(
                (load.aboard, load.pending, load.reserved),
                (2, pending, reserved)
            );
        }
        assert_eq!(active.view(Axis), guns.view(Axis));
        assert_eq!(active.save().terminal, guns.save().terminal);
        assert_eq!(active.restore(&guns.save()), Err(Error::ReplayMismatch));
        assert_eq!(active.restore(&idle.save()), Err(Error::ReplayMismatch));
        for host in [&mut active, &mut idle, &mut guns] {
            issue(host, Axis, &bot::infantry());
            finish(host);
            let vi = host.view(Axis).book.vi.unwrap();
            assert_eq!((vi.dry_stages, vi.toe, vi.defense), (1, 5, Defense::Half));
            assert!(vi.capped_at_cpa && !vi.offensive_assault);
        }
        let cw = active.view(Commonwealth);
        assert_eq!(cw.book.loads[0].free(), 0);
        assert_eq!(cw.book.loads[0].aboard, 1);
        assert_eq!(
            bot::outcome(&cw, Vehicles(Trucks(Rnf))),
            Some(Effect::Vehicles {
                reserved: 1,
                short: 9
            })
        );
        assert_eq!(
            bot::outcome(&cw, Vehicles(RhaGuns)),
            Some(Effect::Vehicles {
                reserved: 0,
                short: 6
            })
        );
        assert_eq!(idle.view(Commonwealth).book.loads[0].free(), 1);
        let other = guns.view(Commonwealth);
        assert_eq!(other.book.loads[0].aboard, 2);
        assert_eq!(
            bot::outcome(&other, RNF),
            Some(Effect::Infantry {
                dry_stages: 1,
                toe: 3
            })
        );
        assert_eq!(active.restore(&guns.save()), Err(Error::ReplayMismatch));
        replay(&mut active);
    }
}

#[test]
fn split_light_stays_with_rha_and_no_remote_rnf_issue_is_possible() {
    let opening = Opening::prepare(
        points(0, 3),
        DutyGoal::Lift {
            keep_empty: points(0, 0),
        },
        SPLIT,
        Reading::RetainXxi,
        Continuity::UNCHANGED,
    )
    .unwrap();
    let loads = facts(Rha, 4, 13);
    let game = start(&opening, &loads, STATIONARY);
    let close = ready(&game, BOTH_AGAIN, "C3818", Axis);
    let mut host = close
        .into_water(Evidence {
            rnf_active: true,
            rha_active: true,
            ..evidence()
        })
        .unwrap();
    let cw = host.view(Commonwealth);
    assert_eq!(
        (cw.book.loads[0].carrier, cw.book.loads[0].hex),
        (LightTwo(Rha), "C3821")
    );
    assert_eq!(cw.book.claims[0].hex, "C3720");
    let rev = cw.clock.revision;
    let guns = Issue {
        from: LightTwo(Rha),
        to: Vehicles(RhaGuns),
        points: 1,
    };
    let before = host.save();
    for (revision, issues) in [
        (rev - 1, vec![guns]),
        (rev, vec![guns, guns]),
        (rev, vec![guns, Issue { to: RNF, ..guns }]),
        (
            rev,
            vec![Issue {
                from: DivisionLightOne,
                to: FOOT,
                ..guns
            }],
        ),
        (rev, vec![Issue { points: 3, ..guns }]),
    ] {
        assert_eq!(
            host.seat(Commonwealth)
                .unwrap()
                .submit(Allocation { revision, issues }),
            Err(Reject)
        );
        assert_eq!(host.save(), before);
        replay(&mut host);
    }
    issue(&mut host, Commonwealth, &bot::ESCORT);
    assert_eq!(
        host.view(Commonwealth).book.issues,
        [Issue { points: 2, ..guns }]
    );
    issue(&mut host, Axis, &bot::infantry());
    finish(&mut host);
    let cw = host.view(Commonwealth);
    assert_eq!(
        bot::outcome(&cw, RNF),
        Some(Effect::Infantry {
            dry_stages: 1,
            toe: 3
        })
    );
    assert_eq!(cw.book.loads[0].reserved, 2);
}

const DRY: Manifest = Manifest {
    water_access: AttachedOnly,
    stores_access: AttachedOnly,
    ..STATIONARY
};

#[test]
fn rest_and_drinking_water_do_not_clear_pasta_disorganization() {
    let opening = deploy(SPLIT);
    let loads = loads();
    let manifest = Manifest {
        initial_cohesion: -9,
        ..DRY
    };
    let game = start(&opening, &loads, manifest);
    let close = ready(&game, BOTH_AGAIN, "C3920", Commonwealth);
    let mut host = close.into_water(evidence()).unwrap();
    let old = host.view(Axis).opening.axis.unwrap();
    assert_eq!(old.closing.pasta, Pasta::Missed);
    assert_eq!(old.closing.allowance.cohesion(), -10);
    assert_eq!(old.closing.effective_cohesion(), -26);
    assert_eq!(old.allowance.cohesion(), -5);
    issue(&mut host, Axis, &[FOOT]);
    issue(&mut host, Commonwealth, &bot::ESCORT);
    finish(&mut host);
    let vi = host.view(Axis).book.vi.unwrap();
    assert_eq!((vi.dry_stages, vi.toe), (0, 5));
    assert_eq!(vi.effective_cohesion, -26);
    assert!(!vi.mobile && !vi.offensive_assault);
    assert_eq!(vi.defense, Defense::None);
}

#[test]
fn nine_at_home_split_over_two_lights_resets_only_ordinary_water() {
    let opening = deploy(SPLIT);
    let loads = loads();
    let mut manifest = DRY;
    // No whole-point loss. Seven pasta and five other issues leave 2 + 7.
    manifest.cargo.water = [14, 7];
    let game = start(&opening, &loads, manifest);
    let close = ready(&game, BOTH_AGAIN, "C3920", Commonwealth);
    let mut facts = evidence();
    facts.division.tanks = 4;
    let mut foot_first = bot::infantry().to_vec();
    foot_first.push(Vehicles(Ix));
    let armor_first = [
        Vehicles(Ix),
        Libyan("II/3L"),
        Libyan("VII/3L"),
        Libyan("XIV/4L"),
        Libyan("XV/4L"),
        Libyan("XVI/4L"),
        FOOT,
    ];
    for (priority, access, supplied) in [
        (&foot_first[..], SameHex, true),
        (&armor_first[..], SameHex, false),
        (&foot_first[..], AttachedOnly, false),
    ] {
        let mut host = close
            .restore(&close.save())
            .unwrap()
            .into_water(Evidence {
                axis_access: access,
                ..facts
            })
            .unwrap();
        let axis = host.view(Axis);
        let old = axis.opening.axis.unwrap();
        assert_eq!(old.division.cargo.water, [2, 7]);
        assert_eq!(
            (
                old.closing.short_turns(),
                old.closing.dry_stages(),
                old.closing.pasta
            ),
            (1, 1, Pasta::Missed)
        );
        let natural = old.allowance.cohesion();
        issue(&mut host, Axis, priority);
        let book = host.view(Axis).book;
        assert_eq!(book.loads[0].free() + book.loads[1].free(), 0);
        assert_eq!(
            book.loads[0].pending + book.loads[1].pending,
            if supplied { 6 } else { 5 }
        );
        issue(&mut host, Commonwealth, &bot::ESCORT);
        finish(&mut host);
        let axis = host.view(Axis);
        let vi = axis.book.vi.unwrap();
        assert_eq!(vi.effective_cohesion, natural);
        assert!(vi.capped_at_cpa);
        assert_eq!(
            axis.opening.axis.as_ref().unwrap().closing.pasta,
            Pasta::Missed
        );
        assert_eq!(
            (vi.dry_stages, vi.toe),
            if supplied { (0, 5) } else { (2, 4) }
        );
        let reserved = if supplied { 3 } else { 4 };
        assert_eq!(
            bot::outcome(&axis, Vehicles(Ix)),
            Some(Effect::Vehicles {
                reserved,
                short: 4 - reserved
            })
        );
        // Armor first spans the two surviving loads. Infantry first spends
        // the first Light before making any reservations.
        let left = if priority[0] == Vehicles(Ix) { 2 } else { 0 };
        for (load, amount) in axis.book.loads.iter().zip([left, reserved - left]) {
            assert_eq!(
                (load.aboard, load.reserved, load.free()),
                (amount, amount, 0)
            );
        }
    }
}

#[test]
fn aresca_requires_evidence_and_competes_locally_with_vi() {
    let opening = deploy(SPLIT);
    let loads = loads();
    let game = start(&opening, &loads, STATIONARY);
    let close = ready(&game, BOTH_AGAIN, "C3919", Axis);
    let open = |facts| close.restore(&close.save()).unwrap().into_water(facts);
    let mut facts = evidence();
    facts.aresca.battalion = 9;
    facts.aresca.water = Local::Unknown;
    assert!(matches!(open(facts), Err(Error::Unconfirmed)));
    facts.aresca.water = Local::CertifiedEmpty;
    assert!(matches!(
        open(Evidence {
            complete: false,
            ..facts
        }),
        Err(Error::Unconfirmed)
    ));
    let mut empty = open(facts).unwrap();
    facts.aresca.water = Local::ArescaMediumOne {
        setup: 10,
        pasta_paid: true,
    };
    let mut infantry = open(facts).unwrap();
    let mut tanks = open(facts).unwrap();
    facts.aresca.battalion = 8;
    let mut fewer = open(facts).unwrap();
    assert_eq!(infantry.view(Commonwealth), fewer.view(Commonwealth));
    assert_eq!(infantry.view(Commonwealth), empty.view(Commonwealth));
    assert_eq!(infantry.restore(&fewer.save()), Err(Error::ReplayMismatch));
    assert_eq!(infantry.restore(&empty.save()), Err(Error::ReplayMismatch));
    let mut priority = bot::infantry().to_vec();
    priority.push(Vehicles(Xxi));
    let mut armor = priority.clone();
    armor.rotate_right(1);
    for (host, plan, demand, reserved, dry) in [
        (&mut empty, &priority, 9, 0, 1),
        (&mut infantry, &priority, 9, 8, 0),
        (&mut tanks, &armor, 9, 9, 1),
        (&mut fewer, &armor, 8, 8, 0),
    ] {
        issue(host, Axis, plan);
        let axis = host.view(Axis);
        assert_eq!(axis.book.loads[2].reserved, reserved);
        assert_eq!(axis.book.loads[2].pending, 1 - dry);
        issue(host, Commonwealth, &bot::ESCORT);
        finish(host);
        let axis = host.view(Axis);
        let local = axis.book.loads[2];
        assert_eq!(
            (local.carrier, local.hex, local.aboard, local.free()),
            (ArescaMediumOne, "C3919", reserved, 0)
        );
        assert_eq!(axis.book.vi.unwrap().dry_stages, dry as u8);
        assert_eq!(axis.book.loads[0].aboard, 19);
        assert_eq!(axis.book.loads[1].aboard, 38);
        assert_eq!(
            bot::outcome(&axis, Vehicles(Xxi)),
            Some(Effect::Vehicles {
                reserved,
                short: demand - reserved
            })
        );
    }
    assert_eq!(empty.view(Commonwealth), infantry.view(Commonwealth));
    assert_eq!(infantry.view(Commonwealth), tanks.view(Commonwealth));
    assert_eq!(tanks.restore(&infantry.save()), Err(Error::ReplayMismatch));
}

#[test]
fn remote_second_miss_costs_one_toe_only_at_joint_attrition_and_history_is_private() {
    let opening = deploy(SPLIT);
    let loads = loads();
    let fed = start(&opening, &loads, STATIONARY);
    let dry = start(&opening, &loads, DRY);
    let mut a = ready(&fed, BOTH_AGAIN, "C3818", Commonwealth)
        .into_water(evidence())
        .unwrap();
    let mut b = ready(&dry, BOTH_AGAIN, "C3818", Commonwealth)
        .into_water(evidence())
        .unwrap();
    assert_eq!(a.view(Commonwealth), b.view(Commonwealth));
    assert_ne!(a.view(Axis), b.view(Axis));
    assert_eq!(a.save().terminal, b.save().terminal);
    assert_eq!(b.restore(&a.save()), Err(Error::ReplayMismatch));
    for (host, previous) in [(&mut a, 0), (&mut b, 1)] {
        let axis = host.view(Axis);
        let vi = axis
            .book
            .claims
            .iter()
            .find(|c| c.recipient == FOOT)
            .unwrap();
        assert_eq!((vi.hex, vi.prior_dry), ("C3818", previous));
        assert!(vi.eligible.is_empty());
        issue(host, Axis, &bot::infantry());
        assert_eq!(host.view(Axis).book.issues.len(), 5);
        issue(host, Commonwealth, &bot::ESCORT);
        assert_eq!(host.view(Axis).book.vi.unwrap().dry_stages, previous + 1);
        finish(host);
        let axis = host.view(Axis);
        assert_eq!(axis.opening.axis.unwrap().closing.toe, 5);
        assert_eq!(axis.book.vi.unwrap().toe, 5 - u16::from(previous));
    }
    assert_eq!(a.view(Commonwealth), b.view(Commonwealth));
    // Same Normal result and public clock, different private weather dice.
    let mut other_dice = b.save();
    let cert = other_dice
        .prefix
        .commands
        .iter_mut()
        .find_map(|command| match command {
            Command::Certified(_, Cert::Weather { dice, .. }) => Some(dice),
            _ => None,
        })
        .unwrap();
    *cert = [1, 2];
    assert_eq!(b.restore(&other_dice), Err(Error::ReplayMismatch));
    let mut swapped = b.save();
    swapped.prefix = a.save().prefix;
    assert_eq!(b.restore(&swapped), Err(Error::ReplayMismatch));
    let mut changed = b.save();
    changed.commands.swap(0, 1);
    assert_eq!(b.restore(&changed), Err(Error::ReplayMismatch));
    replay(&mut b);
}
