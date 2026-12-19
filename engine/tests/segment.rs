use cna_engine::protocol::{Move, Reject, MAX_ID_BYTES, MAX_PATH_HEXES};
use cna_engine::referee::{Referee, ReplayError, Scenario, SetupError};
use cna_engine::route::Board;

const OWNER: &str = "01";

fn order<'a>(path: &'a [&'a str]) -> Move<'a> {
    Move {
        expected_revision: 0,
        path,
    }
}

fn example() -> Scenario {
    Scenario::example(OWNER).unwrap()
}

fn reject_unchanged(server: &mut Referee, seat: &str, command: Move<'_>, error: Reject) {
    let before = server.view(OWNER).unwrap();
    let history = server.history().to_vec();
    assert_eq!(server.submit(seat, command), Err(error));
    assert_eq!(server.view(OWNER), Ok(before));
    assert_eq!(server.history(), history);
}

#[test]
fn printed_tank_example_charges_one_route_and_closes_segment() {
    // §49.13, PDF p.67. One tank TOE point, rate 4, 12 CP -> 12 Fuel.
    let path = Board::example_path();
    let mut server = Referee::new(example());
    let before = server.view(OWNER).unwrap();
    assert_eq!(before.hex, path[0]);
    assert_eq!((before.remaining_half_cp, before.onboard_fuel), (30, 12));
    assert!(!before.segment_closed);
    let receipt = server.submit(OWNER, order(path)).unwrap();
    assert_eq!((receipt.spent_half_cp, receipt.spent_fuel), (24, 12));
    assert_eq!(receipt.after.hex, *path.last().unwrap());
    assert_eq!(
        (receipt.after.remaining_half_cp, receipt.after.onboard_fuel),
        (6, 0)
    );
    assert_eq!(receipt.after.revision, 1);
    assert!(receipt.after.segment_closed);
    assert_eq!(server.view(OWNER), Ok(receipt.after.clone()));
    assert_eq!(server.history().len(), 1);
    assert_eq!(server.history()[0].receipt, receipt);
    assert_eq!(server.history()[0].path, path);
    reject_unchanged(&mut server, OWNER, order(path), Reject::StaleRevision);
}

#[test]
fn cannot_split_the_route_into_two_orders() {
    let mut server = Referee::new(example());
    let path = Board::example_path();
    server.submit(OWNER, order(&path[..2])).unwrap();
    reject_unchanged(
        &mut server,
        OWNER,
        Move {
            expected_revision: 1,
            path: &path[1..],
        },
        Reject::SegmentClosed,
    );
}

#[test]
fn only_current_owner_can_read_or_move() {
    let mut server = Referee::new(example());
    let path = Board::example_path();
    assert_eq!(server.view("1"), Err(Reject::WrongSeat));
    reject_unchanged(&mut server, "1", order(path), Reject::WrongSeat);
    let future = Move {
        expected_revision: u64::MAX,
        path,
    };
    reject_unchanged(&mut server, "1", future, Reject::WrongSeat);
    reject_unchanged(&mut server, OWNER, future, Reject::StaleRevision);
    server.submit(OWNER, order(path)).unwrap();
}

#[test]
fn bound_input_and_validate_every_step_before_committing() {
    // §§8.0, 8.13, PDF pp.13–14. No skipping to a distant known hex.
    let mut server = Referee::new(example());
    let path = Board::example_path();
    let origin = path[0];
    let overlong = "X".repeat(MAX_ID_BYTES + 1);
    for bad in [
        &[][..],
        &[origin],
        &[origin, ""],
        &[origin, &overlong],
        &[origin; MAX_PATH_HEXES + 1],
    ] {
        reject_unchanged(
            &mut server,
            OWNER,
            Move {
                expected_revision: 0,
                path: bad,
            },
            Reject::InvalidPath,
        );
    }
    reject_unchanged(&mut server, OWNER, order(&path[1..]), Reject::WrongOrigin);
    reject_unchanged(
        &mut server,
        OWNER,
        order(&[origin, origin]),
        Reject::UnsupportedEdge,
    );
    reject_unchanged(
        &mut server,
        OWNER,
        order(&[origin, path[1], path[3]]),
        Reject::UnsupportedEdge,
    );
    let mut bad_end = path.to_vec();
    bad_end.push("unknown");
    reject_unchanged(&mut server, OWNER, order(&bad_end), Reject::UnsupportedEdge);
    server.submit(OWNER, order(path)).unwrap();
}

#[test]
fn reverse_route_charges_only_entries_and_detaches_owned_receipts() {
    // §8.37 Clear/Mot (p.70) and §49.13 (p.67). Two entries cost
    // 4 CP in total, so the order consumes one group of fuel.
    let setup = Scenario::new(Board::example(), OWNER, "B1225", 8, 4).unwrap();
    let mut server = Referee::new(setup);
    let mut receipt = server
        .submit(OWNER, order(&["B1225", "B1224", "B1223"]))
        .unwrap();
    assert_eq!((receipt.spent_half_cp, receipt.spent_fuel), (8, 4));
    receipt.after.hex.clear();
    assert_eq!(server.view(OWNER).unwrap().hex, "B1223");
    assert_eq!(server.history()[0].receipt.after.hex, "B1223");
}

#[test]
fn reject_shortages_and_accept_exact_balances() {
    // §§49.15–16. No drawing from a dump on the way.
    let path = Board::example_path();
    let setup = |cp, fuel| Scenario::new(Board::example(), OWNER, path[0], cp, fuel).unwrap();
    for (cp, fuel, reason) in [
        (23, 12, Reject::OverBudget),
        (24, 11, Reject::InsufficientFuel),
    ] {
        let mut server = Referee::new(setup(cp, fuel));
        reject_unchanged(&mut server, OWNER, order(path), reason);
        server.submit(OWNER, order(&path[..2])).unwrap();
    }
    let mut server = Referee::new(setup(24, 12));
    let after = server.submit(OWNER, order(path)).unwrap().after;
    assert_eq!((after.remaining_half_cp, after.onboard_fuel), (0, 0));
}

#[test]
fn setup_checks_fixture_limits() {
    // §49.14. Capacity = 15 / 5 * 4.
    let start = Board::example_path()[0];
    let invalid =
        |owner, origin, cp, fuel| Scenario::new(Board::example(), owner, origin, cp, fuel).err();
    assert_eq!(invalid("", start, 30, 12), Some(SetupError::InvalidOwner));
    assert_eq!(
        invalid(OWNER, "unknown", 30, 12),
        Some(SetupError::InvalidOrigin)
    );
    assert_eq!(
        invalid(OWNER, start, 31, 12),
        Some(SetupError::BudgetAboveBasicCpa)
    );
    assert_eq!(
        invalid(OWNER, start, 30, 13),
        Some(SetupError::TankOverfilled)
    );
}

#[test]
fn replay_recomputes_state_and_rejects_corruption() {
    let mut server = Referee::new(example());
    let empty = Referee::replay(example(), &[], 0).unwrap();
    assert_eq!(empty.view(OWNER), server.view(OWNER));
    server.submit(OWNER, order(Board::example_path())).unwrap();
    let history = server.history();
    let replay = Referee::replay(example(), history, 1).unwrap();
    assert_eq!(replay.view(OWNER), server.view(OWNER));
    assert_eq!(replay.history(), history);

    let error = |records: &[_]| Referee::replay(example(), records, 1).err().unwrap();
    assert_eq!(error(&[]), ReplayError::HistoryLength);
    assert_eq!(
        error(&[history[0].clone(), history[0].clone()]),
        ReplayError::HistoryLength
    );
    let mut altered = history.to_vec();
    altered[0].receipt.spent_fuel = 0;
    assert_eq!(error(&altered), ReplayError::OutcomeMismatch);
    altered.clone_from_slice(history);
    altered[0].receipt.after.hex.clear();
    assert_eq!(error(&altered), ReplayError::OutcomeMismatch);
    altered.clone_from_slice(history);
    altered[0].seat = "1".into();
    assert_eq!(error(&altered), ReplayError::Rejected(Reject::WrongSeat));
    altered.clone_from_slice(history);
    altered[0].path.push("unknown".into());
    assert_eq!(
        error(&altered),
        ReplayError::Rejected(Reject::UnsupportedEdge)
    );
    altered.clone_from_slice(history);
    altered[0].path.pop();
    assert_eq!(error(&altered), ReplayError::OutcomeMismatch);
    altered.clone_from_slice(history);
    altered[0].expected_revision = 1;
    assert_eq!(
        error(&altered),
        ReplayError::Rejected(Reject::StaleRevision)
    );
}
