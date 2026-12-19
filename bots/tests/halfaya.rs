#[path = "../examples/halfaya.rs"]
mod halfaya;

use cna_engine::{roster::Error as Selection, Side::*};
use halfaya::{practice, replay, Error, Estimate, Survey};

const NORTH: Survey = Survey {
    owner: Axis,
    counter: "s01-r01-c17",
    budget_half_cp: 1,
};
const SOUTH: Survey = Survey {
    owner: Axis,
    counter: "s01-r10-c04",
    budget_half_cp: 6,
};
const TRACK: Survey = Survey {
    owner: Commonwealth,
    counter: "s07-r04-c08",
    budget_half_cp: 2,
};

#[test]
fn first_reachable_objective_changes_with_budget_and_preference() {
    let goals = ["C3718", "C4020"];
    for (budget_half_cp, expected) in [
        (0, None),
        (
            1,
            Some(Estimate {
                path: vec!["C4120", "C4020"],
                half_cp: 1,
                half_bp: 1,
            }),
        ),
        (
            10,
            Some(Estimate {
                path: vec!["C4120", "C4020"],
                half_cp: 1,
                half_bp: 1,
            }),
        ),
        (
            11,
            Some(Estimate {
                path: vec!["C4120", "C4020", "C4019", "C3919", "C3818", "C3718"],
                half_cp: 11,
                half_bp: 21,
            }),
        ),
    ] {
        let survey = Survey {
            budget_half_cp,
            ..NORTH
        };
        let record = practice(Some(Axis), survey, &goals).unwrap();
        assert_eq!(record.origin, "C4120");
        assert_eq!(record.estimate, expected);
        assert_eq!(practice(Some(Axis), survey, &goals).unwrap(), record);
        if budget_half_cp == 11 {
            let other = practice(Some(Axis), survey, &["C4020", "C3718"]).unwrap();
            assert_ne!(other, record);
        }
        assert_eq!(replay(Some(Axis), survey, &record).unwrap(), record);
    }
}

#[test]
fn tracks_are_priced_but_blue_bars_slopes_and_unread_exits_are_not() {
    let track = practice(Some(Commonwealth), TRACK, &["C3821"]).unwrap();
    assert_eq!(
        track.estimate,
        Some(Estimate {
            path: vec!["C3721", "C3821"],
            half_cp: 2,
            half_bp: 4,
        })
    );
    let south = practice(Some(Axis), SOUTH, &["C3921", "C3920"]).unwrap();
    assert_eq!(
        south.estimate,
        Some(Estimate {
            path: vec!["C3918", "C3919", "C3920"],
            half_cp: 6,
            half_bp: 12,
        })
    );
    for (start, goal) in [(SOUTH, "C3921"), (TRACK, "C3922"), (TRACK, "C3620")] {
        let survey = Survey {
            budget_half_cp: 30,
            ..start
        };
        let record = practice(Some(survey.owner), survey, &[goal]).unwrap();
        assert_eq!(record.estimate, None);
        assert_eq!(replay(Some(survey.owner), survey, &record).unwrap(), record);
    }
}

#[test]
fn host_binds_owner_and_uses_only_separately_represented_deployments() {
    let record = practice(Some(Axis), NORTH, &["C4020"]).unwrap();
    for actor in [None, Some(Commonwealth)] {
        assert_eq!(practice(actor, NORTH, &["C4020"]), Err(Error::Unauthorized));
        assert_eq!(replay(actor, NORTH, &record), Err(Error::Unauthorized));
    }
    for (counter, reject) in [
        (TRACK.counter, Selection::Unknown),
        ("no-such-counter", Selection::Unknown),
        ("s02-r06-c04", Selection::Attached),
        ("s01-r08-c10", Selection::NotDeployed),
    ] {
        assert_eq!(
            practice(Some(Axis), Survey { counter, ..NORTH }, &["C4020"]),
            Err(Error::Selection(reject))
        );
    }
}

#[test]
fn replay_reprices_crossings_and_rejects_changed_origins_and_new_exits() {
    // The original direct Clear step remains a valid, more expensive choice.
    let north = Survey {
        budget_half_cp: 12,
        ..NORTH
    };
    let mut prior = practice(Some(Axis), north, &["C3718"]).unwrap();
    prior.estimate = Some(Estimate {
        path: vec!["C4120", "C4019", "C3919", "C3818", "C3718"],
        half_cp: 12,
        half_bp: 24,
    });
    assert_eq!(replay(Some(Axis), north, &prior).unwrap(), prior);

    let survey = Survey {
        budget_half_cp: 30,
        ..SOUTH
    };
    let original = practice(Some(Axis), survey, &["C3920"]).unwrap();
    let mut altered = original.clone();
    altered.estimate.as_mut().unwrap().half_bp -= 1;
    assert_eq!(replay(Some(Axis), survey, &altered), Err(Error::Mismatch));
    let mut altered = original.clone();
    altered.estimate.as_mut().unwrap().path.push("C3921");
    assert_eq!(
        replay(Some(Axis), survey, &altered),
        Err(Error::InvalidRoute)
    );
    assert_eq!(
        replay(
            Some(Axis),
            Survey {
                budget_half_cp: 5,
                ..survey
            },
            &original
        ),
        Err(Error::InvalidRoute)
    );
    assert_eq!(
        replay(
            Some(Axis),
            Survey {
                budget_half_cp: 30,
                ..NORTH
            },
            &original
        ),
        Err(Error::InvalidRoute)
    );
}

