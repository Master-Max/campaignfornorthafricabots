//! §§64.3, 60.31, 59.2, OA pp. 148–149 and fixtures/aresca-occupancy.md.
use super::*;
use crate::{
    setup::libyan_deployment::{Choice, Ledger, Order},
    stacking::{AirSite, Occupant, Position, Route, Terrain, Timing},
};
use std::collections::BTreeSet;
use Reading::*;
use Side::{Axis, Commonwealth};

fn seal(setup: &Setup, choice: Choice) -> Ledger {
    let mut ledger = Ledger::opening(setup).unwrap();
    ledger
        .seat(Axis)
        .unwrap()
        .submit(Order {
            revision: 0,
            choice,
        })
        .unwrap();
    ledger
}

#[test]
fn joint_roster_keeps_actual_pescatori_and_five_external_attachments() {
    let setup = Setup::opening().unwrap();
    for choice in [Choice::Intact, Choice::SeparateViOnFoot] {
        let ledger = seal(&setup, choice);
        let sealed = ledger.completed().unwrap();
        for reading in [RetainXxi, AttachXx, StrictSubtraction] {
            let command = TankCommand::opening(&setup, sealed, reading).unwrap();
            assert_eq!(command.view(Commonwealth), Err(Error::Unavailable));
            let v = command.view(Axis).unwrap();
            assert_eq!(v.reading, reading);
            assert_eq!(v.entries.len(), 12);
            assert_eq!(
                v.entries
                    .iter()
                    .map(|e| e.candidate)
                    .collect::<BTreeSet<_>>()
                    .len(),
                12
            );
            assert_eq!(v.entries.iter().map(|e| e.oa_toe).sum::<u16>(), 80);
            assert_eq!(v.at("C4807").next().unwrap().abbreviation, "LTC");
            for (hex, label, parent, host, strength) in [
                ("C3918", "LXII(L)", "Aresca", "62nd Marmarica Div HQ", 9),
                ("C4120", "LXIII(L)", "Aresca", "63rd Cirene Div HQ", 9),
                ("C4218", "I(M)", "Aresca", "1 CCNN Div", 7),
                ("C3617", "II(M)", "Trvli", "Maletti Div", 7),
                ("C3920", "IX(L)", "Trvli", PESCATORI, 9),
            ] {
                let mut here = v.at(hex);
                let e = here.next().unwrap();
                assert!(here.next().is_none());
                assert_eq!((e.abbreviation, e.assigned_to), (label, Some(parent)));
                assert_eq!(e.attached_to.unwrap().name, host);
                assert_eq!(e.attached_to.unwrap().placement, Placement::Hex(hex));
                assert_eq!(e.local_toe(), Some(strength));
                assert_eq!(e.record.unwrap().front(), Some(e.candidate));
                if strength == 7 {
                    assert_eq!((e.code, e.weapon), ("l", "M11/39"));
                }
            }
            let ix = v.at("C3920").next().unwrap();
            for link in [ix.record.unwrap(), ix.attached_to.unwrap()] {
                assert!(sealed.axis().roster.iter().any(|r| std::ptr::eq(r, link)));
            }
            assert_eq!(ix.candidate, "s02-r06-c10");
            let lx = v.at("C4321").find(|r| r.abbreviation == "LX(L)").unwrap();
            assert_eq!(lx.company_attached_to.unwrap().name, "Maletti Div");
            assert_eq!(
                lx.company_attached_to.unwrap().placement,
                Placement::Hex("C3617")
            );
            assert_eq!((lx.oa_toe, lx.local_toe()), (9, None));
            assert_eq!(v.bardia_garrison.name, "Bardia Garrison");
            assert_eq!(v.bardia_trucks.medium, 20);
        }
    }
}

