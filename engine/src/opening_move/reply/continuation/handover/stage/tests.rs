//! §§6, 8, 13, 20, 21, 29, 48, 49–52, 55, 60 and 64.
//! See fixtures/opening-stage-close.md, paid 35 FP, 3/13 consumers.
use self::Action::*;
use super::super::Action as Prior;
use super::*;
use fixture::{Case, Run};
use full_clock as fc;
use Certification::{Clear, Work as W};
use Decision::{Retreated, Stayed};
use Parent::{Rha, Rnf};
use Work::*;
mod fixture;

fn certify(host: &mut Stage<'_>, clock: &mut FullClock, c: Certification) {
    let rev = clock.view().revision;
    host.certify(clock, rev, c, true).unwrap();
}

fn act(host: &mut Stage<'_>, clock: &mut FullClock, side: Side, action: Action) {
    let revision = clock.view().revision;
    assert!(host.seat(clock, side.other()).is_none());
    let mut seat = host.seat(clock, side).unwrap();
    assert_eq!(seat.view().axis.is_some(), side == Axis);
    assert_eq!(seat.view().commonwealth.is_some(), side == Commonwealth);
    assert_eq!(
        seat.submit(Order {
            revision: revision - 1,
            action
        }),
        Err(Reject)
    );
    let order = Order { revision, action };
    seat.submit(order).unwrap();
    assert_eq!(seat.submit(order), Err(Reject));
}

fn replay<'a, 's>(run: &'a Run<'s>, host: &'a Stage<'_>, clock: &'a FullClock) -> Replay<'a, 's> {
    Replay {
        handover: run.replay(),
        archive: run.archive(),
        commands: host.commands(),
        terminal: clock,
    }
}

fn close(host: &mut Stage<'_>, clock: &mut FullClock) {
    for w in [Breakdown, Position, BarragePlot] {
        for side in [Commonwealth, Axis] {
            certify(host, clock, W(Input::Seal(side, w)));
        }
    }
    certify(host, clock, W(Input::Complete(BarrageResolution)));
    assert!(host.seat(clock, Commonwealth).is_none());
    certify(host, clock, Clear(Clearance::Retreat));
    act(host, clock, Commonwealth, DeclineRetreat);
    for w in [ForceAssignment, AntiArmorFire] {
        for side in [Axis, Commonwealth] {
            certify(host, clock, W(Input::Seal(side, w)));
        }
    }
    for w in [AntiArmorLosses, CloseAssault, ReserveRelease] {
        certify(host, clock, W(Input::Complete(w)));
    }
    act(host, clock, Axis, Finish);
    let rev = clock.view().revision;
    assert_eq!(
        host.certify(
            clock,
            rev,
            Clear(Clearance::Convoy {
                forward_replacements_accounted: false
            }),
            true
        ),
        Err(Error::Unconfirmed)
    );
    certify(
        host,
        clock,
        Clear(Clearance::Convoy {
            forward_replacements_accounted: true,
        }),
    );
    act(host, clock, Axis, DeclineConvoy);
    assert_eq!(clock.view().required, Required::Host(AxisRail));
    certify(host, clock, W(Input::Complete(AxisRail)));
    for (c, a) in [
        (Clearance::Tow, DeclineTow),
        (Clearance::Maintenance, DeclineMaintenance),
    ] {
        certify(host, clock, Clear(c));
        act(host, clock, Axis, a);
    }
    let rev = clock.view().revision;
    for finding in [
        Patrol::Unresolved,
        Patrol::CommonwealthAntiArmorOrCloseAssault,
    ] {
        assert_eq!(
            host.certify(clock, rev, Clear(Clearance::Patrol(finding)), true),
            Err(Error::Unconfirmed)
        );
        assert!(host.seat(clock, Axis).is_none());
    }
    certify(
        host,
        clock,
        Clear(Clearance::Patrol(Patrol::NoCombatAnywhere)),
    );
    act(host, clock, Axis, DeclinePatrol);
    assert_eq!(clock.view().required, Required::Host(StageEnd));
    assert_eq!(
        host.view(clock, Axis)
            .unwrap()
            .axis
            .unwrap()
            .allowance
            .stage(),
        1
    );
    certify(host, clock, Certification::Close);
    let v = clock.view();
    assert_eq!(v.stage, Some(fc::Stage::Second));
    assert_eq!(v.date.turn(), 1);
    assert_eq!(v.first, None);
    assert_eq!(v.required, Required::ChooseOrder(Axis));
}

fn weather(dice: [u8; 2]) -> Certification {
    Certification::Weather {
        reading: weather::Reading::Clarification063,
        dice,
    }
}

