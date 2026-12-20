//! One Land-only first stop on the September Halfaya graph. See
//! fixtures/geography.md, §§8.31–47, 9.31–34, 21.21–38 and 32.11–24.
//! A synthetic, independent, non-shell tank battalion with one homogeneous
//! group, basic CPA 15, fresh stage, normal weather and no modifiers.
//! The owner has one stationary Supply Unit at the origin or none. No
//! historical identity, detachment, arrival, traffic bypass or second move
//! is inferred. Stop before breakdown markers, combat or recovery.
//!
//! The host binds game, window, unit and authenticated side. Only quote,
//! View, protocol::Move and the submit result belong at the seat boundary.
//! Retain the setup, clearance, breakdown draw and audit privately.
use crate::{
    allowance::{Action, Allowance},
    breakdown::{Stage, Vehicle, Weather},
    geography::{EntryCost, Features, Fill, Geography},
    land_cycle::SupplyUnit,
    protocol::{Move, Tank, MAX_ID_BYTES, MAX_PATH_HEXES},
    referee::TankProfile,
    Side,
};

/// Positive host certificates for this one frozen window. No paths here.
/// Omission never implies that an entry or route benefit is available.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Window {
    /// Host verified the active movement slot, independent battalion,
    /// ownership, formation, size, fresh stage and unrestricted departure.
    pub eligible: bool,
    /// Every listed hex is clear for this group to pass through or stop
    /// in, including stacking, enemy absence, no contact or Reaction.
    pub occupancy: Vec<String>,
    /// At these hexes all relevant Road/Track limits allow this group
    /// on the route. Required at both ends of each discounted crossing.
    pub traffic: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Setup {
    pub owner: Side,
    pub origin: String,
    pub mobile: u32,
    /// Independently established neutral or 1R, never derived from a label.
    pub bar: Vehicle,
    /// Order cap, distinct from the actual unspent basic allowance.
    pub limit_half_cp: u16,
    pub supply: Option<SupplyUnit>,
    pub window: Window,
    /// Available for the first required check only. Below threshold it
    /// stays unused. The seat never receives the pair.
    pub dice: Option<[u8; 2]>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidSetup,
    WrongSeat,
    Closed,
    Stale,
    WrongOrigin,
    InvalidPath,
    Unpriced,
    NotCleared,
    OverBudget,
    InsufficientSupply,
    Referee,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View {
    pub revision: u64,
    pub hex: String,
    pub allowance: Allowance,
    pub tank: Tank,
    pub supply: Option<SupplyUnit>,
    /// Zero once the single order has committed, even with unspent CP.
    pub budget_half_cp: u16,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub cost: EntryCost,
    pub spent_fp: u32,
    pub after: View,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Check {
    pub column: u8,
    pub dice: [u8; 2],
    pub raw_percent: u8,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Attempt {
    pub actor: Side,
    pub revision: u64,
    pub path: Vec<String>,
    pub result: Result<Receipt, Error>,
    pub check: Option<Check>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Audit {
    pub setup: Setup,
    pub attempts: Vec<Attempt>,
}

pub struct Halfaya {
    state: View,
    audit: Audit,
}

pub(crate) fn supported(id: &str) -> bool {
    let Some((row, column)) = id.split_at_checked(3) else {
        return false;
    };
    ("C37"..="C41").contains(&row)
        && ("18"..="22").contains(&column)
        && Geography::atlas()
            .hex(id)
            .is_ok_and(|h| h.cell.id == id && h.fill == Fill::CheckedClear)
}

/// Public terrain estimate only. No hidden clearance or authorization
/// lookup. An adjacent crossing without a reviewed price is not free.
pub fn quote(path: &[&str]) -> Result<EntryCost, Error> {
    price(path, |_| Ok(()))
}

pub(crate) fn price(
    path: &[&str],
    mut entry: impl FnMut(u16) -> Result<(), Error>,
) -> Result<EntryCost, Error> {
    if !(2..=MAX_PATH_HEXES).contains(&path.len())
        || path.iter().any(|id| id.len() > MAX_ID_BYTES)
        || !supported(path[0])
    {
        return Err(Error::InvalidPath);
    }
    let mut total = EntryCost {
        half_cp: 0,
        half_bp: 0,
    };
    for pair in path.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let cost = Geography::atlas()
            .motorized_cost(from, to)
            .map_err(|_| Error::InvalidPath)?
            .ok_or(Error::Unpriced)?;
        if !supported(to) {
            return Err(Error::InvalidPath);
        }
        entry(cost.half_cp)?;
        // At most 30 entries, each at most 4 half CP and 8 half BP here.
        total.half_cp += cost.half_cp;
        total.half_bp += cost.half_bp;
    }
    Ok(total)
}

impl Window {
    pub(crate) fn check(&self, from: &str, to: &str) -> Result<(), Error> {
        if !self.occupancy.iter().any(|id| id == to) {
            return Err(Error::NotCleared);
        }
        // On this patch every priced marked crossing uses a connecting
        // road or track. No automatic off-road repricing on denial.
        if matches!(Geography::atlas().side(from, to), Ok(Features::Assessed(_)))
            && ![from, to]
                .iter()
                .all(|hex| self.traffic.iter().any(|id| id == hex))
        {
            return Err(Error::NotCleared);
        }
        Ok(())
    }
}

impl Halfaya {
    pub fn new(setup: Setup) -> Result<Self, Error> {
        if !setup.window.eligible
            || !supported(&setup.origin)
            || !setup.window.occupancy.contains(&setup.origin)
            || !matches!(setup.bar, Vehicle::TankNeutral | Vehicle::TankRightOne)
            || setup.mobile == 0
            || u32::from(setup.limit_half_cp) > 2 * TankProfile::BASIC_CPA
            || setup.supply.as_ref().is_some_and(|s| {
                s.hex != setup.origin || s.ammo > 40 || s.fuel > 60 || (s.ammo == 0 && s.fuel == 0)
            })
        {
            return Err(Error::InvalidSetup);
        }
        let state = View {
            revision: 0,
            hex: setup.origin.clone(),
            allowance: Allowance::new(1, TankProfile::BASIC_CPA as u16, 0).unwrap(),
            tank: Tank {
                cumulative_half_bp: 0,
                mobile: setup.mobile,
                broken: 0,
            },
            supply: setup.supply.clone(),
            budget_half_cp: setup.limit_half_cp,
        };
        Ok(Self {
            state,
            audit: Audit {
                setup,
                attempts: vec![],
            },
        })
    }

    pub fn view(&self, actor: Side) -> Result<View, Error> {
        if actor != self.audit.setup.owner {
            return Err(Error::WrongSeat);
        }
        Ok(self.state.clone())
    }

    pub fn audit(&self) -> &Audit {
        &self.audit
    }

    fn prepare(&self, actor: Side, order: Move<'_>) -> Result<(Receipt, Option<Check>), Error> {
        let mut after = self.view(actor)?;
        if after.revision != 0 {
            return Err(Error::Closed);
        }
        if order.expected_revision != after.revision {
            return Err(Error::Stale);
        }
        if order.path.first().copied() != Some(after.hex.as_str()) {
            return Err(Error::WrongOrigin);
        }
        let setup = &self.audit.setup;
        let cost = price(order.path, |cp| {
            after.budget_half_cp = after
                .budget_half_cp
                .checked_sub(cp)
                .ok_or(Error::OverBudget)?;
            after.allowance = after
                .allowance
                .spend(Action::OwnVoluntaryMove, cp.into())
                .map_err(|_| Error::OverBudget)?;
            Ok(())
        })?;

        // §§32.15–16 and 32.23–24. Zero-distance trace. First move by
        // one battalion, irrespective of the number of TOE points or BP.
        let supply = after.supply.as_mut().ok_or(Error::InsufficientSupply)?;
        supply.fuel = supply
            .fuel
            .checked_sub(2)
            .ok_or(Error::InsufficientSupply)?;
        if supply.fuel == 0 && supply.ammo == 0 {
            after.supply = None;
        }

        // Public geometry and owner affordability precede any private
        // clearance check. A hopeless order cannot probe hidden traffic.
        for pair in order.path.windows(2) {
            setup.window.check(pair[0], pair[1])?;
        }
        let stop = Stage::new(setup.bar, Weather::Normal, setup.mobile)
            .and_then(|stage| stage.stop(cost.half_bp))
            .map_err(|_| Error::Referee)?;
        let column = stop.roll_column();
        let dice = column.and(setup.dice);
        let (outcome, raw_percent) = stop
            .resolve_with_percent(dice)
            .map_err(|_| Error::Referee)?;
        let check = column.zip(dice).map(|(column, dice)| Check {
            column,
            dice,
            raw_percent,
        });
        after.tank = Tank {
            cumulative_half_bp: outcome.next.half_bp(),
            mobile: outcome.next.mobile(),
            broken: outcome.broken,
        };
        after.hex = order.path.last().unwrap().to_string();
        after.revision += 1;
        after.budget_half_cp = 0;
        Ok((
            Receipt {
                cost,
                spent_fp: 2,
                after,
            },
            check,
        ))
    }

    pub fn submit(&mut self, actor: Side, order: Move<'_>) -> Result<Receipt, Error> {
        let prepared = self.prepare(actor, order);
        let mut check = None;
        let result = prepared.map(|(receipt, draw)| {
            self.state = receipt.after.clone();
            check = draw;
            receipt
        });
        self.audit.attempts.push(Attempt {
            actor,
            revision: order.expected_revision,
            path: order.path.iter().map(|id| id.to_string()).collect(),
            result: result.clone(),
            check,
        });
        result
    }

    /// Host only. Compare against the independently retained window and
    /// setup, then rerun every command. Zero denotes an opening mismatch.
    pub fn replay(setup: Setup, audit: &Audit) -> Result<Self, usize> {
        if setup != audit.setup {
            return Err(0);
        }
        let mut game = Self::new(setup).map_err(|_| 0usize)?;
        for (i, expected) in audit.attempts.iter().enumerate() {
            let path: Vec<_> = expected.path.iter().map(String::as_str).collect();
            let _ = game.submit(
                expected.actor,
                Move {
                    expected_revision: expected.revision,
                    path: &path,
                },
            );
            if game.audit.attempts[i] != *expected {
                return Err(i + 1);
            }
        }
        Ok(game)
    }
}

#[cfg(test)]
mod tests;