mod live {
    use super::halfaya::{drive, opening, policy};
    use cna_engine::{
        halfaya::{quote, Error, Halfaya, Setup},
        Side::{Axis, Commonwealth},
    };

    fn check_replay(setup: Setup, game: &Halfaya) {
        let owner = setup.owner;
        let restored = Halfaya::replay(setup, game.audit()).unwrap();
        assert_eq!(restored.audit(), game.audit());
        assert_eq!(restored.view(owner), game.view(owner));
    }

    #[test]
    fn direct_clear_or_two_real_denials_on_the_same_owner_view() {
        let mut setup = opening("C4018", true);
        setup.limit_half_cp = 6;
        let mut clear = Halfaya::new(setup.clone()).unwrap();
        let before = clear.view(Commonwealth).unwrap();
        assert_eq!(drive(&mut clear, Axis, "C4019"), Err(Error::WrongSeat));
        assert!(clear.audit().attempts.is_empty());
        let moved = drive(&mut clear, Commonwealth, "C4019").unwrap().unwrap();
        assert_eq!(clear.audit().attempts[0].path, ["C4018", "C4019"]);
        assert_eq!((moved.cost.half_cp, moved.cost.half_bp), (4, 8));
        assert_eq!(moved.after.hex, "C4019");
        assert_eq!(moved.after.tank.mobile, 1);
        assert_eq!(drive(&mut clear, Commonwealth, "C4018"), Ok(None));
        assert_eq!(clear.audit().attempts.len(), 1);
        check_replay(setup.clone(), &clear);

        // No traffic certificate is required on the unmarked direct side.
        // Withholding the destination also denies arrival via the track.
        setup.window.occupancy.retain(|id| id != "C4019");
        setup.dice = None;
        let mut denied = Halfaya::new(setup.clone()).unwrap();
        assert_eq!(denied.view(Commonwealth).unwrap(), before);
        assert_eq!(drive(&mut denied, Commonwealth, "C4019"), Ok(None));
        let attempts = &denied.audit().attempts;
        assert_eq!(attempts.len(), 2);
        assert_eq!(attempts[0].path, clear.audit().attempts[0].path);
        assert_eq!(attempts[1].path, ["C4018", "C4119", "C4019"]);
        for attempt in attempts {
            assert_eq!(attempt.result, Err(Error::NotCleared));
            assert_eq!(attempt.check, None);
            assert_eq!(attempt.revision, before.revision);
        }
        assert_eq!(denied.view(Commonwealth).unwrap(), before);
        check_replay(setup, &denied);
    }

    #[test]
    fn denied_track_replans_once_and_only_the_accepted_stop_charges_and_draws() {
        let mut setup = opening("C4119", true);
        setup.supply.as_mut().unwrap().fuel = 2;
        let mut clear = Halfaya::new(setup.clone()).unwrap();
        let before = clear.view(Commonwealth).unwrap();
        let track = drive(&mut clear, Commonwealth, "C4019").unwrap().unwrap();
        assert_eq!((track.cost.half_cp, track.cost.half_bp), (2, 4));
        assert_eq!(clear.audit().attempts[0].check, None);
        check_replay(setup.clone(), &clear);

        setup.window.traffic.retain(|id| id != "C4119");
        for hex in ["C4120", "C4020"] {
            setup.window.occupancy.push(hex.into());
            setup.window.traffic.push(hex.into());
        }
        setup.dice = Some([6, 5]);
        let mut game = Halfaya::new(setup.clone()).unwrap();
        assert_eq!(game.view(Commonwealth).unwrap(), before);
        let stop = drive(&mut game, Commonwealth, "C4019").unwrap().unwrap();
        let attempts = &game.audit().attempts;
        assert_eq!(attempts.len(), 2);
        assert_eq!(attempts[0].path, ["C4119", "C4019"]);
        assert_eq!(attempts[0].result, Err(Error::NotCleared));
        assert_eq!(attempts[0].check, None);
        assert_eq!(attempts[1].path, ["C4119", "C4120", "C4020", "C4019"]);
        assert_eq!(attempts[1].check.unwrap().dice, [6, 5]);
        assert_eq!(stop.after, game.view(Commonwealth).unwrap());
        assert_eq!(stop.after.hex, "C4019");
        assert_eq!(stop.after.revision, 1);
        assert_eq!(stop.after.allowance.spent_half_cp(), 7);
        assert_eq!(stop.after.tank.cumulative_half_bp, 13);
        assert_eq!((stop.after.tank.mobile, stop.after.tank.broken), (0, 1));
        assert_eq!((stop.spent_fp, stop.after.supply), (2, None));
        check_replay(setup.clone(), &game);

        // Replay consumes the recorded orders, with no goal or policy.
        let mut changed = game.audit().clone();
        changed.attempts[0].path = attempts[1].path.clone();
        assert!(matches!(Halfaya::replay(setup.clone(), &changed), Err(1)));
        let mut changed = game.audit().clone();
        changed.attempts[1].check = None;
        assert!(matches!(Halfaya::replay(setup, &changed), Err(2)));
    }

