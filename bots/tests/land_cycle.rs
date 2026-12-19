#[path = "../examples/land_cycle.rs"]
mod practice;

use cna_engine::{
    clock::Stage,
    initiative::Choice,
    land_cycle::{Action, Boundary, LandCycle, Prompt, Reject, Setup},
    Side::{Axis, Commonwealth},
};
use practice::{crossing, dispatch, run, step, Bot, Bots, FollowUp};

fn game(setup: &Setup) -> LandCycle {
    LandCycle::new(setup.clone()).unwrap()
}

fn replay(setup: &Setup, original: &LandCycle) -> LandCycle {
    let replayed = LandCycle::replay(setup.clone(), original.audit()).unwrap();
    assert_eq!(replayed.audit(), original.audit());
    assert_eq!(replayed.boundary(), original.boundary());
    for side in [Axis, Commonwealth] {
        assert_eq!(replayed.view(side), original.view(side));
        assert_eq!(replayed.reaction_view(side), original.reaction_view(side));
        assert_eq!(replayed.settled_view(side), original.settled_view(side));
    }
    replayed
}

#[test]
fn quiet_turn_moves_both_seats_each_stage_and_refreshes_only_the_allowance_and_bp() {
    let setup = Setup::practice();
    let mut g = game(&setup);
    assert_eq!(run(&mut g, Bots::quiet()), Ok(Boundary::TurnEnd));
    let tape = &g.audit().attempts;
    assert_eq!(tape.len(), 15);
    assert!(tape.iter().all(|a| a.result.is_ok() && !a.reaction_reply));
    for (i, stage) in [Stage::First, Stage::Second, Stage::Third]
        .into_iter()
        .enumerate()
    {
        let portion = &tape[i * 5..][..5];
        assert_eq!(portion[0].weather_draw.as_ref(), Some(&setup.weather[i]));
        assert_eq!(portion[0].action, Action::Order(Choice::First));
        for (entry, side) in [(1, Axis), (3, Commonwealth)] {
            let a = &portion[entry];
            assert_eq!(a.actor, side);
            assert_eq!(a.clock.stage(), Some(stage));
            assert!(matches!(&a.action, Action::Move(path) if path.len() == 2));
            let f = a.result.as_ref().unwrap();
            assert_eq!(f.tank.movement.remaining_half_cp, 26);
            assert_eq!(f.tank.tank.cumulative_half_bp, 8);
            assert_eq!(f.supply.as_ref().unwrap().fuel, 58 - 2 * i as u32);
            assert_eq!(portion[entry + 1].action, Action::Finish);
        }
    }
    let last = tape.last().unwrap();
    assert_eq!(last.tanks[0].movement.hex, "B1122");
    assert_eq!(last.tanks[1].movement.hex, "B1323");
    replay(&setup, &g);
}

