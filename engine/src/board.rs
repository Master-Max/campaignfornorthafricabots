//! Campaign geometry only. No edge features, movement permission, costs or air distances.
//!
//! Rebuild with `python -m campaign.export_board`. The canonical ID keys
//! data/semantic/hexes.jsonl (including page references) and data/map/atlas.json.
//! Shared centers use the eastern ID per game/map.md and the 33-column spacing
//! of chart 37.42 (p. 72). The §4.1 overlay conflict remains open. See
//! data/map/seam-review.json for label readings and seam-topology.json for sides.
//! Missing sides end the recorded grid, including at unnumbered water.

use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grid {
    /// Sheets A–E, including numbered water.
    Mainland,
    /// Detached inset, with synthetic identifiers on sheet A.
    Malta,
}

/// Both addresses name one center under the atlas convention. Incomplete
/// pairs depend on geometry for at least one label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelSupport {
    BothComplete,
    OneComplete,
    NeitherComplete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnverifiedFill {
    Sea,
    Coast,
    Other,
    Disputed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LookupError {
    UnknownAddress,
    /// §8.81 named boxes have no hex sides. Transit and entry are separate rules.
    OffMapBox,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Cell {
    pub id: &'static str,
    pub alias: Option<(&'static str, LabelSupport)>,
    pub grid: Grid,
    pub unverified_fill: UnverifiedFill,
    q: i16,
    r: i16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    E,
    SE,
    SW,
    W,
    NW,
    NE,
}

// campaign.map.DIRECTIONS, clockwise from east.
const SIDES: [(Direction, i16, i16); 6] = [
    (Direction::E, 1, 0),
    (Direction::SE, 0, 1),
    (Direction::SW, -1, 1),
    (Direction::W, -1, 0),
    (Direction::NW, 0, -1),
    (Direction::NE, 1, -1),
];

pub struct CampaignBoard {
    centers: BTreeMap<(i16, i16), Cell>,
    addresses: BTreeMap<&'static str, (i16, i16)>,
}

impl CampaignBoard {
    /// One immutable snapshot, shared across games and replays.
    pub fn atlas() -> &'static Self {
        static BOARD: OnceLock<CampaignBoard> = OnceLock::new();
        BOARD.get_or_init(|| Self::load(include_str!("../fixtures/board.tsv")))
    }

    // Private, generated input only. A broken build fixture is a programming error.
    fn load(tsv: &'static str) -> Self {
        let mut centers = BTreeMap::new();
        let mut addresses = BTreeMap::new();
        for row in tsv.lines().skip(1) {
            let mut fields = row.split('\t');
            let [id, q, r, fill, west, support] =
                std::array::from_fn(|_| fields.next().expect("missing board field"));
            assert!(fields.next().is_none());
            let pos = (q.parse().unwrap(), r.parse().unwrap());
            let grid = if id.starts_with('M') {
                Grid::Malta
            } else {
                Grid::Mainland
            };
            let unverified_fill = match fill {
                "sea" => UnverifiedFill::Sea,
                "coast" => UnverifiedFill::Coast,
                "other" => UnverifiedFill::Other,
                "disputed" => UnverifiedFill::Disputed,
                _ => panic!("invalid fill for {id}"),
            };
            let alias = match (west, support) {
                ("-", "-") => None,
                ("-", _) => panic!("missing alias for {id}"),
                (_, "both_complete") => Some((west, LabelSupport::BothComplete)),
                (_, "one_complete") => Some((west, LabelSupport::OneComplete)),
                (_, "neither_complete") => Some((west, LabelSupport::NeitherComplete)),
                _ => panic!("invalid seam support for {id}"),
            };
            assert!(addresses.insert(id, pos).is_none());
            if let Some((other, _)) = alias {
                assert!(addresses.insert(other, pos).is_none());
            }
            let cell = Cell {
                id,
                alias,
                grid,
                unverified_fill,
                q: pos.0,
                r: pos.1,
            };
            assert!(centers.insert(pos, cell).is_none());
        }
        Self { centers, addresses }
    }

    /// Exact, case-sensitive atlas ID or alias. Never extrapolate a missing address.
    pub fn resolve(&self, address: &str) -> Result<&Cell, LookupError> {
        match address {
            "Tripolitania" | "Tripoli" | "Gabes" | "Tunis" => Err(LookupError::OffMapBox),
            _ => self
                .addresses
                .get(address)
                .map(|pos| &self.centers[pos])
                .ok_or(LookupError::UnknownAddress),
        }
    }

    /// Recorded physical neighbors in clockwise order. Every result is canonical.
    pub fn neighbors(
        &self,
        address: &str,
    ) -> Result<impl Iterator<Item = (Direction, &Cell)>, LookupError> {
        let cell = self.resolve(address)?;
        Ok(SIDES.into_iter().filter_map(move |(direction, dq, dr)| {
            self.centers
                .get(&(cell.q + dq, cell.r + dr))
                .filter(|other| other.grid == cell.grid)
                .map(|other| (direction, other))
        }))
    }

    /// A shared center is never adjacent to itself.
    pub fn adjacent(&self, from: &str, to: &str) -> Result<bool, LookupError> {
        let target = self.resolve(to)?;
        Ok(self.neighbors(from)?.any(|(_, cell)| cell.id == target.id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_center_and_even_row_crossing() {
        let board = CampaignBoard::atlas();
        let shared = board.resolve("A1934").unwrap();
        assert_eq!(shared.id, "B1901");
        assert_eq!(shared.alias, Some(("A1934", LabelSupport::BothComplete)));
        assert_eq!(board.adjacent("A1934", "B1901"), Ok(false));
        let neighbors: Vec<_> = board
            .neighbors("A1934")
            .unwrap()
            .map(|(_, c)| c.id)
            .collect();
        assert_eq!(
            neighbors,
            ["B1902", "B1801", "A1833", "A1933", "A2033", "B2001"]
        );
        assert_eq!(board.adjacent("A1933", "A1934"), Ok(true));
        assert_eq!(board.adjacent("A1833", "B1801"), Ok(true));
        assert_eq!(board.adjacent("B5134", "C5001"), Ok(true));
        assert_eq!(
            board.resolve("A5534").unwrap().alias,
            Some(("A5534", LabelSupport::NeitherComplete))
        );
        for id in ["B5501", "B4534"] {
            assert_eq!(
                board.resolve(id).unwrap().unverified_fill,
                UnverifiedFill::Disputed
            );
        }
    }

    #[test]
    fn all_physical_sides_and_aliases_round_trip() {
        let board = CampaignBoard::atlas();
        assert_eq!(board.centers.len(), 7079);
        assert_eq!(board.addresses.len(), 7170);
        let (mut links, mut crossings, mut malta) = (0, 0, 0);
        let mut labels = [0; 3];
        for cell in board.centers.values() {
            assert!(std::ptr::eq(cell, board.resolve(cell.id).unwrap()));
            if let Some((alias, support)) = cell.alias {
                labels[match support {
                    LabelSupport::BothComplete => 0,
                    LabelSupport::OneComplete => 1,
                    LabelSupport::NeitherComplete => 2,
                }] += 1;
                assert!(std::ptr::eq(cell, board.resolve(alias).unwrap()));
            }
            malta += usize::from(cell.grid == Grid::Malta);
            for (side, other) in board.neighbors(cell.id).unwrap() {
                let opposite = match side {
                    Direction::E => Direction::W,
                    Direction::W => Direction::E,
                    Direction::NE => Direction::SW,
                    Direction::SW => Direction::NE,
                    Direction::SE => Direction::NW,
                    Direction::NW => Direction::SE,
                };
                assert_eq!(other.grid, cell.grid);
                assert!(board
                    .neighbors(other.id)
                    .unwrap()
                    .any(|pair| pair == (opposite, cell)));
                links += 1;
                crossings += usize::from(cell.id.as_bytes()[0] < other.id.as_bytes()[0]);
            }
        }
        assert_eq!(labels, [71, 4, 16]);
        assert_eq!((links, crossings, malta), (41480, 360, 68));
    }

    #[test]
    fn sheet_b_patch_has_44_internal_sides() {
        let board = CampaignBoard::atlas();
        let patch: Vec<_> = (11..=13)
            .flat_map(|r| (19..=25).map(move |c| format!("B{r}{c}")))
            .collect();
        let mut links = 0;
        for from in &patch {
            for to in &patch {
                links += usize::from(board.adjacent(from, to).unwrap());
            }
        }
        assert_eq!(links, 88);
        assert_eq!(board.adjacent("B1219", "B1320"), Ok(true));
        assert_eq!(board.adjacent("B1219", "B1321"), Ok(false));
    }

    #[test]
    fn separate_grids_water_boxes_and_missing_addresses() {
        let board = CampaignBoard::atlas();
        assert_eq!(board.resolve("M0101").unwrap().grid, Grid::Malta);
        assert_eq!(board.adjacent("M0101", "M0102"), Ok(true));
        assert_eq!(board.adjacent("M0101", "A0101"), Ok(false));
        let sea = board.resolve("D3334").unwrap();
        assert_eq!(sea.id, "E3301");
        assert_eq!(sea.unverified_fill, UnverifiedFill::Sea);
        assert_eq!(board.neighbors(sea.id).unwrap().count(), 3);
        for name in ["Tripolitania", "Tripoli", "Gabes", "Tunis"] {
            assert_eq!(board.adjacent("A2802", name), Err(LookupError::OffMapBox));
        }
        for id in [
            "",
            "A",
            "A0101 ",
            "a0101",
            "A101",
            "A０００１",
            "C5101",
            "E3302",
            "E4102",
        ] {
            assert_eq!(board.resolve(id), Err(LookupError::UnknownAddress));
            assert!(board.neighbors(id).is_err());
            assert_eq!(
                board.adjacent("A0101", id),
                Err(LookupError::UnknownAddress)
            );
        }
    }
}