#[test]
fn both_endings_split_and_reordered_portions_reach_pending_water_with_paid_books() {
    let case = Case::new();
    for (movers, prior, last, cp, action, first) in [
        (&[][..], Stayed, Prior::Hold, 0, First, Axis),
        (&[Rnf, Rha], Retreated, Prior::Hold, 1, Second, Commonwealth),
        (&[Rha], Stayed, Prior::MoveTo(WEST), 2, First, Axis),
        (
            &[Rnf],
            Retreated,
            Prior::MoveTo(FROM),
            2,
            Second,
            Commonwealth,
        ),
    ] {
        let run = case.run(prior, movers, last, false);
        let mut host = run.open();
        let mut clock = run.clock;
        let counters = host.view(&clock, Axis).unwrap().counters;
        close(&mut host, &mut clock);
        assert_eq!(host.original().finish(), run.host.finish());
        assert_eq!(host.original().own, run.host.own);
        let rev = clock.view().revision;
        assert!(host
            .certify(&mut clock, rev, weather([1, 1]), true)
            .is_err());
        act(&mut host, &mut clock, Axis, action);
        assert_eq!(clock.view().first, Some(first));
        assert_eq!(clock.view().actor(), Some(Axis));
        assert!(host.seat(&mut clock, Axis).is_none());
        certify(&mut host, &mut clock, weather([1, 1]));
        let rev = clock.view().revision;
        let mut invalid = Segment::PRINTED;
        invalid.swap(0, 1);
        assert!(host
            .certify(&mut clock, rev, Certification::Arrange(invalid), true)
            .is_err());
        certify(
            &mut host,
            &mut clock,
            Certification::Arrange(Segment::PRINTED),
        );
        assert_eq!(clock.view().required, Required::Joint(Water));
        let rev = clock.view().revision;
        assert!(host
            .certify(&mut clock, rev, W(Input::Seal(Axis, Water)), true)
            .is_err());
        for side in [Axis, Commonwealth] {
            assert!(host.seat(&mut clock, side).is_none());
            let v = host.view(&clock, side).unwrap();
            assert_eq!(v.weather, Some(weather::Weather::Normal));
            assert_eq!(v.counters, counters);
            assert_eq!(v.axis.is_some(), side == Axis);
            assert_eq!(v.commonwealth.is_some(), side == Commonwealth);
        }
        let axis = host.view(&clock, Axis).unwrap().axis.unwrap();
        assert_eq!(axis.closing.allowance.spent_half_cp(), 2 * cp);
        assert_eq!(axis.allowance.cohesion(), if cp == 0 { -2 } else { -7 });
        assert_eq!(axis.allowance.spent_half_cp(), 0);
        assert_eq!(axis.allowance.basic_cp(), 10);
        assert_eq!(axis.closing.ammo, 5);
        assert_eq!(axis.division, run.closed.audit().after);
        assert_eq!(axis.water_due, Some(1));
        let b = host
            .view(&clock, Commonwealth)
            .unwrap()
            .commonwealth
            .unwrap();
        assert_eq!(b.active_water_due, Some([4, 13]));
        assert_eq!(b.ammunition.personal, run.first_stop.personal.unwrap());
        assert_eq!(b.ammunition.lights, run.first_stop.lights.unwrap());
        assert_eq!(b.current.water.points, 2);
        assert_eq!(
            b.current.fuel.unwrap().points,
            16 - 3 * u32::from(movers.contains(&Rnf)) - 13 * u32::from(movers.contains(&Rha))
        );
        assert_eq!(b.current.occupancy, b.closing.occupancy);
        for (p, cpa) in [(Rnf, 20), (Rha, 15)] {
            let moved = movers.contains(&p);
            let old = b.closing.unit(p);
            let new = b.current.unit(p);
            assert_eq!(old.allowance.spent_half_cp(), if moved { 8 } else { 2 });
            assert_eq!(
                old.mediums.unwrap().stage.half_bp(),
                if moved { 16 } else { 4 }
            );
            if let Some(l) = old.lights {
                assert_eq!(l.stage.half_bp(), if moved { 22 } else { 6 });
            }
            assert_eq!(new.allowance.basic_cp(), cpa);
            assert_eq!(new.allowance.spent_half_cp(), 0);
            assert_eq!(new.water_issued, 0);
            assert!(!new.eligible);
            assert_eq!(new.assigned, old.assigned);
            for truck in [new.lights, new.mediums].into_iter().flatten() {
                assert_eq!(truck.allowance.spent_half_cp(), 0);
                assert_eq!(
                    truck.stage,
                    breakdown::Stage::new(
                        breakdown::Vehicle::Trucks,
                        breakdown::Weather::Normal,
                        truck.stage.mobile()
                    )
                    .unwrap()
                );
            }
        }
        assert_eq!(
            FullClock::replay(run.host.original.reply.start.rules, host.history()),
            Ok(clock)
        );
        assert_eq!(replay(&run, &host, &clock).recover(&host).unwrap(), host);
    }
}

