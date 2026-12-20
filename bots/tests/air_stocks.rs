#[path = "../examples/air_stocks.rs"]
mod air_stocks;

use air_stocks::{choose, practice, Stop};
use cna_engine::{
    setup::{
        air_stocks::{AirStocks, Error, Order, View},
        Setup,
    },
    Side::{Axis, Commonwealth},
};

fn opening() -> AirStocks {
    AirStocks::opening(&Setup::opening().unwrap())
}

fn views(stocks: &mut AirStocks) -> [View; 2] {
    [Axis, Commonwealth].map(|side| stocks.seat(side).view().clone())
}

// Trusted host only. Reconstruct from the campaign opening and accepted
// commands alone, then check both private views including local revisions.
fn check_replay(stocks: &mut AirStocks) {
    let mut replay = AirStocks::replay(&Setup::opening().unwrap(), stocks.journal()).unwrap();
    assert_eq!(replay.journal(), stocks.journal());
    assert_eq!(views(&mut replay), views(stocks));
}

fn check_conservation(before: &View, after: &View) {
    assert_eq!(before.separate, after.separate);
    assert_eq!(before.unlimited, after.unlimited);
    assert!(before.dumps.keys().eq(after.dumps.keys()));
    for i in 0..4 {
        let total = |view: &View| {
            view.dumps.values().filter_map(|d| d.points[i]).sum::<u16>()
                + view.remaining[i].unwrap_or(0)
        };
        assert_eq!(total(before), total(after));
    }
}

#[test]
fn interleaved_splits_match_the_independent_opening_cases() {
    // engine/fixtures/air-stocks.md. Aim above the available balance at the
    // second site. Matruh also asks for more Stores than §54.13 allows.
    let cw = [
        ("D3714", [1080, 3150, 4100, 20]),
        ("C4131", [500, 800, 200, 50]),
    ];
    let axis = [
        ("C4507", [700, 350, 60, 25]),
        ("B5504", [700, 700, 100, 100]),
    ];
    let mut stocks = opening();
    let [axis_start, cw_start] = views(&mut stocks);
    assert_eq!(axis_start.remaining, [1200, 850, 100, 100].map(Some));
    assert_eq!(cw_start.remaining, [Some(200), Some(250), Some(50), None]);
    assert_eq!(
        cw_start.dumps["D3714"].points,
        [Some(1000), Some(3000), Some(4000), None]
    );
    assert_eq!(
        cw_start.dumps["C4131"].points,
        [Some(250), Some(500), Some(100), None]
    );
    for hex in ["C4507", "B5504"] {
        assert_eq!(axis_start.dumps[hex].points, [None; 4]);
    }

    for (side, goals, first) in [
        (Commonwealth, cw, [80, 150, 0, 0]),
        (Axis, axis, [700, 350, 60, 25]),
    ] {
        let enemy = stocks.seat(side.other()).view().clone();
        let mut seat = stocks.seat(side);
        let order = choose(seat.view(), &goals).unwrap();
        assert_eq!(order.points, first);
        assert_eq!(order.revision, 0);
        seat.allocate(order).unwrap();
        assert_eq!(stocks.seat(side.other()).view(), &enemy);
        check_replay(&mut stocks);
    }
    let [axis_mid, cw_mid] = views(&mut stocks);
    assert_eq!(axis_mid.remaining, [500, 500, 40, 75].map(Some));
    assert_eq!(axis_mid.dumps["C4507"].points, [700, 350, 60, 25].map(Some));
    assert_eq!(cw_mid.remaining, [Some(120), Some(100), Some(50), None]);
    assert_eq!(
        cw_mid.dumps["D3714"].points,
        [Some(1080), Some(3150), Some(4000), None]
    );

    for (side, goals, last) in [
        (Commonwealth, cw, [120, 100, 50, 0]),
        (Axis, axis, [500, 500, 40, 75]),
    ] {
        let enemy = stocks.seat(side.other()).view().clone();
        assert_eq!(practice(stocks.seat(side), &goals), Ok(Stop::PoolSpent));
        assert_eq!(stocks.journal().last().unwrap().1.points, last);
        assert_eq!(stocks.seat(side.other()).view(), &enemy);
        check_replay(&mut stocks);
    }
    let [axis_end, cw_end] = views(&mut stocks);
    assert_eq!(axis_end.remaining, [Some(0); 4]);
    assert_eq!(cw_end.remaining, [Some(0), Some(0), Some(0), None]);
    assert_eq!(axis_end.dumps["C4507"], axis_mid.dumps["C4507"]);
    assert_eq!(cw_end.dumps["D3714"], cw_mid.dumps["D3714"]);
    assert_eq!(axis_end.dumps["B5504"].points, [500, 500, 40, 75].map(Some));
    assert_eq!(
        cw_end.dumps["C4131"].points,
        [Some(370), Some(600), Some(150), None]
    );
    check_conservation(&axis_start, &axis_end);
    check_conservation(&cw_start, &cw_end);
    assert_eq!(stocks.journal().len(), 4);
}

