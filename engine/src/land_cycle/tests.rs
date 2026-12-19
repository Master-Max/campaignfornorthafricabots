use super::*;
use Action::*;

fn path(cells: &[&str]) -> Action {
    Move(cells.iter().map(|s| s.to_string()).collect())
}
fn act(g: &mut LandCycle, actor: Side, action: Action) -> Feedback {
    let view = g.view(actor).unwrap();
    assert!(g.view(actor.other()).is_none());
    g.submit(actor, view.revision, action).unwrap()
}

#[test]
fn real_initiative_and_order_each_stage() {
    let mut g = LandCycle::new(Setup::practice()).unwrap();
    assert_eq!(g.audit().holder, Axis);
    assert_eq!(g.audit().setup.initiative, [[5, 3], [4, 1]]);
    for (stage, choice, first) in [
        (Stage::First, Choice::First, Axis),
        (Stage::Second, Choice::Second, Commonwealth),
        (Stage::Third, Choice::First, Axis),
    ] {
        let v = g.view(Axis).unwrap();
        assert_eq!((v.stage, v.weather, v.prompt), (stage, None, Prompt::Order));
        act(&mut g, Axis, Order(choice));
        for actor in [first, first.other()] {
            let v = g.view(actor).unwrap();
            assert_eq!(
                (v.stage, v.weather, v.prompt),
                (stage, Some(Weather::Normal), Prompt::Movement)
            );
            act(&mut g, actor, Pass);
            assert_eq!(
                g.view(actor).unwrap().prompt,
                Prompt::Continue { may_repeat: false }
            );
            act(&mut g, actor, Finish);
        }
    }
    assert_eq!(g.boundary(), Some(Boundary::TurnEnd));
    assert_eq!(g.actor(), None);
    let replay = LandCycle::replay(Setup::practice(), g.audit()).unwrap();
    assert_eq!(replay.audit(), g.audit());
}

fn first(s: Setup) -> LandCycle {
    let mut game = LandCycle::new(s).unwrap();
    act(&mut game, Axis, Order(Choice::First));
    game
}

#[test]
fn practice_covers_repeated_checks_and_complete_replay_requires_the_last_attempt() {
    let setup = Setup::practice();
    let mut g = LandCycle::new(setup.clone()).unwrap();
    for stage in 1..=3 {
        act(&mut g, Axis, Order(Choice::First));
        if stage == 1 {
            act(
                &mut g,
                Axis,
                path(&["B1219", "B1220", "B1221", "B1222", "B1223"]),
            );
            act(&mut g, Axis, Repeat);
            act(&mut g, Axis, path(&["B1223", "B1222", "B1223"]));
        } else {
            act(&mut g, Axis, path(&["B1223", "B1124"]));
            act(&mut g, Axis, Repeat);
            act(&mut g, Axis, path(&["B1124", "B1223", "B1124"]));
            act(&mut g, Axis, Repeat);
            act(&mut g, Axis, path(&["B1124", "B1223", "B1124", "B1223"]));
        }
        act(&mut g, Axis, Finish);
        act(&mut g, Commonwealth, Pass);
        act(&mut g, Commonwealth, Finish);
    }
    assert_eq!(g.boundary(), Some(Boundary::TurnEnd));
    assert_eq!(
        g.audit()
            .attempts
            .iter()
            .filter_map(|a| a.stop?.dice)
            .count(),
        8
    );
    assert_eq!(g.submit(Axis, 0, Pass), Err(Reject::WrongSeat));
    let count = g.audit().attempts.len();
    LandCycle::replay_complete(setup.clone(), g.audit(), count).unwrap();
    let mut tape = g.audit().clone();
    for _ in 0..2 {
        tape.attempts.pop();
        assert!(LandCycle::replay(setup.clone(), &tape).is_ok());
        assert_eq!(
            LandCycle::replay_complete(setup.clone(), &tape, count).err(),
            Some(tape.attempts.len() + 1)
        );
    }
}

fn reject(g: &mut LandCycle, actor: Side, action: Action, want: Reject) {
    let before = g.view(actor).unwrap();
    assert_eq!(g.submit(actor, before.revision, action), Err(want));
    assert_eq!(g.view(actor).unwrap(), before);
    let last = g.audit().attempts.last().unwrap();
    assert!(last.stop.is_none() && last.weather_draw.is_none());
}

