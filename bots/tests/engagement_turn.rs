//! Private referee assertions from engine/fixtures/engagement-turn.md.
//! All live continuation orders come from the practice seats.
#[path = "../examples/engagement_turn.rs"]
mod practice;

use cna_engine::{
    clock::{Required, Stage},
    engagement::{
        turn::{Action::*, Prompt, Turn},
        Engagement, Event, Reject,
    },
    Side::{Axis, Commonwealth},
};
use practice::{play, step, Bots};

fn start(events: &[Event]) -> Turn {
    Turn::from_stage(Engagement::replay(events).unwrap()).unwrap()
}

fn verify_replay(turn: &mut Turn) {
    assert_eq!(turn.clock().required(), Required::TurnEnd);
    let mut replay = Turn::replay_complete(turn.events(), turn.orders()).unwrap();
    assert_eq!(&replay, turn);
    for side in [Axis, Commonwealth] {
        let terminal = turn.seat(side).view();
        assert_eq!(terminal, replay.seat(side).view());
        assert_eq!(
            (terminal.prompt, terminal.stage, terminal.phasing),
            (Prompt::Done, None, None)
        );
        assert_eq!(terminal.enemy_hex, turn.seat(side.other()).view().hex);
    }
    assert!(!step(turn, Bots::default()).unwrap());
}

#[test]
fn live_openings_change_order_recovery_and_destination_with_the_same_policies() {
    for (reserve, count, axis_hex, ammo) in [(0, 15, "B1219", [0, 4]), (4, 9, "B1221", [4, 6])] {
        let mut game = play(reserve, Bots::default());
        assert_eq!(game.events().len(), count);
        let mut g = start(game.events());
        assert_eq!(g.clock().stage(), Some(Stage::Second));
        assert_eq!(g.clock().revision(), game.orders()[0].revision);
        let axis = g.seat(Axis).view();
        assert_eq!(axis.prompt, Prompt::Order);
        let debt = if reserve == 0 { -2 } else { 0 };
        assert_eq!(axis.foot.cohesion, debt);
        assert_eq!(axis.hex, "B1220");
        assert_eq!(axis.enemy_hex, "B1222");
        assert_eq!(axis.supply.unwrap().unit.fuel, 3);
        let bots = Bots::default();
        assert!(step(&mut g, bots).unwrap());
        if reserve == 0 {
            assert_eq!(g.orders()[0].action, Second);
            assert_eq!(g.seat(Axis).view().prompt, Prompt::Wait);
        } else {
            assert_eq!(g.orders()[0].action, First);
            // The armed stack's objective is still too close to the enemy.
            let Prompt::Movement(menu) = g.seat(Axis).view().prompt else {
                panic!()
            };
            assert_eq!(menu.iter().map(|s| s.to).collect::<Vec<_>>(), ["B1219"]);
        }
        assert!(step(&mut g, bots).unwrap());
        // Neither handover nor the opponent's step gives early recovery.
        assert_eq!(g.seat(Axis).view().foot.cohesion, debt);
        assert!(step(&mut g, bots).unwrap());
        assert_eq!(g.clock().stage(), Some(Stage::Third));
        let axis = g.seat(Axis).view();
        assert_eq!(
            (axis.hex, axis.enemy_hex, axis.foot.cohesion),
            ("B1220", "B1223", 0)
        );
        let cw = g.seat(Commonwealth).view();
        assert_eq!((cw.foot.spent_half_cp, cw.gun.spent_half_cp), (0, 0));
        assert_eq!(cw.supply.unwrap().unit.fuel, 2);
        while step(&mut g, bots).unwrap() {}
        assert_eq!(g, game);
        let expected = if reserve == 0 {
            [(Axis, Second), (Commonwealth, Move("B1223")), (Axis, Hold)]
        } else {
            [(Axis, First), (Axis, Hold), (Commonwealth, Move("B1223"))]
        };
        assert_eq!(
            game.orders()
                .iter()
                .map(|o| (o.side, o.action))
                .collect::<Vec<_>>(),
            [
                expected,
                [(Axis, First), (Axis, Move(axis_hex)), (Commonwealth, Hold)]
            ]
            .concat()
        );
        for (side, hex, toe, spent, ammo) in [
            (Axis, axis_hex, 5, 4, ammo[0]),
            (Commonwealth, "B1223", 4, 0, ammo[1]),
        ] {
            let view = game.seat(side).view();
            assert_eq!((view.hex, view.foot.toe, view.gun.toe), (hex, 6, toe));
            assert_eq!((view.foot.cohesion, view.gun.cohesion), (0, 0));
            assert_eq!(
                (view.foot.spent_half_cp, view.gun.spent_half_cp),
                (spent, spent)
            );
            let store = view.supply.unwrap().unit;
            assert_eq!((store.ammo, store.fuel), (ammo, 2));
        }
        verify_replay(&mut game);
    }
}

