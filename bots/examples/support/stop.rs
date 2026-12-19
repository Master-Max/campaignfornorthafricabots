//! Trusted adapter for the synthetic first stop only.
use cna_bots::{movement::choose, ClearRoute, Cost, Intent, Observation};
use cna_engine::{
    movement::quote,
    protocol::{Move, Reject, StopReceipt, View},
    referee::{Scenario, StopReferee, StopScenario},
    route::Board,
};

pub const OWNER: &str = "tank-owner";

pub fn setup(pair: [u8; 2]) -> StopScenario {
    StopScenario::new(Scenario::example(OWNER).unwrap(), pair).unwrap()
}

pub fn plan(view: &View, goal: &str) -> Intent<'static> {
    let observation = Observation {
        revision: view.revision,
        hex: &view.hex,
        remaining_half_cp: view.remaining_half_cp,
        onboard_fuel: view.onboard_fuel,
        segment_closed: view.segment_closed,
    };
    let hexes = Board::example_path();
    let board = Board::example();
    let mut entries = Vec::new();
    let totals = hexes
        .windows(2)
        .map(|edge| {
            entries.push(board.edge_cost(edge[0], edge[1]).unwrap());
            let bill = quote(&entries, 4, 1).unwrap();
            Cost {
                half_cp: bill.half_cp,
                fuel: bill.fuel,
            }
        })
        .collect();
    choose(observation, &ClearRoute { hexes, totals }, goal)
}

/// Project only the authenticated seat's view into the bot's input.
pub fn observe(
    game: &StopReferee,
    seat: &str,
) -> Result<cna_bots::stop_status::StopStatus, Reject> {
    let view = game.view(seat)?;
    Ok(cna_bots::stop_status::StopStatus {
        usable_half_cp: view.usable_half_cp(),
        remaining_half_cp: view.movement.remaining_half_cp,
        mobile: view.tank.mobile,
        broken: view.tank.broken,
        segment_closed: view.movement.segment_closed,
        hex: view.movement.hex,
    })
}

pub fn submit(
    game: &mut StopReferee,
    seat: &str,
    intent: &Intent<'_>,
) -> Result<Option<StopReceipt>, Reject> {
    match intent {
        Intent::Abstain => Ok(None),
        Intent::Move {
            expected_revision,
            path,
        } => game
            .submit(
                seat,
                Move {
                    expected_revision: *expected_revision,
                    path,
                },
            )
            .map(Some),
    }
}

/// Only the owner may project the committed breakdown onto a fresh sheet.
/// The count column measures vehicles. The referee reports TOE points.
pub fn paper(game: &StopReferee, seat: &str) -> Result<Option<[String; 3]>, Reject> {
    Ok(game.repair(seat)?.map(|entry| {
        [
            format!("vehicles.01.location={}", entry.location),
            format!("vehicles.01.type={}", entry.vehicle_type),
            format!("vehicles.01.state={}", entry.state),
        ]
    }))
}