    #[test]
    fn no_probe_when_short_of_fuel_cp_or_mobile_strength() {
        for (fuel, cap, goal) in [
            (None, 8, "C4019"),
            (Some(1), 8, "C4019"),
            (Some(2), 3, "C4019"),
            (Some(2), 8, "C4018"),
            (Some(2), 8, "C3921"),
        ] {
            let mut setup = opening("C4018", true);
            setup.limit_half_cp = cap;
            if let Some(fuel) = fuel {
                setup.supply.as_mut().unwrap().fuel = fuel;
            } else {
                setup.supply = None;
            }
            let mut game = Halfaya::new(setup.clone()).unwrap();
            let before = game.view(Commonwealth).unwrap();
            assert_eq!(drive(&mut game, Commonwealth, goal), Ok(None));
            assert_eq!(game.view(Commonwealth).unwrap(), before);
            assert!(game.audit().attempts.is_empty());
            check_replay(setup, &game);
        }
        // The host excludes zero mobile strength from a fresh window.
        let mut view = Halfaya::new(opening("C4018", true))
            .unwrap()
            .view(Commonwealth)
            .unwrap();
        view.tank.mobile = 0;
        assert_eq!(policy::plan(&view, "C4019", None), None);
    }

    #[test]
    fn earlier_clear_detour_still_settles_and_replays_without_traffic_clearance() {
        let setup = opening("C4119", false);
        let mut game = Halfaya::new(setup.clone()).unwrap();
        let stop = game
            .submit(
                Commonwealth,
                cna_engine::protocol::Move {
                    expected_revision: 0,
                    path: &["C4119", "C4018", "C4019"],
                },
            )
            .unwrap();
        assert_eq!((stop.cost.half_cp, stop.cost.half_bp), (8, 16));
        check_replay(setup, &game);
    }

    #[test]
    fn unknown_crossing_never_becomes_clear_and_over_budget_detour_stays_local() {
        for exit in ["C4019", "C4020"] {
            assert_eq!(quote(&["C3920", exit]), Err(Error::Unpriced));
        }
        for cap in [4, 5] {
            // Withhold traffic at origin. Only the unmarked first step of
            // the old detour bypasses the denied track.
            let mut setup = opening("C4019", false);
            setup.limit_half_cp = cap;
            for hex in ["C4120", "C4020"] {
                setup.window.occupancy.push(hex.into());
                setup.window.traffic.push(hex.into());
            }
            let mut game = Halfaya::new(setup.clone()).unwrap();
            let result = drive(&mut game, Commonwealth, "C4020").unwrap();
            let attempts = &game.audit().attempts;
            assert_eq!(attempts[0].path, ["C4019", "C4020"]);
            assert_eq!(attempts[0].result, Err(Error::NotCleared));
            if cap == 4 {
                assert!(result.is_none());
                assert_eq!(attempts.len(), 1);
            } else {
                assert_eq!(result.unwrap().cost.half_cp, 5);
                assert_eq!(attempts[1].path, ["C4019", "C4120", "C4020"]);
            }
            check_replay(setup, &game);
        }

        // At 7 ticks the new detour fits, but its intermediate hexes are
        // outside the original window. Stop after the single allowed retry.
        for cap in [6, 7, 8] {
            let mut setup = opening("C4119", false);
            setup.limit_half_cp = cap;
            let mut game = Halfaya::new(setup.clone()).unwrap();
            let before = game.view(Commonwealth).unwrap();
            assert_eq!(drive(&mut game, Commonwealth, "C4019"), Ok(None));
            let attempts = &game.audit().attempts;
            assert_eq!(attempts.len(), if cap == 6 { 1 } else { 2 });
            for attempt in attempts {
                assert_eq!(attempt.result, Err(Error::NotCleared));
                assert_eq!(attempt.check, None);
            }
            assert_eq!(game.view(Commonwealth).unwrap(), before);
            check_replay(setup, &game);
        }
    }
}