#[test]
fn prioritizing_the_store_defers_rest_until_the_terminal_projection() {
    let mut bots = Bots::default();
    bots.axis.rest_first = false;
    let mut rush = play(0, bots);
    let mut g = start(rush.events());
    for _ in 0..3 {
        assert!(step(&mut g, bots).unwrap());
    }
    let a = g.seat(Axis).view();
    assert_eq!(
        (a.stage, a.hex, a.foot.cohesion),
        (Some(Stage::Third), "B1219", -2)
    );
    assert_eq!(rush.orders()[1].action, Move("B1219"));
    assert_eq!(rush.orders()[3].action, Second);
    assert_eq!(rush.orders()[5].action, Hold);
    let end = rush.seat(Axis).view();
    assert_eq!((end.foot.cohesion, end.foot.spent_half_cp), (0, 0));
    assert_eq!(end.supply.unwrap().unit.fuel, 2);
    verify_replay(&mut rush);
}

#[test]
fn a_fuel_floor_keeps_the_guard_in_place_and_the_other_seat_rechecks_its_goal() {
    let mut bots = Bots::default();
    bots.commonwealth.fuel_reserve = 3;
    let mut stay = play(4, bots);
    let mut advance = play(4, Bots::default());
    assert_eq!(stay.events(), advance.events());
    assert_eq!(&stay.orders()[..2], &advance.orders()[..2]);
    assert_eq!(stay.orders()[2].action, Hold);
    assert_eq!(advance.orders()[2].action, Move("B1223"));
    assert_eq!(stay.orders()[4].action, Hold);
    assert_eq!(advance.orders()[4].action, Move("B1221"));
    for side in [Axis, Commonwealth] {
        assert_eq!(stay.seat(side).view().supply.unwrap().unit.fuel, 3);
    }
    // Alternate objectives change both moves on the same opening.
    bots.axis.objective = "B1219";
    bots.commonwealth.objective = "B1221";
    bots.commonwealth.fuel_reserve = 1;
    let mut alternate = play(4, bots);
    assert_eq!(alternate.events(), stay.events());
    assert_eq!(alternate.orders()[1].action, Move("B1219"));
    assert_eq!(alternate.orders()[2].action, Move("B1221"));
    for game in [&mut stay, &mut advance, &mut alternate] {
        verify_replay(game);
    }
}

#[test]
fn a_private_opening_loss_changes_only_its_owners_following_views() {
    let bots = Bots::default();
    let original = play(4, bots);
    for (observer, shot) in [(Axis, 0), (Commonwealth, 1)] {
        let mut changed = original.events().to_vec();
        let Event::Draw { dice, .. } = &mut changed[5] else {
            panic!()
        };
        dice[shot] = [1, 1];
        let mut a = start(original.events());
        let mut b = start(&changed);
        for _ in 0..=6 {
            let view = a.seat(observer).view();
            assert_eq!(view, b.seat(observer).view());
            let other = observer.other();
            assert_ne!(a.seat(other).view().gun.toe, b.seat(other).view().gun.toe);
            let wrong_bot = if observer == Axis {
                bots.commonwealth
            } else {
                bots.axis
            };
            assert_eq!(wrong_bot.decide(&view), None);
            assert_eq!(step(&mut a, bots), step(&mut b, bots));
            assert_eq!(a.orders(), b.orders());
        }
        assert_eq!(a, original);
        verify_replay(&mut b);
    }
}

#[test]
fn incomplete_and_stale_recordings_cannot_finish_the_turn() {
    let game = play(0, Bots::default());
    let events = game.events();
    let orders = game.orders();
    assert_eq!(
        Turn::replay_complete(&events[..events.len() - 1], orders),
        Err(Reject::OutsideWindow)
    );
    assert_eq!(
        Turn::replay_complete(events, &orders[..5]),
        Err(Reject::OutsideWindow)
    );
    let mut bad = orders.to_vec();
    bad[2].revision = bad[1].revision;
    assert_eq!(Turn::replay_complete(events, &bad), Err(Reject::Stale));
    let mut turn = start(events);
    let before = turn.clone();
    assert_eq!(
        turn.seat(Commonwealth).submit(orders[0].revision, First),
        Err(Reject::OutsideWindow)
    );
    assert_eq!(turn, before);
}

#[test]
fn a_new_objective_uses_the_remaining_fuel_and_fresh_stage_allowance() {
    let mut outbound = Bots::default();
    outbound.axis.objective = "B1219";
    let original = play(4, outbound);
    let mut t = start(original.events());
    for _ in 0..3 {
        assert!(step(&mut t, outbound).unwrap());
    }
    assert_eq!(t.clock().stage(), Some(Stage::Third));
    for side in [Axis, Commonwealth] {
        let view = t.seat(side).view();
        assert_eq!(view.supply.unwrap().unit.fuel, 2);
        assert_eq!(view.gun.spent_half_cp, 0);
    }
    let mut home = outbound;
    home.axis.objective = "B1220";
    home.commonwealth.objective = "B1222";
    for reserve in [1, 2] {
        let mut branch = t.clone();
        home.axis.fuel_reserve = reserve;
        home.commonwealth.fuel_reserve = reserve;
        while step(&mut branch, home).unwrap() {}
        for (side, outward, inward) in [(Axis, "B1219", "B1220"), (Commonwealth, "B1223", "B1222")]
        {
            let view = branch.seat(side).view();
            assert_eq!(view.hex, if reserve == 1 { inward } else { outward });
            assert_eq!(view.supply.unwrap().unit.fuel, reserve);
            assert_eq!(view.foot.spent_half_cp, if reserve == 1 { 4 } else { 0 });
            assert_eq!(view.gun.spent_half_cp, view.foot.spent_half_cp);
        }
        verify_replay(&mut branch);
    }
}