#[test]
fn changing_rally_alone_changes_control_and_replay_never_asks_the_new_policy() {
    let mut setup = Setup::practice();
    setup.axis.supply.as_mut().unwrap().fuel = 2;
    let mut hold = game(&setup);
    let mut leave = game(&setup);
    let guard = Bots::opposed("B1221");
    let withdraw = Bots::opposed("B1220");
    assert_eq!(
        run(&mut hold, guard),
        Ok(Boundary::AfterStop {
            reaction_check: false,
            enemy_control: true,
            breakdown: false,
        })
    );
    // Reaction is already paid for, but there is no fuel to return in a later stage.
    assert_eq!(run(&mut leave, withdraw), Ok(Boundary::TurnEnd));
    let full = Setup::practice();
    let mut back = game(&full);
    // With a fresh payment available, Axis returns in stage two. §8.53(c)
    // newly projected control is unresolved. No manufactured decline.
    assert_eq!(
        run(&mut back, withdraw),
        Ok(Boundary::AfterStop {
            reaction_check: true,
            enemy_control: false,
            breakdown: false
        })
    );
    assert_eq!(back.reaction_actor(), None);
    assert!(back.settled_view(Axis).is_none());
    let last = back.audit().attempts.last().unwrap();
    assert_eq!(last.clock.stage(), Some(Stage::Second));
    assert_eq!(
        last.action,
        Action::Move(vec!["B1220".into(), "B1221".into()])
    );
    assert_eq!(
        back.audit().attempts[4].action,
        leave.audit().attempts[4].action
    );
    replay(&full, &back);
    let h = &hold.audit().attempts;
    let w = &leave.audit().attempts;
    assert_eq!(&h[..4], &w[..4]);
    assert!(h[4].reaction_reply && w[4].reaction_reply);
    assert_eq!(h[4].action, Action::Pass);
    assert_eq!(
        w[4].action,
        Action::Move(vec!["B1221".into(), "B1220".into()])
    );
    assert_eq!(w[4].supplies[0].as_ref().unwrap().fuel, 0);
    assert_eq!(w[4].tanks[0].movement.remaining_half_cp, 18);
    assert_eq!(w[4].tanks[0].tank.cumulative_half_bp, 24);
    assert_eq!(w[4].boundary, None);
    let replayed = replay(&setup, &hold);
    assert_eq!(
        replayed.settled_view(Commonwealth).unwrap().enemy_hexes,
        ["B1221", "B1221"]
    );
    replay(&setup, &leave);
    let mut altered = leave.audit().clone();
    altered.attempts[4].action = Action::Pass;
    assert_eq!(LandCycle::replay(setup, &altered).err(), Some(5));
}

fn approach(rally: &'static str) -> Bots {
    Bots {
        axis: Bot {
            objective: "B1224",
            rally: "B1219",
            pace: 7,
        },
        commonwealth: Bot {
            objective: "B1123",
            rally,
            pace: 3,
        },
    }
}

#[test]
fn concealed_breakdown_never_changes_either_decision_before_reply() {
    let setup = Setup::practice();
    let mut hidden = setup.clone();
    hidden.axis.dice[0] = [6, 6];
    let mut safe = game(&setup);
    let mut broken = game(&hidden);
    let bots = approach("B1123");
    for _ in 0..2 {
        assert_eq!(safe.view(Axis), broken.view(Axis));
        for g in [&mut safe, &mut broken] {
            assert_eq!(step(g, bots), Ok(true));
        }
    }
    let a = &safe.audit().attempts[1];
    let b = &broken.audit().attempts[1];
    assert_eq!(a.action, b.action);
    assert_eq!(a.result, b.result);
    assert!(a.result.as_ref().unwrap().pending_response);
    assert_eq!(
        safe.reaction_view(Commonwealth),
        broken.reaction_view(Commonwealth)
    );
    for g in [&mut safe, &mut broken] {
        assert_eq!(g.reaction_actor(), Some(Commonwealth));
        assert!(g.reaction_view(Axis).is_none());
        assert!(g.view(Axis).is_none());
        assert!(g.settled_view(Axis).is_none());
        assert_eq!(step(g, bots), Ok(true));
    }
    let a = &safe.audit().attempts[2];
    let b = &broken.audit().attempts[2];
    assert_eq!(a.action, b.action);
    assert_eq!(a.result, b.result);
    assert_eq!(safe.view(Axis).unwrap().enemy_hexes, ["B1123", "B1325"]);
    assert_eq!(broken.actor(), None);
    let settled = broken.settled_view(Axis).unwrap();
    assert_eq!(settled.enemy_hexes, ["B1123", "B1325"]);
    assert_eq!(settled.tank.tank.broken, 1);
    assert_eq!(settled.tank.usable_half_cp(), 0);
    assert_eq!(
        broken.settled_view(Commonwealth).unwrap().enemy_hexes,
        ["B1221", "B1224"]
    );
    replay(&hidden, &broken);
    replay(&setup, &safe);
}

