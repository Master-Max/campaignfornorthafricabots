//! GT1 Pescatori first line, §§64.2–4, 60.31, 59.42–45, September 110.
//! See fixtures/frontier-ammo.md (C3920), libyan-opening.md and
//! opening-foot-supply.md. One host ledger per sealed deployment, opened
//! before initiative. Keep the original facts and clock journal privately.
//! The Axis decision precedes its C.6 seal. Publish only after both seals.
//!
//! Fixed host branch: unchanged C3920 roster and assignment, no other
//! sources, loads, claims, prior shortages, CP or intervening local effects.
//! Full rations for accessible units, normal weather, water before attrition.
//! Host certifies which vehicles use CPA. No parent DP adjudication, later
//! draws, movement, projection, combat or IX(L) detachment here.

use crate::{
    ammo::{Assault, Fire},
    foot_supply::{self, Evidence, Issue, Ration, Receipt, Source, Stock, WithoutStores},
    fuel,
    full_clock::{FullClock, Input, Required, Rulings, Segment, Stage, Work},
    setup::{libyan_deployment::Finalized, Placement},
    trucks::{Supply, Truck},
    weather::Weather,
    Side,
};

type Step = (u64, Input);

/// OA p.148 and p.169 code x. Each personal issue arms TOE 1 through n
/// within the indicated battalion (§50.0, September 101). Index 1 travels
/// with VI even if VI leaves. The other five remain with the division.
pub const INFANTRY: [&str; 6] = ["II/3L", "VI/3L", "VII/3L", "XIV/4L", "XV/4L", "XVI/4L"];
pub const VI: usize = 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Deployment,
    Capacity,
    UnsupportedFacts,
    History,
    Window,
    Unavailable,
    Stale,
    Access,
    Insufficient,
    MissingOrder,
    AlreadyIssued,
    PartialVi,
    Foot(foot_supply::Error),
}

/// §53.11 parent restriction versus same-hex §§51.15, 53.14 and §48
/// V.C.6 redistribution. Decide separately for IV, C.1 and C.6.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Access {
    SameHex,
    AttachedOnly,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HqCost {
    /// §51.13 includes the two 65/17 guns in the three HQ allowances.
    UnitsOnly,
    /// Also charge those two TOE under §51.11.
    PlusGuns,
}

/// Fixed slots from the witness. M1–15 stores, L1–2 water, L3 fuel,
/// L4–11 ammo, L12–15 empty. No passengers, mixed loads or dump.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Cargo {
    pub stores: [u32; 15],
    pub water: [u32; 2],
    pub fuel: u32,
    pub ammo: [u32; 8],
}

impl Cargo {
    pub const WITNESS: Self = Self {
        stores: [15; 15],
        water: [40; 2],
        fuel: 20,
        ammo: [2, 2, 2, 2, 2, 2, 2, 1],
    };

    fn validate(self) -> Result<(), Error> {
        for (truck, supply, loads) in [
            (Truck::Medium, Supply::Stores, self.stores.as_slice()),
            (Truck::Light, Supply::Water, self.water.as_slice()),
            (Truck::Light, Supply::Fuel, std::slice::from_ref(&self.fuel)),
            (Truck::Light, Supply::Ammunition, self.ammo.as_slice()),
        ] {
            let capacity = truck.capacity(supply, 1).map_err(|_| Error::Capacity)?;
            if loads.iter().any(|&n| n > capacity) {
                return Err(Error::Capacity);
            }
        }
        Ok(())
    }
}

/// §52.42. Numbers using CPA, in TOE/truck order within each group.
/// The witness upper bound is conditional, not an automatic water bill.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Users {
    pub tanks: u32,
    pub artillery: u32,
    pub hq_guns: u32,
    pub light: u32,
    pub medium: u32,
}

