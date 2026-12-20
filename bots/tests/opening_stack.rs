//! Private GT1 survey. The probe never receives a movement window.
#[path = "../examples/opening_stack.rs"]
mod demo;

use cna_engine::{
    geography::EntryCost,
    occupancy::Error::Stacking,
    setup::{FirstLine, Placement},
    stacking::{
        Error::{DisputedTerrain, RouteBenefitDenied, TerrainLimit},
        Unit, Usage,
    },
    Side::{Axis, Commonwealth},
};
use demo::{practice, replay, survey, Error, Input};

const RHA: &str = "s07-r04-c08";

#[test]
fn opening_counts_setup_only_rnf_and_keeps_the_first_line_pool_unassigned() {
    let run = practice(Commonwealth, Input::default()).unwrap();
    let v = &run.view;
    assert_eq!(v.origin.len(), 2);
    for (id, unit) in [("s07-r06-c15", Unit::Battalion), (RHA, Unit::Artillery)] {
        assert!(v
            .origin
            .iter()
            .any(|m| m.id == id && m.hex == "C3721" && m.occupant.unit == unit));
    }
    assert_eq!(
        v.trucks,
        FirstLine {
            side: Commonwealth,
            location: Placement::Hex("C3721"),
            light: 5,
            medium: 5,
            heavy: 0,
        }
    );
    assert_eq!(
        v.origin_track,
        Usage {
            points: 2,
            route_halves: Some(4),
            ..Usage::default()
        }
    );
    assert_eq!(v.origin_stop, Err(DisputedTerrain));
    assert_eq!(
        v.approach,
        EntryCost {
            half_cp: 2,
            half_bp: 4
        }
    );
    assert_eq!(
        v.destination,
        Ok(Usage {
            points: 1,
            route_halves: Some(2),
            ..Usage::default()
        })
    );
    assert_eq!(run.nomination, Some(RHA));
    assert_eq!(v.allowance.stage(), 1);
    assert_eq!(v.allowance.basic_cp(), 15);
    assert_eq!(v.allowance.spent_half_cp(), 0);
    assert_eq!(&survey(Commonwealth, run.input).unwrap(), v);
    replay(Commonwealth, &run).unwrap();
}

#[test]
fn track_and_ground_limits_deny_independently_without_changing_the_quote() {
    let initial = survey(Commonwealth, Input::default()).unwrap();
    for (on_track, off_track, expected) in [
        (
            4,
            1,
            Ok(Usage {
                points: 6,
                route_halves: Some(10),
                ..Usage::default()
            }),
        ),
        (5, 0, Err(Stacking(RouteBenefitDenied))),
        (0, 6, Err(Stacking(TerrainLimit))),
    ] {
        let input = Input {
            on_track,
            off_track,
            keep_half_cp: 0,
        };
        let run = practice(Commonwealth, input).unwrap();
        assert_eq!(run.view.destination, expected);
        assert_eq!(run.nomination, expected.is_ok().then_some(RHA));
        assert_eq!(run.view.approach, initial.approach);
        assert_eq!(run.view.allowance, initial.allowance);
        assert_eq!(run.view.origin, initial.origin);
        assert_eq!(run.view.trucks, initial.trucks);
        replay(Commonwealth, &run).unwrap();
    }
}

#[test]
fn reserve_changes_the_decision_at_one_half_cp_without_spending() {
    for (keep_half_cp, choice) in [(28, Some(RHA)), (29, None)] {
        let run = practice(
            Commonwealth,
            Input {
                keep_half_cp,
                ..Input::default()
            },
        )
        .unwrap();
        assert!(run.view.destination.is_ok());
        assert_eq!(run.view.allowance.remaining_half_cp(), 30);
        assert_eq!(run.nomination, choice);
        replay(Commonwealth, &run).unwrap();
    }
}

#[test]
fn deny_opponent_before_validation_and_reject_altered_private_replay() {
    let invalid = Input {
        on_track: 6,
        ..Input::default()
    };
    assert_eq!(practice(Axis, invalid), Err(Error::WrongSeat));
    assert_eq!(practice(Commonwealth, invalid), Err(Error::Unsupported));
    let original = practice(Commonwealth, Input::default()).unwrap();
    assert_eq!(replay(Axis, &original), Err(Error::WrongSeat));
    let mut changed = original.clone();
    changed.nomination = Some("s07-r06-c15");
    assert_eq!(replay(Commonwealth, &changed), Err(Error::Mismatch));
    let mut changed = original.clone();
    changed.view.trucks.light = 4;
    assert_eq!(replay(Commonwealth, &changed), Err(Error::Mismatch));
    let mut changed = original.clone();
    changed.input.on_track = 5;
    assert_eq!(replay(Commonwealth, &changed), Err(Error::Mismatch));
    replay(Commonwealth, &original).unwrap();
}
