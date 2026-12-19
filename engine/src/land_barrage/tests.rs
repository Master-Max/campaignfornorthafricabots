use super::*;
use crate::{
    allowance::Action,
    clock::Decision,
    secrets::Class::{Gun, Infantry},
};

const ACTORS: [&str; 2] = ["ax", "cw"];

// Schedule exercise only. Assume the host has adjudicated every other slot.
fn advance(clock: &mut LandClock) {
    loop {
        let rev = clock.revision();
        match clock.required() {
            Required::Host(Work::Barrage) => return,
            Required::Host(work) => clock.complete(rev, work).unwrap(),
            Required::ChooseOrder(side) => clock.decide(rev, side, Decision::First).unwrap(),
            Required::ChooseCycle(side) => clock.decide(rev, side, Decision::Repeat).unwrap(),
            _ => panic!("not a practice window"),
        }
    }
}

fn start(phasing: Side) -> LandClock {
    let mut clock = LandClock::default();
    clock.resolve_initiative(0, phasing).unwrap();
    advance(&mut clock);
    clock
}

fn units() -> [Force; 2] {
    let battalion = |id: &str, toe, cpa| Battalion {
        id: id.into(),
        toe,
        allowance: Allowance::new(1, cpa, 0).unwrap(),
        pinned: false,
    };
    let make = |hex: &'static str, id: &str, toe, rating| Force {
        hex,
        foot: battalion("foot", 7, 10),
        gun: battalion("gun", toe, 20),
        rating,
        supply: Some(Source {
            id: id.into(),
            unit: SupplyUnit {
                hex: hex.into(),
                ammo: 8,
                fuel: 4,
            },
        }),
    };
    [make("B1220", "01", 6, 20), make("B1221", "02", 5, 18)]
}

fn local() -> [Clearance<'static>; 2] {
    [
        Clearance {
            eligible: true,
            trace: &["B1220"],
        },
        Clearance {
            eligible: true,
            trace: &["B1221"],
        },
    ]
}

fn order(view: &View, class: Class) -> Order {
    Order {
        expected_revision: view.revision,
        target: *view.targets.iter().find(|t| t.class == class).unwrap(),
    }
}

fn plot(game: &mut Barrage<'_>, i: usize, class: Class) -> Order {
    let mut seat = game.seat(ACTORS[i]).unwrap();
    let shot = order(&seat.view(), class);
    seat.submit(shot).unwrap();
    assert_eq!(seat.view().own_plot, Some(shot.target));
    shot
}

#[test]
fn fresh_window_uses_survivors_recharges_the_same_supplies_and_preserves_stage_spending() {
    let mut clock = start(Axis);
    let mut forces = units();
    forces[0].foot.allowance = forces[0]
        .foot
        .allowance
        .spend(Action::OwnVoluntaryMove, 4)
        .unwrap();
    let mut game = Barrage::open(
        &mut clock,
        ACTORS,
        &mut forces,
        local(),
        Purpose::HoldingOff,
    )
    .unwrap();
    let original = plot(&mut game, 0, Gun);
    plot(&mut game, 1, Gun);
    let reports = game.settle().unwrap();
    // 6 × 20 and 5 × 18. A premature two-point loss would reduce
    // the return shot to 5 Actual and miss on 31 (p.97 Gun row).
    assert_eq!(reports.map(|s| s.actual_points), [12, 9]);
    for name in ACTORS {
        assert_eq!(game.seat(name).unwrap().view().announcements, Some(reports));
    }
    let first = game.resolve([[6, 5], [3, 1]]).unwrap();
    assert!(first.held_off);
    assert_eq!(
        first.shots.map(|s| (s.lost, s.pinned)),
        [(2, false), (1, false)]
    );
    assert_eq!(game.resolve([[6, 6]; 2]), Err(Error::WrongWindow));
    assert_eq!(clock.required(), Required::Host(Work::RetreatBeforeAssault));
    assert_eq!((forces[0].gun.toe, forces[1].gun.toe), (5, 3));
    assert_eq!(
        forces
            .each_ref()
            .map(|f| f.supply.as_ref().unwrap().unit.ammo),
        [4, 6]
    );
    assert!(matches!(
        Barrage::open(&mut clock, ACTORS, &mut forces, local(), Purpose::Ordinary),
        Err(Error::WrongWindow)
    ));

    advance(&mut clock);
    assert_eq!(clock.cycle(), Some(2));
    let mut next = Barrage::open(
        &mut clock,
        ACTORS,
        &mut forces,
        local(),
        Purpose::HoldingOff,
    )
    .unwrap();
    let mut ax = next.seat("ax").unwrap();
    assert_eq!(ax.view().own_plot, None);
    assert_eq!(ax.submit(original), Err(secrets::Error::StaleRevision));
    plot(&mut next, 1, Infantry);
    plot(&mut next, 0, Gun);
    assert_eq!(next.settle().unwrap().map(|a| a.actual_points), [10, 5]);
    // 26 misses on Gun 9–10 but still holds off one non-Gun battalion.
    // 42 pins Infantry at 5–6. Charges are independent of the hit.
    let second = next.resolve([[2, 6], [4, 2]]).unwrap();
    assert!(second.held_off);
    assert_eq!(
        second.shots.map(|s| (s.lost, s.pinned)),
        [(0, false), (0, true)]
    );
    let [a, b] = &forces;
    assert!(a.foot.pinned);
    assert!(!a.gun.pinned && !b.foot.pinned && !b.gun.pinned);
    assert_eq!(a.foot.toe, 7);
    assert_eq!(
        (
            a.foot.allowance.spent_half_cp(),
            a.foot.allowance.cohesion()
        ),
        (24, -2)
    );
    assert_eq!(a.gun.allowance.spent_half_cp(), 20);
    assert_eq!(
        (
            b.foot.allowance.spent_half_cp(),
            b.gun.allowance.spent_half_cp()
        ),
        (12, 12)
    );
    for (f, id, ammo) in [(a, "01", 0), (b, "02", 4)] {
        let s = f.supply.as_ref().unwrap();
        assert_eq!((s.id.as_str(), s.unit.ammo, s.unit.fuel), (id, ammo, 4));
    }
}

