//! §60.31 and assessed p149. See engine/fixtures/aresca-occupancy.md.
use super::*;
use demo::{
    handoff::Eligibility,
    policy::{tanks, TankFocus::*},
};
use Reading::*;

fn opening(reading: Reading, goal: DeploymentGoal) -> Opening {
    Opening::prepare(
        points(5, 5),
        DutyGoal::Lift {
            keep_empty: points(5, 2),
        },
        goal,
        reading,
        Continuity::UNCHANGED,
    )
    .unwrap()
}

#[test]
fn only_axis_can_distinguish_assignment_attachment_and_possible_occupants() {
    for goal in [KEEP, SPLIT] {
        let baseline = opening(RetainXxi, goal);
        let (_, mut end, mut original) = settle(&baseline, facts(Rnf, 11, 6), BOTH, Axis);
        let opponent = original.observe(&mut end, Commonwealth).unwrap();
        assert!(opponent.tanks.is_none());
        assert!(tanks(&opponent, At("C3919")).is_none());
        for (reading, retained) in [
            (RetainXxi, vec!["XXI(L)"]),
            (AttachXx, vec!["XX(L)"]),
            (StrictSubtraction, vec![]),
        ] {
            let setup = opening(reading, goal);
            let (saved, terminal, run) = settle(&setup, facts(Rnf, 11, 6), BOTH, Axis);
            assert_eq!(saved.prefix.reading, reading);
            let (mut run, mut clock) = run.restore(&saved, &terminal).unwrap();
            assert_eq!(run.observe(&mut clock, Commonwealth).unwrap(), opponent);
            let axis = run.observe(&mut clock, Axis).unwrap();
            let command = axis.tanks.unwrap();
            assert_eq!(command.reading, reading);
            let names = |focus| {
                tanks(&axis, focus)
                    .unwrap()
                    .iter()
                    .map(|r| r.abbreviation)
                    .collect::<Vec<_>>()
            };
            assert_eq!(
                names(Assigned("Aresca")),
                ["XXI(L)", "LXII(L)", "LXIII(L)", "I(M)"]
            );
            assert_eq!(
                names(Assigned("Trvli")),
                ["IX(L)", "XX(L)", "LX(L)", "LXI(L)", "II(M)"]
            );
            assert_eq!(names(Attached("Aresca Regt")), retained);
            assert_eq!(names(At("C3919")), [vec!["Aresca"], retained].concat());
            assert_eq!(names(At("C4321")).contains(&"XX(L)"), reading != AttachXx);
            assert_eq!(
                names(Unplaced),
                if reading == RetainXxi {
                    vec![]
                } else {
                    vec!["XXI(L)"]
                }
            );
            let bardia = tanks(&axis, At("C4321")).unwrap();
            let lx = bardia
                .into_iter()
                .find(|r| r.abbreviation == "LX(L)")
                .unwrap();
            assert_eq!(lx.local_toe(), None);
            assert_eq!(lx.company_attached_to.unwrap().name, "Maletti Div");
            assert_eq!(names(Attached("Maletti Div")), ["II(M)"]);
            let ix = tanks(&axis, At("C3920")).unwrap();
            assert_eq!(ix.len(), 1);
            assert_eq!(ix[0].abbreviation, "IX(L)");
            let armor = policy::inspect(&axis, Focus::Armor);
            assert_eq!(armor.len(), 1);
            assert!(std::ptr::eq(ix[0].record.unwrap(), armor[0]));
            assert!(std::ptr::eq(
                ix[0].attached_to.unwrap(),
                axis.axis
                    .unwrap()
                    .roster
                    .iter()
                    .find(|r| r.name == "2nd Libyan Infantry HQᴱ")
                    .unwrap()
            ));
            assert!(!axis.map.iter().any(|s| s.fronts.contains(&ix[0].candidate)));
            let result = run.into_reply(clock, Eligibility::CLEAR);
            if reading == StrictSubtraction {
                assert!(matches!(result, Err(Error::Unconfirmed)));
            } else {
                assert!(result.unwrap().save().facts.one_retained);
            }
        }
    }
}

#[test]
fn equal_shells_cannot_swap_readings_or_reuse_a_command_row_as_traffic() {
    let a = opening(RetainXxi, SPLIT);
    let b = opening(AttachXx, SPLIT);
    let (first, clock, left) = settle(&a, facts(Rnf, 11, 6), BOTH, Axis);
    let (second, end, right) = settle(&b, facts(Rnf, 11, 6), BOTH, Axis);
    assert_eq!(clock, end);
    assert_eq!(first.journal, second.journal);
    assert!(left.restore(&second, &end).is_none());
    assert!(right.restore(&first, &clock).is_none());
    let eligibility = Eligibility {
        extra_battalions: 4,
        ..Eligibility::CLEAR
    };
    let left = left.into_reply(clock, eligibility).unwrap();
    let right = right.into_reply(end, eligibility).unwrap();
    assert_eq!(left.view(Commonwealth), right.view(Commonwealth));
    assert_eq!(left.save().facts, right.save().facts);
    assert!(left.restore(&right.save()).is_none());
    for id in ["s02-r06-c10", "XX(L)", "Aresca Regt"] {
        let mut changed = left.save();
        changed.facts.extras[0].id = id.into();
        assert!(left.restore(&changed).is_none());
    }
}
