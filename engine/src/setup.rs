//! §64.2–4 full campaign, September III 1940, GT 1 OpStage 1.
//! Bounded land opening, not a complete order of battle or movement authority.
//! Regenerate with python -m campaign.campaign_setup. See fixtures/setup.md.
//! Only the trusted host owns Setup and binds the authenticated side.

pub mod air_stocks;
pub mod first_line;
pub mod libyan_deployment;
pub mod opening_dumps;
pub mod strength;
pub mod tank_command;

use crate::board::{CampaignBoard, Grid};
use crate::calendar::CampaignDate;
use crate::Side;
use std::collections::{BTreeMap, BTreeSet};

const LAND: &str = include_str!("../fixtures/setup.tsv");
const TRUCKS: &str = include_str!("../fixtures/setup-trucks.tsv");

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidFixture,
    Duplicate,
    /// Unknown, ambiguous and opposing front ids are indistinguishable.
    Unknown,
    NotCityChoice,
    OutsideArea,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Placement {
    Hex(&'static str),
    Box(&'static str),
    /// Exact alternatives from §60.41 and the location register.
    City(&'static str),
    /// Requires further geography and stacking checks, §59.2.
    Area(&'static str),
    /// §60.31 B4827 vs p155 and location register A4827.
    DisputedBenghazi,
    /// Normal destination under §§20.14–15. No diversion or arrival adjudicated.
    Deferred {
        date: CampaignDate,
        stage: u8,
        default_entry: &'static str,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Record {
    pub name: &'static str,
    pub side: Side,
    /// Catalog color group, not necessarily the unit's nationality.
    pub faction: &'static str,
    pub label: Option<&'static str>,
    /// Zero or multiple candidates leave the physical identity unresolved.
    pub candidates: Vec<&'static str>,
    pub arrives: &'static str,
    pub placement: Placement,
    /// OA membership, not an assertion of independent counter representation.
    pub formation: Option<&'static str>,
    /// Keyed by record name, even when the host's physical id is unresolved.
    pub attached_to: Option<&'static str>,
    /// Printed OA entry, retaining N even when the maximum has been checked.
    pub toe: Option<&'static str>,
    pub source: &'static str,
    /// Selected Unit Characteristics Chart ID and initial TOE points.
    /// Neither a rated movement allowance nor independent deployment follows.
    pub code: Option<&'static str>,
    pub deployed_toe: Option<u16>,
}

impl Record {
    /// A sole candidate can still be provisional. See the row's source.
    pub fn front(&self) -> Option<&'static str> {
        match self.candidates.as_slice() {
            [id] => Some(id),
            _ => None,
        }
    }

    pub fn in_training(&self) -> bool {
        self.name == "6th Australian Division"
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FirstLine {
    pub side: Side,
    pub location: Placement,
    pub light: u16,
    pub medium: u16,
    pub heavy: u16,
}

pub struct Setup {
    records: Vec<Record>,
    trucks: Vec<FirstLine>,
    // Proposals never replace the printed alternatives in Record.
    proposed: BTreeMap<&'static str, &'static str>,
}

/// An owner-bound planning handle. The host supplies the authenticated
/// side. A proposal contains only the owner's front ID and desired hex.
pub struct CityPlanner<'a> {
    setup: &'a mut Setup,
    side: Side,
}

pub struct Seat<'a> {
    setup: &'a Setup,
    side: Side,
}

fn optional(s: &'static str) -> Option<&'static str> {
    (s != "-").then_some(s)
}

fn number(s: &str) -> Result<u16, Error> {
    let n = s.parse::<u16>().map_err(|_| Error::InvalidFixture)?;
    (n.to_string() == s)
        .then_some(n)
        .ok_or(Error::InvalidFixture)
}

fn location(side: Side, raw: &'static str, arrives: &str) -> Result<Placement, Error> {
    use Placement::*;
    if arrives != "D" {
        let (stage, turn) = arrives.split_once('/').ok_or(Error::InvalidFixture)?;
        let stage = number(stage)?;
        let turn = u8::try_from(number(turn)?).map_err(|_| Error::InvalidFixture)?;
        if raw != "-" || !(1..=3).contains(&stage) || (turn, stage) <= (1, 1) {
            return Err(Error::InvalidFixture);
        }
        return Ok(Deferred {
            date: CampaignDate::from_turn(turn).map_err(|_| Error::InvalidFixture)?,
            stage: stage as u8,
            default_entry: if side == Side::Axis {
                "Tripoli"
            } else {
                "Cairo"
            },
        });
    }
    let check = |id: &str| {
        CampaignBoard::atlas()
            .resolve(id)
            .is_ok_and(|cell| cell.grid == Grid::Mainland && cell.id == id)
    };
    match (side, raw) {
        (Side::Axis, "Tripoli" | "Tripolitania") => Ok(Box(raw)),
        (Side::Axis, "B4827?A4827") if check("B4827") && check("A4827") => Ok(DisputedBenghazi),
        (Side::Axis, "Libya" | "A/B" | "C0716+3") | (Side::Commonwealth, "D/E") => Ok(Area(raw)),
        (
            Side::Commonwealth,
            "E3613,E3714" | "E1730,E1829,E1830,E1930,E1931" | "E1730,E1829,E1830,E1930,E1931,E1430",
        ) if raw.split(',').all(check) => Ok(City(raw)),
        _ if check(raw) => Ok(Hex(raw)),
        _ => Err(Error::InvalidFixture),
    }
}

fn front_matches(id: &str, faction: &str) -> bool {
    let [b's', s, t, b'-', b'r', r, u, b'-', b'c', c, v] = *id.as_bytes() else {
        return false;
    };
    let pair = |a: u8, b: u8| {
        if a.is_ascii_digit() && b.is_ascii_digit() {
            (a - b'0') * 10 + b - b'0'
        } else {
            0
        }
    };
    (1..=10).contains(&pair(r, u))
        && (1..=20).contains(&pair(c, v))
        && matches!(
            (pair(s, t), faction),
            (1 | 2, "Italian")
                | (3, "Italian Blackshirt")
                | (5, "New Zealand" | "Allied")
                | (7 | 8, "British")
                | (8, "Australian" | "Indian")
        )
}

impl Setup {
    pub fn opening() -> Result<Self, Error> {
        Self::read(LAND, TRUCKS)
    }

    pub fn seat(&self, side: Side) -> Seat<'_> {
        Seat { setup: self, side }
    }

    pub fn city_planner(&mut self, authenticated: Side) -> CityPlanner<'_> {
        CityPlanner {
            setup: self,
            side: authenticated,
        }
    }

    // The generated data are compiled in. Never parse a client-supplied roster.
    fn read(land: &'static str, trucks: &'static str) -> Result<Self, Error> {
        use Error::*;
        let mut records = Vec::new();
        let mut names = BTreeSet::new();
        let mut ids = BTreeSet::new();
        let mut lines = land.lines();
        if lines.next() != Some("record\tside\tfaction\tlabel\tcandidates\tarrives\tlocation\tformation\tattached_to\ttoe\tsource\tcode\tdeployed_toe") {
            return Err(InvalidFixture);
        }
        for line in lines {
            let fields: Vec<_> = line.split('\t').collect();
            let [name, side, faction, label, raw, arrives, place, formation, host, toe, source, code, deployed_toe] =
                fields[..]
            else {
                return Err(InvalidFixture);
            };
            if fields.iter().any(|s| s.is_empty() || s.trim() != *s) || name == "-" || source == "-"
            {
                return Err(InvalidFixture);
            }
            let side = match (side, faction) {
                ("Axis", "Italian" | "Italian Blackshirt") => Side::Axis,
                (
                    "Commonwealth",
                    "British" | "Indian" | "Australian" | "New Zealand" | "Allied",
                ) => Side::Commonwealth,
                _ => return Err(InvalidFixture),
            };
            let candidates: Vec<_> = optional(raw)
                .into_iter()
                .flat_map(|s| s.split(','))
                .collect();
            if candidates.is_empty() != (label == "-")
                || candidates.iter().any(|id| !front_matches(id, faction))
                || candidates.windows(2).any(|pair| pair[0] >= pair[1])
            {
                return Err(InvalidFixture);
            }
            let code = optional(code);
            let deployed_toe = optional(deployed_toe).map(number).transpose()?;
            if code.is_some() != deployed_toe.is_some()
                || deployed_toe == Some(0)
                || code.is_some() && (toe == "-" || arrives != "D" || candidates.len() != 1)
            {
                return Err(InvalidFixture);
            }
            let record = Record {
                name,
                side,
                faction,
                label: optional(label),
                candidates,
                arrives,
                placement: location(side, place, arrives)?,
                formation: optional(formation),
                attached_to: optional(host),
                toe: optional(toe),
                source,
                code,
                deployed_toe,
            };
            if !names.insert(name) || record.front().is_some_and(|id| !ids.insert(id)) {
                return Err(Duplicate);
            }
            records.push(record);
        }
        for r in &records {
            if r.front().is_none() && r.candidates.iter().any(|id| ids.contains(id)) {
                return Err(Duplicate);
            }
            // §§4.25 and 19.14 allow a battalion's host to be attached in turn.
            // Every link must stay within one owner's hex and reach a root.
            let mut chain = BTreeSet::new();
            let mut next = r.attached_to;
            while let Some(host) = next {
                if !matches!(r.placement, Placement::Hex(_)) || !chain.insert(host) {
                    return Err(InvalidFixture);
                }
                next = records
                    .iter()
                    .find(|h| h.name == host && h.side == r.side && h.placement == r.placement)
                    .ok_or(InvalidFixture)?
                    .attached_to;
            }
        }
        let mut pools = Vec::new();
        let mut lines = trucks.lines();
        if lines.next() != Some("side\tlocation\tlight\tmedium\theavy\tsource") {
            return Err(InvalidFixture);
        }
        for line in lines {
            let fields: Vec<_> = line.split('\t').collect();
            let [side, raw, light, medium, heavy, source] = fields[..] else {
                return Err(InvalidFixture);
            };
            let side = match (side, source) {
                ("Axis", "60.31") => Side::Axis,
                ("Commonwealth", "60.41") => Side::Commonwealth,
                _ => return Err(InvalidFixture),
            };
            let location = location(side, raw, "D")?;
            let pool = FirstLine {
                side,
                location,
                light: number(light)?,
                medium: number(medium)?,
                heavy: number(heavy)?,
            };
            if (pool.light, pool.medium, pool.heavy) == (0, 0, 0)
                || !records
                    .iter()
                    .any(|r| r.side == side && r.placement == location)
                || pools
                    .iter()
                    .any(|p: &FirstLine| p.side == side && p.location == location)
            {
                return Err(InvalidFixture);
            }
            pools.push(pool);
        }
        if records.len() != 161 || pools.len() != 25 {
            return Err(InvalidFixture);
        }
        Ok(Self {
            records,
            trucks: pools,
            proposed: BTreeMap::new(),
        })
    }
}

impl<'a> Seat<'a> {
    pub fn owned(&self) -> impl Iterator<Item = &'a Record> {
        let side = self.side;
        self.setup.records.iter().filter(move |r| r.side == side)
    }

    pub fn first_line(&self) -> impl Iterator<Item = &'a FirstLine> {
        let side = self.side;
        self.setup.trucks.iter().filter(move |r| r.side == side)
    }

    pub fn find(&self, front: &str) -> Result<&'a Record, Error> {
        self.owned()
            .find(|r| r.front() == Some(front))
            .ok_or(Error::Unknown)
    }

    /// Last provisional city selection for this owner's unit only.
    pub fn proposed_city(&self, front: &str) -> Result<Option<&'static str>, Error> {
        if !matches!(self.find(front)?.placement, Placement::City(_)) {
            return Err(Error::NotCityChoice);
        }
        Ok(self.setup.proposed.get(front).copied())
    }

    /// §59.2 validate one owner's city selection. A proposal only, pending
    /// stacking, formation and truck assignment. No area or movement authority.
    pub fn choose_city(&self, front: &str, hex: &str) -> Result<&'static str, Error> {
        let Placement::City(choices) = self.find(front)?.placement else {
            return Err(Error::NotCityChoice);
        };
        choices
            .split(',')
            .find(|&id| id == hex)
            .ok_or(Error::OutsideArea)
    }
}

