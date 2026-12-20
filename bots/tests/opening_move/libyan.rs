//! §§48–53, 59.42–45, 60.31, 64.2–4, September 100–101 and 110.
//! C3920 witness in frontier-ammo.md and VI receipts in opening-foot-supply.md.
use super::*;
use cna_engine::{
    foot_supply::{Issue, Source, Stock},
    libyan_supply::{Access::AttachedOnly, Facts as Manifest, HqCost, Users, VI},
    opening_move::ammunition::Event,
};
use demo::{
    ammo::Goal::{AntiArmor, BothClose},
    libyan::{Goal::*, STATIONARY},
};

fn paid() -> Facts {
    let mut loads = facts(Rnf, 11, 6);
    loads.loads.fuel.as_mut().unwrap().points = 35;
    loads
}

fn scarce(n: usize) -> Manifest {
    let mut f = STATIONARY;
    f.cargo.ammo = std::array::from_fn(|i| n.saturating_sub(i * 2).min(2) as u32);
    f
}

#[test]
fn each_sealer_funds_only_feasible_water_and_issues_before_distribution() {
    let opening = deploy(SPLIT);
    let loads = paid();
    // Conditional §52.42 upper bound. No inference about actual movement.
    let mut manifest = Manifest {
        users: Users {
            tanks: 9,
            artillery: 12,
            hq_guns: 2,
            light: 15,
            medium: 15,
        },
        ..STATIONARY
    };
    for first in [Axis, Commonwealth] {
        for (hq, left) in [(HqCost::UnitsOnly, 18), (HqCost::PlusGuns, 10)] {
            manifest.hq = hq;
            manifest.cargo.water = [40, 29];
            assert!(matches!(
                opening.open_funded(&loads, manifest, Screen, BothClose, first),
                Err(Error::InvalidSetup)
            ));
            manifest.cargo.water = [40, 30];
            let mut run = opening
                .open_funded(&loads, manifest, Screen, BothClose, first)
                .unwrap();
            let mut clock = run.initial_clock();
            let prefix = run.prefix();
            let record = prefix.physical.as_ref().unwrap();
            let before = &record.journal.prefix;
            let order = record.journal.order;
            assert_eq!(before, &prefix.steps[..before.len()]);
            assert_eq!(
                prefix.steps[before.len()],
                (order.revision, Input::Seal(Axis, Work::Supply))
            );
            assert_eq!(
                before.last().unwrap().1 == Input::Seal(Commonwealth, Work::Supply),
                first == Commonwealth
            );
            assert!(!before
                .iter()
                .any(|(_, i)| matches!(i, Input::Seal(_, Work::Water))));
            let audit = record.audit;
            assert_eq!(audit.opening, manifest);
            assert_eq!(audit.water_loss, [2, 1]);
            assert_eq!(audit.fuel_loss, 1);
            assert_eq!((audit.division_pasta, audit.division_water), (7, 58));
            assert_eq!(audit.division_stores + 20, 225 - left);
            let own = audit.after;
            assert_eq!(own.cargo.stores.iter().sum::<u32>(), left);
            assert_eq!(own.cargo.water, [0; 2]);
            assert!(own.water_distributed);
            assert_eq!(own.cargo.fuel, 10);
            assert_eq!(own.tank_fuel, [1; 9]);
            assert_eq!(own.cargo.ammo, [0; 8]);
            assert_eq!(own.personal, [5, 5, 5, 0, 0, 0]);
            assert_eq!(order.personal, own.personal);
            let evidence = prefix.supply.as_ref().unwrap();
            assert_eq!(evidence.receipts, audit.vi);
            assert_eq!(audit.vi[1].issue, Issue::CarryAmmo(5));
            assert_eq!(audit.vi[1].revision, order.revision);
            assert_eq!(audit.vi[2].issue, Issue::Water(1));
            assert_eq!(
                evidence.source,
                Source::Issued {
                    stock: Stock {
                        stores: 20,
                        water: 2,
                        ammo: 5
                    },
                    rules: prefix.rules,
                    prefix: prefix.steps.clone().into_boxed_slice(),
                }
            );
            assert_eq!(
                run.observe(&mut clock, Axis).unwrap().division_supply,
                Some(own)
            );
            assert!(run
                .observe(&mut clock, Commonwealth)
                .unwrap()
                .division_supply
                .is_none());
            let combat = reply_host::window_from_run(run, Eligibility::CLEAR, first, BOTH);
            assert_eq!(
                combat.audit().unwrap().remaining,
                Stock {
                    stores: 0,
                    water: 0,
                    ammo: 0
                }
            );
            assert_eq!(combat.audit().unwrap().water_loss, 0);
            assert_eq!(combat.division_supply(Axis), Some(own));
        }
    }
}