#[test]
fn stacking_the_anchor_changes_the_next_seats_route_and_contact() {
    let mut hold = first(Setup::practice());
    let mut stack = first(Setup::practice());
    act(&mut hold, Axis, Pass);
    act(&mut stack, Axis, path(&["B1219", "B1220", "B1221"]));
    for game in [&mut hold, &mut stack] {
        act(game, Axis, Finish);
        assert_eq!(game.actor(), Some(Commonwealth));
    }
    assert_eq!(
        hold.view(Commonwealth).unwrap().enemy_hexes,
        ["B1219", "B1221"]
    );
    assert_eq!(
        stack.view(Commonwealth).unwrap().enemy_hexes,
        ["B1221", "B1221"]
    );
    let through = path(&["B1225", "B1224", "B1223", "B1222", "B1122"]);
    let moved = act(&mut hold, Commonwealth, through.clone());
    assert_eq!(moved.tank.movement.hex, "B1122");
    assert_eq!(moved.supply.unwrap().fuel, 58);
    assert_eq!(hold.boundary(), None);
    reject(
        &mut stack,
        Commonwealth,
        through,
        Reject::Transit(transit::Error::Blocked),
    );
    let stop = act(
        &mut stack,
        Commonwealth,
        path(&["B1225", "B1224", "B1223", "B1222"]),
    );
    assert_eq!(stop.controlled, Some(true));
    assert_eq!(
        stop.entry_control.last().unwrap().by_counter,
        [Some(true); 2]
    );
    assert_eq!(stop.tank.movement.remaining_half_cp, 18);
    assert_eq!(stop.tank.tank.cumulative_half_bp, 24);
    assert_eq!(stop.supply.unwrap().fuel, 58);
    assert_eq!(
        stack.boundary(),
        Some(Boundary::AfterStop {
            reaction_check: true,
            enemy_control: true,
            breakdown: false,
        })
    );
    assert_eq!(stack.actor(), None);
    assert_eq!(
        LandCycle::replay(Setup::practice(), stack.audit())
            .unwrap()
            .audit(),
        stack.audit()
    );
}

#[test]
fn repeat_retains_stage_payment_bp_and_cp_next_stage_only_resets_cp_and_bp() {
    let mut setup = Setup::practice();
    setup.axis.dice = vec![[1, 1], [1, 2], [1, 3]];
    let mut g = first(setup.clone());
    let first = act(
        &mut g,
        Axis,
        path(&["B1219", "B1220", "B1221", "B1222", "B1223"]),
    );
    assert_eq!(first.tank.movement.remaining_half_cp, 14);
    assert_eq!(first.tank.tank.cumulative_half_bp, 32);
    assert_eq!(first.supply.unwrap().fuel, 58);
    assert_eq!(
        g.view(Axis).unwrap().prompt,
        Prompt::Continue { may_repeat: true }
    );
    act(&mut g, Axis, Repeat);
    let second = act(&mut g, Axis, path(&["B1223", "B1123", "B1122"]));
    assert_eq!(second.tank.movement.remaining_half_cp, 6);
    assert_eq!(second.tank.tank.cumulative_half_bp, 48);
    assert_eq!(second.supply.as_ref().unwrap().fuel, 58);
    assert_eq!(second.tank.movement.onboard_fuel, 0);
    act(&mut g, Axis, Finish);
    let other = act(&mut g, Commonwealth, path(&["B1225", "B1224"]));
    assert_eq!(other.supply.unwrap().fuel, 58);
    assert_eq!(g.audit().attempts.last().unwrap().tanks[0], second.tank);
    act(&mut g, Commonwealth, Finish);
    let stage = g.view(Axis).unwrap();
    assert_eq!(stage.stage, Stage::Second);
    assert!(!stage.paid);
    assert_eq!(stage.tank.movement.hex, "B1122");
    assert_eq!(stage.tank.movement.remaining_half_cp, 30);
    assert_eq!(stage.tank.tank.cumulative_half_bp, 0);
    assert_eq!(stage.supply, second.supply);
    act(&mut g, Axis, Order(Choice::First));
    let fresh = act(&mut g, Axis, path(&["B1122", "B1121"]));
    assert_eq!(fresh.supply.unwrap().fuel, 56);
    assert_eq!(
        g.audit().attempts.last().unwrap().stop.unwrap().dice,
        Some([1, 3])
    );
    let mut altered = g.audit().clone();
    altered.attempts[1].stop.as_mut().unwrap().dice = Some([1, 2]);
    assert_eq!(LandCycle::replay(setup.clone(), &altered).err(), Some(2));
    assert_eq!(
        LandCycle::replay(setup, g.audit()).unwrap().audit(),
        g.audit()
    );
}

