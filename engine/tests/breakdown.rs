use cna_engine::breakdown::{Error, Stage, Vehicle::*, Weather::*};
use cna_engine::{movement, route::Board};

fn neutral(points: u32) -> Stage {
    Stage::new(TankNeutral, Normal, points).unwrap()
}

#[test]
fn printed_hot_trucks_and_crusaders_21_34() {
    for (vehicle, points, column, dice, expected) in
        [(Trucks, 30, 3, [3, 3], 3), (TankRightOne, 20, 6, [6, 1], 7)]
    {
        let stop = Stage::new(vehicle, Hot, points).unwrap().stop(70).unwrap();
        assert_eq!(stop.roll_column(), Some(column));
        let result = stop.resolve(Some(dice)).unwrap();
        assert_eq!(result.broken, expected);
        assert_eq!(result.next.mobile(), points - expected);
    }
}

#[test]
fn provisional_m13_example_21_23_and_21_26_with_both_ratings() {
    // §8.37 road twice, rough, ridge and clear. No dice printed for these stops.
    let path = [1, 1, 16, 4, 8];
    for (vehicle, column) in [(TankRightOne, 3), (TankRightTwo, 4)] {
        let first = Stage::new(vehicle, Normal, 10)
            .unwrap()
            .stop(path.iter().sum())
            .unwrap();
        assert_eq!(first.roll_column(), Some(column));
        let checked = first.resolve(Some([1, 1])).unwrap();
        assert_eq!(checked.broken, 0);
        assert_eq!(checked.next.half_bp(), 30);
        let second = checked.next.stop(4).unwrap();
        assert_eq!(second.roll_column(), None);
        let unchanged = second.resolve(None).unwrap().next;
        assert_eq!(unchanged.half_bp(), 34);
        let retreat = unchanged.stop(20).unwrap();
        assert_eq!(retreat.roll_column(), Some(column + 1));
        assert_eq!(retreat.resolve(Some([1, 1])).unwrap().next.half_bp(), 54);
    }
}

#[test]
fn printed_table_21_38_every_sequential_pair() {
    // Independently enumerate the printed ranges by rate across columns.
    // 60 points makes 33% and 1/3 agree after rounding.
    #[rustfmt::skip]
    let rows = [
        ( 0, [(11,66), (11,42), (11,32), (11,26), (11,23), (11,16), (11,14), ( 0, 0), ( 0, 0)]),
        ( 6, [( 0, 0), (43,64), (33,62), (31,55), (24,53), (21,46), (15,42), (11,33), (11,25)]),
        (15, [( 0, 0), (65,65), (63,64), (56,62), (54,61), (51,56), (43,54), (34,52), (26,43)]),
        (20, [( 0, 0), (66,66), (65,65), (63,65), (62,64), (61,63), (55,63), (53,62), (44,55)]),
        (30, [( 0, 0), ( 0, 0), (66,66), (66,66), (65,66), (64,65), (64,65), (63,64), (56,63)]),
        (45, [( 0, 0), ( 0, 0), ( 0, 0), ( 0, 0), ( 0, 0), (66,66), (66,66), (65,66), (64,66)]),
    ];
    for (column, half_bp) in [6, 8, 22, 42, 62, 82, 102, 122, 142]
        .into_iter()
        .enumerate()
    {
        let stop = neutral(60).stop(half_bp).unwrap();
        for a in 1..=6 {
            for b in 1..=6 {
                let roll = 10 * a + b;
                let expected: Vec<_> = rows
                    .iter()
                    .filter_map(|(loss, ranges)| {
                        let (lo, hi) = ranges[column];
                        (lo..=hi).contains(&roll).then_some(*loss)
                    })
                    .collect();
                let actual = stop.resolve((column != 0).then_some([a, b])).unwrap();
                assert_eq!(expected, [actual.broken], "column {column}, roll {roll}");
            }
        }
    }
}

#[test]
fn printed_threshold_half_points_adjustments_and_limits() {
    for half_bp in 0..=6 {
        assert_eq!(
            Stage::new(TankRightTwo, Hot, 1)
                .unwrap()
                .stop(half_bp)
                .unwrap()
                .roll_column(),
            None
        );
    }
    for column in 1..=7 {
        let end = 20 * u32::from(column);
        for offset in [0, 1, 2] {
            assert_eq!(
                neutral(1).stop(end + offset).unwrap().roll_column(),
                Some(column + u8::from(offset > 0))
            );
        }
    }
    for (vehicle, weather, half_bp, expected) in [
        (TankNeutral, Normal, 7, Some(1)),
        (TankLeftOne, Normal, 20, None),
        (TankLeftOne, Hot, 7, Some(1)),
        (Trucks, Normal, 40, None),
        (Trucks, Normal, 41, Some(1)),
        (Trucks, Hot, 21, Some(1)),
        (TankRightTwo, Hot, 7, Some(4)),
        (TankRightTwo, Hot, 121, Some(8)),
        (Trucks, Normal, u32::MAX, Some(6)),
    ] {
        assert_eq!(
            Stage::new(vehicle, weather, 1)
                .unwrap()
                .stop(half_bp)
                .unwrap()
                .roll_column(),
            expected
        );
    }
}