#[test]
fn priorities_and_access_drive_the_issue_and_the_quiet_repeat_preserves_every_load() {
    let loads = paid();
    let dry = Manifest {
        water_access: AttachedOnly,
        ..STATIONARY
    };
    let barred = Manifest {
        ammo_access: AttachedOnly,
        ..scarce(10)
    };
    for (manifest, goal, personal, cargo, decision) in [
        (STATIONARY, Screen, [5, 5, 5, 0, 0, 0], 0, Stayed),
        (dry, Screen, [5, 5, 5, 0, 0, 0], 0, Retreated),
        (scarce(10), Screen, [5, 5, 0, 0, 0, 0], 0, Stayed),
        (scarce(10), ThirdRegiment, [5, 0, 5, 0, 0, 0], 0, Retreated),
        (scarce(10), FourthRegiment, [0, 0, 0, 5, 5, 0], 0, Retreated),
        (barred, Screen, [5, 0, 5, 0, 0, 0], 0, Retreated),
        (scarce(4), Screen, [0; 6], 4, Retreated),
    ] {
        for first in [Axis, Commonwealth] {
            let opening = Opening::prepare(
                points(5, 5),
                DutyGoal::Lift {
                    keep_empty: points(5, 2),
                },
                SPLIT,
                Reading::AttachXx,
                Continuity::UNCHANGED,
            )
            .unwrap();
            let run = opening
                .open_funded(&loads, manifest, goal, AntiArmor, first)
                .unwrap();
            assert_eq!(run.prefix().reading, Reading::AttachXx);
            let mut combat = reply_host::window_from_run(run, Eligibility::CLEAR, first, BOTH);
            let stock = combat.division_supply(Axis).unwrap();
            assert!(combat.division_supply(Commonwealth).is_none());
            assert_eq!(stock.personal, personal);
            assert_eq!(stock.cargo.ammo.iter().sum::<u32>(), cargo);
            assert_eq!(
                stock.retained() + personal[VI] + cargo,
                manifest.cargo.ammo.iter().sum::<u32>()
            );
            let before = combat.view(Axis).axis.unwrap().foot.unwrap();
            assert_eq!(before.ammo, personal[VI]);
            assert_eq!(
                before.water_issued,
                u32::from(manifest.water_access != AttachedOnly)
            );
            let order =
                policy::respond(combat.seat(Axis).unwrap(), ReplyGoal { reserve_cp: 9 }).unwrap();
            assert_eq!(order.decision, decision);
            let saved = combat.save();
            let combat = combat.restore(&saved).unwrap();
            let mut host = combat.follow_up(&saved, QUIET).unwrap();
            let check = |host: &FollowUp<'_, '_>| {
                assert_eq!(host.division_supply(Axis), Some(stock));
                assert!(host.division_supply(Commonwealth).is_none());
                assert!(host.current_ammo(Axis, Rha).is_none());
                assert_eq!(host.current_ammo(Commonwealth, Rha).unwrap().personal[0], 3);
                let view = host.view(Axis);
                let foot = view.axis.unwrap().foot.unwrap();
                assert_eq!(foot.ammo, personal[VI]);
                let vi = view
                    .counters
                    .iter()
                    .find(|c| c.front == foot.front)
                    .unwrap();
                assert_eq!(
                    vi.hex,
                    if decision == Retreated {
                        "C3919"
                    } else {
                        "C3920"
                    }
                );
                assert_eq!(
                    foot.allowance.remaining_half_cp(),
                    if decision == Retreated { 18 } else { 20 }
                );
            };
            check(&host);
            choose_cycle(&mut host);
            check(&host);
            for next in [Repeat, Move(Rha), Move(Rnf), Done] {
                assert_eq!(act(&mut host, PAIR).action, next);
                check(&host);
            }
            certify(
                &mut host,
                Input::Complete(Work::Movement { reacting: Axis }),
            );
            check(&host);
            assert_eq!(host.clock().required, Required::Joint(Work::Breakdown));
        }
    }
}