#[test]
fn costs_follow_phasing_and_a_destroyed_last_gun_fires_before_removal() {
    let run = |phasing, sequence: [usize; 2]| {
        let mut clock = start(phasing);
        let mut forces = units();
        forces[1].gun.toe = 1;
        for (i, side) in [Axis, Commonwealth].into_iter().enumerate() {
            let supply = &mut forces[i].supply.as_mut().unwrap().unit;
            supply.ammo = if side == phasing { 4 } else { 2 };
            supply.fuel = 0;
        }
        let mut game =
            Barrage::open(&mut clock, ACTORS, &mut forces, local(), Purpose::Ordinary).unwrap();
        for i in sequence {
            plot(&mut game, i, Gun);
        }
        assert_eq!(game.settle().unwrap().map(|a| a.actual_points), [12, 2]);
        let done = game.resolve([[6, 6], [6, 2]]).unwrap();
        assert!(!done.held_off);
        assert_eq!(done.shots.map(|s| s.lost), [1, 1]);
        assert_eq!((forces[0].gun.toe, forces[1].gun.toe), (5, 0));
        for (i, side) in [Axis, Commonwealth].into_iter().enumerate() {
            let cost = if side == phasing { 10 } else { 6 };
            assert!(forces[i].supply.is_none());
            assert_eq!(forces[i].gun.allowance.spent_half_cp(), cost);
            assert_eq!(forces[i].foot.allowance.spent_half_cp(), cost);
        }
        (forces, done)
    };
    for side in [Axis, Commonwealth] {
        assert_eq!(run(side, [0, 1]), run(side, [1, 0]));
    }
}

#[test]
fn neither_plot_nor_supply_nor_target_identity_is_an_opponent_oracle() {
    let projection = |secret_toe, ammo, aim| {
        let mut clock = start(Commonwealth);
        let mut forces = units();
        forces[0].gun.toe = secret_toe;
        forces[0].gun.id = format!("battery-{secret_toe}");
        forces[0].supply.as_mut().unwrap().unit.ammo = ammo;
        let mut game =
            Barrage::open(&mut clock, ACTORS, &mut forces, local(), Purpose::Ordinary).unwrap();
        assert!(matches!(
            game.seat("?"),
            Err(Error::Plot(secrets::Error::WrongSeat))
        ));
        let before = game.seat("cw").unwrap().view();
        let submitted = plot(&mut game, 0, aim);
        assert_eq!(
            game.seat("ax").unwrap().submit(submitted),
            Err(secrets::Error::AlreadyPlotted)
        );
        assert_eq!(game.settle(), Err(Error::Plot(secrets::Error::MissingPlot)));
        assert_eq!(game.resolve([[1, 1]; 2]), Err(Error::WrongWindow));
        let mut cw = game.seat("cw").unwrap();
        assert_eq!(cw.submit(submitted), Err(secrets::Error::InvalidTarget));
        assert_eq!(cw.view(), before);
        before
    };
    assert_eq!(projection(6, 8, Gun), projection(1, 2, Infantry));
}

