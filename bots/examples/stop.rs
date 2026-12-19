#[path = "support/stop.rs"]
mod host;

use cna_engine::{protocol::Reject, referee::StopReferee};
use host::{plan, setup, submit, OWNER};

fn main() {
    let paper = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => false,
        [flag] if flag == "--owner-paper" => true,
        _ => panic!("usage: stop [--owner-paper]"),
    };
    let mut first = None;
    for pair in [[5, 5], [5, 6]] {
        let scenario = setup(pair);
        let mut game = StopReferee::new(scenario.clone());
        let input = game.view(OWNER).unwrap().movement;
        let intent = plan(&input, "B1225");
        if let Some((previous_input, previous_intent)) = &first {
            assert_eq!(previous_input, &input);
            assert_eq!(previous_intent, &intent);
        }
        submit(&mut game, OWNER, &intent).unwrap().unwrap();
        let after = game.view(OWNER).unwrap();
        assert_eq!(
            submit(&mut game, OWNER, &intent),
            Err(Reject::StaleRevision)
        );
        assert_eq!(game.view(OWNER).unwrap(), after);
        let replay =
            StopReferee::replay(scenario, game.history(), after.movement.revision).unwrap();
        assert_eq!(replay.view(OWNER).unwrap(), after);
        let status = host::observe(&game, OWNER).unwrap();
        assert_eq!(host::observe(&replay, OWNER).unwrap(), status);
        assert!(replay.history() == game.history());
        if paper {
            if let Some(fields) = host::paper(&game, OWNER).unwrap() {
                for field in fields {
                    println!("{field}");
                }
            }
        } else {
            println!(
                "{}: {} mobile, {} broken (TOE SP). Duplicate rejected unchanged. Replay matched.",
                status.hex, status.mobile, status.broken
            );
        }
        first = Some((input, intent));
    }
}
