use cna_engine::protocol::{Move, Reject};
use cna_engine::referee::{Referee, Scenario};
use cna_engine::route::Board;

fn main() {
    let seat = "tank-owner";
    let setup = Scenario::example(seat).expect("valid example");
    let mut referee = Referee::new(setup.clone());
    let order = Move {
        expected_revision: 0,
        path: Board::example_path(),
    };
    let receipt = referee.submit(seat, order).expect("legal example route");
    println!(
        "§49.13 accepted {} -> {}: {} CP / {} Fuel, {} CP and {} Fuel left",
        order.path[0],
        receipt.after.hex,
        receipt.spent_half_cp / 2,
        receipt.spent_fuel,
        receipt.after.remaining_half_cp / 2,
        receipt.after.onboard_fuel
    );
    let error = referee.submit(seat, order).unwrap_err();
    assert_eq!(error, Reject::StaleRevision);
    println!("Rejected duplicate: {error:?}");
    let replay =
        Referee::replay(setup, referee.history(), receipt.after.revision).expect("valid replay");
    assert_eq!(replay.view(seat), Ok(receipt.after));
    println!("Replay matched revision 1");
}
