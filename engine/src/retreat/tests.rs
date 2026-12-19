use super::*;
use crate::clock::Decision as Order;
use Side::*;

fn advance(clock: &mut LandClock, work: Work, side: Side) {
    loop {
        let r = clock.revision();
        match clock.required() {
            Required::DetermineInitiative => clock.resolve_initiative(r, Axis).unwrap(),
            Required::ChooseOrder(s) => clock.decide(r, s, Order::First).unwrap(),
            Required::ChooseCycle(s) => clock.decide(r, s, Order::Finish).unwrap(),
            Required::Host(w) if w == work && clock.phasing() == Some(side) => break,
            Required::Host(w) => clock.complete(r, w).unwrap(),
            _ => panic!("missed requested step"),
        }
    }
}

fn foot() -> Unit {
    Unit {
        id: "1st RNF".into(),
        hex: "B1221".into(),
        allowance: Allowance::new(1, 8, 0).unwrap(),
        marker: Marker::None,
        pinned: false,
        mobility: Mobility::Foot,
    }
}

fn enemy(hex: &str, count: usize) -> Stack {
    Stack {
        hex: hex.into(),
        friendly: 0,
        enemies: vec![
            Enemy {
                raw_defense: 5,
                cohesion: 0
            };
            count
        ],
    }
}

fn friends(hex: &str, friendly: u8) -> Stack {
    Stack {
        hex: hex.into(),
        friendly,
        enemies: vec![],
    }
}

fn open(unit: Unit, stacks: Vec<Stack>) -> (LandClock, Retreat) {
    let mut clock = LandClock::default();
    advance(&mut clock, Work::RetreatBeforeAssault, Axis);
    let game = Retreat::open(&clock, Commonwealth, 7, unit, stacks).unwrap();
    (clock, game)
}