#[test]
fn stock_changes_owner_decisions_without_giving_the_opponent_a_private_oracle() {
    let mut setup = Setup::practice();
    setup.commonwealth.supply.as_mut().unwrap().fuel = 1;
    let bots = approach("B1123");
    let mut scarce = game(&setup);
    let mut enough = game(&Setup::practice());
    for _ in 0..2 {
        assert_eq!(scarce.view(Axis), enough.view(Axis));
        step(&mut scarce, bots).unwrap();
        step(&mut enough, bots).unwrap();
    }
    step(&mut scarce, bots).unwrap();
    step(&mut enough, bots).unwrap();
    assert_eq!(scarce.audit().attempts[2].action, Action::Pass);
    assert!(matches!(enough.audit().attempts[2].action, Action::Move(_)));
    assert_eq!(scarce.view(Axis).unwrap().enemy_hexes, ["B1225", "B1325"]);
    assert_eq!(enough.view(Axis).unwrap().enemy_hexes, ["B1123", "B1325"]);
    setup.axis.supply.as_mut().unwrap().fuel = 1;
    let mut both = game(&setup);
    assert_eq!(run(&mut both, bots), Ok(Boundary::TurnEnd));
    assert!(both.audit().attempts.iter().all(|a| matches!(
        a.action,
        Action::Order(Choice::Second) | Action::Pass | Action::Finish
    )));
    replay(&setup, &both);
}

#[test]
fn failed_cessation_does_not_trigger_a_retry_or_force_a_decline() {
    let mut setup = Setup::practice();
    setup.commonwealth.dice.clear();
    let mut g = game(&setup);
    assert_eq!(run(&mut g, approach("B1123")), Err(Reject::Referee));
    assert_eq!(g.audit().attempts.len(), 3);
    let a = g.audit().attempts.last().unwrap();
    assert!(a.reaction_reply && matches!(a.action, Action::Move(_)));
    assert_eq!(a.result, Err(Reject::Referee));
    let pending = g.reaction_view(Commonwealth).unwrap();
    assert_eq!(pending.tank.movement.hex, "B1225");
    assert_eq!(pending.supply.unwrap().fuel, 60);
    assert_eq!(pending.tank.tank.cumulative_half_bp, 0);
    replay(&setup, &g);
}

// Count actual submissions separately from the recording.
fn follow_turn(setup: &Setup, bots: Bots) -> LandCycle {
    let mut g = game(setup);
    let mut reports = FollowUp::default();
    let mut count = 0;
    while dispatch(&mut g, bots, Some(&mut reports)).unwrap() {
        count += 1;
        if count == 4 {
            // Both destinations permit a repeat. Only the policy declines.
            let seat = g.view(g.actor().unwrap()).unwrap();
            assert_eq!(seat.prompt, Prompt::Continue { may_repeat: true });
            assert!(seat.start_control.is_none());
        }
    }
    assert_eq!(g.boundary(), Some(Boundary::TurnEnd));
    let replay = LandCycle::replay_complete(setup.clone(), g.audit(), count).unwrap();
    assert_eq!(replay.audit(), g.audit());
    assert_eq!(replay.boundary(), g.boundary());
    g
}

