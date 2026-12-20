//! C3920, §§48 IV and V.C, 49–53, 59.42–45, 60.31 and September
//! 100–101, 110. See frontier-ammo.md and opening-foot-supply.md.
//! No inference about control, combat or access beyond the host's readings.
use super::{libya, Prefix};
use cna_engine::{
    foot_supply::WithoutStores,
    full_clock::FullClock,
    libyan_supply::{
        Access, Audit, Cargo, Closed, Facts, HqCost, Journal, Ledger, Order, Seat, Users, View, VI,
    },
    weather::Weather,
};

/// Witness loads with stationary vehicles. The host sets actual CPA users
/// and the contested HQ and cross-parent access readings independently.
pub const STATIONARY: Facts = Facts {
    cargo: Cargo::WITNESS,
    hq: HqCost::UnitsOnly,
    stores_access: Access::SameHex,
    water_access: Access::SameHex,
    ammo_access: Access::SameHex,
    users: Users {
        tanks: 0,
        artillery: 0,
        hq_guns: 0,
        light: 0,
        medium: 0,
    },
    weather: Weather::Normal,
    initial_cohesion: 0,
    without_stores: WithoutStores::MissPasta,
};

#[derive(Clone, Copy, Debug)]
pub enum Goal {
    Screen,
    ThirdRegiment,
    FourthRegiment,
}

/// Fund complete battalions in priority order. Keep any remainder on
/// trucks. VI can take five or zero across the current H.3.c interface.
/// Indices follow libyan_supply::INFANTRY (OA p.148).
pub fn choose(view: View, goal: Goal) -> Order {
    let priority = match goal {
        Goal::Screen => [VI, 0, 2, 3, 4, 5],
        Goal::ThirdRegiment => [0, 2, 3, 4, 5, VI],
        Goal::FourthRegiment => [3, 4, 5, 0, 2, VI],
    };
    let mut batches = view.cargo.ammo.iter().sum::<u32>() / 5;
    let mut personal = [0; 6];
    for i in priority {
        if batches == 0 {
            break;
        }
        if i != VI || view.vi_eligible {
            personal[i] = 5;
            batches -= 1;
        }
    }
    Order {
        revision: view.revision,
        personal,
    }
}

pub(super) fn act(
    mut seat: Seat<'_, '_>,
    goal: Goal,
) -> Result<(), cna_engine::libyan_supply::Error> {
    seat.submit(choose(seat.view(), goal))
}

/// Private original journal and closed physical accounts. Only the owner
/// sees the closing balances. The VI evidence in Prefix is a receipt, never
/// another supply source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Record {
    pub journal: Journal,
    pub audit: Audit,
}

impl Record {
    /// Called only after matching the entire saved prefix to the retained
    /// host. Re-execute the accepted order, never rerun the bot.
    pub(super) fn verify(
        &self,
        setup: libya::Finalized<'_>,
        prefix: &Prefix,
        original: &Closed<'_>,
    ) -> Option<()> {
        let clock = FullClock::replay(prefix.rules, &prefix.steps).ok()?;
        let closed = Ledger::replay(
            setup,
            prefix.rules,
            original.audit().opening,
            &self.journal,
            &clock,
            &prefix.steps,
        )
        .ok()?;
        (&closed == original
            && closed.audit() == &self.audit
            && closed.evidence().ok()? == *prefix.supply.as_ref()?)
        .then_some(())
    }
}
