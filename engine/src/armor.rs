//! One §5.2 Force Assignment and Anti-Armor Step (§§11, 13.28, 14,
//! pp.18–22, 25, addenda pp.45 and chart p.98). One homogeneous tank
//! unit per side after barrage and retreat. The host supplies surviving
//! TOE, current positions, plain positive ratings, exclusive local dumps
//! (§50.2 detailed), CP eligibility and a unique serial. One designated
//! non-Phasing hex, no other attacks on it this segment (§14.22). Clear
//! patch only, no forts, special hexsides, weather or other modifiers.
//!
//! Excludes §14.15 parenthesized ratings, §14.27 multiple targets, guns
//! and halftracks (September 031–032), absent armor, surrender, capture,
//! repair and Assault resolution. Both sides physically have armor, so
//! no §14.23 reassignment even when all armor is withheld (provisional).
//! Blind fire still spends ammo. Never omit a roll based on hidden targets.
//! As in §11.0 and the p.25 example, Anti-Armor-only commitments are
//! exposed to return fire despite §14.12's ambiguous “assaulting”.
//!
//! Keep Exchange and Settlement on the host. Bind each policy to a Seat
//! using its authenticated actor. All paired arrays are Axis, Commonwealth.

mod chart;

use crate::{ammo::Fire, protocol::MAX_ID_BYTES, route::Board, Side};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Ready,
    Pinned,
    /// Non-Phasing unit that retreated INTO the attacked hex.
    Retreated,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Tanks {
    pub unit: String,
    pub hex: String,
    /// Public type label when participating, never a unique unit ID.
    pub equipment: String,
    pub anti_armor: u8,
    pub protection: u8,
    pub toe: u8,
    pub status: Status,
    pub dump: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FirstLoss {
    AntiArmor,
    Assault,
}

/// Owner preselects casualty priority within the homogeneous group.
/// Remaining ready points are withheld. Pinned and retreated units submit
/// zero for both roles, but only the latter are compulsorily exposed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Order {
    pub serial: u64,
    pub fire: u8,
    pub assault: u8,
    pub first_loss: FirstLoss,
}

impl Order {
    fn cost(self) -> u32 {
        u32::from(self.fire) * Fire::AntiArmor.rate()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidSetup,
    UnsupportedEdge,
    WrongSeat,
    Stale,
    Closed,
    InvalidAssignment,
    InsufficientAmmo,
    MissingOrder,
    WrongDiceCount,
    InvalidDie,
}

/// Private host audit of a single attack. Row is one-based after adjustment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Shot {
    pub dice: [u8; 2],
    pub raw: u16,
    pub actual: u16,
    pub column: u8,
    pub row: u8,
    pub damage: u8,
}

fn shoot(raw: u16, phasing: bool, dice: Option<[u8; 2]>) -> Result<Option<Shot>, Error> {
    let dice = match (raw, dice) {
        (0, None) => return Ok(None),
        (0, Some(_)) | (_, None) => return Err(Error::WrongDiceCount),
        (_, Some(pair)) => pair,
    };
    if !dice.iter().all(|d| (1..=6).contains(d)) {
        return Err(Error::InvalidDie);
    }
    // §§11.3, 11.33–35 and examples over printed +10 or September
    // 029's ×10. Only Raw 1–4 can reach 0* on this Clear patch.
    let actual = raw / 10 + u16::from(raw % 10 >= 5);
    let column = actual.min(16) as u8;
    // Sequential [physically larger die, smaller die], not sorted by value.
    // The Phasing Player moves one paired row up, stopping at 11,12.
    let index = ((dice[0] - 1) * 3 + (dice[1] - 1) / 2).saturating_sub(u8::from(phasing));
    Ok(Some(Shot {
        dice,
        raw,
        actual,
        column,
        row: index + 1,
        damage: chart::DAMAGE[index as usize][column as usize],
    }))
}

/// Owner only. When destroyed > 0, record that many of the owner's
/// original equipment type under a Destroyed Tank marker in the combat
/// hex (§§14.0, 14.46). Contents remain private under §3.62.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Report {
    pub exposed: u8,
    pub destroyed: u8,
    pub surviving: u8,
    pub surviving_assault: u8,
    pub dump_remaining: u32,
}

