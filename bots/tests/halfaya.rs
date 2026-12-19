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
            11,
            Some(Estimate {
                path: vec!["C4120", "C4020"],
                half_cp: 1,
                half_bp: 1,
            }),
        ),
        (
            12,
            Some(Estimate {
                path: vec!["C4120", "C4019", "C3919", "C3818", "C3718"],
                half_cp: 12,
                half_bp: 24,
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
        if budget_half_cp == 12 {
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