impl CityPlanner<'_> {
    /// Revise one private proposal after validating ownership and the
    /// printed alternatives. This leaves stacking and deployment pending.
    pub fn propose(&mut self, front: &str, hex: &str) -> Result<(), Error> {
        let owner = self.setup.seat(self.side);
        let destination = owner.choose_city(front, hex)?;
        let id = owner.find(front)?.front().ok_or(Error::Unknown)?;
        self.setup.proposed.insert(id, destination);
        Ok(())
    }
}

/// §60.7 opening construction and §60.6 first-turn initiative.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Opening {
    pub date: CampaignDate,
    pub stage: u8,
    pub initiative: Side,
    pub railhead: &'static str,
    pub tobruk_efficiency: u8,
    pub minefields: u16,
    pub fortifications: u16,
    pub non_rail_pipelines: u16,
}

impl Setup {
    pub fn start(&self) -> Opening {
        Opening {
            date: CampaignDate::from_turn(1).expect("campaign opening"),
            stage: 1,
            initiative: Side::Axis,
            railhead: "D3714",
            tobruk_efficiency: 7,
            minefields: 0,
            fortifications: 0,
            non_rail_pipelines: 0,
        }
    }
}

/// §§59.51–53, 60.34 and 60.44. Unallocated pools are never on-map stocks.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SupplySite {
    Fixed(Placement),
    MobileDump(&'static str),
    AirFacilities,
    Unlimited(&'static str),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Supply {
    pub site: SupplySite,
    /// Printed points in ammo, fuel, stores, water order. None means the
    /// scenario provides no finite figure, including a dash or omitted water.
    pub points: [Option<u16>; 4],
}

impl Seat<'_> {
    pub fn supplies(&self) -> &'static [Supply] {
        use Placement::{Box, DisputedBenghazi, Hex};
        use SupplySite::*;
        const fn pool(site: SupplySite, a: Option<u16>, f: u16, s: u16, w: Option<u16>) -> Supply {
            Supply {
                site,
                points: [a, Some(f), Some(s), w],
            }
        }
        const AXIS: &[Supply] = &[
            pool(Fixed(Hex("C4807")), Some(200), 2000, 500, None),
            pool(Fixed(Hex("C4321")), Some(100), 1000, 200, None),
            pool(Fixed(DisputedBenghazi), Some(100), 250, 100, None),
            pool(Fixed(Hex("B5925")), None, 250, 50, None),
            pool(Fixed(Box("Tripoli")), Some(250), 5000, 250, None),
            pool(MobileDump("Dump 1"), Some(1000), 1500, 1500, Some(200)),
            pool(MobileDump("Dump 2"), Some(1000), 1500, 1000, Some(200)),
            pool(Fixed(Hex("C0716")), Some(100), 50, 50, None),
            pool(AirFacilities, Some(1200), 850, 100, Some(100)),
        ];
        const COMMONWEALTH: &[Supply] = &[
            pool(Fixed(Hex("D3714")), Some(1000), 3000, 4000, None),
            pool(Fixed(Hex("C4131")), Some(250), 500, 100, None),
            pool(MobileDump("Dump I"), Some(500), 750, 500, None),
            pool(AirFacilities, Some(200), 250, 50, None),
            Supply {
                site: Unlimited("Cairo"),
                points: [None; 4],
            },
            Supply {
                site: Unlimited("Alexandria"),
                points: [None; 4],
            },
        ];
        match self.side {
            Side::Axis => AXIS,
            Side::Commonwealth => COMMONWEALTH,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::{Month, Week};
    use crate::roster::Roster;
    use Side::*;

    #[test]
    fn opening_and_deferred_weeks_use_stage_before_turn() {
        let setup = Setup::opening().unwrap();
        let start = setup.start();
        assert_eq!(start.date.date(), (1940, Month::September, Week::III));
        assert_eq!((start.stage, start.initiative), (1, Axis));
        assert_eq!((start.railhead, start.tobruk_efficiency), ("D3714", 7));
        for (side, id, turn, stage, month, week, entry) in [
            (
                Axis,
                "s01-r08-c10",
                10,
                3,
                Month::November,
                Week::IV,
                "Tripoli",
            ),
            (
                Commonwealth,
                "s05-r07-c18",
                1,
                3,
                Month::September,
                Week::III,
                "Cairo",
            ),
            (
                Commonwealth,
                "s08-r01-c04",
                5,
                1,
                Month::October,
                Week::III,
                "Cairo",
            ),
            (
                Commonwealth,
                "s08-r08-c13",
                11,
                1,
                Month::December,
                Week::I,
                "Cairo",
            ),
        ] {
            let r = setup.seat(side).find(id).unwrap();
            let date = CampaignDate::from_turn(turn).unwrap();
            assert_eq!(date.date(), (1940, month, week));
            assert_eq!(
                r.placement,
                Placement::Deferred {
                    date,
                    stage,
                    default_entry: entry
                }
            );
        }
    }

    #[test]
    fn replay_preserves_roster_and_owner_boundaries() {
        let setup = Setup::opening().unwrap();
        let replay = Setup::opening().unwrap();
        let roster = Roster::opening().unwrap();
        for (side, total, singles, deferred, trucks) in
            [(Axis, 106, 87, 14, 13), (Commonwealth, 55, 52, 12, 12)]
        {
            let seat = setup.seat(side);
            assert!(seat.owned().eq(replay.seat(side).owned()));
            assert_eq!(seat.owned().count(), total);
            assert_eq!(
                seat.owned().filter(|r| r.front().is_some()).count(),
                singles
            );
            assert_eq!(
                seat.owned()
                    .filter(|r| matches!(r.placement, Placement::Deferred { .. }))
                    .count(),
                deferred
            );
            assert_eq!(seat.first_line().count(), trucks);
            for id in seat.owned().flat_map(|r| &r.candidates) {
                assert_eq!(setup.seat(side.other()).find(id), Err(Error::Unknown));
            }
            for prior in roster.seat(side).owned() {
                let now = seat.find(prior.id).unwrap();
                assert_eq!(
                    (now.label, now.arrives, now.toe),
                    (Some(prior.label), prior.arrives, prior.toe)
                );
                if let Some(id) = prior.hex {
                    assert_eq!(now.placement, Placement::Hex(id));
                }
                if let Some(host) = prior.attached_to {
                    assert_eq!(now.attached_to, Some(seat.find(host).unwrap().name));
                }
            }
        }
    }

    #[test]
    fn c3920_owner_sees_eleven_records_represented_by_one_division() {
        let setup = Setup::opening().unwrap();
        let owner = setup.seat(Axis);
        let other = setup.seat(Commonwealth);
        let here = Placement::Hex("C3920");
        let hq = owner.find("s02-r03-c05").unwrap();
        let third = owner.find("s02-r03-c06").unwrap();
        let fourth = owner.find("s02-r03-c07").unwrap();
        assert_eq!(hq.label, Some("2 Libyan"));
        assert_eq!(third.label, Some("3 Libyan"));
        assert_eq!(fourth.label, Some("4 Libyan"));
        assert_eq!(owner.owned().filter(|r| r.placement == here).count(), 11);
        assert_eq!(owner.find("s02-r02-c06"), Err(Error::Unknown)); // Sibille
        for (id, code, strength, parent) in [
            ("s02-r03-c05", "b", 1, None),
            ("s02-r03-c06", "h", 1, Some(hq.name)),
            ("s02-r03-c08", "x", 5, Some(third.name)),
            ("s02-r03-c09", "x", 5, Some(third.name)),
            ("s02-r03-c10", "x", 5, Some(third.name)),
            ("s02-r03-c07", "h", 1, Some(hq.name)),
            ("s02-r04-c01", "x", 5, Some(fourth.name)),
            ("s02-r04-c02", "x", 5, Some(fourth.name)),
            ("s02-r04-c03", "x", 5, Some(fourth.name)),
            ("s02-r04-c04", "jj", 12, Some(hq.name)),
            ("s02-r06-c10", "k", 9, Some(hq.name)),
        ] {
            let r = owner.find(id).unwrap();
            assert_eq!((r.placement, r.arrives), (here, "D"));
            assert_eq!((r.code, r.deployed_toe), (Some(code), Some(strength)));
            assert_eq!(r.attached_to, parent);
            if code == "k" {
                assert_eq!((r.formation, r.toe), (Some("Trvli/LTC"), Some("9 x CV33")));
                assert!(r.source.contains("+p149-L11+catalog+"));
            } else {
                assert_eq!(r.formation, parent);
                assert!(r.source.contains("+s02-libyan+"));
            }
            assert_eq!(owner.choose_city(id, "C3920"), Err(Error::NotCityChoice));
            assert_eq!(other.find(id), Err(Error::Unknown));
        }
        assert_eq!(
            owner.owned().filter(|r| r.label == Some("IX(L)")).count(),
            1
        );
        let mut pools = owner.first_line().filter(|p| p.location == here);
        let pool = pools.next().unwrap();
        assert_eq!((pool.light, pool.medium, pool.heavy), (15, 15, 0));
        assert!(pools.next().is_none());
        assert!(!other.first_line().any(|p| p.location == here));
    }

    #[test]
    fn matruh_has_two_amended_assignments_and_three_separate_attachments() {
        let setup = Setup::opening().unwrap();
        let cw = setup.seat(Commonwealth);
        for (id, name) in [
            ("s07-r06-c12", "1st Buffs"),
            ("s07-r06-c14", "1st Hampshire"),
        ] {
            let r = cw.find(id).unwrap();
            assert_eq!((r.name, r.arrives, r.toe), (name, "D", Some("N")));
            assert_eq!(r.placement, Placement::Hex("D3714"));
            assert_eq!(r.formation, Some("Matruh Garrison"));
            assert_eq!(r.attached_to, None);
            assert!(r.source.contains("p122+sep1979-010"));
            assert_eq!(cw.choose_city(id, "E1730"), Err(Error::NotCityChoice));
            assert_eq!(setup.seat(Axis).find(id), Err(Error::Unknown));
        }
        let at_matruh = |r: &&Record| r.placement == Placement::Hex("D3714");
        assert_eq!(cw.owned().filter(at_matruh).count(), 6);
        assert_eq!(
            cw.owned()
                .filter(at_matruh)
                .filter(|r| r.attached_to == Some("Matruh Garrison"))
                .count(),
            3
        );
        assert_eq!(
            cw.first_line()
                .filter(|pool| pool.location == Placement::Hex("D3714"))
                .count(),
            1
        );
    }

    #[test]
    fn finite_placement_choices_are_owner_scoped() {
        let setup = Setup::opening().unwrap();
        let cw = setup.seat(Commonwealth);
        let axis = setup.seat(Axis);
        let hq = "s05-r05-c11";
        assert_eq!(cw.choose_city(hq, "E3714"), Ok("E3714"));
        assert_eq!(cw.choose_city(hq, "E3613"), Ok("E3613"));
        assert_eq!(cw.choose_city(hq, "E1430"), Err(Error::OutsideArea));
        assert_eq!(axis.choose_city(hq, "E3613"), Err(Error::Unknown));
        assert_eq!(axis.choose_city("bogus", "E3613"), Err(Error::Unknown));
        assert_eq!(
            cw.choose_city("s05-r07-c18", "E1730"),
            Err(Error::NotCityChoice)
        );
        assert!(cw.find("s08-r07-c07").unwrap().in_training());
        assert_eq!(cw.choose_city("s08-r07-c07", "E1430"), Ok("E1430"));
        assert_eq!(axis.find("s01-r06-c15"), Err(Error::Unknown));
        assert_eq!(cw.find("s07-r03-c06"), Err(Error::Unknown));
        assert!(axis.owned().any(|r| r.name == "Benghazi Garrison"
            && r.placement == Placement::DisputedBenghazi
            && r.front().is_none()));
        assert_eq!(
            axis.find("s02-r03-c13").unwrap().placement,
            Placement::Box("Tripolitania")
        );
        assert_eq!(
            cw.find("s07-r04-c11").unwrap().attached_to,
            Some("Matruh Garrison")
        );
        assert_eq!(axis.supplies().len(), 9);
        assert_eq!(cw.supplies().len(), 6);
        assert_eq!(
            cw.supplies()[0].points,
            [Some(1000), Some(3000), Some(4000), None]
        );
        assert_eq!(axis.supplies()[3].points, [None, Some(250), Some(50), None]);
    }

    #[test]
    fn all_city_proposals_remain_private_revisable_and_provisional() {
        // §60.41 names five Alexandria units, four Cairo units and the
        // Australian division in training, which may also choose Helwan.
        let cities = [
            "E3613", "E3714", "E1730", "E1829", "E1830", "E1930", "E1931", "E1430",
        ];
        let matrix = [
            ("s05-r05-c11", 0..2),
            ("s05-r05-c12", 0..2),
            ("s05-r09-c13", 0..2),
            ("s05-r09-c12", 0..2),
            ("s05-r10-c11", 0..2),
            ("s07-r07-c18", 2..7),
            ("s08-r08-c03", 2..7),
            ("s07-r06-c16", 2..7),
            ("s07-r03-c20", 2..7),
            ("s08-r07-c07", 2..8),
        ];
        let mut setup = Setup::opening().unwrap();
        let mut replay = Setup::opening().unwrap();
        let mut accepted = Vec::new();
        assert_eq!(
            setup
                .seat(Commonwealth)
                .owned()
                .filter(|r| matches!(r.placement, Placement::City(_)))
                .count(),
            matrix.len()
        );
        for (id, choices) in matrix {
            let mut last = None;
            for (i, &hex) in cities.iter().enumerate() {
                assert_eq!(setup.seat(Commonwealth).proposed_city(id), Ok(last));
                assert_eq!(setup.seat(Axis).proposed_city(id), Err(Error::Unknown));
                assert_eq!(
                    setup.city_planner(Axis).propose(id, hex),
                    Err(Error::Unknown)
                );
                let result = setup.city_planner(Commonwealth).propose(id, hex);
                if choices.contains(&i) {
                    assert_eq!(result, Ok(()));
                    accepted.push((id, hex));
                    last = Some(hex);
                } else {
                    assert_eq!(result, Err(Error::OutsideArea));
                }
                assert_eq!(setup.seat(Commonwealth).proposed_city(id), Ok(last));
            }
        }
        assert_eq!(accepted.len(), 36);
        for (id, hex) in accepted {
            replay.city_planner(Commonwealth).propose(id, hex).unwrap();
        }
        for (id, hex, error) in [
            ("s05-r05-c11", "e3714", Error::OutsideArea),
            ("s05-r05-c11", "E3714 ", Error::OutsideArea),
            ("s07-r06-c12", "E1730", Error::NotCityChoice), // fixed
            ("s05-r07-c18", "E1730", Error::NotCityChoice), // deferred
            ("s07-r07-c14", "E1730", Error::NotCityChoice), // area
            ("s07-r03-c06", "E1730", Error::Unknown),       // ambiguous
            ("s01-r08-c10", "E1730", Error::Unknown),       // opposing
            ("bogus", "E1730", Error::Unknown),
        ] {
            assert_eq!(
                setup.city_planner(Commonwealth).propose(id, hex),
                Err(error)
            );
        }
        assert_eq!(setup.proposed, replay.proposed);
        assert_eq!(setup.proposed.len(), 10);
        assert_eq!(setup.records, Setup::opening().unwrap().records);
        assert_eq!(setup.trucks, Setup::opening().unwrap().trucks);
        assert!(setup
            .seat(Commonwealth)
            .find("s08-r07-c07")
            .unwrap()
            .in_training());
    }

    #[test]
    fn reject_malformed_or_inconsistent_evidence() {
        for (before, after) in [
            ("record\t", "wrong\t"),
            ("s01-r08-c10", "s01-r00-c10"),
            ("s01-r08-c10", "s01-r10-c04"),
            ("s01-r08-c10", "s07-r04-c03"),
            ("3/10\t-", "4/10\t-"),
            ("3/10\t-", "3/112\t-"),
            ("3/10\t-", "3/10\tC3918"),
            ("3/1\t-", "1/1\t-"),
            ("D\tC3918", "D\t-"),
            ("D\tC3918", "D\tC9999"),
            ("D\tC3918", "D\tC4120"),
            // Nested hosts still forbid a cycle or attachment across hexes.
            ("C3920\t-\t-\tN", "C3920\t-\tVI Libyan Bn\tN"),
            ("C3920\t3rd Libyan Regt HQ", "C4020\t3rd Libyan Regt HQ"),
            ("+p169\tx\t5", "+p169\t-\t5"),
            ("+p169\tx\t5", "+p169\tx\t0"),
            ("D\tD3714", "D\tTripoli"),
            ("E3613,E3714", "E3613,E3613"),
            ("\tMatruh Garrison\t", "\t1 Essex\t"),
        ] {
            let data = LAND.replacen(before, after, 1);
            assert_ne!(data, LAND);
            assert!(
                Setup::read(data.leak(), TRUCKS).is_err(),
                "{before} -> {after}"
            );
        }
        for data in [
            TRUCKS.replacen("C4218", "C9999", 1),
            TRUCKS.replacen("25", "-1", 1),
            TRUCKS.replacen("C4218", "C4120", 1),
            TRUCKS.replacen("60.31", "60.41", 1),
        ] {
            assert!(Setup::read(LAND, data.leak()).is_err());
        }
        assert!(Setup::read("", TRUCKS).is_err());
    }
}
