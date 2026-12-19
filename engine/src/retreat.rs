//! §13 (p.21), one ordinary independent battalion, one post-Barrage decision.
//! Host freezes the complete Clear patch (fixtures/route-patch.md) and the
//! step-start enemy positions, with no external influence, changing rosters,
//! special units, weather modifiers, prior stop restrictions or attachments.
//! Bind a fresh owner-local serial to this game, turn, stage and unit. Rebuild
//! after another unit moves. Host checks §8.67 releases on both sides.
//! No dump demolition (§13.25 vs §§32.3,32.17,54.14), CRT movement or repairs.
//! §§3.61–62 addenda: only View, Proposal and submit's result cross the seat
//! boundary. Host keeps the patch, diagnostics and dice private.

use crate::allowance::{self, Action, Allowance};
use crate::clock::{LandClock, Required, Work};
use crate::contact::{self, Control, Occupancy, Site};
use crate::protocol::{MAX_ID_BYTES, MAX_PATH_HEXES};
use crate::route::Board;
use crate::stacking::{self, AirSite, Occupant, Position, Route, Terrain, Timing};
use crate::{breakdown, fuel, movement, Side};

/// Only existing, unit-specific markers (§§8.62–68,15.81). A ZOC alone
/// at retreat start is insufficient evidence for an agreed Contact charge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marker {
    None,
    Contact,
    Engaged,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mobility {
    Foot,
    /// §49.13 whole five-CP groups per stop, as in movement::quote.
    /// Host adopts that provisional reading (vs p.106 and §§49.15–16)
    /// and supplies an eligible homogeneous tank group and current BP ledger.
    Tanks {
        rate: u32,
        onboard: u32,
        stage: breakdown::Stage,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    pub id: String,
    pub hex: String,
    pub allowance: Allowance,
    pub marker: Marker,
    pub pinned: bool,
    pub mobility: Mobility,
}

/// Each entry represents one full one-point enemy combat battalion.
/// No larger enemy units, so §21.41's starting-hex exception cannot apply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Enemy {
    pub raw_defense: u32,
    pub cohesion: i16,
}

/// One occupied hex excluding the mover. Omitted hexes are empty.
/// All other friendlies are stationary full combat battalions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stack {
    pub hex: String,
    pub friendly: u8,
    pub enemies: Vec<Enemy>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    pub serial: u64,
    pub unit: String,
    pub hex: String,
    pub allowance: Allowance,
    pub pinned: bool,
    pub marker: Marker,
    pub onboard: Option<u32>,
    pub mobile: Option<u32>,
    pub decision: Option<Decision>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Stayed,
    Retreated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice<'a> {
    Stay,
    /// Entered hexes only, in order. No ancillary actions (§13.25).
    Move(&'a [&'a str]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Proposal<'a> {
    pub serial: u64,
    pub unit: &'a str,
    pub choice: Choice<'a>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reject;

/// Host only. Unresolved cases never change position or consume a decision.
/// See docs/retreat-before-assault-review.md, including at-press and September.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidSetup,
    Timing,
    Unauthorized,
    Expired,
    Barred,
    InvalidPath,
    Occupied,
    Distance,
    UnresolvedContact,
    UnresolvedDistance,
    UnresolvedEmptyControl,
    UnresolvedScreen,
    Contact(contact::Error),
    Stacking(stacking::Error),
    Allowance(allowance::Error),
    Fuel(fuel::Error),
    Quote(movement::CostError),
    Breakdown(breakdown::Error),
    UnexpectedDice,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Retreat {
    owner: Side,
    clock: LandClock,
    serial: u64,
    unit: Unit,
    others: Vec<Stack>,
    decision: Option<Decision>,
}

/// Private record for replay and the next combat sub-segments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Effect {
    pub after: Unit,
    pub decision: Decision,
    pub break_off_cp: u8,
    pub broken_at_stop: u32,
    /// Only an empty origin can qualify under §10.24. Host still checks
    /// adjacency, terrain, continued vacancy and the ensuing Movement Segment.
    pub vacated: Option<String>,
}

