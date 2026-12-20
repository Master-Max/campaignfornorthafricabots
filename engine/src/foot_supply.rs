//! §§64.2–4, 60.31, 48 IV and V.C through the first Italian B H.3.c.
//! See fixtures/opening-foot-supply.md. Host only, except the authenticated
//! Axis view (§§3.61–62 addenda). Retain the setup journal, Evidence and
//! actual FullClock input prefix independently. A replay reconstructs the
//! same reservation and debits, never a second spendable copy.
//!
//! One unchanged, separately deployed VI/3L at C3920. Host certifies no
//! prior shortages, CP use, intervening losses, other usable ammunition or
//! changes to the reserved cargo. Normal weather and water before attrition
//! only. No parent DP, rest, later stages, wells, fuel, convoy unloading or
//! dump allocations. Route, work, training, pins, control, surrender and the
//! decision window itself remain with the movement/combat referee.

use crate::{
    allowance::{self, Action, Allowance},
    ammo::{Assault, Fire},
    fuel,
    full_clock::{FullClock, Input, Required, Rulings, Stage, Work},
    retreat::Decision,
    setup::{libyan_deployment::Finalized, Placement},
    trucks::{Supply, Truck},
    weather::Weather,
    Side,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Deployment,
    WrongWindow,
    AlreadySettled,
    History,
    UnsupportedWeather,
    Capacity,
    Insufficient,
    InvalidReceipt,
    UnauthorizedRation,
    Overflow,
    Disorganized,
    RationLimit,
    Allowance(allowance::Error),
}

/// §52.6, docs/ambiguities.md, rule-52-6/missing-stores. No implicit ruling.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WithoutStores {
    MissPasta,
    NoPastaDue,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Ration {
    Full,
    /// §51.23. Host certifies local totals after higher-priority claims,
    /// including this battalion's normal demand and dedicated stores.
    Half {
        demand: u32,
        available: u32,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Stock {
    pub stores: u32,
    pub water: u32,
    pub ammo: u32,
}

/// §§59.42, 59.45 and September 110. These are dedicated setup loads.
/// No local §60.34 dump is inferred. Paid cases provisionally allow use
/// from the division's first line in the same hex despite §53.11's parent
/// wording (§§51.15, 53.14, fuel/first-line-access). Reserve these points
/// exclusively. Neither transfer of trucks to VI nor convoy access follows.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Source {
    NoAccess,
    /// Division Mediums 1–2 for stores, 3–4 for ammo, Light 1 for water.
    DivisionFirstLine(Stock),
    /// Actual VI debits from a closed division ledger. Even a zero issue
    /// belongs to the original game history through the first H.1.
    Issued {
        stock: Stock,
        rules: Rulings,
        prefix: Box<[(u64, Input)]>,
    },
}

impl Source {
    fn reserve(
        &self,
        setup: Finalized<'_>,
        rules: Rulings,
        history: &[(u64, Input)],
    ) -> Result<Stock, Error> {
        let stock = match self {
            Self::NoAccess => {
                return Ok(Stock {
                    stores: 0,
                    water: 0,
                    ammo: 0,
                })
            }
            Self::DivisionFirstLine(stock) => *stock,
            Self::Issued {
                stock,
                rules: original,
                prefix,
            } => {
                if rules != *original || prefix.is_empty() || !history.starts_with(prefix) {
                    return Err(Error::History);
                }
                *stock
            }
        };
        let division = setup.axis();
        let grant = division.first_line;
        let capacity = |truck: Truck, commodity, count| {
            truck
                .capacity(commodity, count)
                .map_err(|_| Error::Capacity)
        };
        if division.truck_recipient != "s02-r03-c05"
            || grant.location != Placement::Hex("C3920")
            || grant.medium < 4
            || grant.light < 1
            || stock.stores > capacity(Truck::Medium, Supply::Stores, 2)?
            || stock.water > capacity(Truck::Light, Supply::Water, 1)?
            || stock.ammo > capacity(Truck::Medium, Supply::Ammunition, 2)?
        {
            return Err(Error::Capacity);
        }
        Ok(stock)
    }
}

/// Actual issues to this battalion only, including explicit zeros. Record
/// one per Axis seal in chronological order. No V.C.6 receipts fund IV or
/// V.C.1, irrespective of the chosen §48 V.C organization order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Issue {
    Stores {
        ration: Ration,
        points: u32,
        pasta: u32,
    },
    Water(u32),
    /// §50.0, September 100–101. Empty or one complete shot per TOE point.
    CarryAmmo(u32),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub revision: u64,
    pub issue: Issue,
}

