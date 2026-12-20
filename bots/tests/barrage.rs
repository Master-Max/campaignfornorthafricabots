//! engine/fixtures/land-engagement.md, opposed-land.md, logistics-costs.md.
//! Host-only comparisons. No clock, event journal or rolls go to a policy.
#[path = "../examples/barrage.rs"]
mod demo;
use cna_engine::{
    clock::{Required, Work},
    full_clock as full,
    secrets::Class::{Armor, Gun, Infantry},
    Side::{Axis, Commonwealth},
};
use demo::{choose, press_again, Goal, Host, Position, Setup, Status::*};

const AX: &str = "axis";
const CW: &str = "commonwealth";
const LAND: Setup = Setup::Land {
    first: Axis,
    ammo: [8, 8],
};
const LOG: Setup = Setup::Detailed { dumps: [4, 24, 18] };
const GUNS: Goal = Goal {
    priority: Gun,
    focus: Some("C"),
};
const FOOT: Goal = Goal {
    priority: Infantry,
    focus: None,
};
const OPEN: [[u8; 2]; 2] = [[6, 5], [2, 3]];
const SECOND: [[u8; 2]; 2] = [[2, 6], [3, 6]];
const RETURN: [[u8; 2]; 2] = [[4, 1], [6, 2]];

fn replay(host: &Host) -> Host {
    let rebuilt = Host::restart(host.journal()).unwrap();
    assert_eq!(&rebuilt, host);
    rebuilt
}

#[test]
fn both_land_windows_from_the_blind_example_with_roles_reversed_too() {
    for (first, attacker, defender, i, opening, second) in [
        (Axis, AX, CW, 0, OPEN, SECOND),
        (
            Commonwealth,
            CW,
            AX,
            1,
            [OPEN[1], OPEN[0]],
            [SECOND[1], SECOND[0]],
        ),
    ] {
        let mut host = Host::new(Setup::Land {
            first,
            ammo: [8, 8],
        })
        .unwrap();
        let Position::Land(clock, _) = host.position() else {
            panic!()
        };
        assert_eq!(clock.required(), Required::Host(Work::Barrage));
        assert_eq!(clock.cycle(), Some(1));
        assert_eq!(clock.phasing(), Some(first));
        let rev = clock.revision();
        let stale = choose(&host.view(attacker).unwrap(), GUNS).unwrap();
        assert_eq!(
            host.plot_both([GUNS; 2]).unwrap().map(|a| a.actual_points),
            [11, 11]
        );
        assert_eq!(host.resolve(rev, opening), Some(Applied));
        let own = host.outcome(attacker).unwrap();
        assert_eq!((own.ammo, own.units[0]), (4, (Gun, 5, false)));
        assert!(press_again(&own, 0));
        assert!(!press_again(&own, 1));
        let other = host.outcome(defender).unwrap();
        assert_eq!((other.ammo, other.units[0]), (6, (Gun, 4, false)));
        assert_eq!(host.shots()[0][i].lost, 2);
        assert_eq!(host.shots()[0][1 - i].lost, 1);
        let at_retreat = host.position().revision();
        assert_eq!(at_retreat, rev + 1);
        assert!(host.repeat(defender, at_retreat).is_none());
        host.repeat(attacker, at_retreat).unwrap();
        let Position::Land(clock, _) = host.position() else {
            panic!()
        };
        assert_eq!(clock.required(), Required::Host(Work::Barrage));
        assert_eq!(clock.cycle(), Some(2));
        // G.3.c–f, G.4, Repeat, Movement, Breakdown, Position.
        assert_eq!(clock.revision(), at_retreat + 9);
        let rev2 = clock.revision();
        assert!(host.submit(attacker, stale).is_none());
        let pair = host.plot_both([GUNS; 2]).unwrap();
        assert_eq!([pair[i].actual_points, pair[1 - i].actual_points], [9, 7]);
        assert!(host.resolve(rev, opening).is_none());
        assert_eq!(host.resolve(rev2, second), Some(Applied));
        assert_eq!(host.shots()[1].map(|s| (s.lost, s.pinned)), [(0, false); 2]);
        let Position::Land(clock, forces) = host.position() else {
            panic!()
        };
        assert_eq!(clock.required(), Required::Host(Work::RetreatBeforeAssault));
        for (j, cp, ammo, fuel) in [(i, 12, 0, 3), (1 - i, 6, 4, 4)] {
            let f = &forces[j];
            let source = &f.supply.as_ref().unwrap().unit;
            assert_eq!((source.ammo, source.fuel), (ammo, fuel));
            assert_eq!(f.gun.allowance.spent_half_cp(), 2 * cp);
            assert_eq!(f.foot.allowance.spent_half_cp(), 2 * cp);
        }
        assert_eq!(forces[i].foot.allowance.cohesion(), -2);
        assert!(host.repeat(attacker, clock.revision()).is_none());
        replay(&host);
    }
}

