#[path = "../examples/deployment.rs"]
mod deployment;

use cna_engine::{
    setup::{Error, Placement},
    Side::{Axis, Commonwealth},
};
use deployment::{Practice, Proposal};

const HQ: &str = "s05-r05-c11";
const TANK: &str = "s02-r06-c04";
const UNKNOWN: &str = "missing";

fn proposal(front: &'static str, hex: &'static str) -> Proposal {
    Proposal { front, hex }
}

#[test]
fn alexandria_reacts_to_goals_and_current_selection() {
    for (first, second) in [("E3613", "E3714"), ("E3714", "E3613")] {
        let mut run = Practice::opening(Commonwealth).unwrap();
        let original = run.seat().find(HQ).unwrap().clone();
        assert_eq!(original.label, Some("2 NZ"));
        assert_eq!(run.seat().proposed_city(HQ), Ok(None));
        assert_eq!(run.practice(HQ, &["E1430"]), Ok(None));
        let goals = ["E1730", first, second];
        assert_eq!(run.practice(HQ, &goals), Ok(Some(proposal(HQ, first))));
        assert_eq!(run.practice(HQ, &goals), Ok(None));
        assert_eq!(run.practice(HQ, &[]), Ok(None));
        assert_eq!(run.submit(proposal(HQ, "E1730")), Err(Error::OutsideArea));
        assert_eq!(run.seat().proposed_city(HQ), Ok(Some(first)));
        assert_eq!(
            run.practice(HQ, &[second, first]),
            Ok(Some(proposal(HQ, second)))
        );
        assert_eq!(run.accepted(), &[proposal(HQ, first), proposal(HQ, second)]);
        assert_eq!(run.seat().proposed_city(HQ), Ok(Some(second)));
        assert_eq!(run.seat().find(HQ), Ok(&original));
        for (n, expected) in [None, Some(first), Some(second)].into_iter().enumerate() {
            let replay = Practice::replay(Commonwealth, &run.accepted()[..n]).unwrap();
            assert_eq!(replay.seat().proposed_city(HQ), Ok(expected));
        }
    }
}

#[test]
fn same_priorities_use_each_fronts_own_alternatives() {
    let mut run = Practice::opening(Commonwealth).unwrap();
    let trucks: Vec<_> = run.seat().first_line().copied().collect();
    // §60.41. Only the Australian division has Helwan as an alternative.
    let cases = [
        (HQ, "E3714"),
        ("s05-r05-c12", "E3714"),
        ("s05-r09-c13", "E3714"),
        ("s05-r09-c12", "E3714"),
        ("s05-r10-c11", "E3714"),
        ("s08-r07-c07", "E1430"),
        ("s07-r07-c18", "E1931"),
        ("s08-r08-c03", "E1931"),
        ("s07-r06-c16", "E1931"),
        ("s07-r03-c20", "E1931"),
    ];
    for (front, hex) in cases {
        assert_eq!(
            run.practice(front, &["E1430", "E1931", "E3714"]),
            Ok(Some(proposal(front, hex)))
        );
    }
    run.practice(HQ, &["E3613"]).unwrap();
    let replay = Practice::replay(Commonwealth, run.accepted()).unwrap();
    for host in [&run, &replay] {
        for (front, hex) in cases {
            let expected = if front == HQ { "E3613" } else { hex };
            assert_eq!(host.seat().proposed_city(front), Ok(Some(expected)));
        }
        assert!(host.seat().find("s08-r07-c07").unwrap().in_training());
        assert!(host.seat().first_line().copied().eq(trucks.iter().copied()));
    }
}

#[test]
fn private_proposals_deny_opposing_and_missing_fronts_alike() {
    let mut run = Practice::opening(Commonwealth).unwrap();
    let mut axis = Practice::opening(Axis).unwrap();
    // Campaign boundaries, sep1979-63-15. This is a real opposing front.
    let tank = axis.seat().find(TANK).unwrap();
    assert_eq!(tank.formation, Some("Aresca/LTC"));
    assert_eq!(tank.attached_to, Some("63rd Cirene Div HQ"));
    run.practice(HQ, &["E3613"]).unwrap();
    for (host, opponent) in [(&mut run, TANK), (&mut axis, HQ)] {
        for front in [opponent, UNKNOWN] {
            assert_eq!(host.seat().proposed_city(front), Err(Error::Unknown));
            assert_eq!(host.practice(front, &["E3714"]), Err(Error::Unknown));
            assert_eq!(host.submit(proposal(front, "E3714")), Err(Error::Unknown));
        }
    }
    assert_eq!(run.accepted(), &[proposal(HQ, "E3613")]);
    assert_eq!(run.seat().proposed_city(HQ), Ok(Some("E3613")));
    assert!(axis.accepted().is_empty());
    assert!(matches!(
        Practice::replay(Axis, run.accepted()),
        Err(Error::Unknown)
    ));
}

#[test]
fn matruh_assignments_and_attachments_remain_fixed() {
    let mut run = Practice::opening(Commonwealth).unwrap();
    run.practice(HQ, &["E3714"]).unwrap();
    // September 010 assigns Buffs and Hampshire. §60.41 attaches three others.
    let matruh = Some("Matruh Garrison");
    for (front, formation, attachment) in [
        ("s07-r06-c12", matruh, None),
        ("s07-r06-c14", matruh, None),
        ("s07-r04-c11", Some("23/70"), matruh),
        ("s07-r04-c12", Some("23/70"), matruh),
        ("s07-r05-c20", None, matruh),
    ] {
        assert_eq!(run.practice(front, &["E3714"]), Ok(None));
        assert_eq!(
            run.submit(proposal(front, "E3714")),
            Err(Error::NotCityChoice)
        );
        let unit = run.seat().find(front).unwrap();
        assert_eq!(unit.placement, Placement::Hex("D3714"));
        assert_eq!((unit.formation, unit.attached_to), (formation, attachment));
    }
    assert_eq!(run.accepted(), &[proposal(HQ, "E3714")]);
}

#[test]
fn axis_cannot_observe_or_replace_a_live_commonwealth_choice() {
    let mut setup = cna_engine::setup::Setup::opening().unwrap();
    for hex in ["E3613", "E3714"] {
        setup.city_planner(Commonwealth).propose(HQ, hex).unwrap();
        for front in [HQ, UNKNOWN] {
            assert_eq!(setup.seat(Axis).proposed_city(front), Err(Error::Unknown));
            assert_eq!(
                deployment::choose(setup.seat(Axis), front, &["E3613"]),
                Err(Error::Unknown)
            );
            assert_eq!(
                setup.city_planner(Axis).propose(front, "E3613"),
                Err(Error::Unknown)
            );
        }
        assert_eq!(setup.seat(Commonwealth).proposed_city(HQ), Ok(Some(hex)));
    }
}
