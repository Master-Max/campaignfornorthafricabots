//! §64 GT1 Stage 1, second §48 H.1. See engine/fixtures/frontier-ammo.md.
//! A ruling precedes movement and the §§8.51–56, 10.16 triggers.
#[path = "frontier/arrival.rs"]
mod arrival;
#[path = "frontier/response.rs"]
mod response;
use super::*;
use arrival::clear;
use cna_engine::opening_move::reply::continuation::frontier::arrival::Outcome::*;
use cna_engine::opening_move::reply::continuation::{
    self,
    frontier::{Dump, Entry, Facts as Terrain, Projection},
    Action as Next,
};
use demo::{
    ammo::Goal::{self as Load, AntiArmor, BothClose, Empty, Retain},
    frontier::{act, choose, Goal as Aim},
    handoff::{Approach, Combat, Eligibility, FollowUp},
    libyan::{Goal as Issue, STATIONARY},
    policy::{RepeatGoal, ReplyGoal},
};

const BORDER: Terrain = Terrain {
    projection: Projection::BorderAndMayEnter,
    dump: Dump::Absent,
    unchanged: true,
    division_cohesion: Some(0),
};
const ARMED: Aim = Aim {
    keep_fp: 0,
    require_ammo: true,
};
const REPEAT: RepeatGoal = RepeatGoal {
    only: None,
    keep_fp: 0,
};

fn loads(fuel: u32) -> Facts {
    let mut f = facts(Rnf, 11, 6);
    f.loads.fuel.as_mut().unwrap().points = fuel;
    f
}

fn funded<'a>(opening: &'a Opening, f: &'a Facts, issue: Issue, load: Load) -> Combat<'a> {
    let run = opening
        .open_funded(f, STATIONARY, issue, load, Commonwealth)
        .unwrap();
    settle(run)
}

