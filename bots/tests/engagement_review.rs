//! Independent totals from engine/fixtures/land-engagement.md. All event
//! lists, dice and paired ledgers below are private host assertions.
#[path = "../examples/engagement_review.rs"]
mod review;

use cna_engine::{
    engagement::{Action, Engagement, Event, Prompt, Reject},
    Side::{self, Axis, Commonwealth},
};
use review::{export_run, play, policy::Bot, traces};

fn prefix(game: &Engagement, end: usize) -> Engagement {
    Engagement::replay(&game.events()[..end]).unwrap()
}

fn ledger(game: &mut Engagement, side: Side) -> (&'static str, u8, u32, i64, u32, u32) {
    let force = game.seat(side).view().own;
    let cp = force.foot.allowance.spent_half_cp();
    assert_eq!(cp, force.gun.allowance.spent_half_cp());
    assert_eq!(cp % 2, 0);
    assert_eq!(force.foot.toe, 6);
    let unit = force.supply.unwrap().unit;
    (
        force.hex,
        force.gun.toe,
        cp / 2,
        force.foot.allowance.cohesion(),
        unit.ammo,
        unit.fuel,
    )
}

#[test]
fn reserve_at_the_same_live_prompt_changes_only_the_follow_up_and_replay_keeps_it() {
    let repeat = play(0, Axis);
    let once = play(4, Axis);
    assert_eq!((repeat.events().len(), once.events().len()), (15, 9));
    assert_eq!(&repeat.events()[..6], &once.events()[..6]);
    let mut g = prefix(&repeat, 6);
    let view = g.seat(Axis).view();
    assert_eq!(view.prompt, Prompt::Cycle { may_repeat: true });
    assert_eq!(ledger(&mut g, Axis), ("B1220", 5, 7, 0, 4, 3));
    assert_eq!(ledger(&mut g, Commonwealth), ("B1221", 4, 3, 0, 6, 4));
    for (reserve, action, game) in [(0, Action::Repeat, &repeat), (4, Action::Finish, &once)] {
        let bot = Bot {
            owner: Axis,
            reserve,
        };
        assert_eq!(bot.decide(&view), Some(action));
        assert_eq!(bot.decide(&g.seat(Commonwealth).view()), None);
        assert_eq!(
            game.events()[6],
            Event::Choice {
                side: Axis,
                revision: view.revision,
                action
            }
        );
        assert_eq!(Engagement::replay(game.events()).unwrap(), *game);
    }
    // Replaying the original tape still repeats after the reserve-run decision.
    assert_eq!(prefix(&repeat, 7).clock().cycle(), Some(2));
    assert_eq!(prefix(&once, 7).clock().phasing(), Some(Commonwealth));
}

#[test]
fn two_simultaneous_shots_charge_each_stack_once_and_handover_preserves_spending() {
    for reserve in [0, 4] {
        let mut game = play(reserve, Axis);
        let first = game.settlements()[0];
        assert!(first.held_off);
        assert_eq!(
            first
                .shots
                .map(|s| (s.announcement.actual_points, s.dice, s.lost)),
            [(11, [6, 5], 2), (11, [2, 3], 1)]
        );
        let (axis_cp, cw_cp, cohesion, axis_ammo, cw_ammo) = if reserve == 0 {
            let second = game.settlements()[1];
            assert!(second.held_off);
            assert_eq!(
                second
                    .shots
                    .map(|s| (s.announcement.actual_points, s.dice, s.lost)),
                [(9, [2, 6], 0), (7, [3, 6], 0)]
            );
            (12, 6, -2, 0, 4)
        } else {
            assert_eq!(game.settlements().len(), 1);
            (7, 3, 0, 4, 6)
        };
        let n = game.events().len();
        let mut before = prefix(&game, n - 2);
        let mut after = prefix(&game, n - 1);
        assert_eq!(before.seat(Commonwealth).view().enemy_control, Some(true));
        assert_eq!(
            ledger(&mut before, Axis),
            ("B1220", 5, axis_cp, cohesion, axis_ammo, 3)
        );
        assert_eq!(ledger(&mut after, Axis), ledger(&mut before, Axis));
        assert_eq!(
            ledger(&mut before, Commonwealth),
            ("B1221", 4, cw_cp, 0, cw_ammo, 4)
        );
        assert_eq!(
            ledger(&mut after, Commonwealth),
            ("B1222", 4, cw_cp + 4, 0, cw_ammo, 3)
        );
        assert_eq!(
            ledger(&mut game, Axis),
            ("B1220", 5, 0, cohesion, axis_ammo, 3)
        );
        assert_eq!(
            ledger(&mut game, Commonwealth),
            ("B1222", 4, 0, 0, cw_ammo, 3)
        );
    }
}