impl Users {
    fn count(self) -> Result<u32, Error> {
        if self.tanks > 9
            || self.artillery > 12
            || self.hq_guns > 2
            || self.light > 15
            || self.medium > 15
        {
            return Err(Error::UnsupportedFacts);
        }
        Ok(self.tanks + self.artillery + self.hq_guns + self.light + self.medium)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Facts {
    pub cargo: Cargo,
    pub hq: HqCost,
    pub stores_access: Access,
    pub water_access: Access,
    pub ammo_access: Access,
    pub users: Users,
    pub weather: Weather,
    pub initial_cohesion: i32,
    pub without_stores: WithoutStores,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Order {
    pub revision: u64,
    pub personal: [u32; 6],
}

/// Owner only. No opposing seal, hidden clock history or host diagnostics.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct View {
    pub revision: u64,
    pub cargo: Cargo,
    pub vi_eligible: bool,
    pub personal: [u32; 6],
    pub tank_fuel: [u32; 9],
    pub water_distributed: bool,
}

impl View {
    /// Personal ammunition only. Excludes both VI and unissued cargo.
    pub fn retained(&self) -> u32 {
        self.personal
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != VI)
            .map(|(_, n)| n)
            .sum()
    }
}

/// Closed local accounts. The initial manifest and these debits determine
/// every intermediate load by drawing in ascending truck order within type.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Audit {
    pub opening: Facts,
    pub water_loss: [u32; 2],
    pub fuel_loss: u32,
    /// Includes attached infantry, IX(L), artillery and HQs. Excludes VI.
    pub division_stores: u32,
    pub division_pasta: u32,
    pub division_water: u32,
    pub vi: [Receipt; 3],
    pub after: View,
}

fn draw(loads: &mut [u32], mut due: u32) -> Result<(), Error> {
    for load in loads {
        let take = due.min(*load);
        *load -= take;
        due -= take;
    }
    if due != 0 {
        return Err(Error::Insufficient);
    }
    Ok(())
}

fn evaporate(load: &mut u32) -> Result<u32, Error> {
    let lost = fuel::loss(
        *load,
        fuel::Exposure::StoredOnMap,
        fuel::Event::Stores {
            commonwealth: false,
            year: 1940,
            month: 9,
        },
    )
    .map_err(|_| Error::Capacity)?;
    *load -= lost;
    Ok(lost)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Accounts {
    view: View,
    water_loss: [u32; 2],
    fuel_loss: u32,
    division_stores: u32,
    division_water: u32,
    vi_stores: Issue,
    vi_water: Option<Issue>,
}

impl Accounts {
    // §§49.3, 51.11–15, 52.44, 52.6. IV closes before the V.A choice.
    // Six infantry, IX and the one jj artillery equivalent receive pasta
    // with stores. A barred VI receives neither. Preserve §52.6 alternatives.
    fn stores(facts: Facts, revision: u64) -> Result<Self, Error> {
        let mut cargo = facts.cargo;
        let water_loss = [
            evaporate(&mut cargo.water[0])?,
            evaporate(&mut cargo.water[1])?,
        ];
        let fuel_loss = evaporate(&mut cargo.fuel)?;
        let division_stores = (25 + 9 + 12) * 4
            + 3
            + match facts.hq {
                HqCost::UnitsOnly => 0,
                HqCost::PlusGuns => 8,
            };
        let vi = u32::from(facts.stores_access == Access::SameHex);
        draw(&mut cargo.stores, division_stores + 20 * vi)?;
        draw(&mut cargo.water, 7 + vi)?;
        Ok(Self {
            view: View {
                revision,
                cargo,
                vi_eligible: facts.ammo_access == Access::SameHex,
                personal: [0; 6],
                tank_fuel: [0; 9],
                water_distributed: false,
            },
            water_loss,
            fuel_loss,
            division_stores,
            division_water: 0,
            vi_stores: Issue::Stores {
                ration: Ration::Full,
                points: 20 * vi,
                pasta: vi,
            },
            vi_water: None,
        })
    }

    fn water(&mut self, facts: Facts) -> Result<(), Error> {
        self.division_water = 5 + facts.users.count()?;
        let vi = u32::from(facts.water_access == Access::SameHex);
        draw(&mut self.view.cargo.water, self.division_water + vi)?;
        self.vi_water = Some(Issue::Water(vi));
        self.view.water_distributed = true;
        Ok(())
    }

    fn issue(&mut self, order: Order) -> Result<(), Error> {
        if order.revision != self.view.revision {
            return Err(Error::Stale);
        }
        if !self.view.vi_eligible && order.personal[VI] != 0 {
            return Err(Error::Access);
        }
        let shot = Fire::CloseAssault(Assault::Infantry).rate();
        if order.personal.iter().any(|&n| n > 5 * shot) {
            return Err(Error::Capacity);
        }
        draw(&mut self.view.cargo.ammo, order.personal.iter().sum())?;
        // §49.14. One per tank fits either disputed IX CPA. No movement
        // charged and no credit for any second use of the cargo.
        draw(std::slice::from_mut(&mut self.view.cargo.fuel), 9)?;
        self.view.tank_fuel = [1; 9];
        self.view.personal = order.personal;
        Ok(())
    }
}

/// The journal records the exact point of the private decision, including
/// whether the other contribution was already sealed. Host only.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Journal {
    pub prefix: Vec<Step>,
    pub order: Order,
}