/// Trusted host record, never an order or a seat projection. A missing
/// receipt cannot be certified by completing the corresponding clock slot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Evidence {
    pub initial_cohesion: i32,
    pub source: Source,
    pub without_stores: WithoutStores,
    pub weather: Weather,
    pub receipts: Vec<Receipt>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pasta {
    Paid,
    Missed,
    NotDue,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Defense {
    None,
    Half,
    Full,
}

/// Only this owner's unit. No other unit's balances, scarcity evidence,
/// clock inputs or orders. CP and natural cohesion live in one §6 ledger.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct View {
    pub front: &'static str,
    pub toe: u16,
    pub allowance: Allowance,
    pub stores_due: u32,
    pub stores_issued: u32,
    pub half_rations: bool,
    pub pasta: Pasta,
    // Preserve the §52.6 trigger at weekly issue across §6.24 rest.
    // Ordinary stage water cannot discharge this separate obligation.
    pasta_disorganized_at_issue: bool,
    pub water_issued: u32,
    pub ammo: u32,
}

impl View {
    // GT1/1 starts with no previous misses. Neither §51.22 nor §52.53
    // eliminates a TOE point on this first miss.
    pub fn short_turns(&self) -> u8 {
        u8::from(self.stores_issued < self.stores_due)
    }

    pub fn dry_stages(&self) -> u8 {
        u8::from(self.water_issued == 0)
    }

    /// §52.6 overlays, never replaces, the natural value after §51.21.
    pub fn effective_cohesion(&self) -> i64 {
        let natural = self.allowance.cohesion();
        if self.pasta == Pasta::Missed && (self.pasta_disorganized_at_issue || natural <= -10) {
            natural.min(-26)
        } else {
            natural
        }
    }

    /// §§6.26 and 13.1 cohesion check. CP, pins and route checks are separate.
    pub fn mobile(&self) -> bool {
        self.effective_cohesion() > -26
    }

    pub fn capped_at_cpa(&self) -> bool {
        self.half_rations || self.pasta == Pasta::Missed || self.water_issued == 0
    }

    /// Supply restrictions only, including §50.12's need for support if
    /// out of ammunition. §13.26, control and the stop are checked outside.
    pub fn permits_enemy_zoc_entry(&self, supported: bool) -> bool {
        self.mobile() && !self.half_rations && (self.ammo > 0 || supported)
    }

    /// §§10.11–15 and 50.12. Aggregate the eligible stack separately.
    /// This single one-point battalion never projects control on its own.
    pub fn eligible_for_zoc(&self) -> bool {
        self.mobile() && self.ammo > 0
    }

    pub fn defense(&self) -> Defense {
        if !self.mobile() || self.ammo == 0 {
            Defense::None
        } else if self.water_issued == 0 {
            Defense::Half
        } else {
            Defense::Full
        }
    }

    /// Supply and cohesion only. Host still prices the assault and
    /// enforces the voluntary CP ceiling on that charge.
    pub fn permits_offensive_assault(&self) -> bool {
        self.defense() == Defense::Full
    }

    fn charge(self, action: Action, half_cp: u32) -> Result<Self, Error> {
        if !self.mobile() {
            return Err(Error::Disorganized);
        }
        if self.capped_at_cpa() && half_cp > self.allowance.remaining_half_cp() {
            return Err(Error::RationLimit);
        }
        let allowance = self
            .allowance
            .spend(action, half_cp)
            .map_err(Error::Allowance)?;
        Ok(Self { allowance, ..self })
    }

    /// Cost projection only, if the host later opens the Italian portion.
    /// §6.14 includes any H.3.c cost, §8.17 September 019 excludes it
    /// from own-portion expenditure. See allowance for the mixed limit.
    pub fn project_own_move(self, half_cp: u32) -> Result<Self, Error> {
        self.charge(Action::OwnVoluntaryMove, half_cp)
    }
}

/// Private audit. The remaining dedicated cargo supersedes the setup load.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Audit {
    pub evidence: Evidence,
    pub water_loss: u32,
    pub remaining: Stock,
}