#[test]
fn reversing_secret_commitments_hides_the_first_choice_and_preserves_both_results() {
    let mut left = play(0, Axis);
    let mut right = play(0, Commonwealth);
    assert_ne!(left.events(), right.events());
    assert_eq!(left.settlements(), right.settlements());
    for (game, second) in [(&left, Commonwealth), (&right, Axis)] {
        for n in [1, 3, 7, 9] {
            let before = prefix(game, n).seat(second).view();
            let after = prefix(game, n + 1).seat(second).view();
            assert_eq!(before, after);
            assert!(after.announcements.is_none());
            assert!(matches!(after.prompt, Prompt::Forward | Prompt::Plot));
        }
        for n in [5, 11] {
            let mut g = prefix(game, n);
            let disclosed = g.seat(Axis).view().announcements.unwrap();
            assert_eq!(g.seat(Commonwealth).view().announcements, Some(disclosed));
            assert_eq!(
                game.settlements()[g.settlements().len()]
                    .shots
                    .map(|s| s.announcement),
                disclosed
            );
        }
    }
    for side in [Axis, Commonwealth] {
        assert_eq!(left.seat(side).view(), right.seat(side).view());
    }
}

#[test]
fn invalid_draw_and_stale_choice_leave_the_accepted_history_untouched() {
    let original = play(0, Commonwealth);
    let mut g = prefix(&original, 5);
    let frozen = g.clone();
    let rev = g.clock().revision();
    assert_eq!(g.draw(rev, [[6, 5], [2, 7]]), Err(Reject::InvalidDraw));
    assert_eq!(g, frozen);
    assert_eq!(
        g.seat(Axis).submit(rev - 1, Action::Finish),
        Err(Reject::Stale)
    );
    assert_eq!(g, frozen);
    assert_eq!(
        g.seat(Commonwealth).submit(rev, Action::Repeat),
        Err(Reject::OutsideWindow)
    );
    assert_eq!(g, frozen);
    let Event::Draw { revision, dice } = original.events()[5] else {
        panic!("missing draw")
    };
    g.draw(revision, dice).unwrap();
    assert_eq!(g, prefix(&original, 6));
}

#[test]
fn checked_in_private_export_contains_every_post_commit_frame() {
    assert_eq!(traces(), include_str!("../../review/engagement.json"));
    for (reserve, id) in [(0, "repeat"), (4, "once")] {
        let game = play(reserve, Axis);
        let json = export_run(id, game.events());
        assert_eq!(json.lines().count(), game.events().len() + 1);
        assert!(json.contains(r#""points":[11,11],"dice":["65","23"],"losses":[1,2]"#));
        assert_eq!(
            json.contains(r#""points":[9,7],"dice":["26","36"],"losses":[0,0]"#),
            reserve == 0
        );
        assert!(json
            .lines()
            .last()
            .unwrap()
            .contains(r#""kind":"finish","actor":"cw""#));
    }
}

#[test]
#[should_panic]
fn exporter_refuses_a_valid_but_incomplete_recording() {
    let game = play(4, Axis);
    export_run("once", &game.events()[..game.events().len() - 1]);
}