#[test]
fn structural_no_rounding_carry_and_only_one_roll_when_skipping_columns() {
    let stage = neutral(10).stop(5).unwrap().resolve(None).unwrap().next;
    let stage = stage.stop(1).unwrap().resolve(None).unwrap().next;
    let stage = stage.stop(1).unwrap().resolve(Some([6, 5])).unwrap().next;
    assert_eq!((stage.half_bp(), stage.mobile()), (7, 7));
    let stage = stage.stop(13).unwrap().resolve(None).unwrap().next;
    let jump = stage.stop(121).unwrap();
    assert_eq!(jump.roll_column(), Some(8));
    let last = jump.resolve(Some([6, 6])).unwrap();
    assert_eq!(last.broken, 6);
    assert_eq!(last.next.stop(60).unwrap().roll_column(), None);
}

#[test]
fn provisional_capped_repeat_and_third_disagreement_are_unresolved() {
    let capped = Stage::new(TankRightOne, Normal, 10)
        .unwrap()
        .stop(122)
        .unwrap()
        .resolve(Some([1, 1]))
        .unwrap()
        .next;
    assert_eq!(capped.stop(18).unwrap().roll_column(), None);
    assert_eq!(capped.stop(19), Err(Error::AmbiguousRepeatAtCap));
    for count in [100, u32::MAX] {
        assert_eq!(
            neutral(count).stop(8).unwrap().resolve(Some([6, 6])),
            Err(Error::AmbiguousThird)
        );
    }
    assert_eq!(
        neutral(99)
            .stop(8)
            .unwrap()
            .resolve(Some([6, 6]))
            .unwrap()
            .broken,
        33
    );
}

#[test]
fn printed_single_point_exception_and_structural_exact_large_losses() {
    for vehicle in [TankNeutral, Trucks] {
        let stop = Stage::new(vehicle, Normal, 1).unwrap().stop(142).unwrap();
        assert_eq!(stop.resolve(Some([2, 1])).unwrap().broken, 0);
        let loss = stop.resolve(Some([4, 3])).unwrap();
        assert_eq!(loss.broken, 1);
        assert_eq!(loss.next.stop(1), Err(Error::NoMobilePoints));
    }
    let stop = neutral(u32::MAX).stop(u32::MAX).unwrap();
    let loss = stop.resolve(Some([6, 6])).unwrap();
    assert_eq!(loss.broken, 3_221_225_472);
    assert_eq!(loss.next.stop(1), Err(Error::Overflow));
}

#[test]
fn structural_reject_invalid_inputs() {
    assert_eq!(Stage::new(Trucks, Normal, 0), Err(Error::NoMobilePoints));
    assert_eq!(
        neutral(1).stop(6).unwrap().resolve(Some([1, 1])),
        Err(Error::UnexpectedDice)
    );
    let stop = neutral(1).stop(7).unwrap();
    assert_eq!(stop.resolve(None), Err(Error::MissingDice));
    for bad in [0, 7, 255] {
        for dice in [[bad, 1], [6, bad]] {
            assert_eq!(stop.resolve(Some(dice)), Err(Error::InvalidDie));
        }
    }
}

#[test]
fn structural_clear_route_keeps_bp_separate_from_movement_cp() {
    let board = Board::example();
    let costs: Vec<_> = Board::example_path()
        .windows(2)
        .map(|edge| board.edge_cost(edge[0], edge[1]).unwrap())
        .collect();
    assert_eq!(movement::quote(&costs, 4, 1).unwrap().half_cp, 24);
    // §8.37 p. 70, clear at 4 BP per entry. Neutral BAR is a fixture choice.
    let stop = neutral(1).stop(costs.iter().map(|_| 8).sum()).unwrap();
    assert_eq!(stop.roll_column(), Some(3));
    let result = stop.resolve(Some([5, 6])).unwrap();
    assert_eq!((result.next.half_bp(), result.broken), (48, 1));
}