#[test]
fn alternatives_rebuild_without_exchanging_or_duplicating_battalions() {
    let setup = Setup::opening().unwrap();
    let ledger = seal(&setup, Choice::SeparateViOnFoot);
    let replay_setup = Setup::opening().unwrap();
    let replay = Ledger::replay(&replay_setup, ledger.journal(), 1).unwrap();
    for (reading, here, bardia, unit, points) in [
        (
            RetainXxi,
            vec!["Aresca", "XXI(L)"],
            vec!["Trvli", "XX(L)", "LX(L)", "LXI(L)"],
            Unit::BrigadeShell,
            1,
        ),
        (
            AttachXx,
            vec!["Aresca", "XX(L)"],
            vec!["Trvli", "LX(L)", "LXI(L)"],
            Unit::BrigadeShell,
            1,
        ),
        (
            StrictSubtraction,
            vec!["Aresca"],
            vec!["Trvli", "XX(L)", "LX(L)", "LXI(L)"],
            Unit::EmptyHq,
            0,
        ),
    ] {
        let command = TankCommand::opening(&setup, ledger.completed().unwrap(), reading).unwrap();
        for other in [RetainXxi, AttachXx, StrictSubtraction] {
            let rebuilt =
                TankCommand::opening(&replay_setup, replay.completed().unwrap(), other).unwrap();
            assert_eq!(command == rebuilt, reading == other);
        }
        let v = command.view(Axis).unwrap();
        let ids = |hex| v.at(hex).map(|e| e.abbreviation).collect::<Vec<_>>();
        assert_eq!(ids("C3919"), here);
        assert_eq!(ids("C4321"), bardia);
        assert_eq!(v.aresca_unit, unit);
        assert_eq!((v.aresca_trucks.medium, v.aresca_trucks.heavy), (5, 5));
        let usage = stacking::check(
            Terrain::Clear,
            AirSite::None,
            Timing::AllStopped,
            Route::NoClaim,
            &[Occupant {
                unit: v.aresca_unit,
                position: Position::OffRoute,
            }],
        )
        .unwrap();
        assert_eq!(usage.points, points);
        assert_eq!(command.one_retained(&[]), reading != StrictSubtraction);
        let unplaced = v
            .entries
            .iter()
            .filter(|e| e.hex.is_none())
            .collect::<Vec<_>>();
        assert_eq!(unplaced.len(), usize::from(reading != RetainXxi));
        for e in unplaced {
            assert_eq!(e.abbreviation, "XXI(L)");
            assert!(e.attached_to.is_none() && e.local_toe().is_none());
        }
        for (label, candidate, parent) in [
            ("XX(L)", "s02-r06-c06", "Trvli"),
            ("XXI(L)", "s02-r06-c02", "Aresca"),
        ] {
            let e = v.entries.iter().find(|e| e.abbreviation == label).unwrap();
            assert_eq!(
                (e.candidate, e.assigned_to, e.oa_toe),
                (candidate, Some(parent), 9)
            );
            if e.hex.is_some() {
                assert_eq!(
                    e.attached_to.unwrap().name,
                    if e.hex == Some("C3919") {
                        ARESCA
                    } else {
                        TRVLI
                    }
                );
            }
        }
        for id in ["s02-r06-c10", "s02-r06-c02", "XX(L)", "extra"] {
            let extra = Member {
                id: id.into(),
                hex: "C3919".into(),
                occupant: Occupant {
                    unit: Unit::Battalion,
                    position: Position::OffRoute,
                },
            };
            assert_eq!(
                command.one_retained(&[extra]),
                id == "extra" && reading != StrictSubtraction
            );
        }
    }
}

#[test]
fn contradictory_setup_cannot_certify_a_stop() {
    let original = Setup::opening().unwrap();
    let ledger = seal(&original, Choice::Intact);
    for case in 0..8 {
        let mut setup = Setup::opening().unwrap();
        fn unit<'a>(setup: &'a mut Setup, name: &str) -> &'a mut Record {
            setup.records.iter_mut().find(|r| r.name == name).unwrap()
        }
        match case {
            0 => unit(&mut setup, ARESCA).placement = Placement::Hex("C4321"),
            1 => unit(&mut setup, TRVLI).formation = None,
            2 => unit(&mut setup, "IX(L)").attached_to = None,
            3 => unit(&mut setup, "LXII(L) Tank Bn").toe = Some("8 x CV33"),
            4 => unit(&mut setup, "II(M)").formation = Some("Aresca/LTC"),
            5 => unit(&mut setup, "Bardia Garrison")
                .candidates
                .push("s02-r06-c06"),
            6 => unit(&mut setup, "I(M)").attached_to = None,
            _ => {
                setup
                    .trucks
                    .iter_mut()
                    .find(|t| t.location == Placement::Hex("C3919"))
                    .unwrap()
                    .heavy = 4
            }
        }
        assert!(
            matches!(
                TankCommand::opening(&setup, ledger.completed().unwrap(), RetainXxi),
                Err(Error::UnsupportedSetup)
            ),
            "case {case}"
        );
    }
}