pub struct Ledger<'a> {
    setup: Finalized<'a>,
    rules: Rulings,
    facts: Facts,
    accepted: Option<(Journal, Accounts)>,
    closed: bool,
}

pub struct Seat<'a, 's> {
    host: &'a mut Ledger<'s>,
    history: &'a [Step],
    accounts: Accounts,
}

impl Seat<'_, '_> {
    pub fn view(&self) -> View {
        self.accounts.view
    }

    pub fn submit(&mut self, order: Order) -> Result<(), Error> {
        if self.host.accepted.is_some() {
            return Err(Error::AlreadyIssued);
        }
        let mut next = self.accounts;
        next.issue(order)?;
        self.host.accepted = Some((
            Journal {
                prefix: self.history.to_vec(),
                order,
            },
            next,
        ));
        Ok(())
    }
}

fn opening(clock: &FullClock, rules: Rulings, history: &[Step]) -> Result<(), Error> {
    let v = clock.view();
    if v.date.turn() != 1 || v.stage != Some(Stage::First) || v.first != Some(Side::Commonwealth) {
        return Err(Error::Window);
    }
    if FullClock::replay(rules, history).as_ref() != Ok(clock) {
        return Err(Error::History);
    }
    Ok(())
}

fn sealed(history: &[Step], work: Work) -> bool {
    history
        .iter()
        .any(|&(_, input)| input == Input::Seal(Side::Axis, work))
}

impl<'s> Ledger<'s> {
    pub fn open(setup: Finalized<'s>, rules: Rulings, facts: Facts) -> Result<Self, Error> {
        // Finalized already checked all eleven OA records and the grant.
        let axis = setup.axis();
        let grant = axis.first_line;
        if setup.separate_foot().is_none()
            || axis.truck_recipient != "s02-r03-c05"
            || grant.location != Placement::Hex("C3920")
            || grant.side != Side::Axis
            || (grant.light, grant.medium, grant.heavy) != (15, 15, 0)
        {
            return Err(Error::Deployment);
        }
        facts.cargo.validate()?;
        facts.users.count()?;
        if facts.weather != Weather::Normal
            || facts.initial_cohesion > 10
            || (facts.initial_cohesion == i32::MIN && facts.stores_access == Access::AttachedOnly)
        {
            return Err(Error::UnsupportedFacts);
        }
        Ok(Self {
            setup,
            rules,
            facts,
            accepted: None,
            closed: false,
        })
    }

    /// Bind the authenticated owner independently. Host calls immediately
    /// before the Axis seal of C.6. The first joint seal changes no balance.
    pub fn seat<'a>(
        &'a mut self,
        clock: &'a FullClock,
        history: &'a [Step],
        actor: Side,
    ) -> Result<Seat<'a, 's>, Error> {
        if actor != Side::Axis {
            return Err(Error::Unavailable);
        }
        if self.accepted.is_some() {
            return Err(Error::AlreadyIssued);
        }
        opening(clock, self.rules, history)?;
        if clock.view().required != Required::Joint(Work::Supply) || sealed(history, Work::Supply) {
            return Err(Error::Window);
        }
        // FullClock already checked the permutation. The bounded foot
        // referee requires water before the attrition check.
        if !history.iter().any(|(_, input)| matches!(input, Input::Arrange(order)
            if order.iter().find(|s| matches!(s, Segment::Water | Segment::Attrition)) == Some(&Segment::Water))) {
            return Err(Error::UnsupportedFacts);
        }
        let mut accounts = Accounts::stores(self.facts, clock.view().revision)?;
        // A later mandatory water bill must be feasible before accepting
        // the C.6 order. Do not publish or debit that later issue early.
        let mut watered = accounts;
        watered.water(self.facts)?;
        if sealed(history, Work::Water) {
            accounts = watered;
        }
        Ok(Seat {
            host: self,
            history,
            accounts,
        })
    }

    pub fn journal(&self) -> Option<&Journal> {
        self.accepted.as_ref().map(|(j, _)| j)
    }

    /// Close once at the first Commonwealth H.1. Host retains this exact
    /// prefix with the same movement journal used by opening_move::reply.
    pub fn finish(&mut self, clock: &FullClock, history: &[Step]) -> Result<Closed<'s>, Error> {
        if self.closed {
            return Err(Error::AlreadyIssued);
        }
        let (journal, mut accounts) = self
            .accepted
            .as_ref()
            .map(|(j, a)| (j, *a))
            .ok_or(Error::MissingOrder)?;
        opening(clock, self.rules, history)?;
        let v = clock.view();
        if !matches!(v.required, Required::Host(Work::Movement { .. }))
            || v.cycle != Some(1)
            || v.phasing != v.first
        {
            return Err(Error::Window);
        }
        if !history.starts_with(&journal.prefix) {
            return Err(Error::History);
        }
        if !accounts.view.water_distributed {
            accounts.water(self.facts)?;
        }
        accounts.view.revision = v.revision;
        let vi = receipts(&accounts, journal.order.revision, history)?;
        let audit = Audit {
            opening: self.facts,
            water_loss: accounts.water_loss,
            fuel_loss: accounts.fuel_loss,
            division_stores: accounts.division_stores,
            division_pasta: 7,
            division_water: accounts.division_water,
            vi,
            after: accounts.view,
        };
        self.closed = true;
        Ok(Closed {
            setup: self.setup,
            rules: self.rules,
            history: history.to_vec(),
            decision_at: journal.prefix.len(),
            audit,
        })
    }

    pub fn replay(
        setup: Finalized<'s>,
        rules: Rulings,
        facts: Facts,
        journal: &Journal,
        clock: &FullClock,
        history: &[Step],
    ) -> Result<Closed<'s>, Error> {
        let mut ledger = Self::open(setup, rules, facts)?;
        let before = FullClock::replay(rules, &journal.prefix).map_err(|_| Error::History)?;
        ledger
            .seat(&before, &journal.prefix, Side::Axis)?
            .submit(journal.order)?;
        ledger.finish(clock, history)
    }
}

