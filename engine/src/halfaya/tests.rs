use super::*;
use Side::{Axis, Commonwealth};

// Geography evidence in fixtures/geography.md. No actual §60 deployment.
// All test grants cover a synthetic empty window, not 1940 stack positions.
const MIXED: &[&str] = &["C4020", "C4120", "C4019", "C4119"];

fn setup(origin: &str) -> Setup {
    let occupancy: Vec<_> = (37..=41)
        .flat_map(|r| (18..=22).map(move |c| format!("C{r}{c}")))
        .filter(|id| supported(id))
        .collect();
    Setup {
        owner: Axis,
        origin: origin.into(),
        mobile: 8,
        bar: Vehicle::TankNeutral,
        limit_half_cp: 30,
        supply: Some(SupplyUnit {
            hex: origin.into(),
            ammo: 40,
            fuel: 60,
        }),
        window: Window {
            eligible: true,
            traffic: occupancy.clone(),
            occupancy,
        },
        dice: Some([6, 3]),
    }
}

fn order<'a>(path: &'a [&'a str]) -> Move<'a> {
    Move {
        expected_revision: 0,
        path,
    }
}

fn reject(host: &mut Halfaya, path: &[&str], error: Error) {
    let before = host.view(Axis).unwrap();
    assert_eq!(host.submit(Axis, order(path)), Err(error));
    assert_eq!(host.view(Axis).unwrap(), before);
    assert!(host.audit().attempts.last().unwrap().check.is_none());
}

#[test]
fn single_road_and_track_only_use_exact_half_units_and_no_draw() {
    for (path, cp, bp) in [
        (["C4120", "C4020"], 1, 1),
        (["C4020", "C4120"], 1, 1),
        (["C3721", "C3821"], 2, 4),
        (["C4119", "C4019"], 2, 4),
        (["C4019", "C4020"], 2, 4),
        (["C4020", "C4019"], 2, 4),
    ] {
        let mut s = setup(path[0]);
        s.dice = None;
        s.bar = Vehicle::TankRightOne;
        s.limit_half_cp = cp;
        s.supply.as_mut().unwrap().ammo = 0;
        s.supply.as_mut().unwrap().fuel = 2;
        let mut host = Halfaya::new(s).unwrap();
        let moved = host.submit(Axis, order(&path)).unwrap();
        assert_eq!(
            moved.cost,
            EntryCost {
                half_cp: cp,
                half_bp: bp
            }
        );
        assert_eq!(moved.spent_fp, 2);
        assert_eq!(moved.after.supply, None);
        assert_eq!(moved.after.hex, path[1]);
        assert_eq!(
            moved.after.allowance.remaining_half_cp(),
            30 - u32::from(cp)
        );
        assert_eq!(moved.after.budget_half_cp, 0);
        assert_eq!(moved.after.tank.cumulative_half_bp, bp);
        assert_eq!(moved.after.tank.mobile, 8);
        assert!(host.audit().attempts[0].check.is_none());
    }
}

#[test]
fn mixed_half_road_clear_track_preserve_bp_and_shift_only_the_lookup() {
    // ½ + 2 + 1 CP. ½ + 4 + 2 BP. §21.38 roll 63 is 10% in
    // column one and 25% in column two. Round eight points' losses up.
    assert_eq!(
        quote(MIXED),
        Ok(EntryCost {
            half_cp: 7,
            half_bp: 13
        })
    );
    for (bar, column, raw_percent, lost) in [
        (Vehicle::TankNeutral, 1, 10, 1),
        (Vehicle::TankRightOne, 2, 25, 2),
    ] {
        let mut s = setup(MIXED[0]);
        s.bar = bar;
        let mut host = Halfaya::new(s).unwrap();
        let moved = host.submit(Axis, order(MIXED)).unwrap();
        assert_eq!(moved.cost, quote(MIXED).unwrap());
        assert_eq!(moved.after.hex, "C4119");
        assert_eq!(moved.after.allowance.spent_half_cp(), 7);
        assert_eq!(
            moved.after.tank,
            Tank {
                cumulative_half_bp: 13,
                mobile: 8 - lost,
                broken: lost
            }
        );
        assert_eq!(
            moved.after.supply,
            Some(SupplyUnit {
                hex: "C4020".into(),
                ammo: 40,
                fuel: 58
            })
        );
        assert_eq!(
            host.audit().attempts[0].check,
            Some(Check {
                column,
                dice: [6, 3],
                raw_percent
            })
        );
        reject(&mut host, MIXED, Error::Closed);
    }
}

#[test]
fn no_partial_debit_through_unpriced_or_nonadjacent_crossings() {
    let mut host = Halfaya::new(setup("C3918")).unwrap();
    for exit in ["C3921", "C4019", "C4020"] {
        let path = ["C3918", "C3919", "C3920", exit];
        assert_eq!(quote(&path), Err(Error::Unpriced));
        reject(&mut host, &path, Error::Unpriced);
    }
    for (origin, exit) in [("C4020", "C4121"), ("C3821", "C3922"), ("C3721", "C3620")] {
        let mut other = Halfaya::new(setup(origin)).unwrap();
        reject(&mut other, &[origin, exit], Error::Unpriced);
    }
    // The connected track never licenses the separate C3920 branch.
    for (a, b) in [("C4019", "C4020"), ("C4020", "C4019")] {
        let mut other = Halfaya::new(setup(a)).unwrap();
        reject(&mut other, &[a, b, "C3920"], Error::Unpriced);
    }
    reject(&mut host, &["C3918", "C3920"], Error::InvalidPath);
    reject(&mut host, &["C3918", "bogus"], Error::InvalidPath);
    reject(&mut host, &["C3918"], Error::InvalidPath);
    reject(
        &mut host,
        &["C3918"; MAX_PATH_HEXES + 1],
        Error::InvalidPath,
    );
    assert_eq!(quote(&["B1219", "B1220"]), Err(Error::InvalidPath));
    let receipt = host
        .submit(Axis, order(&["C3918", "C3919", "C3920"]))
        .unwrap();
    assert_eq!(
        receipt.cost,
        EntryCost {
            half_cp: 6,
            half_bp: 12
        }
    );
}

#[test]
fn public_price_does_not_grant_the_slot_occupancy_or_traffic() {
    let mut s = setup(MIXED[0]);
    s.window.eligible = false;
    assert!(matches!(Halfaya::new(s), Err(Error::InvalidSetup)));
    for id in MIXED {
        let mut s = setup(MIXED[0]);
        s.window.traffic.retain(|cell| cell != id);
        reject(&mut Halfaya::new(s).unwrap(), MIXED, Error::NotCleared);
    }
    for id in &MIXED[1..] {
        let mut s = setup(MIXED[0]);
        s.window.occupancy.retain(|cell| cell != id);
        reject(&mut Halfaya::new(s).unwrap(), MIXED, Error::NotCleared);
    }
    let mut s = setup("C3918");
    s.window.traffic.clear();
    let mut host = Halfaya::new(s).unwrap();
    let clear = host.submit(Axis, order(&["C3918", "C3919"])).unwrap();
    assert_eq!(
        clear.cost,
        EntryCost {
            half_cp: 4,
            half_bp: 8
        }
    );
}

#[test]
fn host_caps_authority_store_and_check_fail_before_committing() {
    for failure in [Error::InsufficientSupply, Error::OverBudget, Error::Referee] {
        let mut s = setup(MIXED[0]);
        match failure {
            Error::InsufficientSupply => s.supply.as_mut().unwrap().fuel = 1,
            Error::OverBudget => s.limit_half_cp = 6,
            Error::Referee => s.dice = None,
            _ => unreachable!(),
        }
        reject(&mut Halfaya::new(s).unwrap(), MIXED, failure);
    }
    let mut s = setup(MIXED[0]);
    s.supply = None;
    reject(
        &mut Halfaya::new(s).unwrap(),
        MIXED,
        Error::InsufficientSupply,
    );
    let mut s = setup(MIXED[0]);
    s.dice = Some([1, 7]);
    reject(&mut Halfaya::new(s).unwrap(), MIXED, Error::Referee);
    for (hex, ammo, fuel) in [
        ("C4020", 41, 2),
        ("C4020", 0, 61),
        ("C4020", 0, 0),
        ("C4120", 0, 2),
    ] {
        let mut s = setup(MIXED[0]);
        s.supply = Some(SupplyUnit {
            hex: hex.into(),
            ammo,
            fuel,
        });
        assert!(matches!(Halfaya::new(s), Err(Error::InvalidSetup)));
    }
    let mut s = setup(MIXED[0]);
    s.limit_half_cp = 31;
    assert!(matches!(Halfaya::new(s), Err(Error::InvalidSetup)));
    let mut s = setup(MIXED[0]);
    s.bar = Vehicle::Trucks;
    assert!(matches!(Halfaya::new(s), Err(Error::InvalidSetup)));
}

#[test]
fn unaffordable_orders_do_not_disclose_private_blockers() {
    for clear in [true, false] {
        let mut s = setup(MIXED[0]);
        if !clear {
            s.window.occupancy = vec![s.origin.clone()];
            s.window.traffic.clear();
        }
        s.limit_half_cp = 6;
        reject(
            &mut Halfaya::new(s.clone()).unwrap(),
            MIXED,
            Error::OverBudget,
        );
        s.limit_half_cp = 7;
        s.supply = None;
        reject(
            &mut Halfaya::new(s).unwrap(),
            MIXED,
            Error::InsufficientSupply,
        );
    }
}

#[test]
fn owner_only_and_replay_covers_failed_orders_window_and_draw() {
    let setup = setup(MIXED[0]);
    let mut host = Halfaya::new(setup.clone()).unwrap();
    let before = host.view(Axis).unwrap();
    assert_eq!(host.view(Commonwealth), Err(Error::WrongSeat));
    assert_eq!(
        host.submit(Commonwealth, order(MIXED)),
        Err(Error::WrongSeat)
    );
    assert_eq!(
        host.submit(
            Axis,
            Move {
                expected_revision: 1,
                path: MIXED
            }
        ),
        Err(Error::Stale)
    );
    reject(&mut host, &MIXED[1..], Error::WrongOrigin);
    assert_eq!(host.view(Axis).unwrap(), before);
    let receipt = host.submit(Axis, order(MIXED)).unwrap();
    reject(&mut host, MIXED, Error::Closed);
    let replayed = Halfaya::replay(setup.clone(), host.audit()).unwrap();
    assert_eq!(replayed.audit(), host.audit());
    assert_eq!(replayed.view(Axis).unwrap(), receipt.after);
    let mut changed = host.audit().clone();
    changed.attempts[3].check.as_mut().unwrap().dice = [1, 1];
    assert_eq!(Halfaya::replay(setup.clone(), &changed).err(), Some(4));
    let mut changed = host.audit().clone();
    changed.setup.window.traffic.clear();
    assert_eq!(Halfaya::replay(setup, &changed).err(), Some(0));
}
