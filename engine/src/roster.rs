//! Provisional front candidates for the §64.3 full campaign opening (§60.31,
//! §60.41). Rebuild with python -m campaign.export_roster. No reverse faces,
//! label lookup, later arrivals, optional §59.2 regrouping or movement authority.
//! A sole catalog match is still provisional (docs/september-formations.md).
//! The host binds the authenticated side and hands policy only a Seat.

use crate::Side;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Candidate {
    pub id: &'static str,
    pub side: Side,
    pub nationality: &'static str,
    pub label: &'static str,
    /// §4.45 OA notation. Only D is deployed at this opening.
    pub arrives: &'static str,
    pub hex: Option<&'static str>,
    /// Printed organization, independent of which counter represents it
    /// (§3.1 addendum, §§19.11–14). These designations are not physical IDs.
    pub parent: Option<&'static str>,
    pub regiment: Option<&'static str>,
    /// Physical front candidate representing this unit (§4.25).
    pub attached_to: Option<&'static str>,
    /// OA entry only, never a computed current strength. N remains literal.
    pub toe: Option<&'static str>,
    pub source: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidFixture,
    DuplicatePhysicalId,
    /// Opposing, ambiguous, unsupported and unknown identities look alike.
    Unknown,
    NotDeployed,
    Attached,
    EmptySelection,
}

pub struct Roster(Vec<Candidate>);

pub struct Seat<'a> {
    roster: &'a Roster,
    side: Side,
}

fn optional(value: &'static str) -> Option<&'static str> {
    (value != "-").then_some(value)
}

impl Roster {
    pub fn opening() -> Result<Self, Error> {
        Self::read(include_str!("../fixtures/roster.tsv"))
    }

    fn read(data: &'static str) -> Result<Self, Error> {
        let mut units = Vec::<Candidate>::new();
        for line in data.lines().skip(1) {
            let fields: Vec<_> = line.split('\t').collect();
            if fields.iter().any(|s| s.is_empty()) {
                return Err(Error::InvalidFixture);
            }
            let [id, side, nationality, label, arrives, hex, parent, regiment, attached, toe, source] =
                fields[..]
            else {
                return Err(Error::InvalidFixture);
            };
            let side = match (side, nationality) {
                ("Axis", "Italian") => Side::Axis,
                ("Commonwealth", "British") => Side::Commonwealth,
                _ => return Err(Error::InvalidFixture),
            };
            if units.iter().any(|u| u.id == id) {
                return Err(Error::DuplicatePhysicalId);
            }
            if !matches!((arrives, hex), ("3/10", "-")) && !(arrives == "D" && hex != "-") {
                return Err(Error::InvalidFixture);
            }
            units.push(Candidate {
                id,
                side,
                nationality,
                label,
                arrives,
                hex: optional(hex),
                parent: optional(parent),
                regiment: optional(regiment),
                attached_to: optional(attached),
                toe: optional(toe),
                source,
            });
        }
        if units.is_empty() {
            return Err(Error::InvalidFixture);
        }
        // This slice has only one level of explicit attachments. Require a
        // deployed, separately represented friendly counter in the same hex.
        for unit in &units {
            if let Some(id) = unit.attached_to {
                if !units.iter().any(|host| {
                    host.id == id
                        && host.side == unit.side
                        && host.hex.is_some()
                        && host.hex == unit.hex
                        && host.attached_to.is_none()
                }) {
                    return Err(Error::InvalidFixture);
                }
            }
        }
        Ok(Self(units))
    }

    pub fn seat(&self, side: Side) -> Seat<'_> {
        Seat { roster: self, side }
    }
}