#[test]
fn charge_from_origin_in_medium_truck_range_only() {
    // 15 CPA / 2 = 7.5 CP, so three Clear entries fit and four do not.
    for (foot, legal) in [("B1222", true), ("B1223", false)] {
        let mut s = Setup::practice();
        s.axis.foot = foot.into();
        s.axis.supply.as_mut().unwrap().hex = foot.into();
        let mut g = first(s);
        let order = path(&["B1219", "B1220"]);
        if legal {
            let f = act(&mut g, Axis, order);
            assert_eq!(f.supply.unwrap().fuel, 58);
        } else {
            // Destination is in range. The origin is not.
            reject(&mut g, Axis, order, Reject::SupplyOutOfRange);
        }
    }
}

#[test]
fn stage_payment_survives_removal_of_an_empty_store() {
    let mut s = Setup::practice();
    let source = s.axis.supply.as_mut().unwrap();
    source.fuel = 2;
    source.ammo = 0;
    let mut g = first(s);
    let initial = act(
        &mut g,
        Axis,
        path(&["B1219", "B1220", "B1221", "B1222", "B1223"]),
    );
    assert_eq!(initial.supply, None);
    act(&mut g, Axis, Repeat);
    let repeat = act(&mut g, Axis, path(&["B1223", "B1222"]));
    assert_eq!(repeat.supply, None);
    act(&mut g, Axis, Finish);
    act(&mut g, Commonwealth, Pass);
    act(&mut g, Commonwealth, Finish);
    act(&mut g, Axis, Order(Choice::First));
    reject(
        &mut g,
        Axis,
        path(&["B1222", "B1221"]),
        Reject::InsufficientSupply,
    );
}

#[test]
fn unsuccessful_attempts_spend_no_points_dice_or_history_in_the_inner_referee() {
    let mut g = first(Setup::practice());
    let before = g.view(Axis).unwrap();
    let step = path(&["B1219", "B1220"]);
    assert_eq!(
        g.submit(Commonwealth, before.revision, step.clone()),
        Err(Reject::WrongSeat)
    );
    assert_eq!(
        g.submit(Axis, before.revision - 1, step.clone()),
        Err(Reject::Stale)
    );
    reject(&mut g, Axis, Finish, Reject::OutsideWindow);
    reject(&mut g, Axis, path(&["B1219", "B1221"]), Reject::Path);
    reject(
        &mut g,
        Axis,
        path(&[
            "B1219", "B1220", "B1219", "B1220", "B1219", "B1220", "B1219", "B1220", "B1219",
        ]),
        Reject::Transit(transit::Error::Movement(
            crate::protocol::Reject::OverBudget,
        )),
    );
    assert_eq!(g.view(Axis).unwrap(), before);
    act(&mut g, Axis, step.clone());
    reject(&mut g, Axis, Repeat, Reject::RepeatBarred);
    for fuel in [0, 1] {
        let mut s = Setup::practice();
        s.axis.supply.as_mut().unwrap().fuel = fuel;
        reject(
            &mut first(s),
            Axis,
            step.clone(),
            Reject::InsufficientSupply,
        );
    }
    let mut s = Setup::practice();
    s.axis.dice.clear();
    reject(&mut first(s), Axis, step, Reject::Referee);
}