#[test]
fn private_target_goals_change_who_is_pinned_until_combat_ends() {
    let mut host = Host::new(LAND).unwrap();
    let rev = host.position().revision();
    let pair = host.plot_both([FOOT, GUNS]).unwrap();
    assert_eq!(pair.map(|a| a.target.class), [Infantry, Gun]);
    host.resolve(rev, [[4, 5], [2, 3]]).unwrap();
    assert_eq!(host.outcome(CW).unwrap().units[1], (Infantry, 5, true));
    assert_eq!(host.outcome(AX).unwrap().units[0], (Gun, 5, false));
    host.repeat(AX, host.position().revision()).unwrap();
    let Position::Land(_, f) = host.position() else {
        panic!()
    };
    assert!(!f[1].foot.pinned);
    assert_eq!(f[1].foot.toe, 5);
    assert!(host.view(CW).unwrap().own_plot.is_none());
    assert!(host.view(CW).unwrap().announcements.is_none());
    replay(&host);
}

#[test]
fn detailed_clock_charges_every_firing_toe_even_when_the_last_gun_dies() {
    for order in [[AX, CW], [CW, AX]] {
        let mut host = Host::new(LOG).unwrap();
        let Position::Detailed(clock, _, None) = host.position() else {
            panic!()
        };
        assert_eq!(
            clock.view().required,
            full::Required::Joint(full::Work::BarragePlot)
        );
        assert_eq!(clock.view().cycle, Some(1));
        let rev = clock.view().revision;
        for actor in order {
            let choice = choose(&host.view(actor).unwrap(), GUNS).unwrap();
            host.submit(actor, choice).unwrap();
        }
        let pair = host.publish(rev).unwrap();
        assert_eq!(
            pair.map(|a| (a.target.hex, a.actual_points)),
            [("A", 9), ("C", 1)]
        );
        let Position::Detailed(clock, _, None) = host.position() else {
            panic!()
        };
        assert_eq!(
            clock.view().required,
            full::Required::Host(full::Work::BarrageResolution)
        );
        assert_eq!(clock.view().revision, rev + 1);
        assert!(host.resolve(rev, RETURN).is_none());
        assert_eq!(host.resolve(rev + 1, RETURN), Some(Applied));
        let Position::Detailed(clock, _, Some(r)) = host.position() else {
            panic!()
        };
        assert_eq!(
            clock.view().required,
            full::Required::Host(full::Work::RetreatBeforeAssault)
        );
        assert_eq!(clock.view().revision, rev + 2);
        assert_eq!(host.shots()[0].map(|s| s.lost), [1, 1]);
        assert_eq!(r[1].ammo.stocks["A"].points, 0);
        assert_eq!(r[0].ammo.stocks["B"].points, 0);
        assert_eq!(r[0].ammo.stocks["C"].points, 2);
        assert!(r[1].ammo.toes.is_empty());
        assert_eq!(r[0].ammo.toes.len(), 9);
        let cw = host.outcome(CW).unwrap();
        assert_eq!(cw.ammo, 0);
        assert_eq!(cw.units, [(Armor, 8, false), (Gun, 0, false)]);
        assert_eq!(host.outcome(AX).unwrap().ammo, 2);
        assert!(host.outcome("spy").is_none());
        assert!(host.repeat(AX, rev + 2).is_none());
        replay(&host);
    }
}

#[test]
fn authorized_blind_handles_only_and_no_readiness_leak() {
    for setup in [LAND, LOG] {
        let mut host = Host::new(setup).unwrap();
        let before = host.clone();
        let ax = host.view(AX).unwrap();
        let cw = host.view(CW).unwrap();
        let order = choose(&ax, GUNS).unwrap();
        assert!(host.view("spy").is_none());
        assert!(host.submit("spy", order).is_none());
        assert!(host.submit(CW, order).is_none());
        assert!(host.resolve(ax.revision, OPEN).is_none());
        assert_eq!(host, before);
        host.submit(AX, order).unwrap();
        let saved = host.clone();
        assert!(host.publish(ax.revision).is_none());
        assert!(host.submit(AX, order).is_none());
        assert_eq!(host, saved);
        assert_eq!(host.view(CW), Some(cw.clone()));
        let mut different = before;
        let other = choose(
            &ax,
            Goal {
                priority: if setup == LAND { Infantry } else { Armor },
                focus: None,
            },
        )
        .unwrap();
        assert_ne!(order, other);
        different.submit(AX, other).unwrap();
        assert_eq!(different.view(CW), Some(cw));
        replay(&host);
    }
    let mut host = Host::new(LOG).unwrap();
    let v = host.view(CW).unwrap();
    assert_eq!(choose(&v, GUNS).unwrap().target.hex, "C");
    assert_eq!(
        choose(
            &v,
            Goal {
                focus: Some("B"),
                ..GUNS
            }
        )
        .unwrap()
        .target
        .hex,
        "B"
    );
    assert_eq!(choose(&v, FOOT).unwrap().target.class, Infantry);
}

