//! PDF pp. 33–34, 45, 102, 181. First stop, one non-HQ tank, no enemy,
//! normal weather and neutral BAR. The §21.41 start-hex exception, trucks,
//! combat resolution, towing, repair and individual vehicle counts are outside
//! this fixture. Ordered dice and grouped fuel follow fixtures/movement-stop.md.
use cna_engine::protocol::{Move, Reject, RepairEntry, MAX_ID_BYTES};
use cna_engine::referee::{ReplayError, Scenario, StopRecord, StopReferee, StopScenario};

const OWNER: &str = "owner";
const PATH: [&str; 9] = [
    "B1219", "B1220", "B1221", "B1222", "B1223", "B1224", "B1225", "B1224", "B1223",
];

fn setup(dice: [u8; 2]) -> StopScenario {
    StopScenario::new(Scenario::example(OWNER).unwrap(), dice)
        .unwrap()
        .with_marker_id("016")
        .unwrap()
}

fn order(entries: usize) -> Move<'static> {
    Move {
        expected_revision: 0,
        path: &PATH[..=entries],
    }
}

// §21.38, first three playable columns, sequential d6 faces only.
// Each string is one first die, each character one second die.
// A=0%, B=10%, C=25%, D=33%, E=50%.
const CELLS: [[&str; 6]; 3] = [
    ["AAAAAA", "AAAAAA", "AAAAAA", "AABBBB", "BBBBBB", "BBBBCD"],
    ["AAAAAA", "AAAAAA", "AABBBB", "BBBBBB", "BBBBBB", "BBCCDE"],
    ["AAAAAA", "AAAAAA", "BBBBBB", "BBBBBB", "BBBBBC", "CCDDDE"],
];

#[test]
fn final_stop_places_only_actual_losses_across_all_252_cases() {
    let mut cases = 0;
    for (entries, col) in (1..=7).zip([1, 1, 2, 2, 2, 3, 3]) {
        for a in 1..=6 {
            for b in 1..=6 {
                let cell = CELLS[col - 1][a - 1].as_bytes()[b - 1];
                let percent = [0, 10, 25, 33, 50][usize::from(cell - b'A')];
                let lost = percent > 10;
                let dice = [a as u8, b as u8];
                let scenario = setup(dice);
                let mut game = StopReferee::new(scenario.clone());
                assert_eq!(game.repair(OWNER), Ok(None));
                assert_eq!(game.view(OWNER).unwrap().usable_half_cp(), 30);
                let receipt = game.submit(OWNER, order(entries)).unwrap();
                let view = game.view(OWNER).unwrap();
                let [record] = game.history() else {
                    panic!("expected one record")
                };
                assert_eq!(
                    (
                        record.dice,
                        record.draw_count,
                        record.column,
                        record.raw_percent
                    ),
                    (dice, 1, col as u8, percent)
                );
                let expected = lost.then(|| RepairEntry {
                    marker_id: "016".into(),
                    location: PATH[entries].into(),
                    vehicle_type: "Tank",
                    state: "Broken down",
                    broken_toe_points: 1,
                });
                assert_eq!(record.repair, expected);
                assert_eq!(game.repair(OWNER), Ok(expected.clone()));
                assert_eq!(game.repair("other"), Err(Reject::WrongSeat));
                assert_eq!(view.tank.broken, u32::from(lost));
                assert_eq!(view.tank.mobile, u32::from(!lost));
                assert_eq!(view.tank.barred_from_combat_by_breakdown(), lost);
                let balance = 30 - 4 * entries as u32;
                assert_eq!(view.movement.remaining_half_cp, balance);
                assert_eq!(receipt.movement.spent_half_cp + balance, 30);
                assert_eq!(view.usable_half_cp(), if lost { 0 } else { balance });
                assert_eq!(receipt.usable_half_cp(), view.usable_half_cp());
                assert!(view.movement.segment_closed);
                let restored = StopReferee::replay(scenario, game.history(), 1).unwrap();
                assert_eq!(restored.repair(OWNER), Ok(expected));
                assert_eq!(restored.view(OWNER), Ok(view));
                cases += 1;
            }
        }
    }
    assert_eq!(cases, 252);
}