#[test]
fn weather_and_breakdown_halt_before_unsupported_work() {
    let mut s = Setup::practice();
    s.weather[0] = vec![5, 5, 1];
    let g = first(s);
    assert_eq!(g.boundary(), Some(Boundary::Weather(Weather::Sandstorm)));
    assert_eq!(g.audit().attempts[0].weather_draw, Some(vec![5, 5, 1]));
    assert!(g.view(Axis).is_none());
    let mut s = Setup::practice();
    s.weather[0] = vec![5, 5, 3]; // D and E only
    s.axis.dice[0] = [6, 6];
    let mut g = first(s);
    assert_eq!(g.view(Axis).unwrap().weather, Some(Weather::Normal));
    let f = act(&mut g, Axis, path(&["B1219", "B1220"]));
    assert_eq!(f.tank.tank.broken, 1);
    assert_eq!(f.tank.usable_half_cp(), 0);
    assert_eq!(f.supply.unwrap().fuel, 58);
    assert_eq!(
        g.boundary(),
        Some(Boundary::AfterStop {
            reaction_check: false,
            enemy_control: false,
            breakdown: true,
        })
    );
}

#[test]
fn private_dice_profile_and_stock_are_absent_from_opposing_view() {
    let mut setup = Setup::practice();
    setup.commonwealth.profile = TankProfile::A10Cruiser;
    setup.commonwealth.dice[0] = [6, 6];
    setup.commonwealth.supply.as_mut().unwrap().fuel = 1;
    let blind = first(setup);
    let base = first(Setup::practice());
    assert_eq!(blind.view(Axis), base.view(Axis));
    assert!(blind.view(Commonwealth).is_none());
}

#[test]
fn campaign_inputs_and_section_32_caps_fail_closed() {
    for (ammo, fuel) in [(41, 60), (40, 61), (0, 0)] {
        let mut s = Setup::practice();
        let stock = s.axis.supply.as_mut().unwrap();
        stock.ammo = ammo;
        stock.fuel = fuel;
        assert_eq!(LandCycle::new(s).err(), Some(SetupError::Supply));
    }
    let mut s = Setup::practice();
    s.axis.supply.as_mut().unwrap().hex = "B1220".into();
    assert_eq!(LandCycle::new(s).err(), Some(SetupError::Supply));
    let mut s = Setup::practice();
    s.axis.tank = "B1224".into();
    assert_eq!(LandCycle::new(s).err(), Some(SetupError::Placement));
    let mut s = Setup::practice();
    s.initiative = vec![[5, 3]];
    assert_eq!(LandCycle::new(s).err(), Some(SetupError::Initiative));
    let mut s = Setup::practice();
    s.weather[0] = vec![5, 5];
    assert_eq!(LandCycle::new(s).err(), Some(SetupError::Weather));
}

#[test]
fn supply_mode_never_authorizes_free_moves_over_the_detailed_interface() {
    let mut t = transit::Transit::new(transit::Setup {
        owner: "seat".into(),
        origin: "B1219".into(),
        profile: TankProfile::Synthetic,
        remaining_half_cp: 30,
        onboard_fuel: 0,
        fuel_policy: FuelPolicy::LandSupply,
        dice: vec![[1, 1]],
    })
    .unwrap();
    t.open(transit::Window {
        ordinal: 1,
        eligible: true,
        blocked: vec![],
        must_stop: vec![],
    })
    .unwrap();
    let before = t.view("seat").unwrap();
    assert_eq!(
        t.submit(
            "seat",
            crate::protocol::Move {
                expected_revision: 1,
                path: &["B1219", "B1220"]
            }
        ),
        Err(transit::Error::Ineligible)
    );
    assert_eq!(t.view("seat").unwrap(), before);
}

fn approach(setup: Setup) -> (LandCycle, Feedback) {
    let mut g = first(setup);
    let f = act(
        &mut g,
        Axis,
        path(&["B1219", "B1220", "B1221", "B1222", "B1223", "B1224"]),
    );
    (g, f)
}

fn reply(g: &mut LandCycle, defender: Side, action: Action) -> Feedback {
    let revision = g.reaction_view(defender).unwrap().revision;
    g.respond(defender, revision, action).unwrap()
}