#[test]
fn only_an_intermediate_answer_prompts_a_repeat_and_the_same_stage_pays_once() {
    let (near, bots) = crossing("B1322");
    let (far, _) = crossing("B1325");
    let advance = follow_turn(&near, bots);
    let wait = follow_turn(&far, bots);
    let a = &advance.audit().attempts;
    let w = &wait.audit().attempts;
    assert_eq!((a.len(), w.len()), (18, 16));
    for tape in [a, w] {
        assert_eq!(tape[0].action, Action::Order(Choice::Second));
        assert_eq!(tape[1].actor, Commonwealth);
        assert_eq!(tape[3].actor, Axis);
        assert_eq!(
            tape[3].action,
            Action::Move(
                ["B1219", "B1220", "B1221", "B1222", "B1223"]
                    .map(String::from)
                    .into()
            )
        );
        let feedback = tape[3].result.as_ref().unwrap();
        assert_eq!(feedback.controlled, None);
        assert_eq!(feedback.tank.movement.remaining_half_cp, 14);
        assert_eq!(feedback.tank.tank.cumulative_half_bp, 32);
        assert_eq!(feedback.supply.as_ref().unwrap().fuel, 58);
        assert_eq!(tape[4].actor, Axis);
    }
    let entries = |g: &LandCycle| {
        g.audit().attempts[3]
            .result
            .as_ref()
            .unwrap()
            .entry_control
            .iter()
            .map(|at| at.by_counter)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        entries(&advance),
        [
            [None, None],
            [None, Some(false)],
            [None, Some(false)],
            [None, None],
        ]
    );
    assert_eq!(entries(&wait), [[None; 2]; 4]);
    assert_eq!(w[4].action, Action::Finish);
    assert_eq!(a[4].action, Action::Repeat);
    assert_eq!(a[5].clock.stage(), Some(Stage::First));
    assert_eq!(a[5].actor, Axis);
    assert_eq!(
        a[5].action,
        Action::Move(vec!["B1223".into(), "B1224".into()])
    );
    assert!(a[5].result.as_ref().unwrap().pending_response);
    assert!(a[6].reaction_reply);
    assert_eq!(a[6].actor, Commonwealth);
    assert_eq!(a[6].action, Action::Pass);
    assert!(a[6].result.as_ref().unwrap().entry_control.is_empty());
    assert_eq!(a[7].action, Action::Finish);
    assert_eq!(a[7].actor, Axis);
    assert_eq!(a[6].tanks[0].movement.remaining_half_cp, 10);
    assert_eq!(a[6].tanks[0].tank.cumulative_half_bp, 40);
    assert_eq!(a[6].tanks[1].tank, a[1].tanks[1].tank);
    assert_eq!(a[6].tanks[1].movement.hex, "B1125");
    assert_eq!(a[6].tanks[1].movement.remaining_half_cp, 26);
    assert_eq!(a[6].supplies, a[3].supplies);
    for supply in &a.last().unwrap().supplies {
        let store = supply.as_ref().unwrap();
        assert_eq!((store.fuel, store.ammo), (58, 40));
    }
    // Switch initiative and both deployments. The same reports and
    // repeat now go to Commonwealth, including across the defender's reply.
    let mut swapped = near.clone();
    std::mem::swap(&mut swapped.axis, &mut swapped.commonwealth);
    swapped.initiative = vec![[1, 6]];
    let reversed = follow_turn(
        &swapped,
        Bots {
            axis: bots.commonwealth,
            commonwealth: bots.axis,
        },
    );
    assert_eq!(reversed.audit().attempts.len(), a.len());
    for (left, right) in a.iter().zip(&reversed.audit().attempts) {
        assert_eq!(left.actor.other(), right.actor);
        assert_eq!(left.action, right.action);
        assert_eq!(left.result, right.result);
    }
    // A new goal would finish at B1223 even with the same answers.
    let mut changed = bots;
    changed.axis.objective = "B1223";
    let changed_run = follow_turn(&near, changed);
    assert_eq!(&changed_run.audit().attempts[..4], &a[..4]);
    assert_eq!(changed_run.audit().attempts[4].action, Action::Finish);
    let replayed = LandCycle::replay_complete(near.clone(), advance.audit(), 18).unwrap();
    assert_eq!(replayed.audit(), advance.audit());
    let mut altered = advance.audit().clone();
    altered.attempts[3]
        .result
        .as_mut()
        .unwrap()
        .entry_control
        .remove(1);
    assert_eq!(
        LandCycle::replay_complete(near, &altered, 18).err(),
        Some(4)
    );
}

