#[path = "../examples/support/mod.rs"]
mod support;
use cna_bots::Intent;
use cna_engine::{
    protocol::Reject,
    referee::{Referee, Scenario},
    route::Board,
};
use support::{plan, submit};

const OWNER: &str = "owner";

#[test]
fn full_move_refusal_duplicate_and_replay() {
    let setup = Scenario::example(OWNER).unwrap();
    let mut game = Referee::new(setup.clone());
    let before = game.view(OWNER).unwrap();
    assert_eq!(plan(&game, "other", "B1225"), Err(Reject::WrongSeat));
    let intent = plan(&game, OWNER, "B1225").unwrap();
    assert_eq!(
        intent,
        Intent::Move {
            expected_revision: 0,
            path: vec!["B1219", "B1220", "B1221", "B1222", "B1223", "B1224", "B1225"]
        }
    );
    assert_eq!(submit(&mut game, "other", &intent), Err(Reject::WrongSeat));
    assert_eq!(game.view(OWNER).unwrap(), before);
    assert!(game.history().is_empty());
    let receipt = submit(&mut game, OWNER, &intent).unwrap().unwrap();
    assert_eq!((receipt.spent_half_cp, receipt.spent_fuel), (24, 12));
    let after = receipt.after;
    assert_eq!((after.remaining_half_cp, after.onboard_fuel), (6, 0));
    assert_eq!(after.hex, "B1225");
    assert!(after.segment_closed);
    assert_eq!(after.revision, 1);
    assert_eq!(
        submit(&mut game, OWNER, &intent),
        Err(Reject::StaleRevision)
    );
    assert_eq!(game.view(OWNER).unwrap(), after);
    assert_eq!(game.history().len(), 1);
    let replay = Referee::replay(setup, game.history(), 1).unwrap();
    assert_eq!(replay.view(OWNER).unwrap(), after);
}

#[test]
fn stops_at_goal_or_last_affordable_entry() {
    for (origin, goal, cp, fuel, path, left) in [
        (
            "B1224",
            "B1219",
            30,
            7,
            vec!["B1224", "B1223", "B1222"],
            (22, 3),
        ),
        (
            "B1220",
            "B1225",
            15,
            12,
            vec!["B1220", "B1221", "B1222", "B1223"],
            (3, 4),
        ),
        ("B1222", "B1221", 30, 12, vec!["B1222", "B1221"], (26, 8)),
        (
            "B1224",
            "B1219",
            20,
            8,
            vec!["B1224", "B1223", "B1222", "B1221", "B1220", "B1219"],
            (0, 0),
        ),
    ] {
        let mut game =
            Referee::new(Scenario::new(Board::example(), OWNER, origin, cp, fuel).unwrap());
        let intent = plan(&game, OWNER, goal).unwrap();
        assert_eq!(
            intent,
            Intent::Move {
                expected_revision: 0,
                path
            }
        );
        let after = submit(&mut game, OWNER, &intent).unwrap().unwrap().after;
        assert_eq!((after.remaining_half_cp, after.onboard_fuel), left);
        assert_eq!(plan(&game, OWNER, origin), Ok(Intent::Abstain));
    }
}

#[test]
fn abstention_leaves_segment_open_and_history_empty() {
    for (goal, cp, fuel) in [
        ("B1220", 3, 12),
        ("B1220", 30, 3),
        ("B1219", 30, 12),
        ("B1218", 30, 12),
    ] {
        let mut game =
            Referee::new(Scenario::new(Board::example(), OWNER, "B1219", cp, fuel).unwrap());
        let before = game.view(OWNER).unwrap();
        let intent = plan(&game, OWNER, goal).unwrap();
        assert_eq!(intent, Intent::Abstain);
        assert_eq!(submit(&mut game, OWNER, &intent), Ok(None));
        assert_eq!(game.view(OWNER).unwrap(), before);
        assert!(game.history().is_empty());
    }
}