#[test]
fn safe_and_breaking_private_checks_have_identical_views_until_commit() {
    let mut setup = Setup::practice();
    setup.axis.dice[0] = [6, 6];
    let (mut broken, before_loss) = approach(setup);
    let (mut safe, before_safe) = approach(Setup::practice());
    assert_eq!(before_loss, before_safe);
    assert!(before_loss.pending_response);
    assert_eq!(before_loss.tank.tank.broken, 0);
    assert_eq!(before_loss.tank.usable_half_cp(), 10);
    assert_eq!(before_loss.tank.tank.cumulative_half_bp, 40);
    assert_eq!(safe.boundary(), broken.boundary());
    assert_eq!(
        safe.reaction_view(Commonwealth),
        broken.reaction_view(Commonwealth)
    );
    for g in [&mut safe, &mut broken] {
        assert_eq!(g.actor(), None);
        assert_eq!(g.reaction_actor(), Some(Commonwealth));
        assert!(g.reaction_view(Axis).is_none());
        for side in [Axis, Commonwealth] {
            assert!(g.view(side).is_none());
            assert!(g.settled_stop(side).is_none());
            assert!(g.settled_view(side).is_none());
        }
        assert_eq!(g.submit(Axis, 0, Finish), Err(Reject::WrongSeat));
    }
    let escape = path(&["B1225", "B1125"]);
    assert_eq!(
        reply(&mut safe, Commonwealth, escape.clone()),
        reply(&mut broken, Commonwealth, escape)
    );
    assert_eq!(safe.actor(), Some(Axis));
    assert_eq!(broken.actor(), None);
    assert_eq!(broken.settled_stop(Axis).unwrap().tank.broken, 1);
    assert_eq!(
        broken.boundary(),
        Some(Boundary::AfterStop {
            reaction_check: false,
            enemy_control: false,
            breakdown: true
        })
    );
}

#[test]
fn private_defender_order_charges_once_then_real_own_movement_uses_same_ledger() {
    let mut setup = Setup::practice();
    setup.commonwealth.dice = vec![[1, 2], [1, 3]];
    let (mut g, _) = approach(setup.clone());
    let view = g.reaction_view(Commonwealth).unwrap();
    assert_eq!(view.enemy_hexes, ["B1221", "B1224"]);
    assert!(!view.paid);
    let reply = reply(&mut g, Commonwealth, path(&["B1225", "B1125", "B1124"]));
    assert_eq!(reply.controlled, None);
    assert!(reply.entry_control.is_empty());
    assert!(!reply.pending_response);
    assert_eq!(reply.tank.movement.hex, "B1124");
    assert_eq!(reply.tank.movement.remaining_half_cp, 22);
    assert_eq!(reply.tank.tank.cumulative_half_bp, 16);
    assert_eq!(reply.supply.as_ref().unwrap().fuel, 58);
    let last = g.audit().attempts.last().unwrap();
    assert!(last.reaction_reply);
    assert_eq!(last.stop.unwrap().dice, Some([1, 2]));
    assert_eq!(g.view(Axis).unwrap().enemy_hexes, ["B1124", "B1325"]);
    assert_eq!(g.reaction_actor(), None);
    assert_eq!(
        g.respond(Commonwealth, view.revision, Pass),
        Err(Reject::WrongSeat)
    );
    act(&mut g, Axis, Finish);
    let current = g.view(Commonwealth).unwrap();
    assert!(current.paid);
    assert_eq!(current.tank.tank, reply.tank.tank);
    let movement = act(&mut g, Commonwealth, path(&["B1124", "B1123"]));
    assert_eq!(movement.supply, reply.supply);
    assert_eq!(movement.tank.movement.remaining_half_cp, 18);
    assert_eq!(movement.tank.tank.cumulative_half_bp, 24);
    assert_eq!(
        g.audit().attempts.last().unwrap().stop.unwrap().dice,
        Some([1, 3])
    );
    act(&mut g, Commonwealth, Finish);
    act(&mut g, Axis, Order(Choice::Second));
    let next = g.view(Commonwealth).unwrap();
    assert_eq!(next.stage, Stage::Second);
    assert_eq!(next.tank.movement.hex, "B1123");
    assert_eq!(next.supply, reply.supply);
    assert_eq!(next.tank.tank.cumulative_half_bp, 0);
    assert_eq!(next.tank.movement.remaining_half_cp, 30);
    assert!(!next.paid);
    assert_eq!(
        LandCycle::replay(setup.clone(), g.audit()).unwrap().audit(),
        g.audit()
    );
    let mut altered = g.audit().clone();
    altered.attempts[2].reaction_reply = false;
    assert_eq!(LandCycle::replay(setup, &altered).err(), Some(3));
}

