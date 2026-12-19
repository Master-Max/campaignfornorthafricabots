//! Private inspection priorities on public geography. See game/map.md for
//! the atlas convention (§4.1 discrepancy) and engine/fixtures/geography.md
//! for §8.37 and September 001. Neither inspection nor a base quote is a move.
use cna_engine::{
    board::CampaignBoard,
    geography::{self, EntryCost, Features, Geography},
    Side,
};

type Hex = &'static str;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exercise {
    pub owner: Side,
    pub origin: Hex,
    pub priorities: Vec<Hex>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Neighbor {
    pub hex: Hex,
    pub features: Features<'static>,
    pub price: Option<EntryCost>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    pub origin: Hex,
    pub neighbors: Vec<Neighbor>,
    pub priorities: Vec<Hex>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    NoAdjacentObjective,
    AbstainUnpriced(Hex),
    Quote(Hex, EntryCost),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    input: Exercise,
    pub view: View,
    pub choice: Choice,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Unauthorized,
    Map(geography::Error),
    InvalidChoice,
    ReplayMismatch,
}

impl Exercise {
    fn observe(&self, authenticated: Option<Side>) -> Result<View, Error> {
        if authenticated != Some(self.owner) {
            return Err(Error::Unauthorized);
        }
        let board = CampaignBoard::atlas();
        let map = Geography::atlas();
        let canonical = |id: Hex| {
            board
                .resolve(id)
                .map(|c| c.id)
                .map_err(|e| Error::Map(e.into()))
        };
        let origin = canonical(self.origin)?;
        let mut priorities = Vec::new();
        for &id in &self.priorities {
            let hex = canonical(id)?;
            if hex != origin && !priorities.contains(&hex) {
                priorities.push(hex);
            }
        }
        let mut neighbors = Vec::new();
        for (_, cell) in board.neighbors(origin).map_err(|e| Error::Map(e.into()))? {
            neighbors.push(Neighbor {
                hex: cell.id,
                features: map.side(origin, cell.id).map_err(Error::Map)?,
                price: map.motorized_cost(origin, cell.id).map_err(Error::Map)?,
            });
        }
        Ok(View {
            origin,
            neighbors,
            priorities,
        })
    }
}

// Inspect the first adjacent objective. Do not substitute a lower priority
// just because its price is known.
fn choose(view: &View) -> Choice {
    for &hex in &view.priorities {
        if let Some(side) = view.neighbors.iter().find(|n| n.hex == hex) {
            return match side.price {
                Some(cost) => Choice::Quote(hex, cost),
                None => Choice::AbstainUnpriced(hex),
            };
        }
    }
    Choice::NoAdjacentObjective
}

pub fn practice(input: &Exercise, authenticated: Option<Side>) -> Result<Record, Error> {
    let view = input.observe(authenticated)?;
    Ok(Record {
        input: input.clone(),
        choice: choose(&view),
        view,
    })
}

/// Rebuild the observation and validate the recorded inspection independently
/// of priority order. Any adjacent objective is a valid inspection.
pub fn replay(
    input: &Exercise,
    authenticated: Option<Side>,
    record: &Record,
) -> Result<Record, Error> {
    let view = input.observe(authenticated)?;
    if input != &record.input || view != record.view {
        return Err(Error::ReplayMismatch);
    }
    let mut eligible = view
        .neighbors
        .iter()
        .filter(|n| view.priorities.contains(&n.hex));
    let valid = match record.choice {
        Choice::NoAdjacentObjective => eligible.next().is_none(),
        Choice::AbstainUnpriced(hex) => eligible.any(|n| n.hex == hex && n.price.is_none()),
        Choice::Quote(hex, cost) => eligible.any(|n| n.hex == hex && n.price == Some(cost)),
    };
    if !valid {
        return Err(Error::InvalidChoice);
    }
    Ok(Record {
        input: input.clone(),
        view,
        choice: record.choice,
    })
}

#[cfg(not(test))]
fn main() {
    let owner = Side::Axis;
    for (origin, priorities) in [
        ("A0433", vec!["B0401", "A0334", "B0301"]),
        ("A0433", vec!["A0334", "B0301", "B0401"]),
        ("D2228", vec!["D2328"]),
        ("B1225", vec!["B1224"]),
    ] {
        let input = Exercise {
            owner,
            origin,
            priorities,
        };
        let record = practice(&input, Some(owner)).unwrap();
        assert_eq!(replay(&input, Some(owner), &record).unwrap(), record);
        println!("Private survey from {origin}: {:?}", record.choice);
    }
}
