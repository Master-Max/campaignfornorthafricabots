//! §§9.31–32, engine/fixtures/occupancy-reserve.md, exchange and passage.
//! Opening selections are on sheet C. Never relocate them to the priced
//! sheet B line (engine/fixtures/route.md). Only the geography here is real.
//! Independent synthetic battalions, 15 CPA each, one voluntary order each.
//! Stationary division, ample supply, no enemy influence or road use. Only
//! CP and friendly occupancy are tracked, not fuel, breakdown or combat.
//! All units stop between orders. No simultaneous exchange ruling.

use cna_engine::{
    allowance::{Action, Allowance},
    occupancy::{Clearance, Entry, Error, Hex, Member, Occupancy, Order},
    route::Board,
    stacking::{AirSite, Occupant, Position, Route, Terrain, Unit, Usage},
    Side,
};
use std::collections::BTreeMap;

/// Only the authenticated owner's counters, public geography and objectives.
pub mod policy {
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct Piece {
        pub id: String,
        pub hex: String,
        pub points: u32,
        /// None for the stationary division.
        pub spent_half_cp: Option<u32>,
    }

    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct View {
        pub revision: u64,
        pub line: &'static [&'static str],
        pub pieces: Vec<Piece>,
    }

    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct Move {
        pub revision: u64,
        pub member: String,
        pub path: Vec<String>,
    }

    /// Reconsider the highest priority after every departure. A full
    /// intermediate hex is fine for ordinary off-road voluntary passage.
    pub fn choose(view: &View, goals: &[(&str, &str)]) -> Option<Move> {
        let index = |id: &str| view.line.iter().position(|&hex| hex == id);
        goals.iter().find_map(|&(id, target)| {
            let mover = view.pieces.iter().find(|p| p.id == id)?;
            let used: u32 = view
                .pieces
                .iter()
                .filter(|p| p.hex == target)
                .map(|p| p.points)
                .sum();
            if mover.spent_half_cp != Some(0) || mover.hex == target || used + mover.points > 6 {
                return None;
            }
            let (from, to) = (index(&mover.hex)?, index(target)?);
            // This seven-hex Clear line costs at most 12 CP in either direction.
            let mut path = view.line[from.min(to)..=from.max(to)].to_vec();
            if from > to {
                path.reverse();
            }
            Some(Move {
                revision: view.revision,
                member: id.into(),
                path: path.into_iter().map(String::from).collect(),
            })
        })
    }
}

use policy::{Move, Piece, View};

pub const OWNER: Option<Side> = Some(Side::Commonwealth);
const SEAT: &str = "Commonwealth";
/// Desired end positions in priority order, independent of execution order.
pub const GOALS: &[(&str, &str)] = &[("A", "B1222"), ("D", "B1223"), ("B", "B1224")];

pub struct Host {
    occupancy: Occupancy,
    cp: BTreeMap<String, Allowance>,
}

pub fn fixture() -> Host {
    let hexes = Board::example_path()
        .iter()
        .map(|&id| Hex {
            id: id.into(),
            terrain: Terrain::Clear,
            site: AirSite::None,
        })
        .collect();
    let members = [
        ("Div", "B1222", Unit::Division),
        ("D", "B1222", Unit::Battalion),
        ("A", "B1221", Unit::Battalion),
        ("B", "B1220", Unit::Battalion),
    ]
    .into_iter()
    .map(|(id, hex, unit)| Member {
        id: id.into(),
        hex: hex.into(),
        occupant: Occupant {
            unit,
            position: Position::OffRoute,
        },
    })
    .collect();
    Host {
        occupancy: Occupancy::new(SEAT, hexes, members).unwrap(),
        cp: ["A", "B", "D"]
            .into_iter()
            .map(|id| (id.into(), Allowance::new(1, 15, 0).unwrap()))
            .collect(),
    }
}

impl Host {
    pub fn view(&self, actor: Option<Side>) -> Result<View, Error> {
        if actor != OWNER {
            return Err(Error::WrongSeat);
        }
        let own = self.occupancy.view(SEAT)?;
        Ok(View {
            revision: own.revision,
            line: Board::example_path(),
            pieces: own
                .members
                .iter()
                .map(|m| Piece {
                    id: m.id.clone(),
                    hex: m.hex.clone(),
                    points: match m.occupant.unit {
                        Unit::Division => 5,
                        Unit::Battalion => 1,
                        _ => unreachable!("fixture classes"),
                    },
                    spent_half_cp: self.cp.get(&m.id).map(Allowance::spent_half_cp),
                })
                .collect(),
        })
    }

    pub fn submit(&mut self, actor: Option<Side>, intent: &Move) -> Result<Usage, Error> {
        if actor != OWNER {
            return Err(Error::WrongSeat);
        }
        let balance = self
            .cp
            .get_mut(&intent.member)
            .ok_or(Error::InvalidSelection)?;
        if balance.spent_half_cp() != 0 {
            return Err(Error::InvalidSelection);
        }
        let [origin, destinations @ ..] = intent.path.as_slice() else {
            return Err(Error::InvalidPath);
        };
        let mut staged = *balance;
        let board = Board::example();
        for edge in intent.path.windows(2) {
            let cost = board
                .edge_cost(&edge[0], &edge[1])
                .ok_or(Error::InvalidPath)?;
            if u32::from(cost) > staged.remaining_half_cp() {
                return Err(Error::Unsupported);
            }
            staged = staged
                .spend(Action::OwnVoluntaryMove, cost.into())
                .map_err(|_| Error::Unsupported)?;
        }
        let order = Order {
            expected_revision: intent.revision,
            members: vec![intent.member.clone()],
            origin: origin.clone(),
            entries: destinations
                .iter()
                .map(|hex| Entry {
                    hex: hex.clone(),
                    route: Route::NoClaim,
                })
                .collect(),
        };
        let usage = self.occupancy.apply(
            SEAT,
            &order,
            Clearance {
                geography: true,
                pricing: true,
                contact: true, // No enemy influence anywhere in this exercise.
            },
        )?;
        *balance = staged;
        Ok(usage)
    }

    /// Private host driver. Only the owner projection enters policy.
    pub fn practice(&mut self, goals: &[(&str, &str)]) -> Result<Vec<Move>, Error> {
        let mut log = Vec::new();
        while let Some(order) = policy::choose(&self.view(OWNER)?, goals) {
            self.submit(OWNER, &order)?;
            log.push(order);
        }
        Ok(log)
    }
}

/// Host-only replay of the accepted orders. No policy or objectives needed.
pub fn replay(log: &[Move]) -> Result<View, Error> {
    let mut host = fixture();
    for order in log {
        host.submit(OWNER, order)?;
    }
    host.view(OWNER)
}

#[cfg(not(test))]
fn main() {
    let mut host = fixture();
    // Separate negative control. No failed trial is used to generate bot moves.
    let before = host.view(OWNER).unwrap();
    let early = Move {
        revision: 0,
        member: "A".into(),
        path: vec!["B1221".into(), "B1222".into()],
    };
    println!(
        "Synthetic units on sheet B. Early stop denied with {:?}.",
        host.submit(OWNER, &early).unwrap_err()
    );
    assert_eq!(host.view(OWNER).unwrap(), before);
    let log = host.practice(GOALS).unwrap();
    for order in &log {
        println!("{} follows {}", order.member, order.path.join(" → "));
    }
    assert_eq!(replay(&log).unwrap(), host.view(OWNER).unwrap());
    println!("Replay matched positions and CP after all stops.");
}
