//! §§6.14, 8.23, 18 and the blind occupancy-reserve fixture.
#[path = "../examples/reserve.rs"]
mod demo;

use cna_engine::{
    clock::Work::{Movement, ReserveDesignation, ReserveRelease},
    contact::Control,
    reserve::{Activity, Choice::*, Error, Marker::*, Nearby, Status::*, Window},
    Side::Axis,
};
use demo::{policy::Goal::*, Host, Input, Record};

fn orders(tape: &[Record]) -> Vec<cna_engine::reserve::Choice> {
    tape.iter()
        .filter_map(|r| match r.input {
            Input::Work(_, Some(choice)) => {
                assert_ne!(r.before.window, Window::Closed);
                assert_eq!(r.before.spent_half_cp, r.after.spent_half_cp);
                Some(choice)
            }
            _ => None,
        })
        .collect()
}

#[test]
fn first_later_and_held_through_stage_end() {
    for (cp, goal, choices, status, ceiling, spent) in [
        (
            10,
            FirstOpening(1),
            vec![Designate, Release],
            Released(I),
            Some(20),
            4,
        ),
        (
            25,
            WaitIfAffordable(6),
            vec![Designate, Retain, Release],
            Released(II),
            Some(24),
            24,
        ),
        (
            10,
            Hold,
            vec![Designate, Retain, Retain, Retain],
            Held(II),
            None,
            0,
        ),
    ] {
        let initial = Host::new(cp, 0);
        let mut host = initial;
        let tape = host.play(goal);
        assert_eq!(orders(&tape), choices);
        let v = host.view();
        assert_eq!(
            (v.status, v.ceiling_half_cp, v.spent_half_cp),
            (status, ceiling, spent)
        );
        let waivers: Vec<_> = tape.iter().filter(|r| r.before.distance_waived).collect();
        assert_eq!(waivers.len(), usize::from(status != Held(II)));
        for r in waivers {
            assert!(matches!(
                r.input,
                Input::Movement(Activity::Movement {
                    prior: Nearby::NoneWithinTwo,
                    ..
                })
            ));
            assert!(!r.after.distance_waived);
        }
        assert_eq!(initial.replay(&tape), Some(host));
    }
}

#[test]
fn same_unit_changes_decision_with_objective_and_earlier_spending() {
    for (prior, goal, choices, spent) in [
        (0, FirstOpening(6), vec![Designate, Release], 24),
        (0, WaitIfAffordable(6), vec![Designate, Retain, Release], 24),
        (2, WaitIfAffordable(6), vec![Designate, Release], 28),
        (2, WaitIfAffordable(5), vec![Designate, Retain, Release], 24),
        (2, WaitIfAffordable(12), vec![], 4),
    ] {
        let initial = Host::new(25, prior);
        let mut host = initial;
        let tape = host.play(goal);
        assert_eq!(orders(&tape), choices);
        assert_eq!(host.view().spent_half_cp, spent);
        assert_eq!(initial.replay(&tape), Some(host));
    }
}

#[test]
fn wrong_owner_missing_choice_stale_order_and_excess_path_leave_checkpoint_intact() {
    let initial = Host::new(25, 0);
    let mut host = initial;
    let mut tape = host.play(WaitIfAffordable(6));
    let mut check = initial;
    let designation = check.view().revision;
    for record in &tape {
        let before = check;
        let revision = record.before.revision;
        assert_eq!(check.unit.view(Axis, &check.clock), Err(Error::WrongOwner));
        match record.input {
            Input::Work(ReserveDesignation, _) => {
                assert_eq!(
                    check.unit.decide(Axis, &check.clock, revision, Designate),
                    Err(Error::WrongOwner)
                );
            }
            Input::Work(ReserveRelease, Some(Retain)) => {
                assert_eq!(
                    check.apply(revision, Input::Work(ReserveRelease, None)),
                    Err(Error::MissingFirstDecision)
                );
                assert_eq!(
                    check.apply(designation, Input::Work(ReserveRelease, Some(Release))),
                    Err(Error::Stale)
                );
            }
            Input::Movement(Activity::Movement { .. }) => {
                let extra = Activity::Movement {
                    entries: 7,
                    normal_half_cp: 28,
                    destination: Control::Clear,
                    prior: Nearby::NoneWithinTwo,
                };
                assert_eq!(
                    check.apply(revision, Input::Movement(extra)),
                    Err(Error::VoluntaryLimit)
                );
                assert_eq!(
                    check.apply(revision, Input::Work(Movement, None)),
                    Err(Error::WrongWindow)
                );
            }
            _ => (),
        }
        assert_eq!(check, before);
        assert_eq!(check.apply(revision, record.input), Ok(*record));
    }
    assert_eq!(check, host);
    assert_eq!(initial.replay(&tape[1..]), None);
    assert_eq!(initial.replay(&tape[..tape.len() - 1]), None);
    tape.iter_mut()
        .find(|r| r.input == Input::Work(ReserveRelease, Some(Retain)))
        .unwrap()
        .input = Input::Work(ReserveRelease, Some(Release));
    assert_eq!(initial.replay(&tape), None);
}