#[test]
fn holding_keeps_control_while_departure_lifts_it_and_joining_can_create_it() {
    let blocked = Some(Boundary::AfterStop {
        reaction_check: false,
        enemy_control: true,
        breakdown: false,
    });
    for stay in [true, false] {
        let mut g = first(Setup::practice());
        act(&mut g, Axis, path(&["B1219", "B1220", "B1221"]));
        act(&mut g, Axis, Finish);
        let stop = act(
            &mut g,
            Commonwealth,
            path(&["B1225", "B1224", "B1223", "B1222"]),
        );
        assert_eq!(stop.controlled, Some(true));
        let offer = g.reaction_view(Axis).unwrap();
        assert!(offer.paid);
        let order = if stay {
            Pass
        } else {
            path(&["B1221", "B1220"])
        };
        let result = reply(&mut g, Axis, order);
        assert_eq!(result.supply.unwrap().fuel, 58);
        if stay {
            assert_eq!(result.tank.tank, offer.tank.tank);
            assert_eq!(result.tank.movement.remaining_half_cp, 22);
            assert!(g.audit().attempts.last().unwrap().stop.is_none());
            assert_eq!(g.boundary(), blocked);
        } else {
            assert_eq!(result.tank.movement.remaining_half_cp, 18);
            assert_eq!(result.tank.tank.cumulative_half_bp, 24);
            assert_eq!(
                g.view(Commonwealth).unwrap().enemy_hexes,
                ["B1220", "B1221"]
            );
            assert_eq!(g.boundary(), None);
        }
    }
    let (mut g, movement) = approach(Setup::practice());
    assert_eq!(movement.controlled, Some(false));
    reply(&mut g, Commonwealth, path(&["B1225", "B1325"]));
    assert_eq!(g.boundary(), blocked);
}

#[test]
fn failed_replies_preserve_live_offer_and_replay_with_same_draw() {
    let (mut g, _) = approach(Setup::practice());
    let offer = g.reaction_view(Commonwealth).unwrap();
    let r = offer.revision;
    for (side, revision, action, expected) in [
        (Axis, r, Pass, Reject::WrongSeat),
        (Commonwealth, r - 1, Pass, Reject::Stale),
        (Commonwealth, r, Repeat, Reject::OutsideWindow),
        (
            Commonwealth,
            r,
            path(&["B1225", "B1224", "B1223"]),
            Reject::Path,
        ),
        (
            Commonwealth,
            r,
            path(&["B1225", "B1125", "B1124", "B1123", "B1122", "B1221"]),
            Reject::Path,
        ),
        (
            Commonwealth,
            r,
            path(&[
                "B1225", "B1125", "B1225", "B1125", "B1225", "B1125", "B1225", "B1125", "B1225",
            ]),
            Reject::Transit(transit::Error::Movement(
                crate::protocol::Reject::OverBudget,
            )),
        ),
    ] {
        assert_eq!(g.respond(side, revision, action), Err(expected));
        assert_eq!(g.reaction_view(Commonwealth).unwrap(), offer);
        let a = g.audit().attempts.last().unwrap();
        assert!(a.stop.is_none() && a.weather_draw.is_none());
        assert_eq!(a.tanks, g.audit().attempts[1].tanks);
        assert_eq!(a.supplies, g.audit().attempts[1].supplies);
    }
    let mut replay = LandCycle::replay(Setup::practice(), g.audit()).unwrap();
    assert_eq!(replay.reaction_view(Commonwealth).unwrap(), offer);
    for game in [&mut g, &mut replay] {
        reply(game, Commonwealth, path(&["B1225", "B1125", "B1124"]));
        act(game, Axis, Repeat);
        act(game, Axis, path(&["B1224", "B1223"]));
        let fresh = game.reaction_view(Commonwealth).unwrap();
        assert!(fresh.revision > r);
        assert_eq!(game.respond(Commonwealth, r, Pass), Err(Reject::Stale));
        let second = reply(game, Commonwealth, path(&["B1124", "B1125"]));
        assert_eq!(second.tank.tank.cumulative_half_bp, 24);
        assert_eq!(second.supply.unwrap().fuel, 58);
    }
    assert_eq!(replay.audit(), g.audit());
}

