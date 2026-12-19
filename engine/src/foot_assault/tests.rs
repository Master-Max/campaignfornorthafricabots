use super::*;
use crate::clock::Decision;
use Side::*;

fn clock(side: Side) -> LandClock {
    let mut c = LandClock::default();
    loop {
        let r = c.revision();
        match c.required() {
            Required::DetermineInitiative => c.resolve_initiative(r, Axis).unwrap(),
            Required::ChooseOrder(s) => c.decide(r, s, Decision::First).unwrap(),
            Required::ChooseCycle(s) => c.decide(r, s, Decision::Finish).unwrap(),
            Required::Host(Work::CloseAssault) if c.phasing() == Some(side) => return c,
            Required::Host(w) => c.complete(r, w).unwrap(),
            _ => panic!("missed assault"),
        }
    }
}

fn ledger(cohesion: i32) -> Ledger {
    Allowance::new(1, 8, cohesion).unwrap().into()
}

fn battle(side: Side) -> ([Force; 2], Input<'static>) {
    let force = |id: &str, hex: &str, toe, source: &str| Force {
        id: id.into(),
        hex: hex.into(),
        toe,
        maximum: 10,
        offense: 3,
        defense: 2,
        basic_morale: 0,
        marker: Marker::None,
        ledger: ledger(0),
        supply: Some(SupplyUnit {
            hex: source.into(),
            ammo: 5,
            fuel: 0,
        }),
    };
    let mut forces = [
        force("001", "B1221", 8, "B1220"),
        force("002", "B1222", 6, "B1224"),
    ];
    let mut input = Input {
        eligible: true,
        prior: Prior::None,
        edition: Edition::September1979,
        rolls: [
            Rolls {
                morale: [3, 2],
                assault: [3, 4],
            },
            Rolls {
                morale: [3, 2],
                assault: [2, 5],
            },
        ],
        traces: [&["B1221", "B1220"], &["B1222", "B1223", "B1224"]],
        withdrawal: &["B1223", "B1224"],
    };
    if side == Commonwealth {
        forces.reverse();
        input.rolls.reverse();
        input.traces.reverse();
    }
    (forces, input)
}

fn choose(w: &mut Assault<'_>, defender: Side, steps: u8) {
    assert!(w.seat(defender.other()).is_none());
    let mut seat = w.seat(defender).unwrap();
    let revision = seat.view().revision;
    assert!(!seat.submit(Order {
        revision: revision - 1,
        steps
    }));
    assert!(!seat.submit(Order { revision, steps: 3 }));
    assert!(seat.submit(Order { revision, steps }));
    assert!(!seat.submit(Order { revision, steps }));
    assert!(w.seat(defender).is_none());
}

#[test]
fn printed_ratio_and_roll_examples_both_portions() {
    // §15.51, 24 vs 12 raw -> 2−1 and two shifts. §15.73a,
    // attacker 34 at +3 loses 5%. p.99 defender 25 loses 15% and
    // sum 7 requires one hex. Clear costs 2 CP (p.70).
    for side in [Axis, Commonwealth] {
        let a = usize::from(side == Commonwealth);
        let d = 1 - a;
        let mut c = clock(side);
        let (mut f, input) = battle(side);
        let mut w = Assault::open(&mut c, &mut f, input).unwrap();
        let seat = w.seat(side.other()).unwrap();
        assert_eq!(seat.view().own.id, "002");
        assert_eq!(seat.view().base_percent, 15);
        assert_eq!(seat.view().corridor, ["B1223"]);
        choose(&mut w, side.other(), 1);
        let r = w.settle().unwrap();
        assert_eq!(r.column.chart_column(), 12);
        assert_eq!(
            r.losses[a],
            Casualties {
                percent: 5,
                raw: 2,
                toe: 1,
                dp: 0
            }
        );
        assert_eq!(
            r.losses[d],
            Casualties {
                percent: 15,
                raw: 1,
                toe: 1,
                dp: 0
            }
        );
        assert_eq!((r.withdrawn, r.victory_rp), (1, 3));
        assert_eq!((&*f[a].hex, &*f[d].hex), ("B1221", "B1223"));
        assert_eq!((f[a].toe, f[d].toe), (7, 5));
        assert_eq!((f[a].ledger.cohesion(), f[d].ledger.cohesion()), (3, 0));
        for (owner, index) in [(side, a), (side.other(), d)] {
            let view = r.settled_view(owner);
            assert_eq!(view.own, f[index]);
            assert_eq!(view.cohesion(), f[index].ledger.cohesion());
        }
        assert_eq!(
            (f[a].ledger.spent_half_cp(), f[d].ledger.spent_half_cp()),
            (10, 10)
        );
        assert_eq!(
            (
                f[a].supply.as_ref().unwrap().ammo,
                f[d].supply.as_ref().unwrap().ammo
            ),
            (3, 4)
        );
        assert!(f.iter().all(|unit| unit.marker == Marker::None));
        assert_eq!(c.required(), Required::Host(Work::ReserveRelease));
        assert!(matches!(
            Assault::open(&mut c, &mut f, battle(side).1),
            Err(Stop::WrongWindow)
        ));
    }
}