/// Host record after an authorized action. Retain for independent replay.
#[derive(Debug, Eq, PartialEq)]
pub struct Settled {
    pub decision: Decision,
    pub after: View,
    original: Handoff,
}

impl Settled {
    pub fn audit(&self) -> &Audit {
        self.original.audit()
    }

    /// Recompute from independently retained host inputs and compare the
    /// entire accepted record, including the exact order of joint seals.
    pub fn verify(
        &self,
        setup: Finalized<'_>,
        rules: Rulings,
        history: &[(u64, Input)],
        current: &FullClock,
        evidence: &Evidence,
    ) -> Result<(), Error> {
        let mut replay = Some(Handoff::prepare(setup, rules, history, current, evidence)?);
        let result = Handoff::settle(&mut replay, current, history, self.decision)?;
        if result != *self {
            return Err(Error::History);
        }
        Ok(())
    }
}

/// Opaque one-use host handoff. Keep only one live instance per game.
/// The history is retained because different orders can converge on an
/// identical FullClock, even at the same revision.
#[derive(Debug, Eq, PartialEq)]
pub struct Handoff {
    history: Vec<(u64, Input)>,
    terminal: FullClock,
    audit: Audit,
    before: View,
}

impl Stock {
    /// §51.23. For half rations support only a dedicated load issued in
    /// full. Unallocated local stocks belong in the host scarcity totals.
    fn issue_stores(
        &mut self,
        toe: u16,
        ration: Ration,
        points: u32,
        pasta: u32,
        without_stores: WithoutStores,
    ) -> Result<(u32, Pasta), Error> {
        let full = u32::from(toe) * 4;
        let due = match ration {
            Ration::Full => full,
            Ration::Half { demand, available }
                if demand >= full
                    && available < demand
                    && available >= self.stores
                    && self.stores == points =>
            {
                full / 2
            }
            Ration::Half { .. } => return Err(Error::UnauthorizedRation),
        };
        if points > due || pasta > 1 || (points == 0 && pasta != 0) {
            return Err(Error::InvalidReceipt);
        }
        self.stores = self.stores.checked_sub(points).ok_or(Error::Insufficient)?;
        self.water = self.water.checked_sub(pasta).ok_or(Error::Insufficient)?;
        let pasta = match (pasta, points, without_stores) {
            (1, _, _) => Pasta::Paid,
            (0, 0, WithoutStores::NoPastaDue) => Pasta::NotDue,
            _ => Pasta::Missed,
        };
        Ok((due, pasta))
    }
}

impl Evidence {
    fn distribute(
        &self,
        mut remaining: Stock,
        front: &'static str,
        toe: u16,
        history: &[(u64, Input)],
    ) -> Result<(View, Audit), Error> {
        // §§49.3, 52.44. Round down the loss on this one recorded level
        // before issuing pasta. Other stocks, including fuel, stay outside.
        let water_loss = fuel::loss(
            remaining.water,
            fuel::Exposure::StoredOnMap,
            fuel::Event::Stores {
                commonwealth: false,
                year: 1940,
                month: 9,
            },
        )
        .map_err(|_| Error::Overflow)?;
        remaining.water -= water_loss;

        let mut receipts = self.receipts.iter();
        let mut stores = None;
        let mut water = None;
        let mut ammo = None;
        for &(revision, input) in history {
            let Input::Seal(Side::Axis, work) = input else {
                continue;
            };
            if work == Work::Attrition && water.is_none() {
                return Err(Error::History);
            }
            if !matches!(work, Work::Stores | Work::Water | Work::Supply) {
                continue;
            }
            let receipt = receipts
                .next()
                .filter(|r| r.revision == revision)
                .ok_or(Error::InvalidReceipt)?;
            match (work, receipt.issue) {
                (
                    Work::Stores,
                    Issue::Stores {
                        ration,
                        points,
                        pasta,
                    },
                ) => {
                    let (due, pasta) =
                        remaining.issue_stores(toe, ration, points, pasta, self.without_stores)?;
                    stores = Some((due, points, pasta));
                }
                (Work::Water, Issue::Water(issued @ 0..=1)) => {
                    remaining.water = remaining
                        .water
                        .checked_sub(issued)
                        .ok_or(Error::Insufficient)?;
                    water = Some(issued);
                }
                (Work::Supply, Issue::CarryAmmo(issued)) => {
                    let shot = u32::from(toe) * Fire::CloseAssault(Assault::Infantry).rate();
                    if issued != remaining.ammo || (issued != 0 && issued != shot) {
                        return Err(Error::InvalidReceipt);
                    }
                    remaining.ammo -= issued;
                    ammo = Some(issued);
                }
                _ => return Err(Error::InvalidReceipt),
            }
        }
        if receipts.next().is_some() {
            return Err(Error::InvalidReceipt);
        }
        let (stores_due, stores_issued, pasta) = stores.ok_or(Error::InvalidReceipt)?;
        // Validate the original value before deducting one DP (§§6.22–23,
        // 51.21). A malformed +11 must not become a valid +10.
        let initial = self.initial_cohesion;
        if initial > 10 {
            return Err(Error::Allowance(allowance::Error::InvalidCohesion));
        }
        let natural = initial
            .checked_sub(i32::from(stores_issued < stores_due))
            .ok_or(Error::Overflow)?;
        let before = View {
            front,
            toe,
            allowance: Allowance::new(1, 10, natural).map_err(Error::Allowance)?,
            stores_due,
            stores_issued,
            half_rations: stores_due == u32::from(toe) * 2,
            pasta,
            pasta_disorganized_at_issue: pasta == Pasta::Missed && natural <= -10,
            water_issued: water.ok_or(Error::InvalidReceipt)?,
            ammo: ammo.ok_or(Error::InvalidReceipt)?,
        };
        Ok((
            before,
            Audit {
                evidence: self.clone(),
                water_loss,
                remaining,
            },
        ))
    }
}

