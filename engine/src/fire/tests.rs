use super::*;
use secrets::{
    Class::{self, Armor, Gun, Infantry},
    Order,
};

fn target(hex: &'static str, class: Class) -> Target {
    Target {
        hex,
        class,
        number: "1",
    }
}

fn cell(class: Class, actual_points: u16, cover: Cover, dice: [u8; 2]) -> Shot {
    lookup(
        Announcement {
            firing_side: Side::Axis,
            target: target("A", class),
            actual_points,
        },
        cover,
        dice,
    )
    .unwrap()
}

#[test]
fn lookup_rejects_zero_points_and_malformed_pairs_even_off_the_chart() {
    let mut announcement = Announcement {
        firing_side: Side::Commonwealth,
        target: target("C", Infantry),
        actual_points: 0,
    };
    assert_eq!(
        lookup(announcement, Cover::Clear, [1, 1]),
        Err(Error::NoStrength)
    );
    announcement.actual_points = 1;
    for pair in [[0, 6], [7, 1], [6, 0], [1, 7]] {
        assert_eq!(
            lookup(announcement, Cover::Rough, pair),
            Err(Error::InvalidDie)
        );
    }
    let off = lookup(announcement, Cover::Rough, [6, 6]).unwrap();
    assert_eq!((off.announcement, off.column), (announcement, None));
}