#[test]
fn stage_does_not_supply_a_dry_unit_or_erase_prior_shortages() {
    let case = Case::new();
    let run = case.run(Stayed, &[], Prior::Hold, true);
    let mut host = run.open();
    let mut clock = run.clock;
    close(&mut host, &mut clock);
    act(&mut host, &mut clock, Axis, Second);
    certify(&mut host, &mut clock, weather([1, 1]));
    certify(
        &mut host,
        &mut clock,
        Certification::Arrange(Segment::PRINTED),
    );
    let axis = host.view(&clock, Axis).unwrap().axis.unwrap();
    assert_eq!(
        (axis.closing.short_turns(), axis.closing.dry_stages()),
        (1, 1)
    );
    assert_eq!(axis.allowance.cohesion(), -3);
    assert_eq!(axis.division, run.closed.audit().after);
    assert_eq!(axis.water_due, Some(1));
}

#[test]
fn partial_seals_pending_clearances_and_archives_are_bound_even_at_equal_revision() {
    let case = Case::new();
    let run = case.run(Stayed, &[], Prior::Hold, false);
    let mut host = run.open();
    let mut clock = run.clock;
    let rev = clock.view().revision;
    let seal = W(Input::Seal(Axis, Breakdown));
    assert_eq!(
        host.certify(&mut clock, rev, seal, false),
        Err(Error::Unconfirmed)
    );
    assert!(host.commands().is_empty());
    certify(&mut host, &mut clock, seal);
    assert_eq!(clock.view().revision, rev);
    assert!(host.view(&run.clock, Axis).is_none());
    assert!(host.certify(&mut clock, rev, seal, true).is_err());
    assert_eq!(replay(&run, &host, &clock).recover(&host).unwrap(), host);
    certify(
        &mut host,
        &mut clock,
        W(Input::Seal(Commonwealth, Breakdown)),
    );
    for w in [Position, BarragePlot] {
        for side in [Axis, Commonwealth] {
            certify(&mut host, &mut clock, W(Input::Seal(side, w)));
        }
    }
    certify(&mut host, &mut clock, W(Input::Complete(BarrageResolution)));
    certify(&mut host, &mut clock, Clear(Clearance::Retreat));
    let rev = clock.view().revision;
    assert_eq!(
        host.seat(&mut clock, Commonwealth).unwrap().submit(Order {
            revision: rev,
            action: Finish
        }),
        Err(Reject)
    );
    let mut r = replay(&run, &host, &clock);
    assert_eq!(r.recover(&host).unwrap(), host);
    let mut commands = host.commands().to_vec();
    commands.swap(0, 1);
    r.commands = &commands;
    assert!(r.recover(&host).is_err());
    r.commands = &host.commands()[..host.commands().len() - 1];
    assert!(r.recover(&host).is_err());
    r.commands = host.commands();
    let mut stop = run.first_stop.clone();
    stop.lights.as_mut().unwrap()[0].points = 0;
    r.archive.first_stop = &stop;
    assert!(r.recover(&host).is_err());
    r.archive = run.archive();
    let mut journal = r.archive.italian_order.clone();
    journal.order.personal.swap(1, 3);
    r.archive.italian_order = &journal;
    assert!(r.recover(&host).is_err());
    let mut r = replay(&run, &host, &clock);
    r.handover.commands = &r.handover.commands[..r.handover.commands.len() - 1];
    assert!(r.recover(&host).is_err());
}

#[test]
fn unresolved_weather_preserves_roll_and_stops_before_distribution() {
    let case = Case::new();
    let run = case.run(Stayed, &[], Prior::Hold, false);
    for dice in [[5, 5], [4, 1]] {
        let mut host = run.open();
        let mut clock = run.clock;
        close(&mut host, &mut clock);
        act(&mut host, &mut clock, Axis, First);
        let before = clock;
        let rev = clock.view().revision;
        assert!(host
            .certify(&mut clock, rev, weather([0, 2]), true)
            .is_err());
        certify(&mut host, &mut clock, weather(dice));
        assert!(host.blocked());
        assert_eq!(clock, before);
        assert!(host
            .certify(&mut clock, rev, weather([1, 1]), true)
            .is_err());
        assert_eq!(host.view(&clock, Commonwealth).unwrap().weather, None);
        assert_eq!(replay(&run, &host, &clock).recover(&host).unwrap(), host);
    }
}