#[test]
fn disclosed_plots_survive_restart_and_bad_faces_in_all_three_windows() {
    for (setup, repeat, dice) in [
        (LAND, false, OPEN),
        (LAND, true, SECOND),
        (LOG, false, RETURN),
    ] {
        let mut initial = Host::new(setup).unwrap();
        if repeat {
            initial.plot_both([GUNS; 2]).unwrap();
            initial
                .resolve(initial.position().revision(), OPEN)
                .unwrap();
            initial.repeat(AX, initial.position().revision()).unwrap();
        }
        let view = initial.view(CW).unwrap();
        let replacement = choose(&view, FOOT).unwrap();
        let pair = initial.plot_both([GUNS; 2]).unwrap();
        let rev = initial.position().revision();
        assert_ne!(pair[1].target, replacement.target);
        let mut clean = replay(&initial);
        assert_eq!(clean.resolve(rev, dice), Some(Applied));
        for bad in 0..4 {
            let mut corrupt = dice;
            corrupt[bad / 2][bad % 2] = if bad % 2 == 0 { 0 } else { 7 };
            let mut host = initial.clone();
            assert_eq!(host.resolve(rev, corrupt), Some(CorrectMalformedFaces));
            let mut recovered = replay(&host);
            for actor in [AX, CW] {
                let locked = recovered.view(actor).unwrap();
                assert_eq!(locked.announcements, Some(pair));
                assert_eq!(locked.own_plot, Some(pair[usize::from(actor == CW)].target));
                assert!(choose(&locked, FOOT).is_none());
                assert!(recovered.outcome(actor).is_none());
            }
            assert_eq!(recovered.position(), initial.position());
            assert_eq!(recovered.shots(), initial.shots());
            assert!(recovered.submit(CW, replacement).is_none());
            assert!(recovered.repeat(AX, rev).is_none());
            assert!(recovered.publish(rev).is_none());
            let mut switched = dice;
            let untouched = &mut switched[bad / 2][1 - bad % 2];
            *untouched = *untouched % 6 + 1;
            assert!(recovered.resolve(rev, switched).is_none());
            assert_eq!(recovered, host);
            assert_eq!(recovered.resolve(rev, dice), Some(Applied));
            assert_eq!(recovered.position(), clean.position());
            assert_eq!(recovered.shots(), clean.shots());
            assert!(recovered.view(CW).is_none());
            assert!(recovered.resolve(rev, dice).is_none());
            replay(&recovered);
        }
    }
}

#[test]
fn stock_shortages_block_both_reservations_without_swapping_payment_models() {
    for ammo in [[3, 8], [8, 1]] {
        assert!(Host::new(Setup::Land { first: Axis, ammo }).is_none());
    }
    for dumps in [[3, 24, 18], [4, 23, 18], [4, 24, 15]] {
        assert!(Host::new(Setup::Detailed { dumps }).is_none());
    }
    let mut host = Host::new(Setup::Land {
        first: Axis,
        ammo: [4, 2],
    })
    .unwrap();
    host.plot_both([GUNS; 2]).unwrap();
    host.resolve(host.position().revision(), OPEN).unwrap();
    let before = host.clone();
    assert!(host.repeat(AX, host.position().revision()).is_none());
    assert_eq!(host, before);
}

