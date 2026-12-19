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
//! §14.43's "at least" leaves voluntary extra losses open. This exercise
//! supports exactly the minimum sufficient whole points of one protection
//! rating. The owner chooses the split only after both shots are fixed.
//!
//! Keep Exchange, Settlement and Audit on the host. Bind each policy to a Seat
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

/// Owner's private response to the required loss count. Counts are from
/// the two disjoint §14.26 commitments, never from withheld points.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Allocation {
    pub serial: u64,
    pub fire: u8,
    pub assault: u8,
}

/// Force assignment only. No casualty priority is committed before fire.
/// Remaining ready points are withheld. Pinned and retreated units submit
/// zero for both roles, but only the latter are compulsorily exposed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Order {
    pub serial: u64,
    pub fire: u8,
    pub assault: u8,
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
    InvalidAllocation,
    InvalidReplay,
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

/// Derived independently for each owner from the frozen commitments.
/// A forced loss has only one possible distribution and needs no reply.
#[derive(Clone, Copy)]
struct Damage {
    exposed: u8,
    destroyed: u8,
    choice: bool,
}

impl Tanks {
    fn damage(&self, order: Order, incoming: Option<Shot>) -> Damage {
        let exposed = match self.status {
            Status::Ready => order.fire + order.assault,
            Status::Pinned => 0,           // §12.44 and p.25 Stuarts
            Status::Retreated => self.toe, // §§13.28, 14.12
        };
        // §§14.41–45. Discard excess only after exhausting exposed TOE.
        let damage = incoming.map_or(0, |s| s.damage);
        let destroyed = damage.div_ceil(self.protection).min(exposed);
        Damage {
            exposed,
            destroyed,
            choice: order.fire > 0 && order.assault > 0 && destroyed > 0 && destroyed < exposed,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Settlement {
    pub shots: [Option<Shot>; 2],
    pub reports: [Report; 2],
    pub combat_hex: String,
}

/// Completed private receipt. No player receives the opponent's order,
/// random input, allocation, losses, identity or stock.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Audit {
    pub serial: u64,
    pub phasing: Side,
    pub actors: [String; 2],
    pub tanks: [Tanks; 2],
    pub orders: [Order; 2],
    pub dice: [Option<[u8; 2]>; 2],
    /// None only for forced distributions, including zero loss.
    pub allocations: [Option<Allocation>; 2],
    pub outcome: Settlement,
}

/// §11.36 refers to revealing strengths upon attack. The §3.62 addendum
/// permits participating types but protects numbers. Even a disclosed
/// 0* can identify one firing TOE. Withhold all numerical strengths while
/// this conflict remains unresolved, including whether a shot was rolled.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StrengthDisclosure {
    Disputed,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Announcement {
    /// Read active participation as either committed role under §11.0.
    /// Mere compulsory exposure does not disclose a type.
    pub equipment: Option<String>,
    pub strength: StrengthDisclosure,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View {
    pub serial: u64,
    pub side: Side,
    pub phasing: Side,
    pub combat_hex: String,
    pub own: Tanks,
    pub committed: Option<Order>,
    /// Required total only while this owner has more than one legal split.
    pub allocate: Option<u8>,
    /// Independent of whether the other owner owes or submitted a choice.
    pub result: Option<(Report, Announcement)>,
}

pub struct Exchange {
    serial: u64,
    phasing: Side,
    actors: [String; 2],
    tanks: [Tanks; 2],
    orders: [Option<Order>; 2],
    shots: Option<[Option<Shot>; 2]>,
    allocations: [Option<Allocation>; 2],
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
            shots: None,
            allocations: [None; 2],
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
        if self.shots.is_some() {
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
    /// Once successful the dice and ammunition are fixed, even while
    /// waiting for a private allocation. Read settlement() for completion.
    pub fn resolve(&mut self, dice: [Option<[u8; 2]>; 2]) -> Result<(), Error> {
        let orders = self.committed()?;
        let fire = |i: usize| {
            let raw = u16::from(orders[i].fire) * u16::from(self.tanks[i].anti_armor);
            shoot(raw, self.phasing == SIDES[i], dice[i])
        };
        self.shots = Some([fire(0)?, fire(1)?]);
        Ok(())
    }

    fn damage(&self, i: usize) -> Option<Damage> {
        Some(self.tanks[i].damage(self.orders[i]?, self.shots?[1 - i]))
    }

    fn pending(&self, i: usize) -> Option<u8> {
        let damage = self.damage(i)?;
        (damage.choice && self.allocations[i].is_none()).then_some(damage.destroyed)
    }

    fn report(&self, i: usize) -> Option<Report> {
        let damage = self.damage(i)?;
        let order = self.orders[i]?;
        let assault_loss = if damage.choice {
            self.allocations[i]?.assault
        } else {
            // A single active role, zero loss, total destruction or
            // compulsory exposure after retreat (no committed roles).
            order.assault.min(damage.destroyed)
        };
        Some(Report {
            exposed: damage.exposed,
            destroyed: damage.destroyed,
            surviving: self.tanks[i].toe - damage.destroyed,
            surviving_assault: order.assault - assault_loss,
            dump_remaining: self.tanks[i].dump - order.cost(),
        })
    }

    /// Host only. Both losses must be assigned before advancing.
    pub fn settlement(&self) -> Option<Settlement> {
        Some(Settlement {
            shots: self.shots?,
            reports: [self.report(0)?, self.report(1)?],
            combat_hex: self.combat_hex().to_owned(),
        })
    }

    pub fn audit(&self) -> Option<Audit> {
        let outcome = self.settlement()?;
        Some(Audit {
            serial: self.serial,
            phasing: self.phasing,
            actors: self.actors.clone(),
            tanks: self.tanks.clone(),
            orders: [self.orders[0]?, self.orders[1]?],
            dice: outcome.shots.map(|s| s.map(|shot| shot.dice)),
            allocations: self.allocations,
            outcome,
        })
    }

    /// Reapply a completed exchange to the host's fresh setup without
    /// consulting policies. Both orders precede either loss decision.
    pub fn replay(mut self, record: &Audit) -> Result<Self, Error> {
        if self.serial != record.serial
            || self.phasing != record.phasing
            || self.actors != record.actors
            || self.tanks != record.tanks
            || self.orders != [None; 2]
        {
            return Err(Error::InvalidReplay);
        }
        for (actor, order) in record.actors.iter().zip(record.orders) {
            self.seat(actor)?.submit(order)?;
        }
        self.resolve(record.dice)?;
        for (actor, choice) in record.actors.iter().zip(record.allocations) {
            if let Some(loss) = choice {
                self.seat(actor)?.allocate(loss)?;
            }
        }
        if self.audit().as_ref() != Some(record) {
            return Err(Error::InvalidReplay);
        }
        Ok(self)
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
            allocate: h.pending(i),
            result: h.report(i).map(|report| {
                let active = h.orders[enemy].is_some_and(|o| o.fire > 0 || o.assault > 0);
                (
                    report,
                    Announcement {
                        equipment: active.then(|| h.tanks[enemy].equipment.clone()),
                        strength: StrengthDisclosure::Disputed,
                    },
                )
            }),
        }
    }

    /// §§14.43–44. Reject an incorrect total or an oversubscribed role
    /// without changing either seat, spending again or reopening fire.
    pub fn allocate(&mut self, loss: Allocation) -> Result<(), Error> {
        let h = &mut self.host;
        let i = self.index;
        if loss.serial != h.serial {
            return Err(Error::Stale);
        }
        let required = h.pending(i).ok_or(Error::Closed)?;
        let order = h.orders[i].ok_or(Error::Closed)?;
        if loss.fire > order.fire
            || loss.assault > order.assault
            || loss.fire.checked_add(loss.assault) != Some(required)
        {
            return Err(Error::InvalidAllocation);
        }
        h.allocations[i] = Some(loss);
        Ok(())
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
