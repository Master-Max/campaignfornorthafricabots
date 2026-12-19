#[path = "../examples/support/stop.rs"]
mod host;

use cna_bots::{stop_status::StopStatus, Intent};
use cna_engine::{
    protocol::{Reject, Tank},
    referee::StopReferee,
    route::Board,
};
use host::{paper, plan, setup, submit, OWNER};

#[test]
fn identical_decision_straddles_singleton_exception_and_replays() {
    let initial = StopReferee::new(setup([5, 5])).view(OWNER).unwrap();
    // Six Clear entries: 24 BP. §21.38, 21–30 column, then §21.35.
    for (pair, broken) in [([5, 5], 0), ([5, 6], 1)] {
        let scenario = setup(pair);
        let mut game = StopReferee::new(scenario.clone());
        assert_eq!(host::observe(&game, "other"), Err(Reject::WrongSeat));
        let before = game.view(OWNER).unwrap();
        assert_eq!(before, initial);
        assert_eq!(paper(&game, OWNER), Ok(None));
        let intent = plan(&before.movement, "B1225");
        assert_eq!(
            intent,
            Intent::Move {
                expected_revision: 0,
                path: Board::example_path().to_vec()
            }
        );
        assert_eq!(submit(&mut game, "other", &intent), Err(Reject::WrongSeat));
        let skip = Intent::Move {
            expected_revision: 0,
            path: vec!["B1219", "B1221"],
        };
        assert_eq!(
            submit(&mut game, OWNER, &skip),
            Err(Reject::UnsupportedEdge)
        );
        assert_eq!(game.view(OWNER).unwrap(), before);
        assert!(game.history().is_empty());

        let receipt = submit(&mut game, OWNER, &intent).unwrap().unwrap();
        let after = game.view(OWNER).unwrap();
        assert_eq!(
            after.tank,
            Tank {
                cumulative_half_bp: 48,
                mobile: 1 - broken,
                broken
            }
        );
        assert_eq!(receipt.tank, after.tank);
        assert_eq!(receipt.movement.after, after.movement);
        assert_eq!(
            (receipt.movement.spent_half_cp, receipt.movement.spent_fuel),
            (24, 12)
        );
        assert_eq!(after.movement.hex, "B1225");
        assert_eq!(
            (
                after.movement.remaining_half_cp,
                after.movement.onboard_fuel
            ),
            (6, 0)
        );
        assert!(after.movement.segment_closed);
        assert_eq!(after.movement.revision, 1);
        assert_eq!(paper(&game, "other"), Err(Reject::WrongSeat));
        assert_eq!(
            paper(&game, OWNER).unwrap(),
            (broken == 1).then(|| [
                "vehicles.01.location=B1225".into(),
                "vehicles.01.type=Tank".into(),
                "vehicles.01.state=Broken down".into()
            ])
        );

        let committed = game.history().to_vec();
        assert_eq!(committed.len(), 1);
        assert_eq!(committed[0].dice, pair);
        assert_eq!(
            submit(&mut game, OWNER, &intent),
            Err(Reject::StaleRevision)
        );
        assert_eq!(plan(&after.movement, "B1219"), Intent::Abstain);
        assert_eq!(game.view(OWNER).unwrap(), after);
        assert_eq!(game.history(), committed);
        let replay = StopReferee::replay(scenario, game.history(), 1).unwrap();
        assert_eq!(replay.view(OWNER).unwrap(), after);
        for settled in [&game, &replay] {
            assert_eq!(paper(settled, OWNER), paper(&game, OWNER));
            assert_eq!(host::observe(settled, "other"), Err(Reject::WrongSeat));
            assert_eq!(
                host::observe(settled, OWNER),
                Ok(StopStatus {
                    hex: "B1225".into(),
                    mobile: 1 - broken,
                    broken,
                    remaining_half_cp: 6,
                    usable_half_cp: if broken == 0 { 6 } else { 0 },
                    segment_closed: true,
                })
            );
        }
        assert_eq!(replay.history(), committed);
    }
}

#[test]
fn abstention_preserves_the_first_stop() {
    let mut game = StopReferee::new(setup([5, 6]));
    let before = game.view(OWNER).unwrap();
    let intent = plan(&before.movement, "B1219");
    assert_eq!(intent, Intent::Abstain);
    assert_eq!(submit(&mut game, OWNER, &intent), Ok(None));
    assert_eq!(game.view(OWNER).unwrap(), before);
    assert!(game.history().is_empty());
}