fn settle(run: Run<'_>) -> Combat<'_> {
    let mut combat = reply_host::window_from_run(run, Eligibility::CLEAR, Axis, BOTH);
    policy::respond(combat.seat(Axis).unwrap(), ReplyGoal { reserve_cp: 9 }).unwrap();
    combat
}

fn cycle<'h, 'a>(combat: &'h Combat<'a>, first: Side) -> FollowUp<'h, 'a> {
    let mut host = combat
        .follow_up(
            &combat.save(),
            continuation::Facts {
                quiet_and_unchanged: true,
                clear_route: true,
            },
        )
        .unwrap();
    for work in [Work::ForceAssignment, Work::AntiArmorFire] {
        for side in [first, first.other()] {
            host.certify((host.clock().revision, Input::Seal(side, work)), true)
                .unwrap();
        }
    }
    for work in [
        Work::AntiArmorLosses,
        Work::CloseAssault,
        Work::ReserveRelease,
    ] {
        host.certify((host.clock().revision, Input::Complete(work)), true)
            .unwrap();
    }
    host
}

fn repeat<'h, 'a>(combat: &'h Combat<'a>, first: Side) -> FollowUp<'h, 'a> {
    let mut host = cycle(combat, first);
    let order = policy::follow(host.seat(Commonwealth).unwrap(), REPEAT).unwrap();
    assert_eq!(order.action, Next::Repeat);
    host
}

fn open<'h, 'a>(combat: &'h Combat<'a>, facts: Terrain) -> Approach<'h, 'a> {
    let host = repeat(combat, Axis);
    let saved = host.save();
    host.into_frontier(&saved, facts).unwrap()
}

#[test]
fn fuel_issue_and_reserve_drive_the_seat_and_replay_ignores_changed_goals() {
    let opening = deploy(SPLIT);
    // 35 -> 32 after IV -> 16 at C3821. RNF costs 10, RHA 6.
    // 24 -> 22 -> 6. Only RHA is affordable, without a reserve.
    for (fuel, load, keep_fp, expected) in [
        (35, Retain, 6, Some((Rnf, 0, 4))),
        (35, Retain, 7, None),
        (35, AntiArmor, 10, Some((Rha, 3, 0))),
        (35, BothClose, 11, None),
        (24, Retain, 0, None),
        (24, BothClose, 0, Some((Rha, 2, 0))),
        (24, BothClose, 1, None),
        (35, Empty, 0, None),
    ] {
        let f = loads(fuel);
        let combat = funded(&opening, &f, Issue::Screen, load);
        let mut host = open(&combat, BORDER);
        let initial = host.save();
        host.restore(&initial).unwrap();
        let goal = Aim { keep_fp, ..ARMED };
        let seat = host.seat(Commonwealth).unwrap();
        let candidate = choose(&seat, goal);
        assert_eq!(candidate.map(|o| o.parent), expected.map(|e| e.0));
        assert_eq!(
            choose(
                &seat,
                Aim {
                    keep_fp: u32::MAX,
                    ..ARMED
                }
            ),
            None
        );
        let result = act(host.seat(Commonwealth).unwrap(), goal).unwrap();
        assert_eq!(result, candidate);
        if let Some((parent, issued, aboard)) = expected {
            let finding = host.finding().unwrap();
            let q = finding.quote.unwrap();
            assert_eq!(
                (finding.order.parent, q.issued, q.aboard),
                (parent, issued, aboard)
            );
            assert_eq!(
                finding.entry,
                Entry::RequiresReactionCheck {
                    mandatory_stop: true
                }
            );
            assert!(host.restore(&initial).is_none());
        } else {
            assert_eq!(host.save(), initial);
            assert!(host.reaction().is_none());
        }
        let saved = host.save();
        let finding = host.finding();
        host.restore(&saved).unwrap();
        assert_eq!(host.save(), saved);
        assert_eq!(host.finding(), finding);
        assert_eq!(host.seat(Commonwealth).is_some(), result.is_none());
    }
}

#[test]
fn hidden_control_never_changes_receipt_map_or_retry_rights() {
    let opening = deploy(SPLIT);
    let f = loads(35);
    let combat = funded(&opening, &f, Issue::Screen, Empty);
    let baseline = open(&combat, BORDER);
    let mut first = None;
    for (projection, entry) in [
        (Projection::BorderAndMayEnter, Entry::DryLeaderBarred),
        (Projection::Unknown, Entry::UnresolvedControl),
        (
            Projection::Escarpment,
            Entry::RequiresReactionCheck {
                mandatory_stop: false,
            },
        ),
    ] {
        let mut host = open(
            &combat,
            Terrain {
                projection,
                ..BORDER
            },
        );
        assert!(host.seat(Axis).is_none());
        let axis = host.view(Axis);
        assert!(axis.ammunition.is_none() && axis.own_dump.is_none() && axis.italian.is_some());
        let cw = host.view(Commonwealth);
        assert!(cw.ammunition.is_some() && cw.italian.is_none());
        assert_eq!(cw.board.counters, axis.board.counters);
        assert!(cw.board.counters.iter().all(|c| c.hex != "C3820"));
        let aim = Aim {
            require_ammo: false,
            ..ARMED
        };
        let mut seat = host.seat(Commonwealth).unwrap();
        let mut order = choose(&seat, aim).unwrap();
        order.revision -= 1;
        assert_eq!(seat.submit(order), Err(Reject));
        order.revision += 1;
        order.occupancy_revision += 1;
        assert_eq!(seat.submit(order), Err(Reject));
        assert_eq!(seat.view().repeat, baseline.view(Commonwealth).board);
        let receipt = act(seat, aim).unwrap().unwrap();
        assert_eq!(receipt.parent, Rha);
        assert_eq!(receipt, *first.get_or_insert(receipt));
        assert_eq!(host.finding().unwrap().entry, entry);
        let saved = host.save();
        for replay in [false, true] {
            if replay {
                host.restore(&saved).unwrap();
            }
            for side in [Axis, Commonwealth] {
                assert!(host.seat(side).is_none());
                assert_eq!(host.view(side), baseline.view(side));
            }
            for change in 0..4 {
                let mut record = saved.clone();
                match change {
                    0 => record.attempt.as_mut().unwrap().0 = Axis,
                    1 => record.attempt.as_mut().unwrap().1.parent = Rnf,
                    2 => record.facts.division_cohesion = Some(-26),
                    _ => record.attempt = None,
                }
                assert!(host.restore(&record).is_none());
            }
        }
        let expected = match projection {
            Projection::BorderAndMayEnter => Refused,
            Projection::Unknown => Unresolved,
            _ => ReactionPending,
        };
        let evidence = clear(receipt);
        assert_eq!(host.settle(&saved, evidence), Ok(expected));
        let settled = host.save();
        assert!(host.restore(&saved).is_none());
        host.restore(&settled).unwrap();
        assert_eq!(host.settle(&settled, evidence), Err(Error::WrongWindow));
        assert_eq!(host.reaction().is_some(), expected == ReactionPending);
        for side in [Axis, Commonwealth] {
            assert!(host.seat(side).is_none());
            let view = host.view(side);
            assert!(view.answers.is_empty());
            if expected == ReactionPending {
                assert!(view.board.counters.iter().any(|c| c.hex == "C3820"));
            } else {
                assert_eq!(view, baseline.view(side));
            }
        }
    }
}

#[test]
fn equal_clock_valid_archives_cannot_replace_either_ledger_setup_or_order() {
    let opening = deploy(SPLIT);
    let f = loads(35);
    let original = funded(&opening, &f, Issue::ThirdRegiment, AntiArmor);
    let italian = funded(&opening, &f, Issue::FourthRegiment, AntiArmor);
    let british = funded(&opening, &f, Issue::ThirdRegiment, BothClose);
    let other_setup = Opening::prepare(
        points(5, 5),
        DutyGoal::Lift {
            keep_empty: points(5, 2),
        },
        SPLIT,
        Reading::AttachXx,
        Continuity::UNCHANGED,
    )
    .unwrap();
    let other = funded(&other_setup, &f, Issue::ThirdRegiment, AntiArmor);
    let mut host = open(&original, BORDER);
    let reference = host.save();
    let saved = &reference.prefix;
    assert_eq!(original.save().facts, italian.save().facts);
    assert_eq!(original.save().effect, italian.save().effect);
    assert_ne!(
        original.division_supply(Axis),
        italian.division_supply(Axis)
    );
    assert_eq!(original.view(Commonwealth), italian.view(Commonwealth));
    assert_ne!(
        original.save().position.ammunition,
        british.save().position.ammunition
    );
    let order = act(host.seat(Commonwealth).unwrap(), ARMED)
        .unwrap()
        .unwrap();
    let submitted = host.save();
    assert_eq!(host.settle(&submitted, clear(order)), Ok(ReactionPending));
    for (combat, first) in [
        (&italian, Axis),
        (&british, Axis),
        (&other, Axis),
        (&original, Commonwealth),
    ] {
        let valid = repeat(combat, first);
        let alt = valid.save();
        assert_ne!(&alt, saved);
        assert_eq!(alt.terminal, saved.terminal);
        assert!(valid.into_frontier(&alt, BORDER).is_ok());
        assert!(matches!(
            repeat(&original, Axis).into_frontier(&alt, BORDER),
            Err(Error::ReplayMismatch)
        ));
        let mut substituted = host.save();
        substituted.prefix = alt;
        assert!(host.restore(&substituted).is_none());
        host.restore(&host.save()).unwrap();
        assert!(host.reaction().is_some());
    }
}

#[test]
fn only_the_funded_repeat_before_departure_can_branch() {
    let opening = deploy(SPLIT);
    let f = loads(35);
    let combat = funded(&opening, &f, Issue::Screen, Retain);
    let early = cycle(&combat, Axis);
    let saved = early.save();
    assert!(matches!(
        early.into_frontier(&saved, BORDER),
        Err(Error::WrongWindow)
    ));
    let mut live = repeat(&combat, Axis);
    let before = live.save();
    let action = policy::follow(live.seat(Commonwealth).unwrap(), REPEAT)
        .unwrap()
        .action;
    assert_eq!(action, Next::Move(Rha));
    let moved = live.save();
    assert_eq!(before.terminal, moved.terminal);
    assert!(live
        .restore(&moved)
        .unwrap()
        .into_frontier(&before, BORDER)
        .is_err());
    assert!(matches!(
        live.into_frontier(&moved, BORDER),
        Err(Error::WrongWindow)
    ));
    let fixture = settle(
        opening
            .open_with_ammo(&f, Provision::DivisionFirstLine, Retain, Commonwealth)
            .unwrap(),
    );
    let live = repeat(&fixture, Axis);
    let saved = live.save();
    assert!(matches!(
        live.into_frontier(&saved, BORDER),
        Err(Error::InvalidSetup)
    ));
}

#[test]
fn hidden_division_issue_changes_only_the_private_ruling_for_a_dry_probe() {
    let opening = deploy(SPLIT);
    let f = loads(35);
    // Both histories leave VI dry. The same visible withdrawal precedes
    // either fifteen retained points or an entirely dry division.
    let armed = funded(&opening, &f, Issue::ThirdRegiment, Empty);
    let mut manifest = STATIONARY;
    manifest.cargo.ammo = [0; 8];
    let dry = settle(
        opening
            .open_funded(&f, manifest, Issue::ThirdRegiment, Empty, Commonwealth)
            .unwrap(),
    );
    let mut a = open(&armed, BORDER);
    let mut b = open(&dry, BORDER);
    assert_eq!(a.view(Commonwealth), b.view(Commonwealth));
    assert_ne!(a.view(Axis).italian, b.view(Axis).italian);
    let goal = Aim {
        require_ammo: false,
        ..ARMED
    };
    let mut held = a.seat(Commonwealth).unwrap();
    let mut other = b.seat(Commonwealth).unwrap();
    let order = choose(&held, goal).unwrap();
    assert_eq!(choose(&other, goal), Some(order));
    for seat in [&mut held, &mut other] {
        assert_eq!(seat.submit(order), Ok(()));
        assert_eq!(seat.submit(order), Err(Reject));
    }
    assert_eq!(a.view(Commonwealth), b.view(Commonwealth));
    assert_eq!(a.finding().unwrap().entry, Entry::DryLeaderBarred);
    assert_eq!(
        b.finding().unwrap().entry,
        Entry::RequiresReactionCheck {
            mandatory_stop: false
        }
    );
    assert!(a.restore(&b.save()).is_none());
    assert_eq!(a.settle(&a.save(), clear(order)), Ok(Refused));
    assert_eq!(b.settle(&b.save(), clear(order)), Ok(ReactionPending));
    assert!(a.view(Commonwealth).answers.is_empty());
    let entered = b.view(Commonwealth);
    assert_eq!(entered.answers.len(), 1);
    assert!(!entered.answers[0].projects);
    assert_eq!(entered.answers[0].front, "s02-r03-c05");
    assert!(b.view(Axis).answers.is_empty());
}