#[test]
fn stay_combines_percent_before_rounding_and_applies_loss_dp() {
    let mut c = clock(Axis);
    let (mut f, input) = battle(Axis);
    f[1].supply.as_mut().unwrap().ammo = 1;
    let mut w = Assault::open(&mut c, &mut f, input).unwrap();
    choose(&mut w, Commonwealth, 0);
    let r = w.settle().unwrap();
    // §15.83c–d: floor(12×.25)=3, ceil(3/2)=2. 2/6 ≥ 30%.
    assert_eq!(
        r.losses[1],
        Casualties {
            percent: 25,
            raw: 3,
            toe: 2,
            dp: 3
        }
    );
    assert_eq!(r.victory_rp, 0);
    assert_eq!(
        (
            f[1].toe,
            f[1].ledger.cohesion(),
            f[1].ledger.spent_half_cp()
        ),
        (4, -3, 6)
    );
    assert!(f[1].supply.is_none());
    assert_eq!(r.settled_view(Commonwealth).cohesion(), -3);
    assert_eq!(r.settled_view(Commonwealth).own, f[1]);
    assert_eq!(f[1].hex, "B1222");
    assert!(f.iter().all(|unit| unit.marker == Marker::Contact));
}

#[test]
fn two_hex_result_supports_each_prefix_and_excess_cp() {
    for steps in 0..=2 {
        let (mut f, mut input) = battle(Axis);
        input.rolls[1].assault = [5, 6]; // +3, 0%, sum 11
        f[1].ledger = ledger(0).spend(Action::OwnVoluntaryMove, 8).unwrap();
        let mut c = clock(Axis);
        let mut w = Assault::open(&mut c, &mut f, input).unwrap();
        choose(&mut w, Commonwealth, steps);
        let r = w.settle().unwrap();
        assert_eq!(r.losses[1].percent, 10 * (2 - steps));
        assert_eq!(f[1].hex, ["B1222", "B1223", "B1224"][steps as usize]);
        assert_eq!(f[1].ledger.spent_half_cp(), 14 + 4 * u32::from(steps));
        assert_eq!(f[1].ledger.cohesion(), [0, -1, -3][steps as usize]);
        assert_eq!(
            r.settled_view(Commonwealth).cohesion(),
            [0, -1, -3][steps as usize]
        );
        assert_eq!(r.victory_rp, if steps > 0 { 3 } else { 0 });
    }
}

#[test]
fn immediate_cp_before_morale_and_automatic_engagement() {
    // §6.22 example: CPA 8, 5 CP already used, CL −2 -> −4.
    // §17.22 roll 42 is −2 at −4, not zero as at −2.
    let (mut f, mut input) = battle(Axis);
    f[0].ledger = ledger(-2).spend(Action::OwnVoluntaryMove, 10).unwrap();
    input.rolls[0] = Rolls {
        morale: [4, 2],
        assault: [4, 5],
    };
    input.rolls[1].assault = [6, 6];
    let mut c = clock(Axis);
    let mut w = Assault::open(&mut c, &mut f, input).unwrap();
    assert!(w.seat(Commonwealth).is_none());
    let r = w.settle().unwrap();
    assert_eq!(r.column.chart_column(), 10); // +1, sum 9 engages
    assert_eq!(f[0].ledger.cohesion(), -4);
    assert!(f.iter().all(|unit| unit.marker == Marker::Engaged));
}

#[test]
fn net_one_cp_only_for_undisputed_refund() {
    let (mut f, mut input) = battle(Axis);
    f[0].toe = 5;
    f[0].offense = 2;
    f[1].defense = 5;
    input.rolls[0].assault = [5, 3];
    input.rolls[1].assault = [6, 6];
    let mut c = clock(Axis);
    let r = Assault::open(&mut c, &mut f, input)
        .unwrap()
        .settle()
        .unwrap();
    assert_eq!(r.column.chart_column(), 5); // 1−3 and −2
    assert_eq!(f[1].ledger.spent_half_cp(), 2);
}

