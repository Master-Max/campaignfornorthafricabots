#[path = "../examples/route_patch.rs"]
mod host;

use cna_bots::{stop_status::StopStatus, Intent};
use cna_engine::{
    board::CampaignBoard,
    protocol::Reject,
    referee::{
        StopReferee,
        TankProfile::{A10Cruiser, ChurchillII, ValentineMkII},
    },
    route::Board,
};
use host::{setup, submit, CELLS, OWNER};

#[test]
fn public_graph_contains_only_reviewed_atlas_neighbors_in_cell_order() {
    let (_, patch) = setup(A10Cruiser, "B1219", 30, 6, [5, 4]);
    let atlas = CampaignBoard::atlas();
    let board = Board::route_patch();
    assert_eq!(patch.graph.keys().copied().collect::<Vec<_>>(), CELLS);
    assert_eq!(patch.graph.values().map(Vec::len).sum::<usize>(), 88);
    assert_eq!(atlas.adjacent("B1219", "B1218"), Ok(true));
    assert!(!patch.graph["B1219"].contains(&"B1218"));
    for (&from, edges) in &patch.graph {
        assert!(edges.len() <= 6);
        assert!(edges.windows(2).all(|pair| pair[0] < pair[1]));
        for &to in edges {
            assert_eq!(atlas.adjacent(from, to), Ok(true));
            assert_eq!(board.edge_cost(from, to), Some(4));
            assert!(patch.graph[to].contains(&from));
        }
    }
}

#[test]
fn restricted_copy_does_not_change_the_next_seats_tie_break_or_prices() {
    let (setup_a, mut first) = setup(A10Cruiser, "B1222", 30, 6, [5, 4]);
    let view = StopReferee::new(setup_a).view(OWNER).unwrap().movement;
    first.graph.remove("B1123");
    first.totals.truncate(1);
    assert_eq!(
        first.plan(&view, "B1124"),
        Intent::Move {
            expected_revision: 0,
            path: vec!["B1222", "B1223"]
        }
    );
    let (_, second) = setup(A10Cruiser, "B1222", 30, 6, [6, 6]);
    assert_eq!(
        second.plan(&view, "B1124"),
        Intent::Move {
            expected_revision: 0,
            path: vec!["B1222", "B1123", "B1124"]
        }
    );
}

// Independent p. 189 oracle: horizontal steps span two half-columns,
// diagonal steps one. Both outer rows sit half a column west of row 12.
fn distance(a: &str, b: &str) -> usize {
    let position = |hex: &str| {
        let row = hex[1..3].parse::<usize>().unwrap();
        let col = hex[3..].parse::<usize>().unwrap();
        (row, 2 * col + usize::from(row == 12))
    };
    let (r, x) = position(a);
    let (s, y) = position(b);
    let vertical = r.abs_diff(s);
    vertical + x.abs_diff(y).saturating_sub(vertical) / 2
}

#[test]
fn all_ordered_pairs_reach_the_goal_by_a_shortest_legal_order_and_replay() {
    let board = Board::route_patch();
    for (model, rate) in [(A10Cruiser, 2), (ValentineMkII, 3), (ChurchillII, 7)] {
        for start in CELLS {
            let (scenario, patch) = setup(model, start, 30, rate * 3, [5, 4]);
            for goal in CELLS {
                let mut game = StopReferee::new(scenario.clone());
                let before = game.view(OWNER).unwrap();
                let intent = patch.plan(&before.movement, goal);
                if start == goal {
                    assert_eq!(intent, Intent::Abstain);
                    assert_eq!(submit(&mut game, OWNER, &intent), Ok(None));
                    assert_eq!(game.view(OWNER).unwrap(), before);
                    assert!(game.history().is_empty());
                    continue;
                }
                let Intent::Move { path, .. } = &intent else {
                    panic!("{start} to {goal}")
                };
                let n = distance(start, goal);
                assert_eq!(path.len(), n + 1);
                assert_eq!(path[0], start);
                assert_eq!(path[n], goal);
                for edge in path.windows(2) {
                    assert_eq!(board.edge_cost(edge[0], edge[1]), Some(4));
                    assert_eq!(distance(edge[0], edge[1]), 1);
                }
                let receipt = submit(&mut game, OWNER, &intent).unwrap().unwrap();
                let price = patch.totals[n - 1];
                assert_eq!(price.half_cp, 4 * n as u32);
                assert_eq!(price.fuel, rate * (2 * n as u32).div_ceil(5));
                assert_eq!(receipt.movement.spent_half_cp, price.half_cp);
                assert_eq!(receipt.movement.spent_fuel, price.fuel);
                let after = game.view(OWNER).unwrap();
                assert_eq!(after.movement.hex, goal);
                assert_eq!(patch.plan(&after.movement, start), Intent::Abstain);
                let replay = StopReferee::replay(scenario.clone(), game.history(), 1).unwrap();
                assert_eq!(replay.view(OWNER).unwrap(), after);
                assert_eq!(replay.history(), game.history());
            }
        }
    }
}

#[test]
fn trusted_host_demo_runs() {
    host::main();
}

