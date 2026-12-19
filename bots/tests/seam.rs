#[path = "../examples/seam.rs"]
mod host;

use cna_engine::{
    board::LookupError,
    geography::{EntryCost, Error as MapError, Features, Status},
    Side::{Axis, Commonwealth},
};
use host::{practice, replay, Choice, Error, Exercise, Record};

const CLEAR: EntryCost = EntryCost {
    half_cp: 4,
    half_bp: 8,
};

fn exercise(origin: &'static str, priorities: Vec<&'static str>) -> Exercise {
    Exercise {
        owner: Axis,
        origin,
        priorities,
    }
}

fn check(input: &Exercise, expected: Choice) -> Record {
    let actor = Some(input.owner);
    let record = practice(input, actor).unwrap();
    assert_eq!(record.choice, expected);
    assert_eq!(practice(input, actor).unwrap(), record);
    assert_eq!(replay(input, actor, &record).unwrap(), record);
    record
}

#[test]
fn distinct_sheet_neighbors_and_shared_centers_drive_inspection() {
    // data/semantic/hexes.jsonl A0433 and data/features/routes.jsonl:24.
    let mut input = exercise("A0433", vec!["B0402", "B0401", "A0334", "B0301"]);
    let record = check(&input, Choice::AbstainUnpriced("B0401"));
    assert_eq!(record.view.priorities, ["B0402", "B0401", "B0301"]);
    let neighbors = &record.view.neighbors;
    assert_eq!(
        neighbors.iter().map(|n| n.hex).collect::<Vec<_>>(),
        ["B0401", "B0301", "A0333", "A0432", "A0533", "B0501"]
    );
    assert!(
        matches!(neighbors[0].features, Features::Provisional([mark])
        if mark.kind == "track" && mark.status == Status::Observed)
    );
    input.priorities.reverse();
    let changed = check(&input, Choice::AbstainUnpriced("B0301"));
    assert_eq!(changed.view.neighbors, *neighbors);
    assert_eq!(changed.view.priorities, ["B0301", "B0401", "B0402"]);
    check(
        &exercise("B0401", vec!["A0433"]),
        Choice::AbstainUnpriced("A0433"),
    );

    let shared = exercise("A0334", vec!["B0301", "A0334", "A0433"]);
    let alias = check(&shared, Choice::AbstainUnpriced("A0433"));
    assert_eq!(alias.view.origin, "B0301");
    assert_eq!(alias.view.priorities, ["A0433"]);
    assert_eq!(
        alias.view,
        check(&exercise("B0301", vec!["A0433"]), alias.choice).view
    );
    check(
        &exercise("A0334", vec!["B0301", "B0402"]),
        Choice::NoAdjacentObjective,
    );
}

#[test]
fn september_001_has_no_high_side_or_quote_in_either_direction() {
    for (from, to) in [("D2228", "D2328"), ("D2328", "D2228")] {
        let record = check(&exercise(from, vec![to]), Choice::AbstainUnpriced(to));
        let side = record.view.neighbors.iter().find(|n| n.hex == to).unwrap();
        assert!(matches!(side.features, Features::Amended(item)
            if item.kind == "escarpment" && item.high_side.is_none()
            && item.source.ends_with("sep1979-001")));
        assert_eq!(side.price, None);
    }
}

#[test]
fn clear_price_does_not_extend_over_the_unchecked_rim() {
    let mut input = exercise("B1225", vec!["B1226", "B1224"]);
    input.owner = Commonwealth;
    check(&input, Choice::AbstainUnpriced("B1226"));
    input.priorities.reverse();
    check(&input, Choice::Quote("B1224", CLEAR));
}

#[test]
fn replay_accepts_another_inspection_but_checks_the_side_and_price() {
    let input = exercise("B1225", vec!["B1224", "B1226", "B1223"]);
    let mut tape = check(&input, Choice::Quote("B1224", CLEAR));
    tape.choice = Choice::AbstainUnpriced("B1226");
    assert_eq!(replay(&input, Some(Axis), &tape).unwrap(), tape);
    for invalid in [
        Choice::Quote("B1226", CLEAR),
        Choice::Quote(
            "B1224",
            EntryCost {
                half_bp: 0,
                ..CLEAR
            },
        ),
        Choice::AbstainUnpriced("B1224"),
        Choice::Quote("B1223", CLEAR), // non-neighbor
        Choice::Quote("B1325", CLEAR), // outside objectives
        Choice::NoAdjacentObjective,
    ] {
        tape.choice = invalid;
        assert_eq!(replay(&input, Some(Axis), &tape), Err(Error::InvalidChoice));
    }
    tape.choice = Choice::Quote("B1224", CLEAR);
    let mut changed = input.clone();
    changed.priorities.reverse();
    assert_eq!(
        replay(&changed, Some(Axis), &tape),
        Err(Error::ReplayMismatch)
    );
    tape.view.neighbors[0].price = Some(CLEAR);
    assert_eq!(
        replay(&input, Some(Axis), &tape),
        Err(Error::ReplayMismatch)
    );
}

#[test]
fn authenticate_before_projecting_private_objectives_or_replaying() {
    for owner in [Axis, Commonwealth] {
        let mut input = exercise("A0433", vec!["B0401"]);
        input.owner = owner;
        let record = practice(&input, Some(owner)).unwrap();
        for actor in [None, Some(owner.other())] {
            assert_eq!(practice(&input, actor), Err(Error::Unauthorized));
            assert_eq!(replay(&input, actor, &record), Err(Error::Unauthorized));
        }
        input.owner = owner.other();
        assert_eq!(
            replay(&input, Some(input.owner), &record),
            Err(Error::ReplayMismatch)
        );
    }
    for (id, error) in [
        ("Tripoli", LookupError::OffMapBox),
        ("a0433", LookupError::UnknownAddress),
    ] {
        let input = exercise("A0433", vec!["B0401", id]);
        assert_eq!(practice(&input, None), Err(Error::Unauthorized));
        assert_eq!(
            practice(&input, Some(Axis)),
            Err(Error::Map(MapError::Address(error)))
        );
    }
}
