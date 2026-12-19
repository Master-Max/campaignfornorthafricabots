//! Trusted adapter shared by the example and integration tests.
use cna_bots::{movement::choose, ClearRoute, Cost, Intent, Observation};
use cna_engine::{
    movement::quote,
    protocol::{Move, Receipt, Reject},
    referee::Referee,
    route::Board,
};

pub fn plan(referee: &Referee, seat: &str, goal: &str) -> Result<Intent<'static>, Reject> {
    let view = referee.view(seat)?;
    let observation = Observation {
        revision: view.revision,
        hex: &view.hex,
        remaining_half_cp: view.remaining_half_cp,
        onboard_fuel: view.onboard_fuel,
        segment_closed: view.segment_closed,
    };
    let hexes = Board::example_path();
    let board = Board::example();
    let entry = board
        .edge_cost(hexes[0], hexes[1])
        .ok_or(Reject::UnsupportedEdge)?;
    // This price list applies only to the uniform clear line and one rate-4 tank SP.
    let entries = vec![entry; hexes.len() - 1];
    let mut totals = Vec::new();
    for length in 1..=entries.len() {
        let bill = quote(&entries[..length], 4, 1).map_err(|_| Reject::InvalidCost)?;
        totals.push(Cost {
            half_cp: bill.half_cp,
            fuel: bill.fuel,
        });
    }
    Ok(choose(observation, &ClearRoute { hexes, totals }, goal))
}

pub fn submit(
    referee: &mut Referee,
    seat: &str,
    intent: &Intent<'_>,
) -> Result<Option<Receipt>, Reject> {
    match intent {
        Intent::Abstain => Ok(None),
        Intent::Move {
            expected_revision,
            path,
        } => referee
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