#[test]
fn same_balances_give_profile_specific_progress_and_cp_also_limits_the_prefix() {
    for (model, cp, fuel, steps) in [
        (A10Cruiser, 30, 6, 7),
        (ValentineMkII, 30, 6, 5),
        (ChurchillII, 30, 6, 0),
        (ChurchillII, 30, 7, 2),
        (A10Cruiser, 11, 6, 2),
        (ValentineMkII, 3, 9, 0),
    ] {
        let (scenario, patch) = setup(model, "B1119", cp, fuel, [6, 6]);
        let mut game = StopReferee::new(scenario);
        let before = game.view(OWNER).unwrap();
        let intent = patch.plan(&before.movement, "B1325");
        let result = submit(&mut game, OWNER, &intent).unwrap();
        if steps == 0 {
            assert_eq!(intent, Intent::Abstain);
            assert!(result.is_none());
            assert!(game.history().is_empty());
            assert_eq!(game.view(OWNER).unwrap(), before);
        } else {
            let movement = result.unwrap().movement;
            assert_eq!(movement.spent_half_cp, 4 * steps as u32);
            assert_eq!(distance(&movement.after.hex, "B1325"), 7 - steps);
            assert!(movement.after.segment_closed);
        }
    }
}

#[test]
fn omitted_public_crossings_force_a_detour_in_both_directions() {
    // A restricted public graph for this test only. The board itself is Clear.
    let mut route = ["B1219", "B1120", "B1121", "B1221"];
    for _ in 0..2 {
        let (scenario, mut patch) = setup(A10Cruiser, route[0], 30, 6, [5, 4]);
        patch.graph.remove("B1220");
        for neighbors in patch.graph.values_mut() {
            neighbors.retain(|&hex| hex != "B1220");
        }
        let mut game = StopReferee::new(scenario);
        let view = game.view(OWNER).unwrap().movement;
        let intent = patch.plan(&view, route[3]);
        assert_eq!(
            intent,
            Intent::Move {
                expected_revision: 0,
                path: route.to_vec()
            }
        );
        assert_eq!(
            submit(&mut game, OWNER, &intent)
                .unwrap()
                .unwrap()
                .movement
                .spent_half_cp,
            12
        );
        route.reverse();
    }
}

#[test]
fn hidden_dice_change_breakdown_only_after_identical_authorized_orders() {
    let mut first = None;
    for (dice, broken) in [([4, 5], 0), ([5, 4], 1)] {
        let (scenario, patch) = setup(A10Cruiser, "B1219", 30, 6, dice);
        let mut game = StopReferee::new(scenario.clone());
        assert_eq!(game.view("other"), Err(Reject::WrongSeat));
        assert_eq!(host::observe(&game, "other"), Err(Reject::WrongSeat));
        let before = game.view(OWNER).unwrap();
        let intent = patch.plan(&before.movement, "B1225");
        if let Some((view, plan)) = &first {
            assert_eq!(view, &before);
            assert_eq!(plan, &intent);
        }
        assert_eq!(submit(&mut game, "other", &intent), Err(Reject::WrongSeat));
        for invalid in ["B1222", "B1218"] {
            let skip = Intent::Move {
                expected_revision: 0,
                path: vec!["B1219", "B1220", invalid],
            };
            assert_eq!(
                submit(&mut game, OWNER, &skip),
                Err(Reject::UnsupportedEdge)
            );
        }
        assert_eq!(game.view(OWNER).unwrap(), before);
        assert!(game.history().is_empty());
        let receipt = submit(&mut game, OWNER, &intent).unwrap().unwrap();
        assert_eq!(receipt.tank.broken, broken);
        assert_eq!(game.history()[0].dice, dice);
        let after = game.view(OWNER).unwrap();
        assert_eq!(
            submit(&mut game, OWNER, &intent),
            Err(Reject::StaleRevision)
        );
        assert_eq!(game.view(OWNER).unwrap(), after);
        assert_eq!(game.history().len(), 1);
        let replay = StopReferee::replay(scenario, game.history(), 1).unwrap();
        assert_eq!(replay.view(OWNER).unwrap(), after);
        for settled in [&game, &replay] {
            assert_eq!(host::observe(settled, "other"), Err(Reject::WrongSeat));
            assert_eq!(
                host::observe(settled, OWNER),
                Ok(StopStatus {
                    hex: "B1225".into(),
                    mobile: 1 - broken,
                    broken,
                    remaining_half_cp: 6,
                    usable_half_cp: if broken == 0 { 6 } else { 0 },
                    segment_closed: true,
                })
            );
        }
        first = Some((before, intent));
    }
}

#[test]
fn unknown_endpoints_disconnected_goal_and_missing_prices_abstain() {
    let (scenario, mut patch) = setup(A10Cruiser, "B1219", 30, 6, [5, 4]);
    let game = StopReferee::new(scenario);
    let mut view = game.view(OWNER).unwrap().movement;
    for goal in ["B1218", "B1220 ", "b1220", ""] {
        assert_eq!(patch.plan(&view, goal), Intent::Abstain);
    }
    view.revision = 42;
    patch.totals.truncate(1);
    assert_eq!(
        patch.plan(&view, "B1225"),
        Intent::Move {
            expected_revision: 42,
            path: vec!["B1219", "B1220"]
        }
    );
    patch.graph.insert("B1219", vec!["B1219", "missing"]);
    assert_eq!(patch.plan(&view, "B1225"), Intent::Abstain);
    view.hex = "B1218".into();
    assert_eq!(patch.plan(&view, "B1225"), Intent::Abstain);
    view.hex = "B1220".into();
    patch.totals.clear();
    assert_eq!(patch.plan(&view, "B1225"), Intent::Abstain);
}
