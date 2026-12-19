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
