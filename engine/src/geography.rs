//! Static map evidence. Rebuild with `python -m campaign.geography`.
//!
//! Geometry and aliases follow board.rs (§4.1 vs chart 37.42). Paired readings
//! on sheets B and C establish bounded September base costs. See fixtures/geography.md.
//! No occupancy, eligibility, construction or weather overlays here.

use crate::board::{CampaignBoard, Cell, LookupError};
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fill {
    /// Representative atlas colors, including sea and coast, are provisional.
    Inferred(&'static str),
    Observed(&'static str),
    Disputed {
        western: &'static str,
        eastern: &'static str,
    },
    CheckedClear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Candidate,
    /// Direct visual reading pending independent review.
    Observed,
    Disputed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    /// Original feature inventory, independent of later paired readings.
    pub kind: &'static str,
    pub status: Status,
    /// JSONL path and one-based line, including original scan addresses.
    pub source: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Features<'a> {
    /// A later correction, distinct from both scan marks and paired assessments.
    Amended(Amendment),
    Unknown,
    Provisional(&'a [Mark]),
    Assessed(&'a Assessment),
    CheckedAbsent,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Hex {
    pub cell: &'static Cell,
    pub fill: Fill,
    /// Place-level annotations, separate from precise symbol observations.
    pub place: Option<&'static str>,
    pub place_flags: Vec<&'static str>,
    points: Vec<Mark>,
}

impl Hex {
    pub fn points(&self) -> Features<'_> {
        if !self.points.is_empty() {
            Features::Provisional(&self.points)
        } else if self.fill == Fill::CheckedClear {
            Features::CheckedAbsent
        } else {
            Features::Unknown
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapBox {
    pub kind: &'static str,
    pub page: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Address(LookupError),
    NotAdjacent,
}

impl From<LookupError> for Error {
    fn from(error: LookupError) -> Self {
        Self::Address(error)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryCost {
    pub half_cp: u16,
    pub half_bp: u32,
}

type Pair = (&'static str, &'static str);

fn pair(a: &'static str, b: &'static str) -> Pair {
    (a.min(b), a.max(b))
}

/// Marked side in data/map/halfaya-readings/assessment.json, keyed by sorted IDs.
#[derive(Debug, PartialEq, Eq)]
pub struct Assessment {
    pub marks: Vec<&'static str>,
    /// Fixed endpoint, independent of travel direction (§8.35).
    pub high_side: Option<&'static str>,
    /// Includes uncertainty about separate branches at the same vertex.
    pub uncertain: bool,
    /// Earlier observations and candidates, including superseded interpretations.
    pub prior: Vec<Mark>,
    cost: Option<EntryCost>,
}

// §8.37 r01, r11. Village/Bir uses the underlying terrain.
const CLEAR: EntryCost = EntryCost {
    half_cp: 4,
    half_bp: 8,
};

/// September 1979, p. 1 col. 1. No elevation direction supplied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Amendment {
    pub kind: &'static str,
    pub high_side: Option<&'static str>,
    pub source: &'static str,
}

enum Side {
    Amended(Amendment),
    CheckedAbsent,
    Marks(Vec<Mark>),
    Assessed(Assessment),
}

pub struct Geography {
    hexes: BTreeMap<&'static str, Hex>,
    sides: BTreeMap<Pair, Side>,
    boxes: BTreeMap<&'static str, MapBox>,
}

impl Geography {
    pub fn atlas() -> &'static Self {
        static MAP: OnceLock<Geography> = OnceLock::new();
        MAP.get_or_init(Self::load)
    }

    /// Exact board ID or alias. Use map_box for non-hex locations.
    pub fn hex(&self, address: &str) -> Result<&Hex, LookupError> {
        Ok(&self.hexes[CampaignBoard::atlas().resolve(address)?.id])
    }

    /// Names such as Tobruk can also label places. A box has no sides.
    pub fn map_box(&self, name: &str) -> Option<MapBox> {
        self.boxes.get(name).copied()
    }

    /// Undirected shared boundary. A missing link is distinct from an
    /// existent side whose features have never been read.
    pub fn side(&self, from: &str, to: &str) -> Result<Features<'_>, Error> {
        let board = CampaignBoard::atlas();
        let a = board.resolve(from)?.id;
        let b = board.resolve(to)?.id;
        if !board.adjacent(a, b)? {
            return Err(Error::NotAdjacent);
        }
        Ok(match self.sides.get(&pair(a, b)) {
            None => Features::Unknown,
            Some(Side::Amended(item)) => Features::Amended(*item),
            Some(Side::CheckedAbsent) => Features::CheckedAbsent,
            Some(Side::Marks(marks)) => Features::Provisional(marks),
            Some(Side::Assessed(reading)) => Features::Assessed(reading),
        })
    }

    /// §8.37 base motorized entry and breakdown only. None means unsupported,
    /// never free or impassable. Eligibility, weather and occupancy are separate.
    pub fn motorized_cost(&self, from: &str, to: &str) -> Result<Option<EntryCost>, Error> {
        Ok(match self.side(from, to)? {
            Features::CheckedAbsent => Some(CLEAR),
            Features::Assessed(reading) => reading.cost,
            Features::Unknown | Features::Provisional(_) | Features::Amended(_) => None,
        })
    }

    // Generated build inputs only. Fail on stale geometry or contradictory evidence.
    fn load() -> Self {
        let board = CampaignBoard::atlas();
        let mut hexes = BTreeMap::new();
        let mut sides = BTreeMap::new();
        let mut boxes = BTreeMap::new();
        for row in include_str!("../fixtures/geography-cells.tsv")
            .lines()
            .skip(1)
        {
            let [id, terrain, method, west, checked, place, flags] = fields(row);
            let cell = board.resolve(id).unwrap();
            assert_eq!(cell.id, id);
            let fill = match (checked, west, method) {
                ("clear", "-", _) if terrain == "clear" => Fill::CheckedClear,
                ("coast" | "sea", "-", _) => Fill::Observed(checked),
                ("-", "-", "inferred") => Fill::Inferred(terrain),
                ("-", "-", "visual") => Fill::Observed(terrain),
                ("-", other, _) if other != "-" && cell.alias.is_some() && other != terrain => {
                    Fill::Disputed {
                        western: other,
                        eastern: terrain,
                    }
                }
                _ => panic!("invalid geography fill at {id}"),
            };
            let hex = Hex {
                cell,
                fill,
                place: (place != "-").then_some(place),
                place_flags: flags.split(',').filter(|&s| s != "-").collect(),
                points: Vec::new(),
            };
            assert!(hexes.insert(id, hex).is_none());
        }
        assert_eq!(hexes.len(), 7079);
        for row in include_str!("../fixtures/geography-marks.tsv")
            .lines()
            .skip(1)
        {
            let [a, b, kind, status, source] = fields(row);
            if b != "-" {
                assert!(board.adjacent(a, b).unwrap());
                assert!(hexes.contains_key(a) && hexes.contains_key(b));
                if status == "amended" {
                    assert_eq!((a, b, kind), ("D2228", "D2328", "escarpment"));
                    assert_eq!(source, "data/external/sep1979-crosswalk.json:sep1979-001");
                    let item = Amendment {
                        kind,
                        high_side: None,
                        source,
                    };
                    assert!(sides.insert(pair(a, b), Side::Amended(item)).is_none());
                    continue;
                }
                if status == "checked" {
                    assert_eq!(kind, "unmarked");
                    assert_eq!(hexes[a].fill, Fill::CheckedClear);
                    assert_eq!(hexes[b].fill, Fill::CheckedClear);
                    assert!(sides.insert(pair(a, b), Side::CheckedAbsent).is_none());
                    continue;
                }
            }
            let status = match status {
                "candidate" => Status::Candidate,
                "observed" => Status::Observed,
                "disputed" => Status::Disputed,
                _ => panic!("invalid mark status at {source}"),
            };
            let mark = Mark {
                kind,
                status,
                source,
            };
            if b == "-" {
                let hex = hexes.get_mut(a).unwrap();
                if hex.fill == Fill::CheckedClear {
                    assert_eq!(kind, "village_bir");
                }
                hex.points.push(mark);
            } else {
                match sides
                    .entry(pair(a, b))
                    .or_insert_with(|| Side::Marks(Vec::new()))
                {
                    Side::Marks(marks) => marks.push(mark),
                    Side::CheckedAbsent | Side::Assessed(_) | Side::Amended(_) => {
                        panic!("conflicting crossing at {source}")
                    }
                }
            }
        }
        for row in include_str!("../fixtures/geography-halfaya.tsv")
            .lines()
            .skip(1)
        {
            let [a, b, marks, high, uncertainty, route] = fields(row);
            assert!(a < b && board.adjacent(a, b).unwrap());
            let prior = match sides.remove(&(a, b)) {
                Some(Side::Marks(items)) => items,
                None => Vec::new(),
                _ => panic!("duplicate assessment {a}/{b}"),
            };
            let high_side = (high != "-").then_some(high);
            assert!(high_side.is_none() || high == a || high == b);
            assert!(matches!(uncertainty, "yes" | "no"));
            let uncertain = uncertainty == "yes";
            let cost = match (route, marks) {
                ("unsupported", _) => None,
                // §8.33, §8.37 note 6.
                ("road", "road") => Some(EntryCost {
                    half_cp: 1,
                    half_bp: 1,
                }),
                // §8.37 note 8, sep1979-021. §8.47 ignores unbuilt rail.
                ("track", "track" | "track,unfinished_railroad") => Some(EntryCost {
                    half_cp: CLEAR.half_cp / 2,
                    half_bp: CLEAR.half_bp / 2,
                }),
                _ => panic!("unsupported route {a}/{b}"),
            };
            if cost.is_some() {
                assert!(high_side.is_none());
                // Only the separate C3920 branch is uncertain at this vertex.
                assert!(
                    !uncertain || (a, b, marks) == ("C4019", "C4020", "track,unfinished_railroad")
                );
                assert_eq!(hexes[a].fill, Fill::CheckedClear);
                assert_eq!(hexes[b].fill, Fill::CheckedClear);
            }
            sides.insert(
                (a, b),
                Side::Assessed(Assessment {
                    marks: marks.split(',').collect(),
                    high_side,
                    uncertain,
                    prior,
                    cost,
                }),
            );
        }
        for row in include_str!("../fixtures/geography-boxes.tsv")
            .lines()
            .skip(1)
        {
            let [name, kind, page] = fields(row);
            let location = MapBox {
                kind,
                page: page.parse().unwrap(),
            };
            assert!(boxes.insert(name, location).is_none());
        }
        Self {
            hexes,
            sides,
            boxes,
        }
    }
}

fn fields<const N: usize>(row: &'static str) -> [&'static str; N] {
    let mut columns = row.split('\t');
    let result = std::array::from_fn(|_| columns.next().unwrap());
    assert!(columns.next().is_none() && result.iter().all(|s| !s.is_empty()));
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_alias_and_shared_side_round_trips_with_the_same_evidence() {
        let map = Geography::atlas();
        let (mut aliases, mut fills, mut sides) = (0, [0; 4], [0; 7]);
        for (&id, hex) in &map.hexes {
            if let Some((west, _)) = hex.cell.alias {
                aliases += 1;
                assert!(std::ptr::eq(hex, map.hex(west).unwrap()));
                assert_eq!(map.side(west, id), Err(Error::NotAdjacent));
            }
            fills[match hex.fill {
                Fill::Inferred(_) => 0,
                Fill::Observed(_) => 1,
                Fill::Disputed { .. } => 2,
                Fill::CheckedClear => 3,
            }] += 1;
            for (_, other) in CampaignBoard::atlas().neighbors(id).unwrap() {
                let to = other.id;
                let reading = map.side(id, to).unwrap();
                assert_eq!(map.side(to, id), Ok(reading));
                if let Some((west, _)) = hex.cell.alias {
                    assert_eq!(map.side(west, to), Ok(reading));
                }
                let cost = map.motorized_cost(id, to).unwrap();
                assert_eq!(cost, map.motorized_cost(to, id).unwrap());
                if !matches!(reading, Features::Assessed(_)) {
                    assert_eq!(cost.is_some(), reading == Features::CheckedAbsent);
                }
                if id < to {
                    sides[match reading {
                        Features::Unknown => 0,
                        Features::CheckedAbsent => 1,
                        Features::Provisional(marks)
                            if marks.iter().all(|m| m.status == Status::Candidate) =>
                        {
                            2
                        }
                        Features::Provisional(marks)
                            if marks.iter().all(|m| m.status == Status::Observed) =>
                        {
                            3
                        }
                        Features::Provisional(_) => 4,
                        Features::Assessed(_) => 5,
                        Features::Amended(_) => 6,
                    }] += 1;
                }
            }
        }
        assert_eq!(aliases, 91);
        assert_eq!(fills, [6952, 83, 2, 42]);
        assert_eq!(sides, [16459, 65, 4079, 77, 24, 35, 1]);
    }

    #[test]
    fn september_escarpment_has_no_inferred_high_side_or_price() {
        let map = Geography::atlas();
        for (from, to) in [("D2228", "D2328"), ("D2328", "D2228")] {
            assert_eq!(
                map.side(from, to),
                Ok(Features::Amended(Amendment {
                    kind: "escarpment",
                    high_side: None,
                    source: "data/external/sep1979-crosswalk.json:sep1979-001",
                }))
            );
            assert_eq!(map.motorized_cost(from, to), Ok(None));
        }
        // The adjacent map candidate remains independent of the amendment.
        let Features::Provisional(prior) = map.side("D2227", "D2328").unwrap() else {
            panic!("lost the separate printed-map candidate");
        };
        assert_eq!(prior[0].status, Status::Candidate);
        assert_eq!(prior[0].kind, "escarpment");
    }

    #[test]
    fn paired_opening_crossings_keep_uncertainties_and_price_both_directions() {
        let map = Geography::atlas();
        let patch: Vec<_> = (37..=41)
            .flat_map(|r| (18..=22).map(move |c| format!("C{r}{c}")))
            .collect();
        let mut counts = [0; 4];
        let (mut bars, mut elevations) = (0, 0);
        for a in &patch {
            for b in patch
                .iter()
                .filter(|b| a < *b && CampaignBoard::atlas().adjacent(a, b).unwrap())
            {
                let expected = match map.side(a, b).unwrap() {
                    Features::CheckedAbsent => {
                        counts[0] += 1;
                        Some(CLEAR)
                    }
                    Features::Assessed(side) => {
                        bars += usize::from(side.marks.contains(&"blue_bars"));
                        elevations += usize::from(side.high_side.is_some());
                        let capuzzo = a == "C4019" && b == "C4020";
                        if capuzzo {
                            assert!(side.uncertain);
                            assert_eq!(side.marks, ["track", "unfinished_railroad"]);
                            assert_eq!(side.high_side, None);
                        }
                        if (side.uncertain && !capuzzo) || side.high_side.is_some() {
                            counts[3] += 1;
                            None
                        } else {
                            match side.marks.as_slice() {
                                ["road"] => {
                                    counts[1] += 1;
                                    Some(EntryCost {
                                        half_cp: 1,
                                        half_bp: 1,
                                    })
                                }
                                ["track"] | ["track", "unfinished_railroad"] => {
                                    counts[2] += 1;
                                    Some(EntryCost {
                                        half_cp: 2,
                                        half_bp: 4,
                                    })
                                }
                                _ => panic!("unexpected certain crossing {a}/{b}"),
                            }
                        }
                    }
                    _ => panic!("missing assessment {a}/{b}"),
                };
                assert_eq!(map.motorized_cost(a, b), Ok(expected), "{a}/{b}");
                assert_eq!(map.motorized_cost(b, a), Ok(expected), "{b}/{a}");
            }
        }
        assert_eq!(counts, [21, 1, 6, 28]);
        assert_eq!((bars, elevations), (11, 8));
        for b in ["C4019", "C4020"] {
            let Features::Assessed(side) = map.side("C3920", b).unwrap() else {
                panic!()
            };
            assert_eq!(side.marks, ["possible_track"]);
            assert!(side.uncertain);
        }
        let Features::Assessed(side) = map.side("C4121", "C4020").unwrap() else {
            panic!()
        };
        assert_eq!(side.high_side, Some("C4020"));
        assert_eq!(side.marks, ["escarpment", "track"]);
        let Features::Assessed(road) = map.side("C4120", "C4020").unwrap() else {
            panic!()
        };
        assert_eq!(road.prior[0].kind, "unfinished_road");
        assert_eq!(map.hex("C4021").unwrap().fill, Fill::Observed("coast"));
        assert_eq!(map.hex("C4022").unwrap().fill, Fill::Observed("sea"));
        assert!(matches!(
            map.hex("C3721").unwrap().points(),
            Features::Provisional(_)
        ));
        assert_eq!(map.motorized_cost("C3721", "C3620"), Ok(None));
    }

    #[test]
    fn opening_route_changes_price_then_stops_at_blue_bars() {
        let map = Geography::atlas();
        let mut total = (0, 0);
        for pair in ["C3918", "C3919", "C3920"].windows(2) {
            let step = map.motorized_cost(pair[0], pair[1]).unwrap().unwrap();
            total.0 += step.half_cp;
            total.1 += step.half_bp;
        }
        assert_eq!(total, (6, 12));
        let Features::Assessed(side) = map.side("C3920", "C3921").unwrap() else {
            panic!()
        };
        assert_eq!(side.marks, ["blue_bars", "border"]);
        assert_eq!(map.motorized_cost("C3920", "C3921"), Ok(None));
    }

    #[test]
    fn checked_corridors_stop_at_the_first_unknown_side() {
        let map = Geography::atlas();
        for row in [11, 12, 13] {
            for col in 19..25 {
                let a = format!("B{row}{col}");
                let b = format!("B{row}{}", col + 1);
                assert_eq!(map.hex(&a).unwrap().points(), Features::CheckedAbsent);
                assert_eq!(
                    map.motorized_cost(&a, &b),
                    Ok(Some(EntryCost {
                        half_cp: 4,
                        half_bp: 8
                    }))
                );
            }
        }
        assert_eq!(map.side("B1219", "B1320"), Ok(Features::CheckedAbsent));
        assert_eq!(map.side("B1225", "B1226"), Ok(Features::Unknown));
        assert_eq!(map.hex("B1226").unwrap().points(), Features::Unknown);
        assert_eq!(map.motorized_cost("B1225", "B1226"), Ok(None));
        assert_eq!(
            map.motorized_cost("B1219", "B1221"),
            Err(Error::NotAdjacent)
        );
    }

    #[test]
    fn seam_crossings_retain_marks_without_promoting_them() {
        let map = Geography::atlas();
        for (a, b, kind) in [
            ("A0433", "B0401", "track"),
            ("B1233", "C1201", "track"),
            ("C4033", "D4001", "road"),
            ("D2033", "E2001", "track"),
        ] {
            let Features::Provisional(marks) = map.side(a, b).unwrap() else {
                panic!()
            };
            assert!(marks
                .iter()
                .any(|m| m.kind == kind && m.status == Status::Observed));
            assert_eq!(map.motorized_cost(a, b), Ok(None));
        }
        let Features::Provisional(marks) = map.side("D3601", "C3633").unwrap() else {
            panic!()
        };
        assert_eq!(
            marks.iter().map(|m| m.kind).collect::<Vec<_>>(),
            ["track", "unfinished_railroad"]
        );
        let Features::Provisional(marks) = map.side("A1934", "A2033").unwrap() else {
            panic!()
        };
        assert_eq!(marks[0].status, Status::Candidate);
        assert_eq!(marks[0].source, "data/features/routes.jsonl:166");
        for (alias, next, western, eastern) in [
            ("A5534", "B5502", "coast", "heavy_vegetation"),
            ("B4534", "C4502", "clear", "rock_gravel"),
        ] {
            assert_eq!(
                map.hex(alias).unwrap().fill,
                Fill::Disputed { western, eastern }
            );
            assert_eq!(map.motorized_cost(next, alias), Ok(None));
        }
    }

    #[test]
    fn places_boxes_water_and_inset_remain_distinct() {
        let map = Geography::atlas();
        assert_eq!(map.map_box("Tobruk").unwrap().kind, "holding");
        assert_eq!(map.hex("C4807").unwrap().place, Some("Tobruk"));
        assert_eq!(map.map_box("Tripoli").unwrap().kind, "off_map_land");
        assert_eq!(
            map.side("Tripoli", "A0101"),
            Err(Error::Address(LookupError::OffMapBox))
        );
        assert_eq!(map.hex("b1901"), Err(LookupError::UnknownAddress));
        assert_eq!(map.hex("D3334").unwrap().fill, Fill::Inferred("sea"));
        assert_eq!(map.motorized_cost("D3334", "D3333"), Ok(None));
        assert_eq!(map.side("M0101", "A0101"), Err(Error::NotAdjacent));
        assert_eq!(map.side("M0101", "M0102"), Ok(Features::Unknown));
        assert_eq!(map.hex("M0106").unwrap().place, Some("Hal Far"));
        let Features::Provisional(marks) = map.hex("E3714").unwrap().points() else {
            panic!()
        };
        assert!(marks
            .iter()
            .any(|m| m.kind == "port" && m.status == Status::Disputed));
    }
}
