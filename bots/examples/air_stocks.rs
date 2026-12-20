//! §64.3, GT1 Stage 1. Distribute only the additional §§60.34 and 60.44
//! pools. Use the owner's §59.52 merged dumps and the engine's provisional
//! §60.5 eligibility and §54.13 limits (chart printed 54.12, p. 109).
//! Mobile dumps, maintenance, expenditure and §36.17 land use stay open.

use cna_engine::setup::air_stocks::{Error, Order, Seat, View};

/// Desired total ammo, fuel, stores and water at a site, including fixed stock.
pub type Goal<'a> = (&'a str, [u16; 4]);

/// Fill the first reachable shortfall. Limits already reflect the remaining
/// grant, so a missing resource (Commonwealth water) never gets requested.
pub fn choose(view: &View, goals: &[Goal<'_>]) -> Option<Order> {
    goals.iter().find_map(|&(hex, target)| {
        let limits = view.limits(hex)?;
        let stock = view.dumps[hex].points;
        let points = std::array::from_fn(|i| {
            target[i]
                .saturating_sub(stock[i].unwrap_or(0))
                .min(limits[i])
        });
        (points != [0; 4]).then(|| Order {
            revision: view.revision,
            hex: hex.into(),
            points,
        })
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stop {
    PoolSpent,
    Abstained,
}

/// Each accepted transfer exhausts the reachable part of one goal. Read
/// the new view before choosing again, including on an already used seat.
pub fn practice(mut seat: Seat<'_>, goals: &[Goal<'_>]) -> Result<Stop, Error> {
    while seat.view().remaining.iter().flatten().any(|&n| n > 0) {
        let Some(order) = choose(seat.view(), goals) else {
            return Ok(Stop::Abstained);
        };
        seat.allocate(order)?;
    }
    Ok(Stop::PoolSpent)
}

#[cfg(not(test))]
fn main() {
    use cna_engine::{
        setup::{air_stocks::AirStocks, Setup},
        Side::{Axis, Commonwealth},
    };

    let setup = Setup::opening().expect("GT1 campaign setup");
    let mut live = AirStocks::opening(&setup);
    let axis = [("C4507", [600, 500, 50, 50]), ("B5825", [u16::MAX; 4])];
    let commonwealth = [("D3714", [1100, 3100, 4050, 0]), ("D3516", [u16::MAX; 4])];
    for (side, goals) in [(Axis, axis), (Commonwealth, commonwealth)] {
        assert_eq!(practice(live.seat(side), &goals), Ok(Stop::PoolSpent));
    }

    // Only the host sees the joint journal. Replay takes no policy or goals.
    let mut replay = AirStocks::replay(&setup, live.journal()).expect("valid GT1 journal");
    assert!(replay.journal() == live.journal());
    for side in [Axis, Commonwealth] {
        assert!(replay.seat(side).view() == live.seat(side).view());
    }
    println!("GT1 air supply practice completed and replay verified.");
}
