//! Host for one simultaneous barrage exchange (§§11.0, 12.0–12.45).
//! Same A vs B+C geometry, secret positions and eligibility assumptions as
//! [secrets]. German Forward guns pool against A, Commonwealth Back guns
//! fire at B or C. Both must plot. The host has already established CP,
//! eligibility, full-strength participation of surviving guns and adjacency.
//! Only ordinary homogeneous land targets, infantry on foot, no trucks
//! anywhere (p. 25 no-truck example, rule-12-46/roll-trigger). No facilities,
//! special targets, split shots, air/naval attacks or Holding Off accounting.
//!
//! Detailed logistics, one dedicated dump and one rated firing unit per hex.
//! Each TOE point has one function here. The exchange owns the supplied
//! balances exclusively until committed or abandoned. No ship/abstract rates,
//! sharing, reloading or spending those balances elsewhere while reserved.
//! CP remains upstream (rule-11-21/ordinary-barrage and rule-11-23/mixed).
//! Pins last through this Combat Segment under §12.44 (rule-12-44/duration).
//! No subsequent movement, Assault, casualty allocation or removal of markers.
//! As in [secrets], pool all Raw before dividing by ten and rounding half
//! up (§§11.3, 11.34–35, p.97). This follows the examples despite the printed
//! plus, September 029 multiplication and possible per-unit cutoff
//! (rule-11-32/operator and rule-11-33/threshold-order).

mod chart;

use crate::{
    ammo::{self, Fire, Ledger, Mode, Source, Stock, Toe},
    secrets::{self, Announcement, Class, Stack, Target, Unit},
    Side,
};

/// §8.37 p. 70, §§12.33–34 and 25.22–24. No terrain stacking.
/// Fields represent existing sites. No construction legality is implied.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Cover {
    Clear,
    Rough,
    Mountain,
    /// Constructed, outside a Major City, on Clear or Rough terrain.
    Fortified {
        rough: bool,
        level: Level,
    },
    /// Current fortification level, including a city reduced to Level One.
    MajorCity(Level),
    LevelThreeCity,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Level {
    One,
    Two,
}

impl Cover {
    fn left(self, class: Class) -> u8 {
        match self {
            Self::Clear => 0,
            Self::Rough | Self::MajorCity(Level::One) => 1,
            Self::Mountain | Self::MajorCity(Level::Two) | Self::LevelThreeCity => 2,
            // §8.37 note 12 applies to the three fortification barrage
            // cells only. Armor still benefits from the surrounding terrain.
            Self::Fortified { rough, .. } if class == Class::Armor => u8::from(rough),
            Self::Fortified { rough, level } => u8::from(rough).max(match level {
                Level::One => 1,
                Level::Two => 2,
            }),
        }
    }
}

pub struct Hex {
    pub stack: Stack,
    pub cover: Cover,
    pub dump: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Declaration(secrets::Error),
    Ammo(ammo::Error),
    NoStrength,
    InvalidDie,
    WrongPhase,
}

/// Private report of the owner's own post-barrage strength and supplies.
/// A destroyed unit remains identifiable at zero TOE. No enemy loss report.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Report {
    pub units: Vec<(Target, Unit)>,
    pub pinned: Vec<Target>,
    pub ammo: Ledger,
}

/// Private host audit. Announcement keeps the pre-shift Actual Points.
/// Column is the post-shift printed lower bound (17 means 17+), or None
/// off the left edge. See [lookup] for nominal vs applied losses.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Shot {
    pub announcement: Announcement,
    pub column: Option<u8>,
    pub dice: [u8; 2],
    pub lost: u8,
    pub pinned: bool,
}

/// Host-only §12.6 result for an already approved land-unit announcement.
/// Large die first. No validation of identity, eligibility, positions or
/// payment here. The chart supplies nominal loss and pin. [Barrage::resolve]
/// caps loss at surviving TOE and removes a destroyed target's pin.
pub fn lookup(announcement: Announcement, cover: Cover, dice: [u8; 2]) -> Result<Shot, Error> {
    if announcement.actual_points == 0 {
        return Err(Error::NoStrength);
    }
    if !dice.iter().all(|d| (1..=6).contains(d)) {
        return Err(Error::InvalidDie);
    }
    Ok(chart::shot(announcement, cover, dice))
}

pub struct Barrage {
    declarations: secrets::Referee,
    cover: [Cover; 3],
    announced: Option<[Announcement; 2]>,
    // Paid on private copies at setup. Never exposed before both shots commit.
    reserved: [Report; 2],
    resolved: bool,
}

fn point(hex: &str, n: u8) -> String {
    // Exactly one firing unit per hex, deterministic fungible TOE ordinals.
    format!("{hex}/{n}")
}