impl Tanks {
    fn assess(&self, order: Order, incoming: Option<Shot>) -> Report {
        let exposed = match self.status {
            Status::Ready => order.fire + order.assault,
            Status::Pinned => 0,           // §12.44 and p.25 Stuarts
            Status::Retreated => self.toe, // §§13.28, 14.12
        };
        // §§14.41–45. Minimum whole TOE covering damage (p.25
        // Crusaders), discarding excess. Never debit withheld points.
        let damage = incoming.map_or(0, |s| s.damage);
        let destroyed = damage.div_ceil(self.protection).min(exposed);
        let assault_loss = match order.first_loss {
            FirstLoss::AntiArmor => destroyed.saturating_sub(order.fire),
            FirstLoss::Assault => destroyed,
        };
        Report {
            exposed,
            destroyed,
            surviving: self.toe - destroyed,
            surviving_assault: order.assault.saturating_sub(assault_loss),
            dump_remaining: self.dump - order.cost(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Settlement {
    pub shots: [Option<Shot>; 2],
    pub reports: [Report; 2],
    pub combat_hex: String,
}

/// §3.62 and §11.36. Read active Assault as either committed role under
/// §11.0. Mere compulsory exposure does not disclose a type. None for
/// actual means no fire, distinct from a shot on 0*.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Announcement {
    pub equipment: Option<String>,
    pub actual: Option<u16>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View {
    pub serial: u64,
    pub side: Side,
    pub phasing: Side,
    pub combat_hex: String,
    pub own: Tanks,
    pub committed: Option<Order>,
    pub result: Option<(Report, Announcement)>,
}

pub struct Exchange {
    serial: u64,
    phasing: Side,
    actors: [String; 2],
    tanks: [Tanks; 2],
    orders: [Option<Order>; 2],
    settled: Option<Settlement>,
}

pub struct Seat<'a> {
    host: &'a mut Exchange,
    index: usize,
}

const SIDES: [Side; 2] = [Side::Axis, Side::Commonwealth];

impl Exchange {
    pub fn new(
        serial: u64,
        phasing: Side,
        actors: [&str; 2],
        tanks: [Tanks; 2],
    ) -> Result<Self, Error> {
        let valid = |s: &str| !s.trim().is_empty() && s.len() <= MAX_ID_BYTES;
        if actors[0] == actors[1]
            || !actors.iter().all(|a| valid(a))
            || tanks[0].unit == tanks[1].unit
            || tanks.iter().enumerate().any(|(i, t)| {
                !valid(&t.unit)
                    || !valid(&t.equipment)
                    || t.toe == 0
                    || t.anti_armor == 0
                    || t.protection == 0
                    || (t.status == Status::Retreated && SIDES[i] == phasing)
            })
        {
            return Err(Error::InvalidSetup);
        }
        if Board::route_patch()
            .edge_cost(&tanks[0].hex, &tanks[1].hex)
            .is_none()
        {
            return Err(Error::UnsupportedEdge);
        }
        Ok(Self {
            serial,
            phasing,
            actors: actors.map(str::to_owned),
            tanks,
            orders: [None; 2],
            settled: None,
        })
    }

    fn combat_hex(&self) -> &str {
        &self.tanks[usize::from(self.phasing == Side::Axis)].hex
    }

    pub fn seat(&mut self, actor: &str) -> Result<Seat<'_>, Error> {
        let index = self
            .actors
            .iter()
            .position(|a| a == actor)
            .ok_or(Error::WrongSeat)?;
        Ok(Seat { host: self, index })
    }

    fn committed(&self) -> Result<[Order; 2], Error> {
        if self.settled.is_some() {
            return Err(Error::Closed);
        }
        match self.orders {
            [Some(a), Some(b)] => Ok([a, b]),
            _ => Err(Error::MissingOrder),
        }
    }

    /// Host-only draw schedule, one sequential pair per firing side.
    pub fn rolls_required(&self) -> Result<[bool; 2], Error> {
        Ok(self.committed()?.map(|o| o.fire > 0))
    }

    /// Atomically validate both pairs and compute both shots from frozen
    /// inputs before assessing either loss. Never expose this audit to seats.
    pub fn resolve(&mut self, dice: [Option<[u8; 2]>; 2]) -> Result<&Settlement, Error> {
        let orders = self.committed()?;
        let fire = |i: usize| {
            let raw = u16::from(orders[i].fire) * u16::from(self.tanks[i].anti_armor);
            shoot(raw, self.phasing == SIDES[i], dice[i])
        };
        let shots = [fire(0)?, fire(1)?];
        let reports = std::array::from_fn(|i| self.tanks[i].assess(orders[i], shots[1 - i]));
        Ok(self.settled.insert(Settlement {
            shots,
            reports,
            combat_hex: self.combat_hex().to_owned(),
        }))
    }
}

impl Seat<'_> {
    pub fn view(&self) -> View {
        let h = &self.host;
        let i = self.index;
        let enemy = 1 - i;
        View {
            serial: h.serial,
            side: SIDES[i],
            phasing: h.phasing,
            combat_hex: h.combat_hex().to_owned(),
            own: h.tanks[i].clone(),
            committed: h.orders[i],
            result: h.settled.as_ref().map(|s| {
                let active = h.orders[enemy].is_some_and(|o| o.fire > 0 || o.assault > 0);
                (
                    s.reports[i],
                    Announcement {
                        equipment: active.then(|| h.tanks[enemy].equipment.clone()),
                        actual: s.shots[enemy].map(|shot| shot.actual),
                    },
                )
            }),
        }
    }

    pub fn submit(&mut self, order: Order) -> Result<(), Error> {
        let h = &mut self.host;
        let i = self.index;
        if order.serial != h.serial {
            return Err(Error::Stale);
        }
        if h.orders[i].is_some() {
            return Err(Error::Closed);
        }
        let t = &h.tanks[i];
        let available = if t.status == Status::Ready { t.toe } else { 0 };
        if order.fire > available || order.assault > available - order.fire {
            return Err(Error::InvalidAssignment);
        }
        if order.cost() > t.dump {
            return Err(Error::InsufficientAmmo);
        }
        h.orders[i] = Some(order);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
