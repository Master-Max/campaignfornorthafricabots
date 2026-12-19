use cna_engine::protocol::{Move, Reject};
use cna_engine::referee::{ReplayError, Scenario, StopReferee, StopScenario};
use cna_engine::route::Board;

fn main() {
    let seat = "tank-owner";
    let setup = StopScenario::new(Scenario::example(seat).unwrap(), [5, 6]).unwrap();
    let mut referee = StopReferee::new(setup.clone());
    let order = Move {
        expected_revision: 0,
        path: Board::example_path(),
    };
    let before = referee.view(seat).unwrap();
    assert_eq!(referee.submit("other", order), Err(Reject::WrongSeat));
    assert_eq!(referee.view(seat).unwrap(), before);
    assert!(referee.history().is_empty());
    println!("Wrong seat rejected before spending fuel or dice");

    let receipt = referee.submit(seat, order).expect("legal example route");
    let after = &receipt.movement.after;
    println!(
        "§49.13 accepted {} -> {}: {} CP / {} Fuel, {} CP and {} Fuel left",
        order.path[0],
        after.hex,
        receipt.movement.spent_half_cp / 2,
        receipt.movement.spent_fuel,
        after.remaining_half_cp / 2,
        after.onboard_fuel
    );
    let tank = receipt.tank;
    println!(
        "§21 stop at {} BP: {} mobile, {} broken",
        tank.cumulative_half_bp / 2,
        tank.mobile,
        tank.broken
    );
    let error = referee.submit(seat, order).unwrap_err();
    assert_eq!(error, Reject::StaleRevision);
    println!("Rejected duplicate: {error:?}");
    let replay = StopReferee::replay(setup.clone(), referee.history(), after.revision).unwrap();
    assert_eq!(replay.view(seat), referee.view(seat));
    println!("Replay matched revision 1");

    let mut changed = referee.history().to_vec();
    changed[0].dice = [6, 6];
    assert_eq!(
        StopReferee::replay(setup, &changed, after.revision).err(),
        Some(ReplayError::OutcomeMismatch)
    );
    println!("Replay rejected substituted dice despite identical loss");
}
