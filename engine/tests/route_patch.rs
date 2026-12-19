use cna_engine::protocol::{Move, Reject};
use cna_engine::referee::{Referee, Scenario};
use cna_engine::route::Board;

// On p. 189 rows 11 and 13 are both shifted west half a cell from row 12.
// Each meets the middle row at its own column and the one immediately west.
// This oracle uses printed addresses, independent of the atlas axial offsets.
fn shared_side((a, i): (i32, i32), (b, j): (i32, i32)) -> bool {
    match (a, b) {
        _ if a == b => i.abs_diff(j) == 1,
        (12, 11 | 13) => j == i || j == i + 1,
        (11 | 13, 12) => i == j || i == j + 1,
        _ => false,
    }
}

#[test]
fn all_ordered_pairs_match_the_printed_grid() {
    let board = Board::route_patch();
    let cells: Vec<_> = (11..=13)
        .flat_map(|r| (19..=25).map(move |c| (r, c)))
        .collect();
    let mut directed = 0;
    for &(a, i) in &cells {
        let from = format!("B{a}{i}");
        assert!(board.contains(&from));
        for &(b, j) in &cells {
            let to = format!("B{b}{j}");
            let expected = shared_side((a, i), (b, j)).then_some(4);
            let cost = board.edge_cost(&from, &to);
            assert_eq!(cost, expected, "{from} to {to}");
            directed += usize::from(cost.is_some());
        }
    }
    assert_eq!(directed, 88);
}

#[test]
fn excludes_the_entire_rim_and_noncanonical_addresses() {
    let board = Board::route_patch();
    let check = |outside: &str| {
        assert!(!board.contains(outside), "{outside:?}");
        for r in 11..=13 {
            for c in 19..=25 {
                let inside = format!("B{r}{c}");
                assert_eq!(board.edge_cost(&inside, outside), None);
                assert_eq!(board.edge_cost(outside, &inside), None);
            }
        }
    };
    for r in 10..=14 {
        for c in 18..=26 {
            if r == 10 || r == 14 || c == 18 || c == 26 {
                check(&format!("B{r}{c}"));
            }
        }
    }
    for bad in [
        "",
        "B",
        "1119",
        "B111",
        "B01119",
        "B1119 ",
        " B1119",
        "B1119\0",
        "b1119",
        "A1119",
        "B１１１９",
        "é1119",
    ] {
        check(bad);
    }
}

#[test]
fn turns_across_three_rows_in_both_directions_and_replays() {
    let mut path = ["B1119", "B1219", "B1320", "B1321", "B1221", "B1122"];
    for _ in 0..2 {
        let setup = Scenario::new(Board::route_patch(), "01", path[0], 20, 12).unwrap();
        let mut referee = Referee::new(setup.clone());
        let receipt = referee
            .submit(
                "01",
                Move {
                    expected_revision: 0,
                    path: &path,
                },
            )
            .unwrap();
        assert_eq!(receipt.spent_half_cp, 20);
        assert_eq!(receipt.after.remaining_half_cp, 0);
        assert_eq!(receipt.after.hex, path[5]);
        let replay = Referee::replay(setup, referee.history(), 1).unwrap();
        assert_eq!(replay.view("01"), Ok(receipt.after));
        path.reverse();
    }
}

#[test]
fn bad_final_step_keeps_the_whole_order_uncommitted() {
    let setup = Scenario::new(Board::route_patch(), "01", "B1120", 20, 12).unwrap();
    let mut referee = Referee::new(setup);
    let before = referee.view("01").unwrap();
    for end in ["B1219", "B1218", "B1321", "B1219 "] {
        let path = ["B1120", "B1219", end];
        assert_eq!(
            referee.submit(
                "01",
                Move {
                    expected_revision: 0,
                    path: &path
                }
            ),
            Err(Reject::UnsupportedEdge)
        );
        assert_eq!(referee.view("01"), Ok(before.clone()));
        assert!(referee.history().is_empty());
    }
}