#[test]
fn defender_retains_barrage_charge_at_minus_four_and_worse() {
    for side in [Axis, Commonwealth] {
        let a = usize::from(side == Commonwealth);
        let d = 1 - a;
        for prior in [Prior::BothFired, Prior::DefenderFired] {
            for (defense, expected_column) in [(5, 5), (8, 3)] {
                let (mut f, mut input) = battle(side);
                f[a].toe = 5;
                f[a].offense = 2;
                f[d].defense = defense;
                input.prior = prior;
                input.rolls[a].assault = [5, 3];
                input.rolls[d].assault = [6, 6];
                f[a].ledger = if prior == Prior::BothFired {
                    Allowance::new(1, 8, 0)
                        .unwrap()
                        .spend_barrage(true)
                        .unwrap()
                        .into()
                } else {
                    ledger(0).spend(Action::OwnVoluntaryMove, 6).unwrap()
                };
                f[d].ledger = Allowance::new(1, 8, 0)
                    .unwrap()
                    .spend_barrage(false)
                    .unwrap()
                    .into();
                let mut c = clock(side);
                let result = Assault::open(&mut c, &mut f, input)
                    .unwrap()
                    .settle()
                    .unwrap();
                assert_eq!(result.column.chart_column(), expected_column);
                assert_eq!(f[d].ledger.spent_half_cp(), 6);
                assert_eq!(f[a].ledger.spent_half_cp(), 10);
                assert_eq!(f[d].supply.as_ref().unwrap().ammo, 4);
                assert_eq!(f[a].supply.as_ref().unwrap().ammo, 3);
            }
        }
    }
}

#[test]
fn mutual_surrender_modifiers_cancel_before_chart_and_leave_accounting_open() {
    for side in [Axis, Commonwealth] {
        for affected in [[true, false], [false, true], [true, true]] {
            let (mut f, mut input) = battle(side);
            for i in 0..2 {
                if affected[i] {
                    f[i].ledger = ledger(-7);
                    input.rolls[i].morale = [6, 4];
                }
                input.rolls[i].assault = [0, 0]; // no CRT roll is used
            }
            let mut c = clock(side);
            let before = (c, f.clone());
            let expected = if affected == [true, true] {
                Stop::BothEngagedWithoutAssault
            } else {
                Stop::Surrender
            };
            assert_eq!(Assault::open(&mut c, &mut f, input).err(), Some(expected));
            assert_eq!((c, f), before);
        }
    }
}

#[test]
fn explicit_prior_fire_no_double_charge() {
    for prior in [Prior::BothFired, Prior::DefenderFired] {
        let (mut f, mut input) = battle(Axis);
        input.prior = prior;
        f[0].ledger = ledger(0)
            .spend(
                Action::OwnVoluntaryMove,
                if prior == Prior::BothFired { 10 } else { 6 },
            )
            .unwrap();
        f[1].ledger = ledger(0).spend(Action::ExemptMove, 6).unwrap();
        let mut c = clock(Axis);
        let mut w = Assault::open(&mut c, &mut f, input).unwrap();
        choose(&mut w, Commonwealth, 0);
        w.settle().unwrap();
        assert_eq!(
            (f[0].ledger.spent_half_cp(), f[1].ledger.spent_half_cp()),
            (10, 6)
        );
    }
}

#[test]
fn pending_and_disputed_stay_are_atomic_but_actual_retreat_suppresses_eng() {
    for steps in [None, Some(0), Some(1)] {
        let (mut f, mut input) = battle(Axis);
        input.rolls[0].assault = [4, 4]; // +3, ENG sum 8 and RETREAT sum 7
        let mut c = clock(Axis);
        let before = (c, f.clone());
        let mut w = Assault::open(&mut c, &mut f, input).unwrap();
        if let Some(n) = steps {
            choose(&mut w, Commonwealth, n);
        }
        let result = w.settle();
        if steps == Some(1) {
            assert!(result.is_ok());
            assert!(f.iter().all(|unit| unit.marker == Marker::None));
        } else {
            assert_eq!(
                result,
                Err(if steps.is_some() {
                    Stop::EngagementConflict
                } else {
                    Stop::Pending
                })
            );
            assert_eq!((c, f), before);
        }
    }
}