// §3.6 and §48 H.3.b. The host binds actors, only the view reaches choose.
// The second seat submits the same ID whether or not the first used it.
#[test]
fn a_competing_id_or_hidden_target_cannot_change_the_other_seats_reply() {
    use cna_engine::{
        orders::{OrderError::*, Request},
        secrets::Error::*,
    };

    for (first, second, alternate) in [
        (
            AX,
            CW,
            Goal {
                priority: Armor,
                focus: None,
            },
        ),
        (CW, AX, FOOT),
    ] {
        let empty = Host::new(LOG).unwrap();
        let mut reference = empty.clone();
        let view = reference.view(second).unwrap();
        let own = Request {
            id: "001",
            intent: choose(&view, GUNS).unwrap(),
        };
        let first_view = reference.view(first).unwrap();
        let guns = choose(&first_view, GUNS).unwrap();
        let other = choose(&first_view, alternate).unwrap();
        assert_ne!(guns, other);
        assert_eq!(reference.request(second, own), Ok(own.intent));
        let waiting = reference.view(second).unwrap();
        for (id, intent) in [("001", guns), ("1", guns), ("001", other), ("1", other)] {
            let mut host = empty.clone();
            let hidden = Request { id, intent };
            assert_eq!(host.request(first, hidden), Ok(intent));
            let mut host = replay(&host);
            assert_eq!(host.view(second), Some(view.clone()));
            let before = host.clone();
            assert_eq!(host.request("spy", hidden), Err(Rejected(WrongSeat)));
            assert_eq!(host.request(second, hidden), Err(Rejected(InvalidTarget)));
            assert_eq!(host, before);
            assert_eq!(host.request(second, own), Ok(own.intent));
            assert_eq!(host.view(second), Some(waiting.clone()));
            let locked = host.clone();
            assert_eq!(
                host.request(second, Request { id: "1", ..own }),
                Err(Rejected(AlreadyPlotted))
            );
            assert_eq!(host.request(first, hidden), Ok(intent));
            assert_eq!(host.request(second, own), Ok(own.intent));
            assert_eq!(host, locked);

            let pair = host.publish(view.revision).unwrap();
            let mut host = replay(&host);
            assert_eq!(host.view(second).unwrap().announcements, Some(pair));
            let disclosed = host.clone();
            assert_eq!(host.request(second, own), Ok(own.intent));
            assert_eq!(
                host.request(second, Request { id: "1", ..own }),
                Err(Rejected(StaleRevision))
            );
            assert_eq!(host, disclosed);
        }
    }
}

#[test]
fn detailed_owner_retries_survive_disclosure_correction_and_settlement() {
    use cna_engine::{
        orders::{OrderError::*, Request},
        protocol::MAX_ID_BYTES,
        secrets::Error::*,
    };

    let mut host = Host::new(LOG).unwrap();
    let view = host.view(CW).unwrap();
    let rev = view.revision;
    let request = Request {
        id: "001",
        intent: choose(&view, GUNS).unwrap(),
    };
    let other = choose(&view, FOOT).unwrap();
    let stale = cna_engine::secrets::Order {
        expected_revision: rev + 1,
        ..request.intent
    };
    let initial = host.clone();
    for id in ["", &"x".repeat(MAX_ID_BYTES + 1)] {
        assert_eq!(
            host.request(CW, Request { id, ..request }),
            Err(InvalidRequestId)
        );
    }
    assert_eq!(
        host.request(
            CW,
            Request {
                intent: stale,
                ..request
            }
        ),
        Err(Rejected(StaleRevision))
    );
    assert_eq!(host, initial);

    let receipt = host.request(CW, request).unwrap();
    assert_eq!(receipt, request.intent);
    let check = |host: &mut Host| {
        let saved = host.clone();
        for _ in 0..2 {
            assert_eq!(host.request(CW, request), Ok(receipt));
            for intent in [other, stale] {
                assert_eq!(
                    host.request(CW, Request { intent, ..request }),
                    Err(RequestIdConflict)
                );
            }
            assert!(matches!(
                host.request(CW, Request { id: "1", ..request }),
                Err(Rejected(_))
            ));
            assert_eq!(*host, saved);
            *host = replay(host);
        }
    };
    check(&mut host);
    let ax = choose(&host.view(AX).unwrap(), GUNS).unwrap();
    host.request(
        AX,
        Request {
            id: "1",
            intent: ax,
        },
    )
    .unwrap();
    check(&mut host);
    let pair = host.publish(rev).unwrap();
    let published = host.position().clone();
    let rev = published.revision();
    check(&mut host);
    let mut clean = host.clone();
    assert_eq!(clean.resolve(rev, RETURN), Some(Applied));
    assert_eq!(
        host.resolve(rev, [[4, 1], [6, 0]]),
        Some(CorrectMalformedFaces)
    );
    check(&mut host);
    assert_eq!(host.view(CW).unwrap().announcements, Some(pair));
    assert_eq!(host.position(), &published);
    assert!(host.shots().is_empty());
    assert!(host.publish(rev).is_none());
    assert!(host.resolve(rev, [[4, 1], [5, 2]]).is_none());
    assert_eq!(host.resolve(rev, RETURN), Some(Applied));
    check(&mut host);
    assert!(host.view(CW).is_none());
    assert!(host.resolve(rev, RETURN).is_none());
    assert_eq!(host.position(), clean.position());
    assert_eq!(host.shots(), clean.shots());
    assert_eq!(host.shots().len(), 1);
    assert_eq!(host.outcome(AX).unwrap().ammo, 2);
    assert_eq!(host.outcome(CW).unwrap().ammo, 0);
}
