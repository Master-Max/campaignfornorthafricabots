//! One explicit §59.45 choice (September 110), fixtures/opening-funding.md.
//! No usable tank fuel, well draw, convoy, dump, reload or other cargo.
//! The owner adds separate loads to unused points at setup. The earlier
//! passenger choice is unchanged. No reassignment or loading in H.1.

use super::{strength, Error, Parent, Side, Truck};
use crate::{fuel, trucks::Supply};

/// One identified Light Truck Point per commodity. A zero balance
/// retains the empty carrier's parent for audit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Cargo {
    pub parent: Parent,
    pub points: u32,
}

/// Trusted record of owner decisions before H.1. IV uses exactly 36
/// Stores (6 on a Light, 15 on each of two Mediums). C.1 issues water
/// once to each parent, including its attached trucks. Certify that the
/// recorded loads are otherwise unchanged through C.6 and later work.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Loads {
    pub actor: Side,
    pub stores_light: Parent,
    pub stores_medium: [Parent; 2],
    /// None certifies no usable fuel, never an unknown opening record.
    pub fuel: Option<Cargo>,
    pub water: Cargo,
    pub rnf_water: u16,
    pub rha_water: u16,
}

fn after_stores(mut load: Cargo, supply: Supply) -> Result<Cargo, Error> {
    let capacity = Truck::Light
        .capacity(supply, 1)
        .map_err(|_| Error::InvalidSetup)?;
    if load.points > capacity {
        return Err(Error::InvalidSetup);
    }
    // §§49.3, 52.44. Round down *loss* per recorded balance, once.
    let loss = fuel::loss(
        load.points,
        fuel::Exposure::StoredOnMap,
        fuel::Event::Stores {
            commonwealth: true,
            year: 1940,
            month: 9,
        },
    )
    .map_err(|_| Error::InvalidSetup)?;
    load.points -= loss;
    Ok(load)
}

impl Loads {
    pub(super) fn distribute(
        self,
        profile: &strength::View,
    ) -> Result<(Option<Cargo>, Cargo), Error> {
        if self.actor != Side::Commonwealth {
            return Err(Error::InvalidSetup);
        }
        // §8.95, §54.2. Reserve individual non-passenger points before
        // IV. Even the subsequently exhausted stores need real carriers.
        for (parent, unit, issued, base) in [
            (Parent::Rnf, profile.rnf, self.rnf_water, 1),
            (Parent::Rha, profile.rha, self.rha_water, profile.rha.toe),
        ] {
            let free = unit.travel.ok_or(Error::InvalidSetup)?.empty;
            let lights = u16::from(self.stores_light == parent)
                + u16::from(self.water.parent == parent)
                + u16::from(self.fuel.is_some_and(|f| f.parent == parent));
            let mediums = self.stores_medium.iter().filter(|&&p| p == parent).count();
            if lights > free.light
                || mediums > usize::from(free.medium)
                || issued > base + unit.assigned.light + unit.assigned.medium
            {
                return Err(Error::InvalidSetup);
            }
        }
        // §§51.11, 51.15. Each TOE draws four, never a second H.1 debit.
        let capacity = |size: Truck, count| {
            size.capacity(Supply::Stores, count)
                .map_err(|_| Error::InvalidSetup)
        };
        let stores = capacity(Truck::Light, 1)? + capacity(Truck::Medium, 2)?;
        if stores != 4 * u32::from(profile.rnf.toe + profile.rha.toe) {
            return Err(Error::InvalidSetup);
        }
        let fuel = self
            .fuel
            .map(|f| after_stores(f, Supply::Fuel))
            .transpose()?;
        let mut water = after_stores(self.water, Supply::Water)?;
        water.points = water
            .points
            .checked_sub(u32::from(self.rnf_water) + u32::from(self.rha_water))
            .ok_or(Error::InvalidSetup)?;
        Ok((fuel, water))
    }
}