impl Report {
    fn reserve(units: Vec<(Target, Unit)>, dumps: &[(&str, u32)]) -> Result<Self, Error> {
        let mut ammo = Ledger::default();
        for &(hex, points) in dumps {
            ammo.stocks.insert(
                hex.into(),
                Stock {
                    hex: hex.into(),
                    source: Source::Dump,
                    points,
                },
            );
        }
        for (target, unit) in &units {
            if unit.barrage_rating.is_some() {
                for n in 1..=unit.toe {
                    ammo.toes.insert(
                        point(target.hex, n),
                        Toe {
                            hex: target.hex.into(),
                            functions: vec![Fire::Barrage],
                            carried: None,
                        },
                    );
                }
            }
        }
        // Detailed §50.2, four Ammo Points per participating TOE, not per
        // Actual Point. No reservation or other state escapes a failed setup.
        let points = ammo.toes.clone();
        let orders: Vec<_> = points
            .iter()
            .map(|(id, toe)| ammo::Order::Land {
                point: id,
                fire: Fire::Barrage,
                payment: ammo::Use::FireFrom(&toe.hex),
            })
            .collect();
        ammo.apply(Mode::Detailed, &orders).map_err(Error::Ammo)?;
        Ok(Self {
            units,
            pinned: Vec::new(),
            ammo,
        })
    }

    fn apply(&mut self, shot: &mut Shot) {
        let target = shot.announcement.target;
        let (_, unit) = self
            .units
            .iter_mut()
            .find(|(t, _)| *t == target)
            .expect("blind target bound by the same declaration roster");
        // A result cannot remove another target's TOE or pin a destroyed unit.
        shot.lost = shot.lost.min(unit.toe);
        for _ in 0..shot.lost {
            if unit.barrage_rating.is_some() {
                self.ammo.toes.remove(&point(target.hex, unit.toe));
            }
            unit.toe -= 1;
        }
        shot.pinned &= unit.toe > 0;
        if shot.pinned {
            self.pinned.push(target);
        }
    }
}

impl Barrage {
    pub fn new(axis: &str, commonwealth: &str, a: Hex, b: Hex, c: Hex) -> Result<Self, Error> {
        let mut declarations = secrets::Referee::new(axis, commonwealth, a.stack, b.stack, c.stack)
            .map_err(Error::Declaration)?;
        let mut roster = |actor: &str| {
            declarations
                .seat(actor)
                .map(|seat| seat.view().own)
                .map_err(Error::Declaration)
        };
        let reserved = [
            Report::reserve(roster(axis)?, &[("B", b.dump), ("C", c.dump)])?,
            Report::reserve(roster(commonwealth)?, &[("A", a.dump)])?,
        ];
        Ok(Self {
            declarations,
            cover: [a.cover, b.cover, c.cover],
            announced: None,
            reserved,
            resolved: false,
        })
    }

    pub fn declare_origins(&mut self) -> Result<(), Error> {
        self.declarations
            .declare_origins()
            .map_err(Error::Declaration)
    }

    /// Give policy only its bound declaration seat. After losses close this
    /// view so no one mistakes the original roster for surviving strength.
    pub fn seat(&mut self, actor: &str) -> Result<secrets::Seat<'_>, Error> {
        let seat = self.declarations.seat(actor).map_err(Error::Declaration)?;
        if self.resolved {
            return Err(Error::WrongPhase);
        }
        Ok(seat)
    }

    /// Both public announcements are frozen before the host resolves fire.
    pub fn settle(&mut self) -> Result<[Announcement; 2], Error> {
        let pair = self.declarations.settle().map_err(Error::Declaration)?;
        self.announced = Some(pair);
        Ok(pair)
    }

    /// Host only. Axis then Commonwealth, irrespective of plot arrival.
    /// Each private pair is [large die, small die]. Reserve both pairs even
    /// when a shift makes a roll immaterial. Never draw again on a miss.
    pub fn resolve(&mut self, dice: [[u8; 2]; 2]) -> Result<[Shot; 2], Error> {
        let announced = self
            .announced
            .filter(|_| !self.resolved)
            .ok_or(Error::WrongPhase)?;
        let fire = |i: usize| {
            let cover = match announced[i].target.hex {
                "A" => self.cover[0],
                "B" => self.cover[1],
                "C" => self.cover[2],
                _ => unreachable!("only A, B and C in the declaration roster"),
            };
            lookup(announced[i], cover, dice[i])
        };
        let mut shots = [fire(0)?, fire(1)?];
        // No remaining fallible operations. Both shots used the frozen
        // §11.34 totals, even if one eliminates the other's last gun.
        self.reserved[1].apply(&mut shots[0]);
        self.reserved[0].apply(&mut shots[1]);
        self.resolved = true;
        Ok(shots)
    }

    pub fn report(&mut self, actor: &str) -> Result<&Report, Error> {
        let side = self
            .declarations
            .seat(actor)
            .map_err(Error::Declaration)?
            .view()
            .side;
        if !self.resolved {
            return Err(Error::WrongPhase);
        }
        Ok(&self.reserved[usize::from(side == Side::Commonwealth)])
    }
}

#[cfg(test)]
mod tests;