#[test]
fn priorities_and_changed_targets_use_the_current_merged_stock() {
    // Hold the opening and first partial allocation fixed, then reverse
    // priorities. Raising a target requests just the difference at that hex.
    let top_up = ("D3231", [120, 100, 50, 0]);
    let other = ("D3416", [120, 100, 50, 0]);
    for (raised, next, final_stock) in [
        (
            [top_up, other],
            [20, 0, 30, 0],
            [[120, 150, 50], [80, 100, 0]],
        ),
        (
            [other, top_up],
            [100, 100, 30, 0],
            [[100, 150, 20], [100, 100, 30]],
        ),
    ] {
        let mut stocks = opening();
        let goals = [("E3433", [u16::MAX; 4]), ("D3231", [100, 150, 20, 1])];
        assert_eq!(
            practice(stocks.seat(Commonwealth), &goals),
            Ok(Stop::Abstained)
        );
        let seat = stocks.seat(Commonwealth);
        assert_eq!(choose(seat.view(), &goals), None);
        assert_eq!(seat.view().revision, 1);
        assert_eq!(practice(seat, &raised), Ok(Stop::PoolSpent));
        let after = stocks.seat(Commonwealth).view().clone();
        for (hex, [ammo, fuel, stores]) in ["D3231", "D3416"].into_iter().zip(final_stock) {
            assert_eq!(
                after.dumps[hex].points,
                [Some(ammo), Some(fuel), (stores > 0).then_some(stores), None]
            );
        }
        assert_eq!(stocks.journal()[1].1.points, next);
        let accepted = stocks.journal().to_vec();
        assert_eq!(
            practice(stocks.seat(Commonwealth), &raised),
            Ok(Stop::PoolSpent)
        );
        assert_eq!(stocks.seat(Commonwealth).view(), &after);
        assert_eq!(stocks.journal(), accepted);
        check_replay(&mut stocks);
    }
}

#[test]
fn every_supported_site_can_be_the_first_goal_including_hex_only_entries() {
    // §60.5 and the bounded control/eligibility decisions at c090922.
    let axis = [
        "A4130", "A4728", "A4829", "B5504", "B5526", "B5825", "C3019", "C4507",
    ];
    let cw = [
        "D3714", "E2132", "E2133", "E3512", "E3613", "E3714", "E3815", "C3926", "C4131", "D3227",
        "D3231", "D3323", "D3416", "D3418", "D3516", "D3520", "D3903", "E3007", "E3109",
    ];
    for (side, sites) in [(Axis, axis.as_slice()), (Commonwealth, cw.as_slice())] {
        for &hex in sites {
            let mut stocks = opening();
            let goals = [("C4119", [u16::MAX; 4]), (hex, [u16::MAX; 4])];
            let before = stocks.seat(side).view().clone();
            let enemy = stocks.seat(side.other()).view().clone();
            assert!(!enemy.dumps.contains_key(hex));
            assert_eq!(choose(&enemy, &goals), None);
            let matruh = hex == "D3714";
            let stop = if matruh {
                Stop::Abstained
            } else {
                Stop::PoolSpent
            };
            assert_eq!(practice(stocks.seat(side), &goals), Ok(stop));
            let after = stocks.seat(side).view().clone();
            assert_eq!(stocks.journal().len(), 1);
            assert_eq!(stocks.journal()[0].1.hex, hex);
            assert_eq!(choose(&after, &goals), None);
            if matruh {
                assert_eq!(after.dumps[hex].points[2], Some(4000));
                assert_eq!(after.remaining, [Some(0), Some(0), Some(50), None]);
            } else {
                assert_eq!(after.remaining, before.remaining.map(|n| n.map(|_| 0)));
            }
            check_conservation(&before, &after);
            assert_eq!(stocks.seat(side.other()).view(), &enemy);
            check_replay(&mut stocks);
        }
    }
}

#[test]
fn ineligible_goals_abstain_and_rejected_orders_preserve_both_views_and_journal() {
    let mut stocks = opening();
    // Axis strips remain disputed under §§36.2 and 60.34. E3433 is Abu
    // Seier, expressly off-map even with a grid address (§§59.52 and 60.5).
    for (side, sites) in [
        (Axis, ["C4807", "C0716", "C4119", "D3714", "missing"]),
        (
            Commonwealth,
            ["E3433", "E2212", "E3614", "C4507", "missing"],
        ),
    ] {
        let before = views(&mut stocks);
        for hex in sites {
            assert_eq!(
                practice(stocks.seat(side), &[(hex, [1; 4])]),
                Ok(Stop::Abstained)
            );
            let order = Order {
                revision: 0,
                hex: hex.into(),
                points: [1, 0, 0, 0],
            };
            assert_eq!(stocks.seat(side).allocate(order), Err(Error::Unavailable));
        }
        assert_eq!(views(&mut stocks), before);
        assert!(stocks.journal().is_empty());
    }

    let mut seat = stocks.seat(Commonwealth);
    let first = choose(seat.view(), &[("D3903", [20, 50, 20, 0])]).unwrap();
    seat.allocate(first.clone()).unwrap();
    let before = views(&mut stocks);
    let journal = stocks.journal().to_vec();
    assert_eq!(
        stocks.seat(Commonwealth).allocate(first.clone()),
        Err(Error::Stale)
    );
    for (hex, points) in [
        ("D3714", [1, 1, 1, 0]),
        ("D3903", [181, 1, 1, 0]),
        ("D3903", [1, 201, 1, 0]),
        ("D3903", [1, 1, 31, 0]),
        ("D3903", [1, 1, 1, 1]),
        ("D3903", [0; 4]),
    ] {
        let order = Order {
            revision: 1,
            hex: hex.into(),
            points,
        };
        assert_eq!(
            stocks.seat(Commonwealth).allocate(order),
            Err(Error::InvalidAmount)
        );
    }
    assert_eq!(views(&mut stocks), before);
    assert_eq!(stocks.journal(), journal);
    check_replay(&mut stocks);
    let duplicate = [(Commonwealth, first.clone()), (Commonwealth, first)];
    assert!(matches!(
        AirStocks::replay(&Setup::opening().unwrap(), &duplicate),
        Err(Error::Stale)
    ));
}
