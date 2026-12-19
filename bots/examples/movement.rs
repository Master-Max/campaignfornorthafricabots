mod support;
use cna_engine::referee::{Referee, Scenario};

fn main() {
    let seat = "tank-owner";
    let setup = Scenario::example(seat).unwrap();
    let mut referee = Referee::new(setup.clone());
    let intent = support::plan(&referee, seat, "B1225").unwrap();
    println!("{intent:?}");
    if let Some(receipt) = support::submit(&mut referee, seat, &intent).unwrap() {
        println!("Accepted {receipt:?}");
        let replay = Referee::replay(setup, referee.history(), receipt.after.revision).unwrap();
        assert_eq!(replay.view(seat), referee.view(seat));
        println!("Replay matched");
    }
}
