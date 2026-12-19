//! Land + Logistics, one on-map draw after entry (§§52.11–17, PDF p. 68).
//! The referee owns the well, entry, dice, errors and receipt. Authenticate
//! the viewer outside this module. Send only knowledge(viewer) and the
//! drawing side's own receipt. Never publish the host dice stream or cursor.
//!
//! The host establishes legal movement, the actual source and usable cargo
//! space after other loads, and issues one Entry per qualifying arrival.
//! Repeated attempts without moving and drawing from a known bad well are
//! outside this slice. No stage reset or draw in the distribution segment
//! is inferred. Excludes box supply, automatic oasis subsistence, pipelines
//! and railroad access, poisoning/sweetening actions (§52.8, p. 100),
//! combined poison and depletion, dumps, transport and usage (§§52.4–6,
//! pp. 68–69). A wadi alone is never a source (§29.55).

use crate::Side;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Source {
    Village,
    Bir,
    MajorCity,
    Oasis,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Trouble {
    Depleted,
    Poisoned,
}

/// Referee setup. Secret means only the indicated side has been informed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Condition {
    Usable,
    Secret(Side, Trouble),
    Revealed(Trouble),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Knowledge {
    Unlimited,
    Unconfirmed,
    Known(Trouble),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Request {
    Table,
    Points(u32),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    MissingHex,
    ImpossibleCondition,
    WrongSide,
    WrongHex,
    UnsupportedRepeat,
    NoCp,
    InvalidLoad,
    WrongRequest,
    InvalidQuantity,
    UnsupportedOverflowDisposition,
    KnownUnavailable,
    MissingDie,
    InvalidDie,
    ExtraDice,
}

/// Referee-only. The host associates the map section with the hex.
pub struct Well {
    hex: String,
    source: Source,
    condition: Condition,
}

/// Referee-only post-movement balances for an otherwise eligible unit.
pub struct Entry {
    side: Side,
    hex: String,
    cp: u32,
    water: u32,
    capacity: u32,
    used: bool,
}

/// Private to the drawer. A newly depleted well still yields its full result.
/// On discovering a pre-existing secret, points is zero and both dice absent.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub points: u32,
    pub availability: Option<u8>,
    pub secret_roll: Option<u8>,
    pub trouble: Option<Trouble>,
}

impl Entry {
    pub fn new(side: Side, hex: &str, cp: u32, water: u32, capacity: u32) -> Result<Self, Error> {
        if hex.trim().is_empty() {
            return Err(Error::MissingHex);
        }
        if water > capacity {
            return Err(Error::InvalidLoad);
        }
        Ok(Self {
            side,
            hex: hex.into(),
            cp,
            water,
            capacity,
            used: false,
        })
    }

    pub fn cp(&self) -> u32 {
        self.cp
    }
    pub fn water(&self) -> u32 {
        self.water
    }
}

// §52.7, PDF p. 109. The prose in §52.13 calls the Town row "village".
// Each pair is (points, requires a second, secret die).
const TOWN: [(u32, bool); 6] = [
    (100, false),
    (150, false),
    (200, false),
    (300, false),
    (350, true),
    (500, true),
];
const BIR: [(u32, bool); 6] = [
    (50, false),
    (100, false),
    (150, false),
    (200, true),
    (300, true),
    (400, true),
];

impl Source {
    fn table(self) -> Option<&'static [(u32, bool); 6]> {
        match self {
            Self::Village => Some(&TOWN),
            Self::Bir => Some(&BIR),
            Self::MajorCity | Self::Oasis => None,
        }
    }
}

impl Well {
    pub fn new(hex: &str, source: Source, condition: Condition) -> Result<Self, Error> {
        if hex.trim().is_empty() {
            return Err(Error::MissingHex);
        }
        if source.table().is_none() && condition != Condition::Usable {
            return Err(Error::ImpossibleCondition);
        }
        Ok(Self {
            hex: hex.into(),
            source,
            condition,
        })
    }

    pub fn knowledge(&self, viewer: Side) -> Knowledge {
        match self.condition {
            Condition::Revealed(t) => Knowledge::Known(t),
            Condition::Secret(owner, t) if owner == viewer => Knowledge::Known(t),
            _ if self.source.table().is_none() => Knowledge::Unlimited,
            _ => Knowledge::Unconfirmed,
        }
    }

    /// Record a voluntary disclosure by the informed side (§§52.14, 52.16).
    /// Until disclosure or paid discovery the opponent learns nothing.
    /// The host supplies the decision, without adding a phase or CP charge.
    pub fn disclose(&mut self, actor: Side) {
        if let Condition::Secret(owner, trouble) = self.condition {
            if actor == owner {
                self.condition = Condition::Revealed(trouble);
            }
        }
    }