#[test]
fn interchangeable_totals_and_clocks_do_not_authenticate_other_private_histories() {
    let opening = deploy(SPLIT);
    let loads = paid();
    let play = |manifest, goal, first| {
        let mut host = opening
            .open_funded(&loads, manifest, goal, AntiArmor, first)
            .unwrap();
        let mut clock = host.initial_clock();
        policy::act(host.seat(&mut clock, Commonwealth).unwrap(), BOTH)
            .unwrap()
            .unwrap();
        (host.save(&clock).unwrap(), clock, host)
    };
    let (saved, mut end, mut host) = play(scarce(10), ThirdRegiment, Axis);
    let mut other_loads = scarce(10);
    other_loads.cargo.ammo.reverse(); // emptied at C.6, identical closing balances
    for (other, mut clock, mut alternate) in [
        play(scarce(10), FourthRegiment, Axis),
        play(other_loads, ThirdRegiment, Axis),
        play(scarce(10), Screen, Axis),
        play(scarce(10), ThirdRegiment, Commonwealth),
    ] {
        assert_eq!(clock, end);
        assert_eq!(
            alternate.observe(&mut clock, Commonwealth),
            host.observe(&mut end, Commonwealth)
        );
        assert!(host.restore(&other, &end).is_none());
        let mut changed = saved.clone();
        changed.prefix.physical = other.prefix.physical;
        assert!(host.restore(&changed, &end).is_none());
    }
    // Swap the very first joint seals everywhere, leaving the later §48
    // stores, C.6 and water seals untouched. Even this valid clock is foreign.
    let mut swap = saved.clone();
    let i = swap
        .prefix
        .steps
        .iter()
        .position(|(_, input)| matches!(input, Input::Seal(..)))
        .unwrap();
    swap.steps.swap(i, i + 1);
    swap.prefix.steps.swap(i, i + 1);
    swap.prefix
        .physical
        .as_mut()
        .unwrap()
        .journal
        .prefix
        .swap(i, i + 1);
    let Source::Issued { prefix, .. } = &mut swap.prefix.supply.as_mut().unwrap().source else {
        panic!()
    };
    prefix.swap(i, i + 1);
    let events = &mut swap.ammunition.as_mut().unwrap().events;
    let j = events
        .iter()
        .position(|e| matches!(e, Event::Clock(_, Input::Seal(..))))
        .unwrap();
    events.swap(j, j + 1);
    assert_eq!(FullClock::replay(swap.prefix.rules, &swap.steps), Ok(end));
    assert!(host.restore(&swap, &end).is_none());
    for edit in 0..4 {
        let mut changed = saved.clone();
        let record = changed.prefix.physical.as_mut().unwrap();
        match edit {
            0 => record.journal.order.personal[VI] = 4,
            1 => record.audit.after.cargo.fuel += 1,
            2 => record.audit.opening.hq = HqCost::PlusGuns,
            _ => changed.prefix.physical = None,
        }
        assert!(host.restore(&changed, &end).is_none());
    }
    assert_eq!(host.save(&end).unwrap(), saved);
    host.restore(&saved, &end).unwrap();
}

#[test]
fn identical_vi_receipts_never_replace_the_division_or_disclose_its_recipients() {
    let opening = deploy(SPLIT);
    let loads = paid();
    let play = |goal, ammo| {
        let run = opening
            .open_funded(&loads, scarce(10), goal, ammo, Commonwealth)
            .unwrap();
        let mut combat = reply_host::window_from_run(run, Eligibility::CLEAR, Axis, BOTH);
        policy::respond(combat.seat(Axis).unwrap(), ReplyGoal { reserve_cp: 9 }).unwrap();
        combat
    };
    let original = play(ThirdRegiment, AntiArmor);
    let other = play(FourthRegiment, AntiArmor);
    let british = play(ThirdRegiment, BothClose);
    let saved = original.save();
    let alternate = other.save();
    assert_eq!(saved.facts, alternate.facts);
    assert_eq!(saved.terminal, alternate.terminal);
    assert_eq!(saved.effect, alternate.effect);
    assert_ne!(original.division_supply(Axis), other.division_supply(Axis));
    assert_eq!(original.view(Commonwealth), other.view(Commonwealth));
    assert_eq!(original.view(Axis), british.view(Axis));
    assert_eq!(
        original.division_supply(Axis),
        british.division_supply(Axis)
    );
    assert!(original.restore(&alternate).is_none());
    assert!(matches!(
        original.follow_up(&alternate, QUIET),
        Err(Error::ReplayMismatch)
    ));
    let mut host = original.follow_up(&saved, QUIET).unwrap();
    let mut substitute = other.follow_up(&alternate, QUIET).unwrap();
    for run in [&mut host, &mut substitute] {
        choose_cycle(run);
        assert_eq!(act(run, PAIR).action, Repeat);
        assert_eq!(act(run, PAIR).action, Move(Rha));
    }
    assert_eq!(host.view(Commonwealth), substitute.view(Commonwealth));
    assert_eq!(host.save().terminal, substitute.save().terminal);
    assert!(host.restore(&substitute.save()).is_none());
    resume(&mut host);

    for fixture in [Provision::EMPTY, Provision::DivisionFirstLine] {
        let run = opening
            .open_with_ammo(&loads, fixture, AntiArmor, Commonwealth)
            .unwrap();
        assert!(run.prefix().physical.is_none());
        let combat = reply_host::window_from_run(run, Eligibility::CLEAR, Axis, BOTH);
        assert!(combat.division_supply(Axis).is_none());
        assert!(!matches!(
            combat.audit().unwrap().evidence.source,
            Source::Issued { .. }
        ));
    }
    assert!(matches!(
        mounted().open_funded(&loads, STATIONARY, Screen, AntiArmor, Axis),
        Err(Error::InvalidSetup)
    ));
}