fn rejects(expected: Stop, change: impl FnOnce(&mut [Force; 2], &mut Input<'static>)) {
    let (mut f, mut input) = battle(Axis);
    change(&mut f, &mut input);
    let mut c = clock(Axis);
    let before = (c, f.clone());
    assert_eq!(Assault::open(&mut c, &mut f, input).err(), Some(expected));
    assert_eq!((c, f), before);
}

#[test]
fn invalid_and_unresolved_inputs_do_not_spend() {
    rejects(Stop::UnsupportedForce, |f, _| f[0].hex = "B1219".into());
    rejects(Stop::UnsupportedForce, |f, _| f[0].toe = 4);
    rejects(Stop::UnsupportedForce, |_, i| i.eligible = false);
    rejects(Stop::Trace, |_, i| i.traces[1] = &["B1222", "B1224"]);
    rejects(Stop::Trace, |f, _| {
        f[1].ledger = Allowance::new(1, 7, 0).unwrap().into()
    });
    rejects(Stop::InsufficientAmmo, |f, _| f[1].supply = None);
    rejects(Stop::PriorCost, |_, i| i.prior = Prior::BothFired);
    rejects(Stop::RetreatPath, |_, i| i.withdrawal = &["B1221"]);
    rejects(Stop::RetreatPath, |_, i| i.withdrawal = &["B1224"]);
    rejects(Stop::RetreatPath, |_, i| i.withdrawal = &["B1122"]);
    rejects(Stop::Surrender, |f, _| f[1].ledger = ledger(-17));
    rejects(
        Stop::Morale(morale::Error::MissingRoll56AtMinusFour),
        |f, i| {
            f[1].ledger = ledger(-4);
            i.rolls[1].morale = [5, 6];
        },
    );
    rejects(Stop::Chart(chart::Error::InvalidDie), |_, i| {
        i.rolls[1].assault = [1, 0]
    });
    rejects(Stop::Capture, |_, i| i.rolls[1].assault = [1, 2]);
    rejects(Stop::Overrun, |f, _| f[0].offense = 15);
    rejects(Stop::DefenderLoss(Loss::Missing), |f, i| {
        f[0].basic_morale = -1;
        i.rolls[1].assault = [3, 4];
    });
    rejects(Stop::DefenderLoss(Loss::Overlap(15, 10)), |f, i| {
        f[0].basic_morale = 1;
        i.edition = Edition::Printed;
    });
    rejects(Stop::RefundConflict, |f, _| {
        f[0].toe = 5;
        f[0].offense = 2;
        f[1].defense = 5;
        f[1].ledger = ledger(0).spend(Action::OwnVoluntaryMove, 12).unwrap();
    });
    assert_eq!(differential(4, 9, 0), Err(Stop::SmallStrengthConflict));
    assert_eq!(
        differential(9, 5, 0),
        Column::new(4, 0).map_err(Stop::Chart)
    );
}

#[test]
fn identical_owner_view_across_private_enemy_changes_and_repeatable_settlement() {
    let run = |alter: bool| {
        let (mut f, mut input) = battle(Axis);
        if alter {
            f[0].id = "unseen".into();
            f[0].supply.as_mut().unwrap().ammo = 2;
            // Keep +3, change attacker's loss and engagement.
            input.rolls[0] = Rolls {
                morale: [6, 4],
                assault: [4, 4],
            };
        }
        let mut c = clock(Axis);
        let mut w = Assault::open(&mut c, &mut f, input).unwrap();
        let view = w.seat(Commonwealth).unwrap().view().clone();
        choose(&mut w, Commonwealth, 1);
        let r = w.settle().unwrap();
        (view, r, c, f)
    };
    let first = run(false);
    assert_eq!(first, run(false));
    let altered = run(true);
    assert_eq!(first.0, altered.0);
    assert_ne!(first.1.losses[0], altered.1.losses[0]);
    assert_eq!(first.3[1], altered.3[1]);
    assert_eq!(
        first.1.settled_view(Commonwealth),
        altered.1.settled_view(Commonwealth)
    );
    assert_ne!(first.1.settled_view(Axis), altered.1.settled_view(Axis));
    assert!(altered.3[0].supply.is_none());
}

#[test]
fn attacker_receives_no_defender_inventory_or_cohesion_after_settlement() {
    let run = |ammo, cohesion| {
        let (mut f, input) = battle(Commonwealth);
        f[0].supply.as_mut().unwrap().ammo = ammo;
        f[0].ledger = ledger(cohesion);
        let mut c = clock(Commonwealth);
        let mut w = Assault::open(&mut c, &mut f, input).unwrap();
        choose(&mut w, Axis, 1);
        w.settle().unwrap()
    };
    let first = run(1, 0);
    let second = run(5, 1);
    assert_ne!(first.settled_view(Axis), second.settled_view(Axis));
    assert_eq!(
        first.settled_view(Commonwealth),
        second.settled_view(Commonwealth)
    );
}

#[test]
fn exact_thirty_percent_and_victory_cap_use_actual_cohesion() {
    let (mut f, _) = battle(Axis);
    f[0].toe = 10;
    f[0].ledger = ledger(9);
    // 25% of 30 raw rounds up to 8. Three TOE out of ten trigger
    // three DP despite the lower printed percentage (§15.87).
    assert_eq!(
        f[0].casualties(true, 25),
        Ok(Casualties {
            percent: 25,
            raw: 8,
            toe: 3,
            dp: 3
        })
    );
    assert_eq!(f[0].ledger.cohesion(), 6);
    f[0].ledger.victory();
    assert_eq!(f[0].ledger.cohesion(), 9);
    f[0].ledger.victory();
    assert_eq!(f[0].ledger.cohesion(), 10);
}