#[test]
fn failed_payment_or_draw_cannot_charge_reaction_and_defender_loss_suspends() {
    for err in [Reject::InsufficientSupply, Reject::Referee] {
        let mut s = Setup::practice();
        if err == Reject::Referee {
            s.commonwealth.dice.clear();
        } else {
            s.commonwealth.supply.as_mut().unwrap().fuel = 1;
        }
        let (mut g, _) = approach(s);
        let offer = g.reaction_view(Commonwealth).unwrap();
        assert_eq!(
            g.respond(Commonwealth, offer.revision, path(&["B1225", "B1125"])),
            Err(err)
        );
        assert_eq!(g.reaction_view(Commonwealth).unwrap(), offer);
        let held = reply(&mut g, Commonwealth, Pass);
        assert_eq!(held.supply, offer.supply);
        assert_eq!(held.tank.tank, offer.tank.tank);
        assert_eq!(g.actor(), Some(Axis));
    }
    let mut s = Setup::practice();
    s.commonwealth.dice[0] = [6, 6];
    let (mut g, _) = approach(s);
    let moved = reply(&mut g, Commonwealth, path(&["B1225", "B1125"]));
    assert_eq!(moved.tank.tank.broken, 1);
    assert_eq!(moved.tank.usable_half_cp(), 0);
    assert_eq!(moved.tank.movement.remaining_half_cp, 26);
    assert_eq!(g.settled_stop(Commonwealth), Some(moved.tank));
    assert_eq!(g.actor(), None);
    assert_eq!(g.reaction_actor(), None);
}

#[test]
fn an_approaching_stack_newly_projecting_control_stays_unresolved() {
    let mut g = first(Setup::practice());
    act(&mut g, Axis, Pass);
    act(&mut g, Axis, Finish);
    act(
        &mut g,
        Commonwealth,
        path(&["B1225", "B1224", "B1223", "B1222"]),
    );
    act(&mut g, Commonwealth, Finish);
    act(&mut g, Axis, Order(Choice::First));
    let f = act(&mut g, Axis, path(&["B1219", "B1220", "B1221"]));
    assert!(f.pending_response);
    assert_eq!(g.reaction_actor(), None);
    assert_eq!(g.actor(), None);
    assert_eq!(g.respond(Commonwealth, 1, Pass), Err(Reject::WrongSeat));
    assert_eq!(g.settled_stop(Axis), None);
    assert_eq!(g.settled_view(Axis), None);
    assert_eq!(g.settled_view(Commonwealth), None);
    assert!(matches!(
        g.boundary(),
        Some(Boundary::AfterStop {
            reaction_check: true,
            ..
        })
    ));
}

#[test]
fn suspension_shows_resulting_map_to_both_seats_even_if_the_mover_broke() {
    // §3.62. The counter remains at the cessation hex before marker work.
    let mut setup = Setup::practice();
    setup.axis.dice[0] = [6, 6];
    let (pending, _) = approach(setup.clone());
    for (action, expected) in [
        (Pass, ["B1225", "B1325"]),
        (path(&["B1225", "B1125"]), ["B1125", "B1325"]),
        (path(&["B1225", "B1325"]), ["B1325", "B1325"]),
    ] {
        let mut g = LandCycle::replay(setup.clone(), pending.audit()).unwrap();
        assert!(g.settled_view(Axis).is_none());
        assert!(g.settled_view(Commonwealth).is_none());
        let reply = reply(&mut g, Commonwealth, action);
        assert!(g.actor().is_none() && g.reaction_actor().is_none());
        let axis = g.settled_view(Axis).unwrap();
        assert_eq!(axis.enemy_hexes, expected);
        assert_eq!(axis.friendly_foot, "B1221");
        assert_eq!(axis.tank.movement.hex, "B1224");
        assert_eq!(axis.tank.tank.broken, 1);
        let cw = g.settled_view(Commonwealth).unwrap();
        assert_eq!(cw.enemy_hexes, ["B1221", "B1224"]);
        assert_eq!(cw.friendly_foot, "B1325");
        assert_eq!(cw.tank, reply.tank);
        let replay = LandCycle::replay(setup.clone(), g.audit()).unwrap();
        assert_eq!(replay.settled_view(Axis), Some(axis));
        assert_eq!(replay.settled_view(Commonwealth), Some(cw));
    }
}