impl Seat<'_> {
    /// Includes attached and pending records, in stable fixture order.
    pub fn owned(&self) -> impl Iterator<Item = &Candidate> {
        self.roster.0.iter().filter(|u| u.side == self.side)
    }

    /// Separately represented counters only. The presence of a candidate
    /// does not establish a legal action, phase, capability or stacking room.
    pub fn represented(&self) -> impl Iterator<Item = &Candidate> {
        self.owned()
            .filter(|u| u.hex.is_some() && u.attached_to.is_none())
    }

    /// Check a proposed nonempty selection against this immutable opening.
    /// No client-provided location, face, side or organization is accepted.
    pub fn select(&self, ids: &[&str]) -> Result<Vec<&Candidate>, Error> {
        if ids.is_empty() {
            return Err(Error::EmptySelection);
        }
        let mut selected = Vec::new();
        for id in ids {
            let unit = self.owned().find(|u| u.id == *id).ok_or(Error::Unknown)?;
            if unit.hex.is_none() {
                return Err(Error::NotDeployed);
            }
            if unit.attached_to.is_some() {
                return Err(Error::Attached);
            }
            if selected.contains(&unit) {
                return Err(Error::DuplicatePhysicalId);
            }
            selected.push(unit);
        }
        Ok(selected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_keeps_both_tanks_with_their_divisions_without_reassignment() {
        let roster = Roster::opening().unwrap();
        let axis = roster.seat(Side::Axis);
        assert_eq!(axis.owned().count(), 5);
        assert_eq!(axis.represented().count(), 2);
        for (tank, hq, hex) in [
            ("s02-r06-c03", "s01-r10-c04", "C3918"),
            ("s02-r06-c04", "s01-r01-c17", "C4120"),
        ] {
            let unit = axis.owned().find(|u| u.id == tank).unwrap();
            assert_eq!(unit.parent, Some("Libyan Tank Command"));
            assert_eq!(unit.regiment, Some("Aresca"));
            assert_eq!(unit.toe, Some("9 x CV33"));
            assert_eq!(unit.attached_to, Some(hq));
            assert_eq!(unit.hex, Some(hex));
            assert_eq!(axis.select(&[hq]).unwrap()[0].hex, Some(hex));
            assert_eq!(axis.select(&[hq, tank]), Err(Error::Attached));
        }
        assert_eq!(axis.select(&["s01-r08-c10"]), Err(Error::NotDeployed));
    }

    #[test]
    fn detached_units_keep_their_assignment_and_share_hexes() {
        let roster = Roster::opening().unwrap();
        let cw = roster.seat(Side::Commonwealth);
        assert_eq!(cw.owned().count(), 5);
        assert_eq!(cw.represented().count(), 5);
        let group = cw.select(&["s07-r04-c05", "s07-r04-c09"]).unwrap();
        assert!(group
            .iter()
            .all(|u| u.hex == Some("C3922") && u.parent == Some("7Spt/7")));
        let tank = cw.select(&["s07-r04-c03"]).unwrap()[0];
        assert_eq!((tank.hex, tank.toe), (Some("C3520"), Some("7 x A9")));
    }

    #[test]
    fn seat_does_not_resolve_enemy_ids_labels_alternate_faces_or_ambiguous_pieces() {
        let roster = Roster::opening().unwrap();
        let axis = roster.seat(Side::Axis);
        for id in [
            "s07-r04-c03",
            "63",
            "s01-r02-c16",
            "s01-r01-c17:back",
            "s09-r01-c01",
            "",
        ] {
            assert_eq!(axis.select(&[id]), Err(Error::Unknown));
        }
        let cw = roster.seat(Side::Commonwealth);
        for unit in axis.owned() {
            assert_eq!(cw.select(&[unit.id]), Err(Error::Unknown));
        }
        assert_eq!(cw.select(&[]), Err(Error::EmptySelection));
        assert_eq!(
            cw.select(&["s07-r04-c03"; 2]),
            Err(Error::DuplicatePhysicalId)
        );
    }

    #[test]
    fn bad_opening_cannot_duplicate_a_piece_or_split_an_attachment() {
        const ROW: &str = "s01-r01-c17\tAxis\tItalian\t63 Cir\tD\tC4120\t-\t-\t-\tN\tsep1979-63-01";
        let repeated = format!("header\n{ROW}\n{ROW}");
        assert_eq!(
            Roster::read(repeated.leak()).err(),
            Some(Error::DuplicatePhysicalId)
        );
        let split = include_str!("../fixtures/roster.tsv").replacen("C4120", "C3918", 1);
        assert_eq!(
            Roster::read(split.leak()).err(),
            Some(Error::InvalidFixture)
        );
    }
}