    /// §52.15 and §29.53. Call immediately for every well in the affected
    /// section only. Rain does not sweeten a poisoned well.
    pub fn rain_here(&mut self) {
        if matches!(
            self.condition,
            Condition::Secret(_, Trouble::Depleted) | Condition::Revealed(Trouble::Depleted)
        ) {
            self.condition = Condition::Usable;
        }
    }

    /// Supply exactly the referee rolls for this attempt in order. A bad
    /// transcript rejects atomically. Errors about dice are host diagnostics.
    /// For finite sources we support loads that fit *every* cell, so neither
    /// overflow nor a secret condition can be probed by trying a small load.
    /// This is a scope limit, not a minimum capacity rule in §52.
    pub fn draw(
        &mut self,
        actor: Side,
        entry: &mut Entry,
        request: Request,
        dice: &[u8],
    ) -> Result<Receipt, Error> {
        if actor != entry.side {
            return Err(Error::WrongSide);
        }
        if entry.hex != self.hex {
            return Err(Error::WrongHex);
        }
        if entry.used {
            return Err(Error::UnsupportedRepeat);
        }
        if entry.cp == 0 {
            return Err(Error::NoCp);
        }
        let room = entry.capacity - entry.water;
        // September 1979 print, p. 2 col. 3, §52.13 (sep1979-102):
        // city/oasis up to carrying capacity, depletion only on a 1.
        let table = self.source.table();
        match (table, request) {
            (Some(row), Request::Table) if room < row[5].0 => {
                return Err(Error::UnsupportedOverflowDisposition)
            }
            (None, Request::Points(n)) if n == 0 || n > room => return Err(Error::InvalidQuantity),
            (Some(_), Request::Table) | (None, Request::Points(_)) => (),
            _ => return Err(Error::WrongRequest),
        }
        if matches!(self.knowledge(actor), Knowledge::Known(_)) {
            return Err(Error::KnownUnavailable);
        }

        let mut rolls = dice.iter().copied();
        let mut roll = || match rolls.next() {
            None => Err(Error::MissingDie),
            Some(n @ 1..=6) => Ok(n),
            Some(_) => Err(Error::InvalidDie),
        };
        let mut receipt = Receipt {
            points: 0,
            availability: None,
            secret_roll: None,
            trouble: None,
        };
        let next = match self.condition {
            // §52.16 refers to §52.14 for secrecy. Apply the same paid
            // discovery to poison. No automatic sweetening roll.
            Condition::Secret(_, t) => {
                receipt.trouble = Some(t);
                Condition::Revealed(t)
            }
            Condition::Usable => {
                if let Some(row) = table {
                    let first = roll()?;
                    receipt.availability = Some(first);
                    let (points, starred) = row[usize::from(first - 1)];
                    receipt.points = points;
                    if starred {
                        receipt.secret_roll = Some(roll()?);
                    }
                } else if let Request::Points(n) = request {
                    receipt.points = n;
                }
                if receipt.secret_roll == Some(1) {
                    receipt.trouble = Some(Trouble::Depleted);
                    Condition::Secret(actor, Trouble::Depleted)
                } else {
                    Condition::Usable
                }
            }
            Condition::Revealed(_) => return Err(Error::KnownUnavailable),
        };
        if rolls.next().is_some() {
            return Err(Error::ExtraDice);
        }
        entry.cp -= 1;
        entry.water += receipt.points;
        entry.used = true;
        self.condition = next;
        Ok(receipt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Request::{Points, Table};
    use Side::{Axis, Commonwealth};
    use Source::{Bir, MajorCity, Oasis, Village};
    use Trouble::{Depleted, Poisoned};

    const HEX: &str = "test-01";
    fn well(source: Source, condition: Condition) -> Well {
        Well::new(HEX, source, condition).unwrap()
    }
    fn arrival(side: Side) -> Entry {
        Entry::new(side, HEX, 2, 7, 507).unwrap()
    }

    fn reject(
        w: &mut Well,
        unit: &mut Entry,
        actor: Side,
        request: Request,
        dice: &[u8],
        expected: Error,
    ) {
        let before = (unit.cp(), unit.water(), unit.used, w.condition);
        assert_eq!(w.draw(actor, unit, request, dice), Err(expected));
        assert_eq!((unit.cp(), unit.water(), unit.used, w.condition), before);
    }

    #[test]
    fn every_printed_cell_and_secret_face_for_both_drawers() {
        // §52.7, p. 109. Asterisks begin at Town 5 and Bir 4.
        for (source, quantities, first_star) in [
            (Village, [100, 150, 200, 300, 350, 500], 5),
            (Bir, [50, 100, 150, 200, 300, 400], 4),
        ] {
            for actor in [Axis, Commonwealth] {
                for (first, expected) in (1..=6).zip(quantities) {
                    let starred = first >= first_star;
                    for second in 1..=if starred { 6 } else { 1 } {
                        let mut w = well(source, Condition::Usable);
                        let mut unit = Entry::new(actor, HEX, 1, 7, 7 + quantities[5]).unwrap();
                        let dice = [first, second];
                        let result = w
                            .draw(
                                actor,
                                &mut unit,
                                Table,
                                &dice[..if starred { 2 } else { 1 }],
                            )
                            .unwrap();
                        let trouble = (starred && second == 1).then_some(Depleted);
                        assert_eq!(
                            result,
                            Receipt {
                                points: expected,
                                availability: Some(first),
                                secret_roll: starred.then_some(second),
                                trouble
                            }
                        );
                        assert_eq!((unit.cp(), unit.water()), (0, 7 + expected));
                        assert_eq!(w.knowledge(actor.other()), Knowledge::Unconfirmed);
                        assert_eq!(
                            w.knowledge(actor),
                            trouble.map_or(Knowledge::Unconfirmed, Knowledge::Known)
                        );
                        assert_eq!(
                            w.condition,
                            trouble.map_or(Condition::Usable, |t| Condition::Secret(actor, t))
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn dice_protocol_and_replay() {
        for (source, star) in [(Village, 5), (Bir, 4)] {
            let mut w = well(source, Condition::Usable);
            let mut unit = arrival(Axis);
            for (dice, error) in [
                (&[][..], Error::MissingDie),
                (&[star], Error::MissingDie),
                (&[0], Error::InvalidDie),
                (&[7], Error::InvalidDie),
                (&[star, 0], Error::InvalidDie),
                (&[star, 7], Error::InvalidDie),
                (&[star - 1, 1], Error::ExtraDice),
                (&[star, 1, 2], Error::ExtraDice),
            ] {
                reject(&mut w, &mut unit, Axis, Table, dice, error);
            }
            let mut replay = well(source, Condition::Usable);
            let mut copy = arrival(Axis);
            let dice = [star, 1];
            let receipt = w.draw(Axis, &mut unit, Table, &dice).unwrap();
            assert_eq!(replay.draw(Axis, &mut copy, Table, &dice), Ok(receipt));
            assert_eq!(
                (copy.cp(), copy.water(), replay.condition),
                (unit.cp(), unit.water(), w.condition)
            );
        }
    }

    #[test]
    fn only_the_informed_side_can_voluntarily_disclose() {
        for trouble in [Depleted, Poisoned] {
            let mut w = well(Village, Condition::Secret(Axis, trouble));
            w.disclose(Commonwealth);
            assert_eq!(w.knowledge(Commonwealth), Knowledge::Unconfirmed);
            w.disclose(Axis);
            assert_eq!(w.knowledge(Commonwealth), Knowledge::Known(trouble));
            assert_eq!(w.knowledge(Axis), Knowledge::Known(trouble));
        }
    }

    #[test]
    fn paid_discovery_then_weather_in_the_affected_section() {
        for owner in [Axis, Commonwealth] {
            for trouble in [Depleted, Poisoned] {
                let other = owner.other();
                let mut w = well(Bir, Condition::Secret(owner, trouble));
                let mut elsewhere = well(Bir, Condition::Secret(owner, trouble));
                assert_eq!(w.knowledge(owner), Knowledge::Known(trouble));
                reject(
                    &mut w,
                    &mut arrival(owner),
                    owner,
                    Table,
                    &[],
                    Error::KnownUnavailable,
                );
                reject(
                    &mut w,
                    &mut Entry::new(other, HEX, 0, 0, 400).unwrap(),
                    other,
                    Table,
                    &[],
                    Error::NoCp,
                );
                let mut unit = arrival(other);
                reject(&mut w, &mut unit, other, Table, &[1], Error::ExtraDice);
                assert_eq!(w.knowledge(other), Knowledge::Unconfirmed);
                assert_eq!(
                    w.draw(other, &mut unit, Table, &[]),
                    Ok(Receipt {
                        points: 0,
                        availability: None,
                        secret_roll: None,
                        trouble: Some(trouble)
                    })
                );
                assert_eq!((unit.cp(), unit.water()), (1, 7));
                for side in [owner, other] {
                    assert_eq!(w.knowledge(side), Knowledge::Known(trouble));
                    reject(
                        &mut w,
                        &mut arrival(side),
                        side,
                        Table,
                        &[],
                        Error::KnownUnavailable,
                    );
                }
                w.rain_here();
                assert_eq!(elsewhere.condition, Condition::Secret(owner, trouble));
                elsewhere.rain_here();
                if trouble == Depleted {
                    for source in [&mut w, &mut elsewhere] {
                        assert_eq!(source.condition, Condition::Usable);
                        assert_eq!(
                            source
                                .draw(owner, &mut arrival(owner), Table, &[1])
                                .unwrap()
                                .points,
                            50
                        );
                    }
                } else {
                    assert_eq!(w.condition, Condition::Revealed(Poisoned));
                    assert_eq!(elsewhere.condition, Condition::Secret(owner, Poisoned));
                }
            }
        }
    }

    #[test]
    fn entry_is_single_use_but_a_new_arrival_can_draw_again() {
        let mut w = well(Village, Condition::Usable);
        let mut unit = arrival(Axis);
        reject(
            &mut w,
            &mut unit,
            Commonwealth,
            Table,
            &[1],
            Error::WrongSide,
        );
        reject(
            &mut w,
            &mut Entry::new(Axis, "test-02", 1, 0, 500).unwrap(),
            Axis,
            Table,
            &[1],
            Error::WrongHex,
        );
        reject(
            &mut w,
            &mut unit,
            Axis,
            Points(100),
            &[1],
            Error::WrongRequest,
        );
        w.draw(Axis, &mut unit, Table, &[1]).unwrap();
        reject(
            &mut w,
            &mut unit,
            Axis,
            Table,
            &[1],
            Error::UnsupportedRepeat,
        );
        let mut next = arrival(Axis);
        w.draw(Axis, &mut next, Table, &[6, 1]).unwrap();
        assert_eq!(w.knowledge(Commonwealth), Knowledge::Unconfirmed);
        let mut opponent = arrival(Commonwealth);
        let receipt = w.draw(Commonwealth, &mut opponent, Table, &[]).unwrap();
        assert_eq!((receipt.points, opponent.cp(), opponent.water()), (0, 1, 7));
        assert_eq!(w.knowledge(Commonwealth), Knowledge::Known(Depleted));
    }

    #[test]
    fn eligibility_precedes_any_hidden_branch() {
        assert!(matches!(
            Well::new(" ", Bir, Condition::Usable),
            Err(Error::MissingHex)
        ));
        assert!(matches!(
            Entry::new(Axis, "", 1, 0, 500),
            Err(Error::MissingHex)
        ));
        assert!(matches!(
            Entry::new(Axis, HEX, 1, 51, 50),
            Err(Error::InvalidLoad)
        ));
        for condition in [
            Condition::Usable,
            Condition::Secret(Commonwealth, Poisoned),
            Condition::Secret(Commonwealth, Depleted),
        ] {
            for (source, max) in [(Village, 500), (Bir, 400)] {
                let mut w = well(source, condition);
                assert_eq!(w.knowledge(Axis), Knowledge::Unconfirmed);
                reject(
                    &mut w,
                    &mut Entry::new(Axis, HEX, 1, 1, max).unwrap(),
                    Axis,
                    Table,
                    &[],
                    Error::UnsupportedOverflowDisposition,
                );
                reject(
                    &mut w,
                    &mut Entry::new(Axis, HEX, 0, 0, max).unwrap(),
                    Axis,
                    Table,
                    &[],
                    Error::NoCp,
                );
                reject(
                    &mut w,
                    &mut arrival(Axis),
                    Axis,
                    Points(1),
                    &[],
                    Error::WrongRequest,
                );
            }
        }
    }

    #[test]
    fn unlimited_sources_still_cost_cp_and_respect_remaining_space() {
        for source in [MajorCity, Oasis] {
            for trouble in [Depleted, Poisoned] {
                for condition in [
                    Condition::Secret(Axis, trouble),
                    Condition::Revealed(trouble),
                ] {
                    assert!(matches!(
                        Well::new(HEX, source, condition),
                        Err(Error::ImpossibleCondition)
                    ));
                }
            }
            let mut w = well(source, Condition::Usable);
            let mut unit = arrival(Axis);
            reject(&mut w, &mut unit, Axis, Table, &[], Error::WrongRequest);
            reject(
                &mut w,
                &mut unit,
                Axis,
                Points(0),
                &[],
                Error::InvalidQuantity,
            );
            reject(
                &mut w,
                &mut unit,
                Axis,
                Points(501),
                &[],
                Error::InvalidQuantity,
            );
            reject(&mut w, &mut unit, Axis, Points(500), &[1], Error::ExtraDice);
            for n in [1, 500, u32::MAX - 7] {
                let mut unit =
                    Entry::new(Axis, HEX, 1, 7, if n > 500 { u32::MAX } else { 507 }).unwrap();
                assert_eq!(
                    w.draw(Axis, &mut unit, Points(n), &[]),
                    Ok(Receipt {
                        points: n,
                        availability: None,
                        secret_roll: None,
                        trouble: None
                    })
                );
                assert_eq!((unit.cp(), unit.water()), (0, 7 + n));
                assert_eq!(w.knowledge(Commonwealth), Knowledge::Unlimited);
            }
        }
    }
}