#[test]
fn private_shortages_seals_and_same_result_dice_do_not_change_opposing_observations() {
    let case = Case::new();
    let wet = case.run(Stayed, &[], Prior::Hold, false);
    let dry = case.run(Stayed, &[], Prior::Hold, true);
    let (mut a, mut b) = (wet.open(), dry.open());
    let (mut ca, mut cb) = (wet.clock, dry.clock);
    assert_eq!(a.view(&ca, Commonwealth), b.view(&cb, Commonwealth));
    assert_ne!(a.view(&ca, Axis), b.view(&cb, Axis));
    assert!(Stage::open(&wet.host, &wet.replay(), dry.archive()).is_err());
    close(&mut a, &mut ca);
    close(&mut b, &mut cb);
    act(&mut a, &mut ca, Axis, First);
    act(&mut b, &mut cb, Axis, First);
    certify(&mut a, &mut ca, weather([1, 1]));
    certify(&mut b, &mut cb, weather([1, 2]));
    assert_eq!(a.view(&ca, Commonwealth), b.view(&cb, Commonwealth));
    let mut commands = a.commands().to_vec();
    *commands.last_mut().unwrap() = *b.commands().last().unwrap();
    let mut changed = replay(&wet, &a, &ca);
    changed.commands = &commands;
    assert!(changed.recover(&a).is_err());
}

#[test]
fn valid_physical_histories_cannot_replace_each_other_at_first_open_or_recovery() {
    use fixture::History::*;
    let case = Case::new();
    let run = |variant| case.run_with(Stayed, &[Rnf, Rha], Prior::Hold, false, variant);
    let base = run(Original);
    let mut stage = base.open();
    let mut clock = base.clock;
    certify(&mut stage, &mut clock, W(Input::Seal(Axis, Breakdown)));
    let original = base.archive();
    assert_eq!(original.closed.audit().after.cargo.water, [0, 9]);
    assert_eq!(original.closed.audit().after.personal, [5, 5, 5, 0, 0, 0]);
    assert_eq!(
        original.first_stop.lights.unwrap().map(|l| l.points),
        [1, 1]
    );
    for variant in [LessWater, OtherRecipients, LaterIssue, LeaveAboard] {
        let other = run(variant);
        let archive = other.archive();
        assert_eq!(base.clock, other.clock);
        assert_eq!(base.host.original, other.host.original);
        assert_eq!(base.host.commands(), other.host.commands());
        assert_eq!(original.closed.evidence(), archive.closed.evidence());
        match variant {
            LessWater => assert_eq!(archive.closed.audit().after.cargo.water, [0, 5]),
            OtherRecipients => {
                assert_eq!(archive.closed.audit().after.personal, [5, 5, 0, 5, 0, 0])
            }
            LaterIssue => {
                assert_eq!(original.first_stop, archive.first_stop);
                let mut moved = original.events.to_vec();
                let i = moved
                    .iter()
                    .position(|e| matches!(e, ammo::Event::Clock(_, Input::Seal(Axis, Supply))))
                    .unwrap();
                moved.swap(i - 1, i);
                assert_eq!(moved, archive.events);
            }
            LeaveAboard => {
                assert_eq!(archive.first_stop.lights.unwrap().map(|l| l.points), [2, 2]);
                assert_eq!(archive.first_stop.personal, Some(ammo::Issue::default()));
            }
            _ => unreachable!(),
        }

        // Each alternative is a real, successful game on its own.
        let alt = other.open();
        assert_eq!(
            replay(&other, &alt, &other.clock).recover(&alt).unwrap(),
            alt
        );
        assert_eq!(
            base.replay().recover_funded(&base.host, archive),
            Err(Error::ReplayMismatch)
        );
        assert_eq!(
            Stage::open(&base.host, &base.replay(), archive),
            Err(Error::ReplayMismatch)
        );
        let mut recovery = replay(&base, &stage, &clock);
        recovery.archive = archive;
        assert_eq!(recovery.recover(&stage), Err(Error::ReplayMismatch));
    }
    assert_eq!(
        replay(&base, &stage, &clock).recover(&stage).unwrap(),
        stage
    );

    let plain = run(Plain);
    assert_eq!(plain.replay().recover(&plain.host).unwrap(), plain.host);
    assert_eq!(
        Stage::open(&plain.host, &plain.replay(), original),
        Err(Error::ReplayMismatch)
    );
    assert_eq!(
        base.replay().recover(&base.host),
        Err(Error::ReplayMismatch)
    );
}