#[test]
fn tank_and_foot_start_answers_change_different_owners_orders() {
    for foot in ["B1322", "B1325"] {
        let near = foot == "B1322";
        let (setup, mut bots) = crossing(foot);
        bots.axis.pace = 3;
        let mut g = game(&setup);
        let mut reports = FollowUp::default();
        // With an answer, repeat now. Otherwise reach the same start
        // next stage. Both have budget for the two steps to the approach.
        for _ in 0..if near { 5 } else { 8 } {
            dispatch(&mut g, bots, Some(&mut reports)).unwrap();
        }
        let view = g.view(Axis).unwrap();
        assert_eq!(view.prompt, Prompt::Movement);
        assert_eq!(view.tank.movement.hex, "B1222");
        let [tank, guard] = view.start_control.unwrap();
        assert_eq!(tank.by_counter, [None, near.then_some(false)]);
        assert_eq!(guard.by_counter, [None; 2]);
        assert!(g.view(Commonwealth).is_none());
        dispatch(&mut g, bots, Some(&mut reports)).unwrap();
        let moved = &g.audit().attempts.last().unwrap().action;
        assert_eq!(
            *moved,
            if near {
                Action::Move(vec!["B1222".into(), "B1223".into()])
            } else {
                Action::Move(vec!["B1222".into(), "B1223".into(), "B1224".into()])
            }
        );
        // Now let Axis end beside the near store. Its guard reports a
        // neighbor only to Commonwealth. Its tank has no neighbor.
        bots.axis.objective = "B1222";
        bots.commonwealth.objective = "B1123";
        bots.commonwealth.pace = 1;
        let mut g = game(&setup);
        let mut reports = FollowUp::default();
        for _ in 0..6 {
            dispatch(&mut g, bots, Some(&mut reports)).unwrap();
        }
        let view = g.view(Commonwealth).unwrap();
        assert_eq!(view.stage, Stage::Second);
        assert_eq!(view.tank.movement.hex, "B1124");
        let [tank, guard] = view.start_control.unwrap();
        assert_eq!(tank.by_counter, [None; 2]);
        assert_eq!(guard.by_counter, [None, near.then_some(false)]);
        assert!(g.view(Axis).is_none());
        dispatch(&mut g, bots, Some(&mut reports)).unwrap();
        let moved = &g.audit().attempts.last().unwrap().action;
        assert_eq!(
            *moved,
            if near {
                Action::Pass
            } else {
                Action::Move(vec!["B1124".into(), "B1123".into()])
            }
        );
    }
}

#[test]
fn changing_private_stock_and_draws_preserves_the_other_seats_follow_up() {
    let (setup, bots) = crossing("B1322");
    let mut hidden = setup.clone();
    hidden.commonwealth.supply.as_mut().unwrap().fuel = 2;
    hidden.axis.dice.fill([1, 2]);
    let mut original = game(&setup);
    let mut alternate = game(&hidden);
    let mut left = FollowUp::default();
    let mut right = FollowUp::default();
    let mut count = 0;
    while original.actor().is_some() || original.reaction_actor().is_some() {
        assert_eq!(original.view(Axis), alternate.view(Axis));
        assert_eq!(original.reaction_view(Axis), alternate.reaction_view(Axis));
        assert!(dispatch(&mut original, bots, Some(&mut left)).unwrap());
        assert!(dispatch(&mut alternate, bots, Some(&mut right)).unwrap());
        let a = &original.audit().attempts[count];
        let b = &alternate.audit().attempts[count];
        assert_eq!((a.actor, &a.action), (b.actor, &b.action));
        if a.actor == Axis {
            assert_eq!(a.result, b.result);
        }
        count += 1;
    }
    assert_eq!(count, 18);
    assert_ne!(
        original.audit().attempts[3].stop,
        alternate.audit().attempts[3].stop
    );
    assert_eq!(alternate.boundary(), Some(Boundary::TurnEnd));
    let replayed = LandCycle::replay_complete(hidden, alternate.audit(), count).unwrap();
    assert_eq!(replayed.audit(), alternate.audit());
}