#[test]
fn printed_runs_cover_every_ordered_pair_in_all_land_unit_columns() {
    // Independent run lengths counted from p097/lower-b.json, rows 1–10.
    // No effect, pin only, one TOE, two TOE, in printed order.
    for (class, runs) in [
        (
            Infantry,
            [
                [27, 9, 0, 0],
                [22, 14, 0, 0],
                [19, 16, 1, 0],
                [16, 18, 2, 0],
                [10, 21, 5, 0],
                [6, 16, 14, 0],
                [0, 17, 17, 2],
                [0, 14, 16, 6],
                [0, 13, 16, 7],
            ],
        ),
        (
            Armor,
            [
                [32, 4, 0, 0],
                [28, 8, 0, 0],
                [23, 13, 0, 0],
                [18, 18, 0, 0],
                [13, 23, 0, 0],
                [8, 28, 0, 0],
                [4, 29, 3, 0],
                [0, 32, 4, 0],
                [0, 28, 8, 0],
            ],
        ),
        (
            Gun,
            [
                [31, 0, 5, 0],
                [28, 0, 8, 0],
                [24, 0, 12, 0],
                [18, 0, 18, 0],
                [12, 0, 24, 0],
                [8, 0, 26, 2],
                [2, 0, 28, 6],
                [0, 0, 28, 8],
                [0, 0, 18, 18],
            ],
        ),
    ] {
        for (column, counts) in runs.into_iter().enumerate() {
            let lower = column as u16 * 2 + 1;
            let outcomes = [(0, false), (0, true), (1, class != Gun), (2, class != Gun)];
            let expected = outcomes
                .into_iter()
                .zip(counts)
                .flat_map(|(outcome, n)| std::iter::repeat_n(outcome, n));
            for (i, want) in expected.enumerate() {
                let dice = [1 + i as u8 / 6, 1 + i as u8 % 6];
                for strength in [lower, lower + 1] {
                    let shot = cell(class, strength, Cover::Clear, dice);
                    assert_eq!(
                        (shot.lost, shot.pinned),
                        want,
                        "{class:?} {strength} {dice:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn armor_keeps_rough_benefits_but_noncity_forts_give_it_no_barrage_shift() {
    // §8.37 note 12. At 11–12 Armor pins from 23, at 9–10 from
    // 32 and at 7–8 from 41. Only the fort benefit depends on city status.
    for level in [Level::One, Level::Two] {
        let clear = Cover::Fortified {
            rough: false,
            level,
        };
        let rough = Cover::Fortified { rough: true, level };
        let open = cell(Armor, 11, clear, [2, 3]);
        assert_eq!((open.column, open.pinned), (Some(11), true));
        let shielded = cell(Armor, 11, rough, [2, 3]);
        assert_eq!((shielded.column, shielded.pinned), (Some(9), false));
        assert!(cell(Armor, 11, rough, [3, 2]).pinned);
    }
}

#[test]
fn armor_receives_city_fortification_shift_and_level_three_pin_immunity() {
    let level_one = Cover::MajorCity(Level::One);
    let level_two = Cover::MajorCity(Level::Two);
    for (cover, lower, roll, pinned) in [
        (level_one, 9, [2, 3], false),
        (level_one, 9, [3, 2], true),
        (level_two, 7, [2, 3], false),
        (level_two, 7, [3, 2], false),
        (level_two, 7, [4, 1], true),
        (Cover::LevelThreeCity, 7, [4, 1], false),
    ] {
        let shot = cell(Armor, 11, cover, roll);
        assert_eq!((shot.column, shot.pinned), (Some(lower), pinned));
    }
}

#[test]
fn best_defense_only_off_table_and_level_three_immunity() {
    use Cover::*;
    // §12.33, twelve points vs a fortified gun shifts to 7–8. Rough
    // plus level two remains there, not 5–6. 41 is the first one-loss cell.
    for rough in [false, true] {
        let fort = Fortified {
            rough,
            level: Level::Two,
        };
        let shot = cell(Gun, 12, fort, [4, 1]);
        assert_eq!((shot.column, shot.lost), (Some(7), 1));
    }
    let miss = cell(Infantry, 2, Rough, [6, 6]);
    assert_eq!((miss.column, miss.pinned, miss.lost), (None, false, 0));
    let shifted = cell(Gun, u16::MAX, Mountain, [6, 1]);
    assert_eq!((shifted.column, shifted.lost), (Some(13), 2));
    let city = cell(Infantry, 9, LevelThreeCity, [6, 6]);
    assert_eq!((city.column, city.lost, city.pinned), (Some(5), 1, false));
}

fn unit(id: &str, class: Class, toe: u8, barrage_rating: Option<u8>) -> Unit {
    Unit {
        id: id.into(),
        class,
        toe,
        barrage_rating,
    }
}

fn hex(counter: &str, cover: Cover, dump: u32, units: Vec<Unit>) -> Hex {
    Hex {
        stack: Stack {
            counter: counter.into(),
            units,
        },
        cover,
        dump,
    }
}

// p.25 strengths, German Forward 6+4 ×9, Commonwealth Back 6 ×8.
// Variant without trucks, infantry dismounted, selected targets only.
fn example() -> [Hex; 3] {
    [
        hex(
            "Brigade",
            Cover::Rough,
            25,
            vec![
                unit("Stuarts", Armor, 8, None),
                unit("25-pounders", Gun, 6, Some(8)),
            ],
        ),
        hex(
            "Kampfgruppe",
            Cover::Clear,
            24,
            vec![
                unit("Infantry I", Infantry, 7, None),
                unit("Infantry II", Infantry, 7, None),
                unit("105mm regiment", Gun, 6, Some(9)),
            ],
        ),
        hex(
            "Group C",
            Cover::Clear,
            18,
            vec![unit("105mm battery", Gun, 4, Some(9))],
        ),
    ]
}

fn open([a, b, c]: [Hex; 3]) -> Result<Barrage, Error> {
    Barrage::new("ax", "cw", a, b, c)
}

fn submit(game: &mut Barrage, actor: &str, target: Target) {
    game.seat(actor)
        .unwrap()
        .submit(Order {
            expected_revision: 1,
            target,
        })
        .unwrap();
}

fn ready(hexes: [Hex; 3], targets: [Target; 2], reverse: bool) -> Barrage {
    let mut game = open(hexes).unwrap();
    game.declare_origins().unwrap();
    let mut orders = [("ax", targets[0]), ("cw", targets[1])];
    if reverse {
        orders.reverse();
    }
    for (actor, aim) in orders {
        submit(&mut game, actor, aim);
    }
    let pair = game.settle().unwrap();
    for actor in ["ax", "cw"] {
        assert_eq!(game.seat(actor).unwrap().view().announcements, Some(pair));
    }
    game
}

#[test]
fn p25_chart_disagreements_use_ordered_dice_and_only_pin_the_blind_target() {
    let aims = [target("A", Armor), target("B", Infantry)];
    let mut game = ready(example(), aims, false);
    let [a, b] = game.resolve([[2, 5], [6, 1]]).unwrap();
    assert_eq!(
        (a.announcement.actual_points, a.column, a.pinned, a.lost),
        (9, Some(7), false, 0)
    );
    assert_eq!(
        (b.announcement.actual_points, b.column, b.pinned, b.lost),
        (5, Some(5), true, 0)
    );
    assert_eq!(game.report("ax").unwrap().pinned, [aims[1]]);
    assert!(game.report("cw").unwrap().pinned.is_empty());
    assert_eq!(
        game.report("other"),
        Err(Error::Declaration(secrets::Error::WrongSeat))
    );
    assert!(matches!(game.seat("cw"), Err(Error::WrongPhase)));
    let mut reversed = ready(example(), aims, true);
    let [a, b] = reversed.resolve([[5, 2], [1, 6]]).unwrap();
    assert!(a.pinned);
    assert!(!b.pinned);
}

#[test]
fn last_gun_still_fires_and_pays_in_either_submission_order() {
    // Opposed-land.md. One surviving 25-pounder has 8 Raw = 1 Actual.
    // German fire kills it, but its own 62 still takes one 105mm point.
    let run = |reverse| {
        let mut hexes = example();
        hexes[0].stack.units[1].toe = 1;
        hexes[0].dump = 4;
        let mut game = ready(hexes, [target("A", Gun), target("C", Gun)], reverse);
        let shots = game.resolve([[4, 1], [6, 2]]).unwrap();
        assert_eq!(shots.map(|s| s.announcement.actual_points), [9, 1]);
        assert_eq!(shots.map(|s| (s.lost, s.pinned)), [(1, false); 2]);
        let reports = ["ax", "cw"].map(|id| game.report(id).unwrap().clone());
        let [ax, cw] = &reports;
        assert_eq!(cw.ammo.stocks["A"].points, 0);
        assert!(cw.ammo.toes.is_empty());
        assert_eq!(ax.ammo.stocks["B"].points, 0);
        assert_eq!(ax.ammo.stocks["C"].points, 2);
        assert_eq!(ax.ammo.toes.len(), 9);
        for (report, id, left) in [
            (cw, "25-pounders", 0),
            (ax, "105mm battery", 3),
            (ax, "105mm regiment", 6),
        ] {
            assert_eq!(
                report
                    .units
                    .iter()
                    .find(|(_, unit)| unit.id == id)
                    .unwrap()
                    .1
                    .toe,
                left
            );
        }
        assert_eq!(game.resolve([[1, 1]; 2]), Err(Error::WrongPhase));
        assert_eq!(game.report("ax").unwrap(), ax);
        assert_eq!(game.report("cw").unwrap(), cw);
        (shots, reports)
    };
    assert_eq!(run(false), run(true));
}

#[test]
fn pre_loss_eleventh_point_preserves_return_hit_and_full_ammo_cost() {
    // land-engagement.md, first-window chart cases only. Use this module's
    // B+C pooling and detailed §50.2, not the hand case's §32 supply mode.
    let mut hexes = example();
    hexes[0].cover = Cover::Clear;
    hexes[0].stack.units[1].barrage_rating = Some(18);
    hexes[1].stack.units[2].barrage_rating = Some(12); // 72 + 36 = 108 Raw
    let mut game = ready(hexes, [target("A", Gun), target("B", Gun)], false);
    let shots = game.resolve([[6, 5], [2, 3]]).unwrap();
    assert_eq!(shots.map(|s| s.announcement.actual_points), [11, 11]);
    assert_eq!(shots.map(|s| s.lost), [2, 1]);
    let cw = game.report("cw").unwrap();
    assert_eq!((cw.ammo.stocks["A"].points, cw.ammo.toes.len()), (1, 4));
    assert_eq!(cw.units[1].1.toe, 4);
    assert_eq!(game.report("ax").unwrap().ammo.toes.len(), 9);
}

#[test]
fn both_plots_required_and_no_private_state_released_on_failed_resolution() {
    use secrets::Error::{MissingPlot, WrongPhase};
    let mut game = open(example()).unwrap();
    let initial = game.reserved.clone();
    assert_eq!(game.settle(), Err(Error::Declaration(WrongPhase)));
    game.declare_origins().unwrap();
    assert_eq!(game.settle(), Err(Error::Declaration(MissingPlot)));
    let before = game.seat("cw").unwrap().view();
    submit(&mut game, "ax", target("A", Gun));
    assert_eq!(game.settle(), Err(Error::Declaration(MissingPlot)));
    assert_eq!(game.resolve([[6, 6]; 2]), Err(Error::WrongPhase));
    assert_eq!(game.seat("cw").unwrap().view(), before);
    submit(&mut game, "cw", target("B", Infantry));
    let pair = game.settle().unwrap();
    for dice in [[[6, 6], [0, 1]], [[1, 7], [1, 1]]] {
        assert_eq!(game.resolve(dice), Err(Error::InvalidDie));
        assert_eq!(game.reserved, initial);
        assert_eq!(game.report("cw"), Err(Error::WrongPhase));
        assert_eq!(game.seat("ax").unwrap().view().announcements, Some(pair));
    }
    let shots = game.resolve([[6, 6]; 2]).unwrap();
    assert!(shots[1].pinned);
    assert_eq!(shots[1].lost, 1);
    let ax = game.report("ax").unwrap();
    assert_eq!(ax.pinned, [target("B", Infantry)]);
    assert_eq!(
        ax.units
            .iter()
            .filter(|(_, u)| u.class == Infantry)
            .map(|(_, u)| u.toe)
            .collect::<Vec<_>>(),
        [6, 7]
    );
}

#[test]
fn each_firing_origin_must_fund_its_own_whole_precommitment() {
    for (index, short) in [(0, 23), (1, 23), (2, 15)] {
        let mut hexes = example();
        hexes[index].dump = short;
        assert!(matches!(
            open(hexes),
            Err(Error::Ammo(ammo::Error::Insufficient))
        ));
    }
}

#[test]
fn coordinated_sub_five_raw_fire_pools_once_even_when_the_shift_negates_it() {
    let mut hexes = example();
    for (i, j) in [(1, 2), (2, 0)] {
        let gun = &mut hexes[i].stack.units[j];
        gun.toe = 1;
        gun.barrage_rating = Some(4);
    }
    let mut game = ready(hexes, [target("A", Armor), target("B", Gun)], false);
    let [axis, _] = game.resolve([[6, 6], [1, 1]]).unwrap();
    assert_eq!(
        (
            axis.announcement.actual_points,
            axis.column,
            axis.lost,
            axis.pinned
        ),
        (1, None, 0, false)
    );
    let stocks = &game.report("ax").unwrap().ammo.stocks;
    assert_eq!((stocks["B"].points, stocks["C"].points), (20, 14));
}

#[test]
fn nominal_two_toe_loss_stays_on_one_target_and_never_pins_a_destroyed_unit() {
    let mut hexes = example();
    let gun = &mut hexes[0].stack.units[1];
    gun.toe = 10;
    gun.barrage_rating = Some(18);
    hexes[0].dump = 40;
    hexes[1].stack.units[0].toe = 1;
    let mut game = ready(hexes, [target("A", Gun), target("B", Infantry)], false);
    let [_, shot] = game.resolve([[1, 1], [6, 6]]).unwrap();
    let raw = lookup(shot.announcement, Cover::Clear, shot.dice).unwrap();
    assert_eq!((raw.lost, raw.pinned), (2, true));
    assert_eq!((shot.lost, shot.pinned), (1, false));
    let report = game.report("ax").unwrap();
    assert!(report.pinned.is_empty());
    for (number, toe) in [("1", 0), ("2", 7)] {
        let id = Target {
            hex: "B",
            class: Infantry,
            number,
        };
        assert_eq!(
            report.units.iter().find(|(t, _)| *t == id).unwrap().1.toe,
            toe
        );
    }
}