fn receipts(
    accounts: &Accounts,
    supply_revision: u64,
    history: &[Step],
) -> Result<[Receipt; 3], Error> {
    let mut issued = Vec::new();

    for &(revision, input) in history {
        let Input::Seal(Side::Axis, work) = input else {
            continue;
        };
        let issue = match work {
            Work::Stores => accounts.vi_stores,
            Work::Water => accounts.vi_water.ok_or(Error::History)?,
            Work::Supply if revision == supply_revision => {
                Issue::CarryAmmo(accounts.view.personal[VI])
            }
            _ => continue,
        };
        issued.push(Receipt { revision, issue });
    }
    issued.try_into().map_err(|_| Error::History)
}

#[derive(Debug, Eq, PartialEq)]
pub struct Closed<'s> {
    setup: Finalized<'s>,
    rules: Rulings,
    history: Vec<Step>,
    decision_at: usize,
    audit: Audit,
}

impl Closed<'_> {
    pub fn view(&self, authenticated: Side) -> Option<View> {
        (authenticated == Side::Axis).then_some(self.audit.after)
    }

    /// Private host record. Never send this to a bot.
    pub fn audit(&self) -> &Audit {
        &self.audit
    }

    /// For opening_move::reply::Facts::supply. Project only VI's actual
    /// debits into foot_supply's dedicated-stock envelope. Its old example
    /// truck numbering is local to that capacity check. Physical loads,
    /// losses and all spendable remainders live exclusively in this audit.
    /// The 0–2 water slice has already borne its share of the load loss,
    /// rounds to zero further loss and has zero remaining balance.
    pub fn evidence(&self) -> Result<Evidence, Error> {
        let mut stock = Stock {
            stores: 0,
            water: 0,
            ammo: 0,
        };
        for receipt in self.audit.vi {
            match receipt.issue {
                Issue::Stores { points, pasta, .. } => {
                    stock.stores = points;
                    stock.water += pasta;
                }
                Issue::Water(n) => stock.water += n,
                Issue::CarryAmmo(n @ (0 | 5)) => stock.ammo = n,
                // The current foot referee cannot represent a partial issue.
                Issue::CarryAmmo(_) => return Err(Error::PartialVi),
            }
        }
        let facts = self.audit.opening;
        Ok(Evidence {
            initial_cohesion: facts.initial_cohesion,
            weather: facts.weather,
            without_stores: facts.without_stores,
            receipts: self.audit.vi.to_vec(),
            source: Source::Issued {
                stock,
                rules: self.rules,
                prefix: self.history.clone().into_boxed_slice(),
            },
        })
    }

    /// Standalone alternative to the reply host. Consume this checkpoint
    /// and bind the later H.3.c history to the very same H.1 prefix.
    pub fn handoff(
        self,
        clock: &FullClock,
        history: &[Step],
    ) -> Result<foot_supply::Handoff, Error> {
        if !history.starts_with(&self.history) {
            return Err(Error::History);
        }
        foot_supply::Handoff::prepare(self.setup, self.rules, history, clock, &self.evidence()?)
            .map_err(Error::Foot)
    }
}

#[cfg(test)]
mod tests;