#[test]
fn rejection_neither_places_nor_replaces_a_marker() {
    let mut game = StopReferee::new(setup([6, 6]));
    let initial = game.view(OWNER).unwrap();
    assert_eq!(game.repair("other"), Err(Reject::WrongSeat));
    for (actor, intent, reason) in [
        ("other", order(1), Reject::WrongSeat),
        (OWNER, order(8), Reject::OverBudget),
        (
            OWNER,
            Move {
                expected_revision: 1,
                ..order(2)
            },
            Reject::StaleRevision,
        ),
        (
            OWNER,
            Move {
                path: &["B1219", "B1220", "B1225"],
                ..order(1)
            },
            Reject::UnsupportedEdge,
        ),
    ] {
        assert_eq!(game.submit(actor, intent), Err(reason));
        assert_eq!(game.view(OWNER), Ok(initial.clone()));
        assert_eq!(game.repair(OWNER), Ok(None));
        assert!(game.history().is_empty());
    }
    game.submit(OWNER, order(7)).unwrap();
    let committed = game.history().to_owned();
    assert_eq!(game.submit(OWNER, order(7)), Err(Reject::StaleRevision));
    assert_eq!(
        game.submit(
            OWNER,
            Move {
                expected_revision: 1,
                ..order(1)
            }
        ),
        Err(Reject::SegmentClosed)
    );
    assert_eq!(game.history(), committed);
    assert_eq!(game.repair(OWNER).unwrap().unwrap().location, "B1224");
}

#[test]
fn host_number_is_exact_and_replay_verifies_each_fact() {
    let scenario = setup([6, 5]);
    for id in ["", "-1", " 1", "１", &"1".repeat(MAX_ID_BYTES + 1)] {
        assert!(scenario.clone().with_marker_id(id).is_err());
    }
    let mut game = StopReferee::new(scenario.clone());
    game.submit(OWNER, order(1)).unwrap();
    let mismatch = Some(ReplayError::OutcomeMismatch);
    assert_eq!(
        StopReferee::replay(
            scenario.clone().with_marker_id("16").unwrap(),
            game.history(),
            1
        )
        .err(),
        mismatch
    );
    let corruptions: &[fn(&mut StopRecord)] = &[
        |r| r.draw_count = 0,
        |r| r.draw_count = 2,
        |r| r.raw_percent = 33,
        |r| r.repair = None,
        |r| r.repair.as_mut().unwrap().marker_id = "16".into(),
        |r| r.repair.as_mut().unwrap().location = PATH[0].into(),
        |r| r.repair.as_mut().unwrap().vehicle_type = "Truck",
        |r| r.repair.as_mut().unwrap().state = "Repaired",
        |r| r.repair.as_mut().unwrap().broken_toe_points = 2,
    ];
    for corrupt in corruptions {
        let mut edited = game.history().to_owned();
        corrupt(&mut edited[0]);
        assert_eq!(
            StopReferee::replay(scenario.clone(), &edited, 1).err(),
            mismatch
        );
    }
    let safe = setup([6, 4]); // §21.35 ignored 10%, not a 0% cell.
    let mut intact = StopReferee::new(safe.clone());
    intact.submit(OWNER, order(1)).unwrap();
    let mut forged = intact.history().to_owned();
    forged[0].repair = game.repair(OWNER).unwrap();
    assert_eq!(StopReferee::replay(safe, &forged, 1).err(), mismatch);
}

#[test]
fn default_and_host_supplied_numbers_stay_local_to_the_scenario() {
    let default = StopScenario::new(Scenario::example(OWNER).unwrap(), [6, 5]).unwrap();
    let longest = "0".repeat(MAX_ID_BYTES - 1) + "1";
    for (setup, number) in [
        (default.clone(), "01"),
        (default.with_marker_id(&longest).unwrap(), longest.as_str()),
    ] {
        let mut game = StopReferee::new(setup);
        game.submit(OWNER, order(1)).unwrap();
        let mut copy = game.repair(OWNER).unwrap().unwrap();
        assert_eq!(copy.marker_id, number);
        copy.marker_id.clear();
        assert_eq!(game.repair(OWNER).unwrap().unwrap().marker_id, number);
    }
}
