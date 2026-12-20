//! Detailed Logistics port handling, PDF pp. 74–75 and chart sheet 15
//! (p. 110, reconciled at c526fb5). One host-authorized Operations Stage
//! at fixed efficiency, using §55.3's interval. §55.16 also limits receipts
//! across a Game-Turn and September §30.57 switches from stage to turn in
//! its example. No conversion, automatic renewal, or strategic receipts.
//! The opening receipt binds Tripoli to its §60.34 box. For isolated
//! intervals the host supplies the location. The host checks timing, control,
//! eligibility and any wider turn limit, and supplies current damage.
//! No damage events, recovery, transport movement, ship CP,
//! convoy allocation, or exceptional Tripoli overflow (September §55.3).
//! Scheduled reinforcements bypass this ledger (§55.15). Axis replacements
//! use a separate stacking schedule, never supply tons (§55.3).

use crate::{
    board::{CampaignBoard, LookupError},
    geography::Geography,
    setup::{Placement, Supply, SupplySite},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Port {
    Tripoli,
    /// Only after the host establishes activation (§55.17, chart star).
    ActivatedBizerta,
    Alexandria,
    Tobruk,
    Benghazi,
    MersaMatruh,
    Bardia,
    Sollum,
    Derna,
    /// A confirmed port in the “All others” row. Never a lookup fallback.
    OtherListedPort,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stacking {
    Points(u8),
    OneZeroPointUnit,
    NotApplicable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Capacity {
    pub peak: u8,
    pub inbound: Stacking,
    pub outbound: Stacking,
    pub tons: u32,
}

impl Port {
    /// §55.3 takes precedence over §55.11 (September 1979 p. 2, col. 3).
    pub fn listed(self) -> Capacity {
        use Stacking::{NotApplicable as Na, OneZeroPointUnit as Zero, Points as Sp};
        let (peak, inbound, outbound, tons) = match self {
            Self::Tripoli => (10, Sp(10), Sp(15), 15_000),
            Self::ActivatedBizerta => (10, Sp(10), Sp(15), 3_333),
            Self::Alexandria => (10, Sp(5), Sp(10), 15_000),
            Self::Tobruk => (5, Sp(1), Sp(3), 1_700),
            Self::Benghazi => (3, Sp(2), Sp(5), 2_500),
            Self::MersaMatruh => (1, Sp(1), Sp(2), 250),
            Self::Bardia => (1, Zero, Sp(1), 400),
            Self::Sollum => (1, Zero, Sp(1), 250),
            Self::Derna => (1, Na, Sp(1), 300),
            Self::OtherListedPort => (1, Na, Na, 100),
        };
        Capacity {
            peak,
            inbound,
            outbound,
            tons,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
    Load,
    Unload,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Supplies {
    pub ammo: u32,
    pub fuel: u32,
    pub stores: u32,
    pub water: u32,
}

/// A booked port with one fixed §60.34 dump. Only the §56.18 lane 2
/// destination has a supported campaign placement here.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct OpeningPort {
    port: Port,
    site: Placement,
}

impl OpeningPort {
    pub(crate) fn resolve(port: Port, grants: &[Supply]) -> Option<(Self, Supplies)> {
        let mut matching = grants.iter().filter_map(|grant| {
            let SupplySite::Fixed(site @ Placement::Box(name)) = grant.site else {
                return None;
            };
            // §8.81 and p. 188 (point-boxes.csv). The four large boxes
            // share a kind. Only Tripoli is this lane's port. Neither a
            // §4.26 holding area nor an unknown address is an off-map box.
            match (
                CampaignBoard::atlas().resolve(name),
                Geography::atlas().map_box(name)?.kind,
                port,
                name,
            ) {
                (Err(LookupError::OffMapBox), "off_map_land", Port::Tripoli, "Tripoli") => {
                    Some((Self { port, site }, grant.points))
                }
                _ => None,
            }
        });
        let (destination, [Some(ammo), Some(fuel), Some(stores), None]) = matching.next()? else {
            return None;
        };
        if matching.next().is_some() {
            return None;
        }
        // §8.87 water and aircraft provision are outside the finite grant.
        Some((
            destination,
            Supplies {
                ammo: ammo.into(),
                fuel: fuel.into(),
                stores: stores.into(),
                water: 0,
            },
        ))
    }

    pub(crate) fn site(self) -> Placement {
        self.site
    }

    pub(crate) fn berth(self, efficiency: u8) -> Result<PortStage, Error> {
        Ok(PortStage {
            site: Some(self.site),
            ..PortStage::new(self.port, efficiency)?
        })
    }
}

impl Supplies {
    /// §54.5 rows 1–4. A 24th of a ton represents both eighths and
    /// sixths exactly. Even four u32::MAX counts fit in u64.
    pub fn ton_24ths(self) -> u64 {
        u64::from(self.ammo) * 96
            + u64::from(self.fuel) * 3
            + u64::from(self.stores) * 24
            + u64::from(self.water) * 4
    }

    fn combine(self, other: Self, op: fn(u32, u32) -> Option<u32>) -> Option<Self> {
        Some(Self {
            ammo: op(self.ammo, other.ammo)?,
            fuel: op(self.fuel, other.fuel)?,
            stores: op(self.stores, other.stores)?,
            water: op(self.water, other.water)?,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidEfficiency,
    Empty,
    InsufficientStock,
    StockOverflow,
    TonnageExceeded,
    NoStackingSchedule,
    StackingExceeded,
    DamagedPersonnelUnsupported,
    TransferAlreadyUsed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PortStage {
    port: Port,
    site: Option<Placement>,
    efficiency: u8,
    loaded: u64,
    unloaded: u64,
    transfer: Option<(Direction, u8)>,
}

impl PortStage {
    /// Start an unused, isolated chart interval. Zero is a valid closed port.
    pub fn new(port: Port, efficiency: u8) -> Result<Self, Error> {
        if efficiency > port.listed().peak {
            return Err(Error::InvalidEfficiency);
        }
        Ok(Self {
            port,
            site: None,
            efficiency,
            loaded: 0,
            unloaded: 0,
            transfer: None,
        })
    }

    /// A resolved campaign location survives handoff with the same usage.
    /// An isolated chart interval carries no placement authority.
    pub fn site(&self) -> Option<Placement> {
        self.site
    }

    /// §55.14 rounds the reduced limit upward, never individual shipments.
    pub fn effective_tons(&self) -> u32 {
        let row = self.port.listed();
        (row.tons * u32::from(self.efficiency)).div_ceil(u32::from(row.peak))
    }

    pub fn used_24ths(&self, direction: Direction) -> u64 {
        match direction {
            Direction::Load => self.loaded,
            Direction::Unload => self.unloaded,
        }
    }

    // September §30.57 (p. 2 columns 1–2) overrides chart independence.
    // Only inbound SP reduce the shared cap. Floor to the largest usable
    // 24th (e.g. Bizerta). Compare aggregate weight, never round cargo.
    fn limit_24ths(&self) -> u64 {
        let incoming = match self.transfer {
            Some((Direction::Unload, points)) => points,
            _ => 0,
        };
        u64::from(self.effective_tons()) * 24 * u64::from(10 - incoming) / 10
    }

    pub fn remaining_24ths(&self) -> u64 {
        self.limit_24ths() - self.loaded - self.unloaded
    }

    fn validate(&self) -> Result<(), Error> {
        if self.loaded + self.unloaded > self.limit_24ths() {
            return Err(Error::TonnageExceeded);
        }
        // Provisional interpretation of “at least 1/3”: retain at most
        // floor(2/3 of inbound SP), at half the pre-troop supply maximum.
        // Recheck both constraints regardless of arrival order.
        if let (Stacking::Points(max), Some((Direction::Unload, points))) =
            (self.port.listed().inbound, self.transfer)
        {
            if max > 1
                && self.unloaded * 2 >= u64::from(self.effective_tons()) * 24
                && points * 3 > max * 2
            {
                return Err(Error::StackingExceeded);
            }
        }
        Ok(())
    }

    /// One Commonwealth personnel operation (§§30.52–54), whole SP only.
    /// Zero denotes exactly one zero-SP unit under ‡. Leave §30.58's
    /// damage threshold vs §55.14 and fractional SP rounding to review.
    pub fn personnel(&mut self, direction: Direction, points: u8) -> Result<(), Error> {
        if self.transfer.is_some() {
            return Err(Error::TransferAlreadyUsed);
        }
        let row = self.port.listed();
        if self.efficiency != row.peak {
            return Err(Error::DamagedPersonnelUnsupported);
        }
        let schedule = match direction {
            Direction::Load => row.outbound,
            Direction::Unload => row.inbound,
        };
        match schedule {
            Stacking::NotApplicable => return Err(Error::NoStackingSchedule),
            Stacking::OneZeroPointUnit if points == 0 => (),
            Stacking::Points(max) if (1..=max).contains(&points) => (),
            _ => return Err(Error::StackingExceeded),
        }
        let next = Self {
            transfer: Some((direction, points)),
            ..*self
        };
        next.validate()?;
        *self = next;
        Ok(())
    }

    /// Move an exact manifest between host-validated balances. The caller
    /// checks carrier and storage rules. Excess remains at source (§56.28)
    /// until a smaller manifest is explicitly submitted.
    pub fn handle(
        &mut self,
        direction: Direction,
        shore: &mut Supplies,
        aboard: &mut Supplies,
        cargo: Supplies,
    ) -> Result<(), Error> {
        let weight = cargo.ton_24ths();
        if weight == 0 {
            return Err(Error::Empty);
        }
        let mut next = *self;
        let (source, target) = match direction {
            Direction::Load => {
                next.loaded += weight;
                (shore, aboard)
            }
            Direction::Unload => {
                next.unloaded += weight;
                (aboard, shore)
            }
        };
        next.validate()?;
        let debit = source
            .combine(cargo, u32::checked_sub)
            .ok_or(Error::InsufficientStock)?;
        let credit = target
            .combine(cargo, u32::checked_add)
            .ok_or(Error::StockOverflow)?;
        *source = debit;
        *target = credit;
        *self = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Direction::*, Error::*, Port::*, *};
    use crate::{setup::Setup, Side};

    #[test]
    fn opening_port_requires_one_finite_grant_at_the_booked_box() {
        use Placement::{Box, DisputedBenghazi, Hex};
        use SupplySite::{AirFacilities, Fixed, MobileDump, Unlimited};

        let setup = Setup::opening().unwrap();
        let grants = setup.seat(Side::Axis).supplies();
        let (destination, stock) = OpeningPort::resolve(Tripoli, grants).unwrap();
        assert_eq!(destination.site(), Box("Tripoli"));
        assert_eq!(
            stock,
            Supplies {
                ammo: 250,
                fuel: 5000,
                ..stores(250)
            }
        );
        for port in [Benghazi, Tobruk, ActivatedBizerta, OtherListedPort] {
            assert_eq!(OpeningPort::resolve(port, grants), None);
        }
        assert_eq!(
            OpeningPort::resolve(Tripoli, setup.seat(Side::Commonwealth).supplies()),
            None
        );

        // Change the balance to identify the source even when other
        // allocations have the same name or an off-map location.
        let grant = Supply {
            site: Fixed(Box("Tripoli")),
            points: [Some(2), Some(3), Some(4), None],
        };
        for site in [
            Fixed(Box("Tripolitania")),
            Fixed(Box("Gabes")),
            Fixed(Box("Tunis")),
            Fixed(Box("In Transit")),
            Fixed(Box("Benghazi")),
            Fixed(Box("Sicily")),
            Fixed(Box("Tripoli ")),
            Fixed(Box("A2802")),
            Fixed(Hex("Tripoli")),
            Fixed(Hex("A2802")),
            Fixed(Hex("A4827")),
            Fixed(Hex("B4827")),
            Fixed(DisputedBenghazi),
            AirFacilities,
            MobileDump("Tripoli"),
            Unlimited("Tripoli"),
        ] {
            let other = Supply {
                site,
                points: [Some(99), Some(99), Some(99), None],
            };
            assert_eq!(OpeningPort::resolve(Tripoli, &[other]), None, "{site:?}");
            assert_eq!(
                OpeningPort::resolve(Tripoli, &[other, grant]),
                Some((
                    destination,
                    Supplies {
                        ammo: 2,
                        fuel: 3,
                        ..stores(4)
                    }
                ))
            );
        }
        let incomplete = Supply {
            points: [None, Some(3), Some(4), None],
            ..grant
        };
        assert_eq!(OpeningPort::resolve(Tripoli, &[incomplete]), None);
        assert_eq!(OpeningPort::resolve(Tripoli, &[grant, grant]), None);
        assert_eq!(OpeningPort::resolve(Tripoli, &[grant, incomplete]), None);
    }

    fn stores(stores: u32) -> Supplies {
        Supplies {
            stores,
            ..Default::default()
        }
    }

    fn receive(stage: &mut PortStage, cargo: Supplies) -> Result<(), Error> {
        let mut aboard = cargo;
        stage.handle(Unload, &mut stores(0), &mut aboard, cargo)
    }

    #[test]
    fn supply_rows_and_exact_mixed_fractions() {
        let fuel = Supplies {
            fuel: 1,
            ..stores(0)
        };
        let water = Supplies {
            water: 1,
            ..stores(0)
        };
        let ammo = Supplies {
            ammo: 1,
            ..stores(0)
        };
        assert_eq!(
            [ammo, fuel, stores(1), water].map(Supplies::ton_24ths),
            [96, 3, 24, 4]
        );
        let mut stage = PortStage::new(OtherListedPort, 1).unwrap();
        receive(
            &mut stage,
            Supplies {
                ammo: 24,
                fuel: 7,
                water: 12,
                stores: 1,
            },
        )
        .unwrap();
        assert_eq!(stage.remaining_24ths(), 3);
        assert_eq!(receive(&mut stage, water), Err(TonnageExceeded));
        receive(&mut stage, fuel).unwrap();
        assert_eq!(stage.remaining_24ths(), 0);
    }

    #[test]
    fn printed_damage_example_and_boundaries() {
        // §55.14, p. 74. The 3/5 example uses Tobruk's listed limit here.
        assert_eq!(PortStage::new(Tobruk, 3).unwrap().effective_tons(), 1020);
        assert_eq!(PortStage::new(Tobruk, 6), Err(InvalidEfficiency));
        let mut stage = PortStage::new(Benghazi, 1).unwrap();
        assert_eq!(stage.effective_tons(), 834);
        assert_eq!(stage.personnel(Load, 1), Err(DamagedPersonnelUnsupported));
        receive(&mut stage, stores(834)).unwrap();
        assert_eq!(receive(&mut stage, stores(1)), Err(TonnageExceeded));
        let mut closed = PortStage::new(Benghazi, 0).unwrap();
        assert_eq!(receive(&mut closed, stores(1)), Err(TonnageExceeded));
        assert_eq!(
            closed.handle(Load, &mut stores(1), &mut stores(0), stores(1)),
            Err(TonnageExceeded)
        );
    }

    #[test]
    fn shared_limit_preserves_pending_balance_and_direction() {
        let mut stage = PortStage::new(MersaMatruh, 1).unwrap();
        let (mut shore, mut aboard) = (stores(101), stores(50));
        stage
            .handle(Load, &mut shore, &mut aboard, stores(100))
            .unwrap();
        assert_eq!((shore, aboard), (stores(1), stores(150)));
        stage
            .handle(Unload, &mut shore, &mut aboard, stores(150))
            .unwrap();
        assert_eq!((shore, aboard), (stores(151), stores(0)));
        assert_eq!(
            (stage.used_24ths(Load), stage.used_24ths(Unload)),
            (2400, 3600)
        );
        let before = (stage, shore, aboard);
        assert_eq!(
            stage.handle(Load, &mut shore, &mut aboard, stores(1)),
            Err(TonnageExceeded)
        );
        assert_eq!((stage, shore, aboard), before);
    }

    #[test]
    fn rejected_manifests_never_commit_partial_changes() {
        let mut stage = PortStage::new(Tripoli, 10).unwrap();
        let mut shore = Supplies {
            water: u32::MAX,
            ..stores(0)
        };
        let mut aboard = Supplies {
            water: 1,
            ..stores(15_001)
        };
        for (cargo, error) in [
            (stores(0), Empty),
            (stores(15_001), TonnageExceeded),
            (
                Supplies {
                    water: 2,
                    ..stores(1)
                },
                InsufficientStock,
            ),
            (
                Supplies {
                    water: 1,
                    ..stores(1)
                },
                StockOverflow,
            ),
            (
                Supplies {
                    ammo: u32::MAX,
                    ..stores(u32::MAX)
                },
                TonnageExceeded,
            ),
        ] {
            let before = (stage, shore, aboard);
            assert_eq!(
                stage.handle(Unload, &mut shore, &mut aboard, cargo),
                Err(error)
            );
            assert_eq!((stage, shore, aboard), before);
        }
        receive(&mut stage, stores(15_000)).unwrap();
    }

    #[test]
    fn zero_footnote_is_neither_na_nor_unlimited() {
        for port in [Bardia, Sollum] {
            let mut stage = PortStage::new(port, 1).unwrap();
            assert_eq!(stage.personnel(Unload, 1), Err(StackingExceeded));
            stage.personnel(Unload, 0).unwrap();
            assert_eq!(stage.personnel(Unload, 0), Err(TransferAlreadyUsed));
        }
        let mut derna = PortStage::new(Derna, 1).unwrap();
        assert_eq!(derna.personnel(Unload, 0), Err(NoStackingSchedule));
        derna.personnel(Load, 1).unwrap();
        let mut other = PortStage::new(OtherListedPort, 1).unwrap();
        for direction in [Load, Unload] {
            assert_eq!(other.personnel(direction, 1), Err(NoStackingSchedule));
        }
    }

    #[test]
    fn september_tobruk_example_and_outbound_exception() {
        let mut stage = PortStage::new(Tobruk, 5).unwrap();
        assert_eq!(stage.personnel(Unload, 2), Err(StackingExceeded));
        stage.personnel(Unload, 1).unwrap();
        assert_eq!(stage.remaining_24ths(), 1530 * 24);
        receive(&mut stage, stores(1530)).unwrap();
        let mut outbound = PortStage::new(Tobruk, 5).unwrap();
        assert_eq!(outbound.personnel(Load, 4), Err(StackingExceeded));
        outbound.personnel(Load, 3).unwrap();
        receive(&mut outbound, stores(1700)).unwrap();
        assert_eq!(outbound.personnel(Unload, 1), Err(TransferAlreadyUsed));
        let mut late = PortStage::new(Tobruk, 5).unwrap();
        receive(&mut late, stores(1531)).unwrap();
        let before = late;
        assert_eq!(late.personnel(Unload, 1), Err(TonnageExceeded));
        assert_eq!(late, before);
    }

    #[test]
    fn half_inbound_threshold_in_both_orders() {
        let mut stage = PortStage::new(Alexandria, 10).unwrap();
        receive(&mut stage, stores(7500)).unwrap();
        assert_eq!(stage.personnel(Unload, 4), Err(StackingExceeded));
        stage.personnel(Unload, 3).unwrap();

        let mut reverse = PortStage::new(Alexandria, 10).unwrap();
        reverse.personnel(Unload, 4).unwrap();
        receive(
            &mut reverse,
            Supplies {
                fuel: 7,
                ..stores(7499)
            },
        )
        .unwrap();
        let before = reverse;
        assert_eq!(
            receive(
                &mut reverse,
                Supplies {
                    fuel: 1,
                    ..stores(0)
                }
            ),
            Err(StackingExceeded)
        );
        assert_eq!(reverse, before);
        reverse
            .handle(Load, &mut stores(1), &mut stores(0), stores(1))
            .unwrap();
    }

    #[test]
    fn bizerta_only_after_activation_and_tripoli_normal_limit() {
        let mut stage = PortStage::new(ActivatedBizerta, 10).unwrap();
        assert_eq!(stage.effective_tons(), 3333);
        stage.personnel(Load, 15).unwrap();
        assert_eq!(stage.remaining_24ths(), 3333 * 24);
        let mut tripoli = PortStage::new(Tripoli, 10).unwrap();
        tripoli.personnel(Unload, 10).unwrap();
        assert_eq!(tripoli.remaining_24ths(), 0);
    }
}