fn stack(count: usize, timing: Timing) -> Result<(), Error> {
    let battalion = Occupant {
        unit: stacking::Unit::Battalion,
        position: Position::OffRoute,
    };
    stacking::check(
        Terrain::Clear,
        AirSite::None,
        timing,
        Route::NoClaim,
        &vec![battalion; count],
    )
    .map_err(Error::Stacking)?;
    Ok(())
}

impl Retreat {
    pub fn open(
        clock: &LandClock,
        owner: Side,
        serial: u64,
        unit: Unit,
        others: Vec<Stack>,
    ) -> Result<Self, Error> {
        if clock.required() != Required::Host(Work::RetreatBeforeAssault)
            || clock.phasing() != Some(owner.other())
        {
            return Err(Error::Timing);
        }
        let board = Board::route_patch();
        if unit.id.trim().is_empty() || unit.id.len() > MAX_ID_BYTES || !board.contains(&unit.hex) {
            return Err(Error::InvalidSetup);
        }
        let basic = unit.allowance.basic_cp();
        match unit.mobility {
            Mobility::Foot if basic <= 10 => (),
            Mobility::Tanks {
                rate,
                onboard,
                stage,
            } if basic > 10 => {
                let capacity =
                    fuel::capacity(basic.into(), rate, stage.mobile()).map_err(Error::Fuel)?;
                fuel::Tank::new(capacity, onboard).map_err(Error::Fuel)?;
            }
            _ => return Err(Error::InvalidSetup),
        }
        for (i, s) in others.iter().enumerate() {
            let here = s.hex == unit.hex;
            if !board.contains(&s.hex)
                || others[..i].iter().any(|p| p.hex == s.hex)
                || (s.enemies.is_empty() && s.friendly == 0)
                || (!s.enemies.is_empty() && (s.friendly != 0 || here))
                || s.enemies.len() > 6
            {
                return Err(Error::InvalidSetup);
            }
            stack(
                s.enemies.len() + usize::from(s.friendly) + usize::from(here),
                Timing::AllStopped,
            )?;
        }
        Ok(Self {
            owner,
            clock: *clock,
            serial,
            unit,
            others,
            decision: None,
        })
    }

    pub fn view(&self, clock: &LandClock, actor: Side) -> Option<View> {
        if actor != self.owner || clock != &self.clock {
            return None;
        }
        let (onboard, mobile) = match self.unit.mobility {
            Mobility::Foot => (None, None),
            Mobility::Tanks { onboard, stage, .. } => (Some(onboard), Some(stage.mobile())),
        };
        Some(View {
            serial: self.serial,
            unit: self.unit.id.clone(),
            hex: self.unit.hex.clone(),
            allowance: self.unit.allowance,
            pinned: self.unit.pinned,
            marker: self.unit.marker,
            onboard,
            mobile,
            decision: self.decision,
        })
    }

    fn site(&self, board: &Board, hex: &str, timing: Timing) -> Result<(Site, bool), Error> {
        let mut site = Site {
            enemy: Control::Clear,
            occupancy: Occupancy::Empty,
        };
        let mut adjacent = false;
        for s in &self.others {
            if s.hex == hex {
                if !s.enemies.is_empty() {
                    return Err(Error::Occupied);
                }
                stack(usize::from(s.friendly) + 1, timing)?;
                site.occupancy = Occupancy::FriendlyCombat;
            } else if !s.enemies.is_empty() && board.edge_cost(&s.hex, hex).is_some() {
                adjacent = true;
                let sources: Vec<_> = s
                    .enemies
                    .iter()
                    .map(|e| contact::Source::Combat {
                        stacking: 1,
                        raw_defense: e.raw_defense,
                        cohesion: e.cohesion,
                        access: contact::Access::Enterable,
                    })
                    .collect();
                if contact::project(contact::Edge::Ordinary, &sources).map_err(Error::Contact)?
                    == Control::Controlled
                {
                    site.enemy = Control::Controlled;
                }
            }
        }
        Ok((site, adjacent))
    }

