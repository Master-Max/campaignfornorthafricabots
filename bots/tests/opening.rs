#[path = "../examples/opening.rs"]
mod host;

use cna_engine::{
    board::LookupError,
    roster::{Error as Identity, Roster},
    Side::{self, Axis, Commonwealth},
};
use host::{practice, replay, Error, Exercise};

const CIRENE: &str = "s01-r01-c17";
const MARMARCIA: &str = "s01-r10-c04";
const KRRC: &str = "s07-r04-c05";
const FOUR_RHA: &str = "s07-r04-c09";
const THREE_RHA: &str = "s07-r04-c08";

fn exercise(owner: Side) -> Exercise {
    Exercise {
        owner,
        priorities: vec!["C4120", "C3922", "C3918", "C3721"],
        unavailable: vec![],
    }
}

#[test]
fn objective_owner_and_available_representatives_drive_selection() {
    let mut input = exercise(Axis);
    for (side, missing, expected, hex) in [
        (Axis, vec![], vec![CIRENE], "C4120"),
        (Axis, vec![CIRENE], vec![MARMARCIA], "C3918"),
        (Commonwealth, vec![], vec![KRRC, FOUR_RHA], "C3922"),
        (Commonwealth, vec![KRRC], vec![FOUR_RHA], "C3922"),
        (Commonwealth, vec![KRRC, FOUR_RHA], vec![THREE_RHA], "C3721"),
    ] {
        input.owner = side;
        input.unavailable = missing;
        let record = practice(&input).unwrap();
        assert_eq!(practice(&input).unwrap(), record);
        assert_eq!(replay(&input, &record).unwrap(), record);
        assert_eq!(record.choice, Some(expected));
        let group = record.result.unwrap();
        assert_eq!(group.hex, hex);
        if side == Commonwealth {
            assert!(group.attachments.is_empty());
            assert!(group.counters.iter().all(|u| u.parent == Some("7Spt/7")));
        }
    }
    let mut input = exercise(Commonwealth);
    input.priorities.reverse();
    assert_eq!(practice(&input).unwrap().choice, Some(vec![THREE_RHA]));
    input.unavailable = vec![THREE_RHA, KRRC, FOUR_RHA];
    let pass = practice(&input).unwrap();
    assert_eq!((pass.choice.as_ref(), pass.result.as_ref()), (None, None));
    assert_eq!(replay(&input, &pass).unwrap(), pass);
}

#[test]
fn owner_only_and_no_enemy_identity_or_location_oracle() {
    let roster = Roster::opening().unwrap();
    for (owner, own, other) in [(Axis, CIRENE, KRRC), (Commonwealth, KRRC, CIRENE)] {
        let input = exercise(owner);
        for actor in [None, Some(owner.other())] {
            assert!(matches!(
                input.seat(&roster, actor),
                Err(Error::Unauthorized)
            ));
        }
        let seat = input.seat(&roster, Some(owner)).unwrap();
        let available = seat.available().unwrap();
        assert_eq!(available.len(), if owner == Axis { 2 } else { 5 });
        for (id, _) in available {
            assert_eq!(seat.select(&[id]).unwrap().counters[0].side, owner);
        }
        for id in [other, "unknown", "s02-r06-c04:back"] {
            assert_eq!(
                seat.select(&[own, id]),
                Err(Error::Selection(Identity::Unknown))
            );
        }
    }
}

#[test]
fn attached_tanks_keep_assignment_and_do_not_become_independent_counters() {
    // §§59.2, 60.31 and campaign-boundaries.md, sep1979-63-15 note a.
    let roster = Roster::opening().unwrap();
    let input = exercise(Axis);
    let seat = input.seat(&roster, Some(Axis)).unwrap();
    assert_eq!(
        seat.available().unwrap(),
        [(MARMARCIA, "C3918"), (CIRENE, "C4120")]
    );
    for (host, child, hex) in [
        (CIRENE, "s02-r06-c04", "C4120"),
        (MARMARCIA, "s02-r06-c03", "C3918"),
    ] {
        let group = seat.select(&[host]).unwrap();
        assert_eq!(group.counters.len(), 1);
        assert_eq!(group.counters[0].id, host);
        assert_eq!(group.attachments.len(), 1);
        let tank = group.attachments[0];
        assert_eq!(
            (tank.id, tank.hex, tank.attached_to),
            (child, Some(hex), Some(host))
        );
        assert_eq!(
            (tank.parent, tank.regiment),
            (Some("Libyan Tank Command"), Some("Aresca"))
        );
        assert_eq!(
            seat.select(&[host, child]),
            Err(Error::Selection(Identity::Attached))
        );
    }
    assert_eq!(
        seat.select(&["s01-r08-c10"]),
        Err(Error::Selection(Identity::NotDeployed))
    );
}

#[test]
fn reject_invalid_groups_and_unavailable_counters_even_during_replay() {
    let mut input = exercise(Commonwealth);
    input.unavailable = vec![FOUR_RHA];
    let mut record = practice(&input).unwrap();
    for (ids, error) in [
        (vec![], Error::Selection(Identity::EmptySelection)),
        (
            vec![KRRC, KRRC],
            Error::Selection(Identity::DuplicatePhysicalId),
        ),
        (vec![KRRC, THREE_RHA], Error::DifferentHex),
        (vec![KRRC, FOUR_RHA], Error::Unavailable),
        (vec![CIRENE], Error::Selection(Identity::Unknown)),
    ] {
        record.choice = Some(ids);
        assert_eq!(replay(&input, &record), Err(error));
    }
}

#[test]
fn replay_uses_recorded_choice_even_when_current_policy_prefers_another_group() {
    let input = exercise(Axis);
    let mut tape = practice(&input).unwrap();
    let roster = Roster::opening().unwrap();
    let seat = input.seat(&roster, Some(Axis)).unwrap();
    tape.choice = Some(vec![MARMARCIA]);
    tape.result = Some(seat.select(&[MARMARCIA]).unwrap());
    assert_eq!(replay(&input, &tape).unwrap(), tape);
    let mut changed = input.clone();
    changed.priorities.reverse();
    assert_eq!(replay(&changed, &tape), Err(Error::ReplayMismatch));
    tape.result.as_mut().unwrap().attachments[0].parent = Some("62");
    assert_eq!(replay(&input, &tape), Err(Error::ReplayMismatch));
}

#[test]
fn canonical_targets_cannot_duplicate_a_center_or_imply_a_crossing() {
    let mut input = exercise(Axis);
    input.priorities = vec!["A5334", "B5301"];
    assert_eq!(practice(&input), Err(Error::DuplicateLocation));
    input.priorities = vec!["A5334", "C4121"]; // Adjacent to Cirene is not occupied by Cirene.
    assert_eq!(practice(&input).unwrap().choice, None);
    for (address, error) in [
        ("Tripoli", LookupError::OffMapBox),
        ("C9999", LookupError::UnknownAddress),
    ] {
        input.priorities = vec![address];
        assert_eq!(practice(&input), Err(Error::Address(error)));
    }
}