impl Handoff {
    /// Validate the live host's complete prefix from setup, including both
    /// seals of every joint window, the Italy B decision and all Air work.
    pub fn prepare(
        setup: Finalized<'_>,
        rules: Rulings,
        history: &[(u64, Input)],
        current: &FullClock,
        evidence: &Evidence,
    ) -> Result<Self, Error> {
        let unit = setup.separate_foot().ok_or(Error::Deployment)?;
        let front = unit.front().ok_or(Error::Deployment)?;
        let toe = unit.deployed_toe.ok_or(Error::Deployment)?;
        // Italian OA pp.147–148, p.169 row x, no motorization or additions.
        if unit.code != Some("x") || unit.placement != Placement::Hex("C3920") {
            return Err(Error::Deployment);
        }
        let v = current.view();
        if v.required != Required::Host(Work::RetreatBeforeAssault)
            || v.date.turn() != 1
            || v.stage != Some(Stage::First)
            || v.first != Some(Side::Commonwealth)
            || v.phasing != v.first
            || v.cycle != Some(1)
        {
            return Err(Error::WrongWindow);
        }
        if FullClock::replay(rules, history).as_ref() != Ok(current) {
            return Err(Error::History);
        }
        if evidence.weather != Weather::Normal {
            return Err(Error::UnsupportedWeather);
        }
        let stock = evidence.source.reserve(setup, rules, history)?;
        let (before, audit) = evidence.distribute(stock, front, toe, history)?;
        Ok(Self {
            history: history.to_vec(),
            terminal: *current,
            audit,
            before,
        })
    }

    pub fn view(&self, authenticated: Side) -> Option<View> {
        (authenticated == Side::Axis).then_some(self.before)
    }

    pub fn audit(&self) -> &Audit {
        &self.audit
    }

    /// Pure validation for an atomic order before taking ownership.
    pub fn check(&self, current: &FullClock, history: &[(u64, Input)]) -> Result<(), Error> {
        if self.terminal != *current || self.history != history {
            return Err(Error::History);
        }
        Ok(())
    }

    /// Consume the live slot only on success. The referee validates the
    /// actual action and the uncontested one-CP C3919 entry first, then
    /// commits this result, position and clock together. No supply redraw.
    pub fn settle(
        pending: &mut Option<Self>,
        current: &FullClock,
        history: &[(u64, Input)],
        decision: Decision,
    ) -> Result<Settled, Error> {
        let handoff = pending.as_ref().ok_or(Error::AlreadySettled)?;
        handoff.check(current, history)?;
        let after = match decision {
            Decision::Stayed => handoff.before,
            Decision::Retreated => handoff.before.charge(Action::ExemptMove, 2)?,
        };
        let original = pending.take().ok_or(Error::AlreadySettled)?;
        Ok(Settled {
            decision,
            after,
            original,
        })
    }
}

#[cfg(test)]
mod tests;