#[test]
fn shortage_at_either_origin_never_charges_the_other_or_moves_the_clock() {
    for phasing in [Axis, Commonwealth] {
        for (i, side) in [Axis, Commonwealth].into_iter().enumerate() {
            let mut clock = start(phasing);
            let mut forces = units();
            forces[i].supply.as_mut().unwrap().unit.ammo = if side == phasing { 3 } else { 1 };
            let before = (clock, forces.clone());
            assert!(matches!(
                Barrage::open(&mut clock, ACTORS, &mut forces, local(), Purpose::Ordinary),
                Err(Error::ShortAmmo)
            ));
            assert_eq!((clock, forces), before);
        }
    }
}

#[test]
fn invalid_second_roll_or_incomplete_exchange_does_not_publish_any_debit() {
    for complete in [true, false] {
        let mut clock = start(Axis);
        let mut forces = units();
        let before = (clock, forces.clone());
        {
            let mut game =
                Barrage::open(&mut clock, ACTORS, &mut forces, local(), Purpose::Ordinary).unwrap();
            plot(&mut game, 0, Gun);
            if complete {
                plot(&mut game, 1, Infantry);
                game.settle().unwrap();
                assert_eq!(
                    game.resolve([[6, 6], [1, 0]]),
                    Err(Error::Fire(fire::Error::InvalidDie))
                );
                assert_eq!(
                    game.resolve([[7, 1], [6, 6]]),
                    Err(Error::Fire(fire::Error::InvalidDie))
                );
            }
            for (i, actor) in ACTORS.into_iter().enumerate() {
                assert_eq!(game.seat(actor).unwrap().view().own, before.1[i]);
            }
        }
        assert_eq!((clock, forces), before);
    }
}

#[test]
fn trace_is_from_the_gun_to_one_real_source_within_half_cpa() {
    let mut clock = start(Commonwealth);
    let mut forces = units();
    // 12 CPA permits three Clear entries at 2 CP each. No passage through
    // the enemy hex and no skipping intermediate cells on a certified trace.
    forces[1].gun.allowance = Allowance::new(1, 12, 0).unwrap();
    for (trace, valid) in [
        (&["B1221", "B1222", "B1223", "B1224"][..], true),
        (&["B1221", "B1222", "B1223", "B1224", "B1225"], false),
        (&["B1221", "B1220", "B1219"], false),
        (&["B1221", "B1223"], false),
    ] {
        forces[1].supply.as_mut().unwrap().unit.hex = trace.last().unwrap().to_string();
        let before = forces.clone();
        let mut cert = local();
        cert[1].trace = trace;
        assert_eq!(
            Barrage::open(&mut clock, ACTORS, &mut forces, cert, Purpose::Ordinary).is_ok(),
            valid
        );
        assert_eq!(forces, before);
    }
}

#[test]
fn unsupported_setup_and_impossible_cp_cost_stop_before_commitment() {
    let mut clock = start(Axis);
    for (case, error) in [
        (0, Error::Supply),
        (1, Error::Unsupported),
        (2, Error::Cost(allowance::Error::Disorganized)),
        (3, Error::Unsupported),
        (4, Error::Unsupported),
        (5, Error::Unsupported),
        (6, Error::Plot(secrets::Error::InvalidSetup)),
        (7, Error::Supply),
    ] {
        let mut forces = units();
        let mut cert = local();
        match case {
            0 => forces[1].supply = None,
            1 => cert[1].eligible = false,
            2 => forces[1].foot.allowance = Allowance::new(1, 10, -26).unwrap(),
            3 => forces[1].gun.pinned = true,
            4 => forces[0].hex = "B1225",
            5 => forces[0].foot.allowance = Allowance::new(2, 10, 0).unwrap(),
            6 => forces[1].gun.toe = 0,
            7 => forces[0].supply.as_mut().unwrap().unit.ammo = 41,
            _ => unreachable!(),
        }
        let before = forces.clone();
        assert_eq!(
            Barrage::open(&mut clock, ACTORS, &mut forces, cert, Purpose::Ordinary).err(),
            Some(error)
        );
        assert_eq!(forces, before);
    }
}