fn proposal(choice: Choice<'_>) -> Proposal<'_> {
    Proposal {
        serial: 7,
        unit: "1st RNF",
        choice,
    }
}

fn check(unit: Unit, stacks: Vec<Stack>, path: &[&str]) -> Result<Effect, Error> {
    let (clock, game) = open(unit, stacks);
    game.inspect(&clock, Commonwealth, proposal(Choice::Move(path)), None)
}

#[test]
fn printed_rnf_6_14_on_synthetic_clear_route() {
    // One enemy battalion is adjacent but does not project (§§10.11,13.23).
    let (clock, mut game) = open(foot(), vec![enemy("B1220", 1)]);
    let order = proposal(Choice::Move(&["B1222", "B1223", "B1224"]));
    let effect = game.inspect(&clock, Commonwealth, order, None).unwrap();
    assert_eq!(effect.vacated.as_deref(), Some("B1221"));
    assert_eq!(effect.break_off_cp, 0);
    let after = game.submit(&clock, Commonwealth, order, None).unwrap();
    assert_eq!(after.hex, "B1224");
    assert_eq!(after.allowance.spent_half_cp(), 12);
    assert_eq!(after.allowance.remaining_half_cp(), 4);
    assert_eq!(after.allowance.cohesion(), 0);
    assert_eq!(after.decision, Some(Decision::Retreated));
    assert_eq!(game.submit(&clock, Commonwealth, order, None), Err(Reject));
}

#[test]
fn between_barrage_and_assignment_only_and_roles_swap() {
    let mut c = LandClock::default();
    for phasing in [Axis, Commonwealth] {
        advance(&mut c, Work::Barrage, phasing);
        let actor = phasing.other();
        assert_eq!(
            Retreat::open(&c, actor, 7, foot(), vec![]),
            Err(Error::Timing)
        );
        c.complete(c.revision(), Work::Barrage).unwrap();
        assert_eq!(
            Retreat::open(&c, phasing, 7, foot(), vec![]),
            Err(Error::Timing)
        );
        let mut game = Retreat::open(&c, actor, 7, foot(), vec![]).unwrap();
        let before = game.clone();
        let stay = proposal(Choice::Stay);
        assert!(game.view(&c, phasing).is_none());
        assert_eq!(game.submit(&c, phasing, stay, None), Err(Reject));
        assert_eq!(
            game.submit(&c, actor, Proposal { serial: 6, ..stay }, None),
            Err(Reject)
        );
        assert_eq!(
            game.submit(
                &c,
                actor,
                Proposal {
                    unit: "other",
                    ..stay
                },
                None
            ),
            Err(Reject)
        );
        c.complete(c.revision(), Work::RetreatBeforeAssault)
            .unwrap();
        assert_eq!(c.required(), Required::Host(Work::ForceAssignment));
        assert!(game.view(&c, actor).is_none());
        assert_eq!(game.submit(&c, actor, stay, None), Err(Reject));
        assert_eq!(game, before);
    }
}

#[test]
fn pin_and_cohesion_bar_movement_but_allow_stay() {
    for (pin, cohesion) in [(true, 0), (false, -26), (false, -27)] {
        let mut unit = foot();
        unit.pinned = pin;
        unit.allowance = Allowance::new(1, 8, cohesion).unwrap();
        let (c, mut game) = open(unit.clone(), vec![]);
        let before = game.clone();
        let order = proposal(Choice::Move(&["B1222"]));
        assert_eq!(
            game.inspect(&c, Commonwealth, order, None),
            Err(Error::Barred)
        );
        assert_eq!(game.submit(&c, Commonwealth, order, None), Err(Reject));
        assert_eq!(game, before);
        let view = game
            .submit(&c, Commonwealth, proposal(Choice::Stay), None)
            .unwrap();
        assert_eq!(view.decision, Some(Decision::Stayed));
        assert_eq!(game.unit, unit);
        assert!(game.combat_at("B1221").is_none());
    }
    assert!(check(
        Unit {
            allowance: Allowance::new(1, 8, -25).unwrap(),
            ..foot()
        },
        vec![],
        &["B1222"]
    )
    .is_ok());
}

#[test]
fn limit_uses_start_adjacency_and_preserves_break_off_conflict() {
    let path = ["B1222", "B1223", "B1224"];
    let far = vec![enemy("B1123", 1)];
    assert!(check(foot(), far.clone(), &path[..2]).is_ok());
    assert_eq!(check(foot(), far, &path), Err(Error::Distance));
    let engaged = Unit {
        marker: Marker::Engaged,
        ..foot()
    };
    assert_eq!(
        check(engaged, vec![], &path[..1]),
        Err(Error::UnresolvedDistance)
    );
    for (marker, cp) in [(Marker::Contact, 2), (Marker::Engaged, 4)] {
        for count in [1, 2] {
            let e = check(
                Unit { marker, ..foot() },
                vec![enemy("B1220", count)],
                &path[..1],
            )
            .unwrap();
            assert_eq!(e.break_off_cp, cp);
            assert_eq!(e.after.marker, Marker::None);
            assert_eq!(e.after.allowance.spent_half_cp(), 4 + 2 * u32::from(cp));
        }
    }
    assert_eq!(
        check(foot(), vec![enemy("B1220", 2)], &path[..1]),
        Err(Error::UnresolvedContact)
    );
}

#[test]
fn controlled_first_entry_and_screened_stop() {
    let controlled = vec![enemy("B1223", 2)];
    assert_eq!(
        check(foot(), controlled.clone(), &["B1222"]),
        Err(Error::UnresolvedEmptyControl)
    );
    assert_eq!(
        check(foot(), controlled, &["B1222", "B1122"]),
        Err(Error::Contact(contact::Error::Stopped))
    );
    let screened = vec![enemy("B1223", 2), friends("B1222", 1)];
    assert_eq!(
        check(foot(), screened.clone(), &["B1222", "B1122"]),
        Err(Error::UnresolvedScreen)
    );
    let (c, mut game) = open(foot(), screened);
    let order = proposal(Choice::Move(&["B1222"]));
    game.submit(&c, Commonwealth, order, None).unwrap();
    assert_eq!(game.combat_at("B1221"), None);
    assert_eq!(
        game.combat_at("B1222"),
        Some(Combat {
            may_fire_anti_armor: false,
            may_withhold_from_anti_armor_effects: false,
            offensive_rating: 0,
            defensive_rating: 0,
            include_in_loss_base: true
        })
    );
}

#[test]
fn direct_transfer_fails_without_forcing_a_retreat() {
    let unit = Unit {
        marker: Marker::Contact,
        ..foot()
    };
    let mut stacks = vec![enemy("B1220", 2), enemy("B1223", 2)];
    assert_eq!(
        check(unit.clone(), stacks.clone(), &["B1222"]),
        Err(Error::Contact(contact::Error::DirectTransfer))
    );
    stacks.push(friends("B1222", 1));
    assert_eq!(
        check(unit.clone(), stacks.clone(), &["B1222"]),
        Err(Error::UnresolvedScreen)
    );
    let (c, mut game) = open(unit, stacks);
    game.submit(&c, Commonwealth, proposal(Choice::Stay), None)
        .unwrap();
    assert_eq!(game.unit.marker, Marker::Contact);
    assert_eq!(game.unit.allowance.spent_half_cp(), 0);
    // September §10.3 exempts this side. §15.29 depends on later allocations.
    assert_eq!(
        contact::attack_required(
            contact::Side::NonPhasing,
            &[contact::Exposed::UnpinnedCombat]
        ),
        Ok(false)
    );
    assert_eq!(
        after_assignment(true, false),
        Assignment::AutomaticRetreat {
            hexes: 3,
            extra_dp: 3
        }
    );
    assert_eq!(
        after_assignment(false, false),
        Assignment::BothUnallocatedUnresolved
    );
    assert_eq!(after_assignment(false, true), Assignment::NoAssault);
    assert_eq!(after_assignment(true, true), Assignment::ResolveAssault);
}

#[test]
fn no_skips_occupied_entries_or_overstacked_stop() {
    for path in [
        &[][..],
        &["B1223"],
        &["B1222", "B1224"],
        &["B1222", "B1022"],
    ] {
        assert_eq!(check(foot(), vec![], path), Err(Error::InvalidPath));
    }
    assert_eq!(
        check(foot(), vec![enemy("B1223", 1)], &["B1222", "B1223"]),
        Err(Error::Occupied)
    );
    let full = vec![friends("B1222", 6)];
    assert_eq!(
        check(foot(), full.clone(), &["B1222"]),
        Err(Error::Stacking(stacking::Error::TerrainLimit))
    );
    assert!(check(foot(), full, &["B1222", "B1223"]).is_ok());
    assert_eq!(
        check(foot(), vec![friends("B1221", 1)], &["B1222"])
            .unwrap()
            .vacated,
        None
    );
}

#[test]
fn disorganization_after_entry_prevents_next_entry_atomically() {
    let mut unit = foot();
    unit.allowance = Allowance::new(1, 8, -24)
        .unwrap()
        .spend(Action::OwnVoluntaryMove, 16)
        .unwrap();
    let (clock, mut game) = open(unit, vec![]);
    let before = game.clone();
    let order = proposal(Choice::Move(&["B1222", "B1223"]));
    assert_eq!(
        game.inspect(&clock, Commonwealth, order, None),
        Err(Error::Allowance(allowance::Error::Disorganized))
    );
    assert_eq!(game.submit(&clock, Commonwealth, order, None), Err(Reject));
    assert_eq!(game, before);
    let view = game
        .submit(
            &clock,
            Commonwealth,
            proposal(Choice::Move(&["B1222"])),
            None,
        )
        .unwrap();
    assert_eq!(view.allowance.cohesion(), -26);
}

#[test]
fn motorized_payment_and_stop_are_one_transaction() {
    let tank = |onboard| Unit {
        id: "tank".into(),
        allowance: Allowance::new(1, 15, 0).unwrap(),
        mobility: Mobility::Tanks {
            rate: 4,
            onboard,
            stage: breakdown::Stage::new(
                breakdown::Vehicle::TankNeutral,
                breakdown::Weather::Normal,
                1,
            )
            .unwrap(),
        },
        ..foot()
    };
    let order = Proposal {
        unit: "tank",
        serial: 7,
        choice: Choice::Move(&["B1222", "B1223", "B1224"]),
    };
    let (c, empty) = open(tank(7), vec![enemy("B1220", 1)]);
    assert_eq!(
        empty.inspect(&c, Commonwealth, order, None),
        Err(Error::Fuel(fuel::Error::InsufficientFuel))
    );
    let (_, mut game) = open(tank(12), vec![enemy("B1220", 1)]);
    let before = game.clone();
    for dice in [None, Some([0, 6])] {
        assert_eq!(game.submit(&c, Commonwealth, order, dice), Err(Reject));
        assert_eq!(game, before);
    }
    let view = game.submit(&c, Commonwealth, order, Some([1, 1])).unwrap();
    assert_eq!(view.onboard, Some(4));
    assert_eq!(view.mobile, Some(1));
    assert_eq!(view.allowance.spent_half_cp(), 12);
    let Mobility::Tanks { stage, .. } = game.unit.mobility else {
        panic!()
    };
    assert_eq!(stage.half_bp(), 24);
    let mut replay = before;
    replay
        .submit(&c, Commonwealth, order, Some([1, 1]))
        .unwrap();
    assert_eq!(game, replay);
}

#[test]
fn same_offer_for_different_hidden_strengths_and_no_retry_side_effects() {
    // Two battalions in both positions. One point of hidden defense changes
    // the control threshold. The owner receives no projection preview.
    let strong = enemy("B1223", 2);
    let mut weak = strong.clone();
    weak.enemies[0].raw_defense = 4;
    let (c, mut blocked) = open(foot(), vec![strong]);
    let (_, mut allowed) = open(foot(), vec![weak]);
    let before = blocked.view(&c, Commonwealth);
    assert_eq!(before, allowed.view(&c, Commonwealth));
    let order = proposal(Choice::Move(&["B1222"]));
    assert_eq!(blocked.submit(&c, Commonwealth, order, None), Err(Reject));
    assert_eq!(blocked.view(&c, Commonwealth), before);
    assert!(allowed.submit(&c, Commonwealth, order, None).is_ok());
    // A different route is still possible after one rejected attempt.
    assert!(blocked
        .submit(&c, Commonwealth, proposal(Choice::Move(&["B1220"])), None)
        .is_ok());
}

#[test]
fn duplicate_or_opposed_occupancy_is_not_a_valid_patch() {
    let (clock, _) = open(foot(), vec![]);
    for invalid in [
        vec![enemy("B1221", 1)],
        vec![enemy("B1222", 1), friends("B1222", 1)],
        vec![enemy("B1222", 1), enemy("B1222", 1)],
        vec![friends("B1221", 6)],
        vec![friends("B1021", 1)],
    ] {
        assert!(Retreat::open(&clock, Commonwealth, 7, foot(), invalid).is_err());
    }
}

#[test]
fn prior_breakdown_column_carries_and_losses_stay_at_stop() {
    let previous = breakdown::Stage::new(
        breakdown::Vehicle::TankNeutral,
        breakdown::Weather::Normal,
        4,
    )
    .unwrap()
    .stop(8)
    .unwrap()
    .resolve(Some([1, 1]))
    .unwrap()
    .next;
    let unit = Unit {
        id: "armor".into(),
        allowance: Allowance::new(1, 15, 0)
            .unwrap()
            .spend(Action::ExemptMove, 4)
            .unwrap(),
        mobility: Mobility::Tanks {
            rate: 4,
            onboard: 32,
            stage: previous,
        },
        ..foot()
    };
    let (c, game) = open(unit, vec![]);
    let step = Proposal {
        serial: 7,
        unit: "armor",
        choice: Choice::Move(&["B1222"]),
    };
    let same = game.inspect(&c, Commonwealth, step, None).unwrap();
    assert_eq!(same.broken_at_stop, 0);
    let longer = Proposal {
        choice: Choice::Move(&["B1222", "B1223"]),
        ..step
    };
    let loss = game
        .inspect(&c, Commonwealth, longer, Some([6, 4]))
        .unwrap();
    assert_eq!(loss.broken_at_stop, 1);
    assert_eq!(loss.after.hex, "B1223");
    let Mobility::Tanks { stage, onboard, .. } = loss.after.mobility else {
        panic!()
    };
    assert_eq!((stage.mobile(), stage.half_bp(), onboard), (3, 24, 16));
}