#[test]
fn identical_final_locations_hide_opposing_route_draw_and_stock() {
    let mut setup = Setup::practice();
    setup.axis.dice[0] = [6, 6];
    let (mut direct, _) = approach(setup.clone());
    setup.commonwealth.dice[0] = [1, 2];
    setup.commonwealth.supply.as_mut().unwrap().fuel = 10;
    let (mut detour, _) = approach(setup);
    let a = reply(&mut direct, Commonwealth, path(&["B1225", "B1125"]));
    let b = reply(
        &mut detour,
        Commonwealth,
        path(&["B1225", "B1325", "B1225", "B1125"]),
    );
    assert_ne!(
        a.tank.tank.cumulative_half_bp,
        b.tank.tank.cumulative_half_bp
    );
    assert_ne!(a.supply, b.supply);
    assert_eq!(
        direct.settled_view(Axis).unwrap(),
        detour.settled_view(Axis).unwrap()
    );
}

#[test]
fn intermediate_entry_answers_survive_a_clear_destination_only_on_accepted_orders() {
    let setup = Setup::practice();
    let mut g = first(setup.clone());
    let passed = act(&mut g, Axis, Pass);
    assert!(passed.entry_control.is_empty());
    act(&mut g, Axis, Finish);
    let prompt = g.view(Commonwealth).unwrap();
    assert_eq!(prompt.enemy_hexes, ["B1219", "B1221"]);
    let route = path(&["B1225", "B1224", "B1223", "B1222", "B1123"]);
    assert_eq!(
        g.submit(Axis, prompt.revision, route.clone()),
        Err(Reject::WrongSeat)
    );
    assert_eq!(
        g.submit(Commonwealth, prompt.revision - 1, route.clone()),
        Err(Reject::Stale)
    );
    // The same qualifying entry followed by an illegal jump has no receipt.
    reject(
        &mut g,
        Commonwealth,
        path(&["B1225", "B1224", "B1223", "B1222", "B1125"]),
        Reject::Path,
    );
    assert_eq!(g.view(Commonwealth), Some(prompt));
    let moved = act(&mut g, Commonwealth, route);
    assert_eq!(moved.controlled, None);
    assert_eq!(
        moved.entry_control,
        ["B1224", "B1223", "B1222", "B1123"].map(|hex| ControlAt {
            hex: hex.into(),
            by_counter: [None, (hex == "B1222").then_some(false)],
        })
    );
    assert!(g.view(Axis).is_none());
    assert!(g.view(Commonwealth).unwrap().start_control.is_none());
    let mut tape = g.audit().clone();
    let count = tape.attempts.len();
    LandCycle::replay_complete(setup.clone(), &tape, count).unwrap();
    tape.attempts
        .last_mut()
        .unwrap()
        .result
        .as_mut()
        .unwrap()
        .entry_control
        .remove(2);
    assert_eq!(LandCycle::replay(setup, &tape).err(), Some(count));
}

#[test]
fn repeated_visits_and_both_phasing_segment_start_locations() {
    let mut g = first(Setup::practice());
    act(&mut g, Axis, Pass);
    act(&mut g, Axis, Finish);
    let moved = act(
        &mut g,
        Commonwealth,
        path(&["B1225", "B1224", "B1223", "B1222", "B1123", "B1222"]),
    );
    assert_eq!(moved.controlled, Some(false));
    assert_eq!(moved.entry_control[2], moved.entry_control[4]);
    assert_eq!(moved.entry_control[4].by_counter, [None, Some(false)]);
    act(&mut g, Commonwealth, Repeat);
    let start = g.view(Commonwealth).unwrap().start_control.unwrap();
    assert_eq!(start[0], moved.entry_control[4]);
    assert_eq!(start[1].by_counter, [None, None]);
    act(&mut g, Commonwealth, Pass);
    act(&mut g, Commonwealth, Finish);
    assert!(g.view(Axis).unwrap().start_control.is_none());
    act(&mut g, Axis, Order(Choice::First));
    let start = g.view(Axis).unwrap().start_control.unwrap();
    assert_eq!(start[0].by_counter, [None, None]);
    assert_eq!(start[1].hex, "B1221");
    assert_eq!(start[1].by_counter, [Some(false), None]);
}