    /// Trusted host dry run. Supply the same recorded dice to submit. Never
    /// draw again for a rejected proposal. A missing roll leaves work pending.
    pub fn inspect(
        &self,
        clock: &LandClock,
        actor: Side,
        proposal: Proposal<'_>,
        dice: Option<[u8; 2]>,
    ) -> Result<Effect, Error> {
        if actor != self.owner || proposal.unit != self.unit.id {
            return Err(Error::Unauthorized);
        }
        if self.clock != *clock || self.serial != proposal.serial || self.decision.is_some() {
            return Err(Error::Expired);
        }
        let mut effect = Effect {
            after: self.unit.clone(),
            decision: Decision::Stayed,
            break_off_cp: 0,
            broken_at_stop: 0,
            vacated: None,
        };
        let Choice::Move(path) = proposal.choice else {
            if dice.is_some() {
                return Err(Error::UnexpectedDice);
            }
            return Ok(effect);
        };
        if self.unit.pinned || self.unit.allowance.disorganized() {
            return Err(Error::Barred);
        }
        if path.is_empty()
            || path.len() >= MAX_PATH_HEXES
            || path.iter().any(|id| id.len() > MAX_ID_BYTES)
        {
            return Err(Error::InvalidPath);
        }
        let board = Board::route_patch();
        let (origin, adjacent) = self.site(&board, &self.unit.hex, Timing::AllStopped)?;
        let mut progress = contact::Progress::Start {
            origin,
            engaged: self.unit.marker == Marker::Engaged,
        };
        let mut from = self.unit.hex.as_str();
        let mut costs = Vec::new();
        let mut half_bp = 0;
        for (i, &to) in path.iter().enumerate() {
            let edge = board.crossing(from, to).ok_or(Error::InvalidPath)?;
            let last = i + 1 == path.len();
            let timing = if last {
                Timing::AllStopped
            } else {
                Timing::FriendlyTransit
            };
            let (destination, _) = self.site(&board, to, timing)?;
            // §§10.23,10.26 vs 13.26. Both readings allow a final stop
            // under a friendly screen from a clear hex. Neither allows an
            // unscreened direct transfer or continuing beyond an empty ZOC.
            let controlled = Control::Controlled;
            let from_zone = i == 0 && origin.enemy == controlled;
            if from_zone && origin.occupancy == Occupancy::FriendlyCombat {
                return Err(Error::UnresolvedScreen);
            }
            let step = contact::step(
                contact::Mode::RetreatBeforeAssault,
                contact::Mover::Combat,
                progress,
                destination,
            )
            .map_err(Error::Contact)?;
            if destination.enemy == controlled {
                if destination.occupancy == Occupancy::Empty {
                    return Err(if last {
                        Error::UnresolvedEmptyControl
                    } else {
                        Error::Contact(contact::Error::Stopped)
                    });
                }
                if from_zone || !last {
                    return Err(Error::UnresolvedScreen);
                }
            }
            if i == 0 {
                effect.break_off_cp = match self.unit.marker {
                    Marker::None if from_zone => return Err(Error::UnresolvedContact),
                    Marker::Contact => 2,
                    _ => step.break_off_cp,
                };
            }
            progress = step.next;
            costs.push(edge.half_cp);
            half_bp += edge.half_bp;
            from = to;
        }

        // §§13.23–24 test adjacency once, independent of projection.
        let movement_half_cp: u32 = costs.iter().copied().map(u32::from).sum();
        let surcharge = u32::from(effect.break_off_cp) * 2;
        if !adjacent {
            if path.len() > 1 && movement_half_cp > 8 {
                return Err(Error::Distance);
            }
            if movement_half_cp + surcharge > 8 {
                return Err(Error::UnresolvedDistance);
            }
        }
        let next = &mut effect.after;
        // §§8.64–66 pay before moving. §8.17 (September 019) exempts
        // opposing-portion retreat from the own-portion voluntary cap.
        if surcharge != 0 {
            next.allowance = next
                .allowance
                .spend(Action::ExemptMove, surcharge)
                .map_err(Error::Allowance)?;
        }
        for &cost in &costs {
            next.allowance = next
                .allowance
                .spend(Action::ExemptMove, cost.into())
                .map_err(Error::Allowance)?;
        }
        match next.mobility {
            Mobility::Foot if dice.is_some() => return Err(Error::UnexpectedDice),
            Mobility::Foot => (),
            Mobility::Tanks {
                rate,
                onboard,
                stage,
            } => {
                // §§49.13–16 bill actual crossings only, from origin stock.
                let cap = fuel::capacity(next.allowance.basic_cp().into(), rate, stage.mobile())
                    .map_err(Error::Fuel)?;
                let mut tank = fuel::Tank::new(cap, onboard).map_err(Error::Fuel)?;
                let bill = movement::quote(&costs, rate, stage.mobile()).map_err(Error::Quote)?;
                tank.pay(&self.unit.hex, bill.fuel, fuel::Payment::Onboard)
                    .map_err(Error::Fuel)?;
                let outcome = stage
                    .stop(half_bp)
                    .and_then(|stop| stop.resolve(dice))
                    .map_err(Error::Breakdown)?;
                effect.broken_at_stop = outcome.broken;
                // Host allocates remaining stock and records §21.42 markers
                // before any further movement, including a forced retreat.
                next.mobility = Mobility::Tanks {
                    rate,
                    onboard: tank.points(),
                    stage: outcome.next,
                };
            }
        }
        next.hex = from.to_owned();
        next.marker = Marker::None;
        if next.hex != self.unit.hex && origin.occupancy == Occupancy::Empty {
            effect.vacated = Some(self.unit.hex.clone());
        }
        effect.decision = Decision::Retreated;
        Ok(effect)
    }

