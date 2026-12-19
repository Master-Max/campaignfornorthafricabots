//! §§9.13–14, 9.31–32. See engine/fixtures/occupancy-reserve.md.
#[path = "../examples/occupancy.rs"]
mod demo;
#[path = "../examples/opening.rs"]
mod opening;

use cna_engine::{occupancy::Error, stacking::Error::TerrainLimit, Side};
use demo::{
    fixture,
    policy::{choose, Move, View},
    replay, GOALS, OWNER,
};

fn points(view: &View, hex: &str) -> u32 {
    view.pieces
        .iter()
        .filter(|p| p.hex == hex)
        .map(|p| p.points)
        .sum()
}

fn attempt(revision: u64, member: &str, path: &[&str]) -> Move {
    Move {
        revision,
        member: member.into(),
        path: path.iter().map(|&s| s.into()).collect(),
    }
}

#[test]
fn opening_selection_does_not_confer_movement_on_the_sheet_b_fixture() {
    let input = opening::Exercise {
        owner: Side::Commonwealth,
        priorities: vec!["C3922"],
        unavailable: vec![],
    };
    let record = opening::practice(&input).unwrap();
    assert_eq!(opening::replay(&input, &record).unwrap(), record);
    let group = record.result.unwrap();
    let mut host = fixture();
    let before = host.view(OWNER).unwrap();
    assert!(!before.line.contains(&group.hex));
    for unit in group.counters {
        assert_eq!(
            host.submit(OWNER, &attempt(0, unit.id, &["B1221", "B1222"])),
            Err(Error::InvalidSelection)
        );
    }
    assert_eq!(host.view(OWNER).unwrap(), before);
}

#[test]
fn departure_then_arrival_then_voluntary_passage_preserve_source_and_stop_counts() {
    let mut host = fixture();
    let initial = host.view(OWNER).unwrap();
    assert_eq!(points(&initial, "B1222"), 6);
    let mut arrival = attempt(0, "A", &["B1221", "B1222"]);
    assert_eq!(
        host.submit(OWNER, &arrival),
        Err(Error::Stacking(TerrainLimit))
    );
    assert_eq!(host.view(OWNER).unwrap(), initial);
    assert_eq!(choose(&initial, &GOALS[..1]), None);

    let departure = choose(&initial, GOALS).unwrap();
    assert_eq!(departure, attempt(0, "D", &["B1222", "B1223"]));
    assert_eq!(host.submit(OWNER, &departure).unwrap().points, 1);
    let after = host.view(OWNER).unwrap();
    assert_eq!(points(&after, "B1222"), 5);
    assert_eq!(host.submit(OWNER, &arrival), Err(Error::StaleRevision));
    assert_eq!(host.view(OWNER).unwrap(), after);
    arrival.revision = 1;
    assert_eq!(choose(&after, GOALS), Some(arrival.clone()));
    assert_eq!(host.submit(OWNER, &arrival).unwrap().points, 6);
    let full = host.view(OWNER).unwrap();
    assert_eq!(points(&full, "B1221"), 0);

    let stop = attempt(2, "B", &["B1220", "B1221", "B1222"]);
    assert_eq!(
        host.submit(OWNER, &stop),
        Err(Error::Stacking(TerrainLimit))
    );
    assert_eq!(host.view(OWNER).unwrap(), full);
    let through = choose(&full, GOALS).unwrap();
    assert!(through.path.starts_with(&stop.path));
    assert_eq!(host.submit(OWNER, &through).unwrap().points, 1);
    let done = host.view(OWNER).unwrap();
    assert_eq!(points(&done, "B1222"), 6);
    assert_eq!(points(&done, "B1223"), 1);
    assert_eq!(points(&done, "B1224"), 1);
    assert_eq!(done.revision, 3);
    let costs: Vec<_> = done
        .pieces
        .iter()
        .map(|p| (p.id.as_str(), p.spent_half_cp))
        .collect();
    assert_eq!(
        costs,
        [
            ("Div", None),
            ("D", Some(4)),
            ("A", Some(4)),
            ("B", Some(16))
        ]
    );
    let log = [departure, arrival, through];
    assert_eq!(replay(&log).unwrap(), done);
    assert_eq!(fixture().practice(GOALS).unwrap(), log);
}

#[test]
fn different_priority_changes_first_mover_and_replay_accepts_other_valid_decisions() {
    let mut host = fixture();
    let goals = [("B", "B1224"), ("D", "B1221"), ("A", "B1219")];
    let log = host.practice(&goals).unwrap();
    assert_eq!(log[0].member, "B");
    assert_eq!(log[1].path, ["B1222", "B1221"]);
    assert_eq!(replay(&log).unwrap(), host.view(OWNER).unwrap());
    let alternate = attempt(0, "A", &["B1221", "B1220"]);
    assert_eq!(points(&replay(&[alternate]).unwrap(), "B1220"), 2);
}

#[test]
fn owner_only_and_no_partial_billing_for_invalid_paths_or_duplicate_orders() {
    let mut host = fixture();
    let before = host.view(OWNER).unwrap();
    let valid = choose(&before, GOALS).unwrap();
    for wrong in [None, Some(Side::Axis)] {
        assert_eq!(host.view(wrong), Err(Error::WrongSeat));
        assert_eq!(host.submit(wrong, &valid), Err(Error::WrongSeat));
    }
    let skipped = attempt(0, "B", &["B1220", "B1221", "B1223"]);
    assert_eq!(host.submit(OWNER, &skipped), Err(Error::InvalidPath));
    assert_eq!(host.view(OWNER).unwrap(), before);
    host.submit(OWNER, &valid).unwrap();
    let after = host.view(OWNER).unwrap();
    assert_eq!(
        host.submit(OWNER, &attempt(1, "D", &["B1223", "B1224"])),
        Err(Error::InvalidSelection)
    );
    assert_eq!(host.view(OWNER).unwrap(), after);
}
