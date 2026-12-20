use super::super::{FROM, ROUTE, TO};
use super::*;
use crate::{
    fuel,
    trucks::{Supply, Truck},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Carrier {
    LightTwo(Parent),
    DivisionLightOne,
    DivisionLightTwo,
    ArescaMediumOne,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Group {
    Trucks(Parent),
    RhaGuns,
    Ix,
    Artillery,
    HqGuns,
    DivisionLights,
    DivisionMediums,
    Xx,
    Xxi,
    ArescaHq,
    ArescaMediums,
    ArescaHeavies,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Recipient {
    Rnf,
    /// libyan_supply::INFANTRY. VI stays detached even in C3920.
    Libyan(&'static str),
    Vehicles(Group),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Issue {
    pub from: Carrier,
    pub to: Recipient,
    pub points: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Load {
    pub carrier: Carrier,
    pub hex: &'static str,
    pub opening: u32,
    /// Physically aboard. Includes reserved points.
    pub aboard: u32,
    pub reserved: u32,
    /// Sealed infantry issues held until both owners submit.
    pub pending: u32,
}

impl Load {
    fn new(carrier: Carrier, hex: &'static str, opening: u32) -> Self {
        Self {
            carrier,
            hex,
            opening,
            aboard: opening,
            reserved: 0,
            pending: 0,
        }
    }
    pub fn free(&self) -> u32 {
        self.aboard - self.reserved - self.pending
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Effect {
    Pending,
    /// §52.52 foot limits. Apply separately from Stores and pasta.
    /// Mounted RNF records deprivation only. Its mixed movement and
    /// defense need a separate ruling before use.
    Infantry {
        dry_stages: u8,
        toe: u16,
    },
    /// §52.51. Unwatered points cannot move or assault offensively
    /// and halve defensive raw strength. No mixed-group permission.
    Vehicles {
        reserved: u32,
        short: u32,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Claim {
    pub recipient: Recipient,
    pub hex: &'static str,
    /// One per battalion or one per declared vehicle point.
    pub demand: u32,
    /// Local and legally accessible. Check free points before ordering.
    pub eligible: Vec<Carrier>,
    pub prior_dry: u8,
    pub allocated: u32,
    pub effect: Effect,
    strength: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Vi {
    // Supply and cohesion limits alone. No ZOC, movement or combat grant.
    pub toe: u16,
    pub dry_stages: u8,
    pub effective_cohesion: i64,
    pub mobile: bool,
    pub capped_at_cpa: bool,
    pub defense: foot_supply::Defense,
    pub offensive_assault: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Book {
    pub access: italy::Access,
    pub loads: Vec<Load>,
    pub claims: Vec<Claim>,
    pub sealed: bool,
    pub aresca: Option<Aresca>,
    /// Named issues including split bookings across the division Lights.
    pub issues: Vec<Issue>,
    /// C.1 result, updated once at C.3. Closing records retain any
    /// ammunition on a lost TOE pending separate disposition.
    pub vi: Option<Vi>,
    foot: Option<foot_supply::View>,
}

impl Local {
    fn remaining(self) -> Result<u32, Error> {
        let (setup, pasta) = match self {
            Self::Unknown => return Err(Error::Unconfirmed),
            Self::CertifiedEmpty => return Ok(0),
            Self::ArescaMediumOne { setup, pasta_paid } => (setup, u32::from(pasta_paid)),
        };
        if setup == 0
            || setup
                > Truck::Medium
                    .capacity(Supply::Water, 1)
                    .map_err(|_| Error::InvalidSetup)?
        {
            return Err(Error::InvalidSetup);
        }
        let loss = fuel::loss(
            setup,
            fuel::Exposure::StoredOnMap,
            fuel::Event::Stores {
                commonwealth: false,
                year: 1940,
                month: 9,
            },
        )
        .map_err(|_| Error::InvalidSetup)?;
        Ok(setup - loss - pasta)
    }
}

const VI: Recipient = Recipient::Libyan(italy::INFANTRY[italy::VI]);

fn parent_access(carrier: Carrier, to: Recipient) -> bool {
    use Carrier::*;
    use Recipient::*;
    match carrier {
        LightTwo(p) => match to {
            Rnf => p == Parent::Rnf,
            Vehicles(Group::RhaGuns) => p == Parent::Rha,
            Vehicles(Group::Trucks(parent)) => p == parent,
            _ => false,
        },
        DivisionLightOne | DivisionLightTwo => to != VI,
        ArescaMediumOne => matches!(to, Vehicles(_)),
    }
}

impl Book {
    fn new(access: italy::Access, loads: Vec<Load>) -> Self {
        Self {
            access,
            loads,
            claims: vec![],
            sealed: false,
            aresca: None,
            issues: vec![],
            vi: None,
            foot: None,
        }
    }

    fn claim(
        &mut self,
        recipient: Recipient,
        hex: &'static str,
        demand: u32,
        prior_dry: u8,
        strength: u16,
    ) {
        let eligible = self
            .loads
            .iter()
            .filter(|l| {
                l.hex == hex
                    && (self.access == italy::Access::SameHex
                        || parent_access(l.carrier, recipient))
            })
            .map(|l| l.carrier)
            .collect();
        self.claims.push(Claim {
            recipient,
            hex,
            demand,
            eligible,
            prior_dry,
            allocated: 0,
            effect: Effect::Pending,
            strength,
        });
    }

    fn vehicles(
        &mut self,
        group: Group,
        hex: &'static str,
        demand: u32,
        max: u32,
    ) -> Result<(), Error> {
        if demand > max {
            return Err(Error::Unconfirmed);
        }
        if demand > 0 {
            self.claim(Recipient::Vehicles(group), hex, demand, 0, 0);
        }
        Ok(())
    }

    pub(super) fn british(stage: &Stage<'_>, f: Facts) -> Result<Self, Error> {
        let own = &stage.reset.as_ref().ok_or(Error::WrongWindow)?.own;
        let hex = |parent| {
            ROUTE
                .into_iter()
                .filter(|h| *h != "C3721")
                .find(|h| Some(*h) == own.hex(parent))
                .ok_or(Error::InvalidSetup)
        };
        let p = own.water.parent;
        let mut book = Self::new(
            f.commonwealth_access,
            vec![Load::new(Carrier::LightTwo(p), hex(p)?, own.water.points)],
        );
        // Both moved together on the first approach. Stage 1 payment
        // includes RNF's infantry issue even while carried (§52.41).
        if stage.original.own.rnf.water_issued == 0 || !own.rnf.motorized {
            return Err(Error::Unconfirmed);
        }
        book.claim(Recipient::Rnf, hex(Parent::Rnf)?, 1, 0, own.rnf.toe);
        for (parent, active) in [(Parent::Rnf, f.rnf_active), (Parent::Rha, f.rha_active)] {
            if active {
                let trucks = own.unit(parent).assigned;
                let count = u32::from(trucks.light + trucks.medium);
                book.vehicles(Group::Trucks(parent), hex(parent)?, count, 10)?;
            }
        }
        if f.rha_active {
            book.vehicles(Group::RhaGuns, hex(Parent::Rha)?, own.rha.toe.into(), 6)?;
        }
        Ok(book)
    }

    pub(super) fn axis(stage: &Stage<'_>, f: Facts) -> Result<Self, Error> {
        use Group::*;
        let old = &stage.original;
        let a = f.aresca;
        if old.facts.reading != a.reading {
            return Err(Error::Unconfirmed);
        }
        let battalion = match a.reading {
            Reading::AttachXx => Xx,
            Reading::RetainXxi => Xxi,
            // Handover requires a retained battalion.
            Reading::StrictSubtraction => return Err(Error::InvalidSetup),
        };
        let mut foot = old.foot;
        foot.allowance = stage.reset.as_ref().ok_or(Error::WrongWindow)?.allowance;
        let [l1, l2] = old
            .supplies
            .as_ref()
            .ok_or(Error::InvalidSetup)?
            .division
            .after
            .cargo
            .water;
        let mut book = Self::new(
            f.axis_access,
            vec![
                Load::new(Carrier::DivisionLightOne, FROM, l1),
                Load::new(Carrier::DivisionLightTwo, FROM, l2),
                Load::new(Carrier::ArescaMediumOne, TO, a.water.remaining()?),
            ],
        );
        book.aresca = Some(a);
        book.foot = Some(foot);
        // libyan_supply::Audit certifies five other full issues and
        // unchanged five-TOE battalions. Never reuse its VI access flag.
        for name in italy::INFANTRY {
            let id = Recipient::Libyan(name);
            if id == VI {
                book.claim(
                    id,
                    old.location().ok_or(Error::InvalidSetup)?.1,
                    1,
                    foot.dry_stages(),
                    foot.toe,
                );
            } else {
                book.claim(id, FROM, 1, 0, 5);
            }
        }
        let d = f.division;
        for (group, count, max) in [
            (Ix, d.tanks, 9),
            (Artillery, d.artillery, 12),
            (HqGuns, d.hq_guns, 2),
            (DivisionLights, d.light, 15),
            (DivisionMediums, d.medium, 15),
        ] {
            book.vehicles(group, FROM, count, max)?;
        }
        for (group, count, max) in [
            (battalion, a.battalion, 9),
            (ArescaHq, u32::from(a.hq), 1),
            (ArescaMediums, a.medium, 5),
            (ArescaHeavies, a.heavy, 5),
        ] {
            book.vehicles(group, TO, count, max)?;
        }
        Ok(book)
    }

    pub(super) fn allocate(&mut self, issues: &[Issue]) -> Result<(), Reject> {
        if self.sealed {
            return Err(Reject);
        }
        for (i, &Issue { from, to, points }) in issues.iter().enumerate() {
            if points == 0 || issues[..i].iter().any(|x| x.from == from && x.to == to) {
                return Err(Reject);
            }
            let claim = self
                .claims
                .iter_mut()
                .find(|c| c.recipient == to)
                .ok_or(Reject)?;
            let load = self
                .loads
                .iter_mut()
                .find(|l| l.carrier == from)
                .ok_or(Reject)?;
            if !claim.eligible.contains(&from)
                || points > claim.demand - claim.allocated
                || points > load.free()
            {
                return Err(Reject);
            }
            claim.allocated += points;
            match to {
                Recipient::Vehicles(_) => load.reserved += points,
                _ => load.pending += points,
            }
        }
        self.issues.extend_from_slice(issues);
        self.sealed = true;
        Ok(())
    }

    pub(super) fn distribute(&mut self) {
        for load in &mut self.loads {
            load.aboard -= load.pending;
            load.pending = 0;
        }
        for c in &mut self.claims {
            if matches!(c.recipient, Recipient::Vehicles(_)) {
                c.effect = Effect::Vehicles {
                    reserved: c.allocated,
                    short: c.demand - c.allocated,
                };
                continue;
            }
            let dry_stages = if c.allocated == 0 { c.prior_dry + 1 } else { 0 };
            c.effect = Effect::Infantry {
                dry_stages,
                toe: c.strength,
            };
            if c.recipient == VI {
                let mut foot = self.foot.expect("authenticated VI");
                foot.water_issued = c.allocated;
                self.vi = Some(Vi {
                    toe: foot.toe,
                    dry_stages,
                    effective_cohesion: foot.effective_cohesion(),
                    mobile: foot.mobile(),
                    capped_at_cpa: foot.capped_at_cpa(),
                    defense: foot.defense(),
                    offensive_assault: foot.permits_offensive_assault(),
                });
            }
        }
    }

    pub(super) fn attrition(&mut self) {
        for c in &mut self.claims {
            if let Effect::Infantry { dry_stages: 2, toe } = &mut c.effect {
                *toe -= 1;
                if c.recipient == VI {
                    self.vi.as_mut().expect("distributed VI").toe = *toe;
                }
            }
        }
    }
}