    pub fn submit(
        &mut self,
        clock: &LandClock,
        actor: Side,
        proposal: Proposal<'_>,
        dice: Option<[u8; 2]>,
    ) -> Result<View, Reject> {
        let result = self
            .inspect(clock, actor, proposal, dice)
            .map_err(|_| Reject)?;
        self.unit = result.after;
        self.decision = Some(result.decision);
        self.view(clock, actor).ok_or(Reject)
    }
}

/// §13.28, §14.12, §15.12. Apply only at this unit's new location, in
/// this combat segment, to surviving eligible TOE. Include the defender in
/// loss accounting but defer the TOE vs raw basis and absorption (§15.83b,d).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Combat {
    pub may_fire_anti_armor: bool,
    pub may_withhold_from_anti_armor_effects: bool,
    pub offensive_rating: u32,
    pub defensive_rating: u32,
    pub include_in_loss_base: bool,
}

impl Retreat {
    /// None confers no permission. Other units and prior Pins have their own
    /// assignment rules. Host resolves target eligibility and actual fire.
    pub fn combat_at(&self, hex: &str) -> Option<Combat> {
        (self.decision == Some(Decision::Retreated) && self.unit.hex == hex).then_some(Combat {
            may_fire_anti_armor: false,
            may_withhold_from_anti_armor_effects: false,
            offensive_rating: 0,
            defensive_rating: 0,
            include_in_loss_base: true,
        })
    }
}

/// Subsequent host work for the entire defending hex (§§15.29,15.82).
/// A failed §13 proposal never itself establishes a compulsory retreat.
/// Do not substitute §10.36 (phasing inability), §15.34 terrain relief,
/// or a voluntary route for these instructions. No inference about how
/// distance is measured, shortfall, Stand, or which path to use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Assignment {
    NoAssault,
    ResolveAssault,
    AutomaticRetreat { hexes: u8, extra_dp: u8 },
    BothUnallocatedUnresolved,
}

pub fn after_assignment(attacker_allocated: bool, defender_allocated: bool) -> Assignment {
    match (attacker_allocated, defender_allocated) {
        (false, false) => Assignment::BothUnallocatedUnresolved,
        (false, true) => Assignment::NoAssault,
        (true, true) => Assignment::ResolveAssault,
        (true, false) => Assignment::AutomaticRetreat {
            hexes: 3,
            extra_dp: 3,
        },
    }
}

#[cfg(test)]
mod tests;
