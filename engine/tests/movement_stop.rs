//! One eligible neutral-BAR non-HQ tank, normal weather, first stop only.
//! §8.37 p. 70 Clear / Mot 2 CP / Breakdown 4 BP. §49.13 p. 67,
//! rate 4 once per five CP or fraction for the whole path (fuel/rounding
//! remains OPEN). No resupply or carry (fuel/partial-supply, fuel/segments).
use cna_engine::breakdown::Error;
use cna_engine::protocol::{Move, Reject, Tank, MAX_ID_BYTES, MAX_PATH_HEXES};
use cna_engine::referee::{ReplayError, Scenario, StopRecord, StopReferee, StopScenario};
use cna_engine::route::Board;

const OWNER: &str = "01";
const PATH: [&str; 9] = [
    "B1219", "B1220", "B1221", "B1222", "B1223", "B1224", "B1225", "B1224", "B1223",
];

fn setup(dice: [u8; 2]) -> StopScenario {
    StopScenario::new(Scenario::example(OWNER).unwrap(), dice).unwrap()
}

fn order<'a>(path: &'a [&'a str]) -> Move<'a> {
    Move {
        expected_revision: 0,
        path,
    }
}

#[test]
fn clear_crossings_price_both_balances_and_check_only_the_final_column() {
    // Hand totals and first losing rolls from §21.38 p. 102. Sequential
    // dice per §§21.31, 21.34 (rule-21-0/dice, rule-21-31/dice,
    // rule-21-34/dice OPEN). §21.35 ignores 10% on one point.
    for (entries, cp, fuel, bp, col, last_safe, first_loss) in [
        (1, 2, 4, 4, 1, [6, 4], [6, 5]),
        (2, 4, 4, 8, 1, [6, 4], [6, 5]),
        (3, 6, 8, 12, 2, [6, 2], [6, 3]),
        (4, 8, 8, 16, 2, [6, 2], [6, 3]),
        (5, 10, 8, 20, 2, [6, 2], [6, 3]),
        (6, 12, 12, 24, 3, [5, 5], [5, 6]),
        (7, 14, 12, 28, 3, [5, 5], [5, 6]),
    ] {
        for (dice, broken) in [(last_safe, 0), (first_loss, 1), ([1, 1], 0), ([6, 6], 1)] {
            let scenario = setup(dice);
            let mut server = StopReferee::new(scenario.clone());
            let receipt = server.submit(OWNER, order(&PATH[..=entries])).unwrap();
            let view = server.view(OWNER).unwrap();
            assert_eq!(
                view.tank,
                Tank {
                    cumulative_half_bp: 2 * bp,
                    mobile: 1 - broken,
                    broken
                }
            );
            assert_eq!(receipt.tank, view.tank);
            assert_eq!(receipt.movement.after, view.movement);
            assert_eq!(receipt.movement.spent_half_cp, 2 * cp);
            assert_eq!(receipt.movement.spent_fuel, fuel);
            assert_eq!(view.movement.hex, PATH[entries]);
            assert_eq!(view.movement.remaining_half_cp, 30 - 2 * cp);
            assert_eq!(view.movement.onboard_fuel, 12 - fuel);
            assert_eq!(view.movement.revision, 1);
            assert!(view.movement.segment_closed);
            assert_eq!(server.view("1"), Err(Reject::WrongSeat));
            let [record] = server.history() else {
                panic!("expected one stop")
            };
            assert_eq!(
                (record.column, record.dice, record.tank),
                (col, dice, view.tank)
            );
            assert_eq!(record.movement.path, &PATH[..=entries]);
            let replay = StopReferee::replay(scenario, server.history(), 1).unwrap();
            assert_eq!(replay.view(OWNER), Ok(view));
            assert_eq!(replay.history(), server.history());
        }
    }
}

#[test]
fn host_must_supply_two_valid_faces() {
    for dice in [[0, 1], [1, 0], [7, 6], [6, 255]] {
        assert_eq!(
            StopScenario::new(Scenario::example(OWNER).unwrap(), dice).err(),
            Some(Error::InvalidDie)
        );
    }
}

#[test]
fn failures_preserve_the_script_and_retry_commits_once() {
    // A return to the origin counts both entries but costs just one fuel group.
    let base = Scenario::new(Board::example(), OWNER, PATH[0], 30, 4).unwrap();
    let scenario = StopScenario::new(base, [6, 5]).unwrap();
    let mut server = StopReferee::replay(scenario.clone(), &[], 0).unwrap();
    let initial = server.view(OWNER).unwrap();
    assert_eq!(
        initial.tank,
        Tank {
            cumulative_half_bp: 0,
            mobile: 1,
            broken: 0
        }
    );
    assert_eq!(server.view("1"), Err(Reject::WrongSeat));
    let long_id = "x".repeat(MAX_ID_BYTES + 1);
    let valid = order(&["B1219", "B1220", "B1219"]);
    let future = Move {
        expected_revision: 1,
        ..valid
    };
    for (seat, intent, reason) in [
        ("1", future, Reject::WrongSeat),
        (OWNER, future, Reject::StaleRevision),
        (OWNER, order(&PATH[..1]), Reject::InvalidPath),
        (
            OWNER,
            order(&[PATH[0]; MAX_PATH_HEXES + 1]),
            Reject::InvalidPath,
        ),
        (OWNER, order(&[PATH[0], &long_id]), Reject::InvalidPath),
        (OWNER, order(&PATH[1..3]), Reject::WrongOrigin),
        (
            OWNER,
            order(&[PATH[0], PATH[1], PATH[3]]),
            Reject::UnsupportedEdge,
        ),
        (OWNER, order(&PATH), Reject::OverBudget),
        (OWNER, order(&PATH[..4]), Reject::InsufficientFuel),
    ] {
        assert_eq!(server.submit(seat, intent), Err(reason));
        assert_eq!(server.view(OWNER).unwrap(), initial);
        assert!(server.history().is_empty());
    }
    let result = server.submit(OWNER, valid).unwrap();
    assert_eq!(
        result.tank,
        Tank {
            cumulative_half_bp: 16,
            mobile: 0,
            broken: 1
        }
    );
    assert_eq!(result.movement.after.hex, PATH[0]);
    assert_eq!(result.movement.after.onboard_fuel, 0);
    assert_eq!(server.history()[0].dice, [6, 5]);
    let committed = server.history().to_vec();
    let after = server.view(OWNER).unwrap();
    assert_eq!(server.submit(OWNER, valid), Err(Reject::StaleRevision));
    assert_eq!(server.submit(OWNER, future), Err(Reject::SegmentClosed));
    assert_eq!(server.history(), committed);
    assert_eq!(server.view(OWNER).unwrap(), after);
    let mut clean = StopReferee::new(scenario);
    assert_eq!(clean.submit(OWNER, valid), Ok(result));
    assert_eq!(clean.history(), committed);
}

#[test]
fn replay_recomputes_every_audit_field_from_trusted_setup_and_order() {
    let scenario = setup([5, 6]);
    let mut server = StopReferee::new(scenario.clone());
    server.submit(OWNER, order(&PATH[..7])).unwrap();
    let history = server.history();
    let error = |records: &[StopRecord], revision| {
        StopReferee::replay(scenario.clone(), records, revision)
            .err()
            .unwrap()
    };
    assert_eq!(error(&[], 1), ReplayError::HistoryLength);
    assert_eq!(error(history, 0), ReplayError::HistoryLength);
    assert_eq!(
        error(&[history[0].clone(), history[0].clone()], 2),
        ReplayError::HistoryLength
    );
    // 56 (25%) and 66 (50%) both break one point. Neither the stored
    // pair nor a different trusted script may pass on loss equality alone.
    assert_eq!(
        StopReferee::replay(setup([6, 6]), history, 1).err(),
        Some(ReplayError::OutcomeMismatch)
    );
    let alter = |change: fn(&mut StopRecord)| {
        let mut copy = history.to_vec();
        change(&mut copy[0]);
        error(&copy, 1)
    };
    assert_eq!(
        alter(|r| r.movement.seat = "1".into()),
        ReplayError::Rejected(Reject::WrongSeat)
    );
    assert_eq!(
        alter(|r| r.movement.expected_revision = 1),
        ReplayError::Rejected(Reject::StaleRevision)
    );
    assert_eq!(
        alter(|r| r.movement.path.resize(MAX_PATH_HEXES + 1, String::new())),
        ReplayError::Rejected(Reject::InvalidPath)
    );
    assert_eq!(
        alter(|r| r.movement.path[1] = "B1222".into()),
        ReplayError::Rejected(Reject::UnsupportedEdge)
    );
    let mismatch = |change| assert_eq!(alter(change), ReplayError::OutcomeMismatch);
    mismatch(|r| r.dice = [6, 6]);
    mismatch(|r| r.dice = [1, 1]);
    mismatch(|r| {
        r.dice = [1, 1];
        r.tank.mobile = 1;
        r.tank.broken = 0;
    });
    mismatch(|r| r.column = 2);
    mismatch(|r| r.tank.mobile = 1);
    mismatch(|r| r.tank.broken = 0);
    mismatch(|r| r.tank.cumulative_half_bp -= 1);
    mismatch(|r| r.movement.receipt.spent_half_cp -= 1);
    mismatch(|r| r.movement.receipt.spent_fuel -= 1);
    mismatch(|r| r.movement.receipt.after.hex = "B1224".into());
    mismatch(|r| r.movement.receipt.after.remaining_half_cp += 1);
    mismatch(|r| r.movement.receipt.after.onboard_fuel += 1);
    mismatch(|r| r.movement.receipt.after.segment_closed = false);
    mismatch(|r| r.movement.receipt.after.revision = 0);
}

#[test]
fn reverse_route_at_exact_balances_distinguishes_sequential_dice() {
    // §21.38, 11–20 BP. 36 gives 10% (ignored), 63 gives 25% (one).
    let path = ["B1225", "B1224", "B1223", "B1222"];
    for (dice, broken) in [([3, 6], 0), ([6, 3], 1)] {
        let base = Scenario::new(Board::example(), OWNER, path[0], 12, 8).unwrap();
        let mut server = StopReferee::new(StopScenario::new(base, dice).unwrap());
        let mut detached = server.submit(OWNER, order(&path)).unwrap();
        detached.movement.after.hex.clear();
        detached.tank.mobile = 99;
        let state = server.view(OWNER).unwrap();
        assert_eq!(state.movement.hex, "B1222");
        assert_eq!(state.movement.remaining_half_cp, 0);
        assert_eq!(state.movement.onboard_fuel, 0);
        assert_eq!(
            state.tank,
            Tank {
                cumulative_half_bp: 24,
                mobile: 1 - broken,
                broken
            }
        );
    }
}
