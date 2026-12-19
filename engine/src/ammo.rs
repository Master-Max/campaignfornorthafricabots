//! Referee-only ammunition accounting. §§50.0–17 (PDF 67–68), §50.2
//! (PDF 108, Logistics Game Played), §38.42–47 (PDF 55), September
//! 1979 print p. 2 right (§50.12, §50.2). No at-press change on pp. 45–46.
//!
//! The host supplies one side's actual usable holdings, its unique TOE
//! point IDs (including unit identity), rated functions, and authorized
//! actions. Resolve ownership, attachment, unloading, SGSU eligibility,
//! timing, combat and aircraft records outside this ledger. A request
//! covers one event, e.g. AA against ONE target group. Use a new event
//! for a second group. No automatic source priority or split payment.
//!
//! No abstract Logistics, ship fire, special free supply, box aircraft,
//! capture adjudication, movement, ZOC or surrender here. In particular,
//! running out does not automatically surrender a unit. September §50.12
//! requires an anti-armor or close assault, unlike the general text.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    Detailed,
    Abstract,
    SpecialSupply,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Assault {
    Armor,
    Gun,
    MachineGunInfantry,
    HeavyWeaponsInfantry,
    Infantry,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fire {
    Barrage,
    AntiArmor,
    /// Offensive or defensive (§50.14).
    CloseAssault(Assault),
    AntiAir,
}

impl Fire {
    pub fn rate(self) -> u32 {
        match self {
            Self::Barrage => 4,
            Self::AntiArmor => 3,
            // September §50.2 is an addition. Retain the two explicitly
            // named specialist infantry rates in the original chart.
            Self::CloseAssault(Assault::Infantry) => 1,
            Self::CloseAssault(_) | Self::AntiAir => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Air {
    TacAir,
    Bombs,
    Torpedoes,
    Mines,
    AirCombatOrStrafe,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Land(Fire),
    Air(Air),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    UnsupportedMode,
    UnresolvedAirExpenditure,
    Empty,
    UnknownPoint,
    UnknownStock,
    Duplicate,
    Unrated,
    WrongHex,
    IneligibleSource,
    AlreadyLoaded,
    DifferentLoad,
    Insufficient,
}

/// Count participating TOE points, distinct squadron portions (one per
/// squadron), or individual payload-bearing planes, never firepower or tons.
/// Widen before multiplying, even for the largest representable count.
pub fn price(mode: Mode, action: Action, count: u32) -> Result<u64, Error> {
    if mode != Mode::Detailed {
        return Err(Error::UnsupportedMode);
    }
    if count == 0 {
        return Err(Error::Empty);
    }
    let rate = match action {
        Action::Land(fire) => fire.rate(),
        // The last detailed row prints "TacAir Bombload", no numeric
        // Ammo Point cost. Do not invent a second debit after rearming.
        Action::Air(Air::AirCombatOrStrafe) => return Err(Error::UnresolvedAirExpenditure),
        Action::Air(_) => 1,
    };
    Ok(u64::from(count) * u64::from(rate))
}

/// §50.16. Apply once to the captured lot, again to the remaining lot
/// on recapture. The same upward rounding is assumed for both.
pub fn captured(points: u32) -> u32 {
    points.div_ceil(3)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Source {
    Dump,
    AirFacilityDump,
    AttachedFirstLine,
    SecondLineConvoy,
    ThirdLineConvoy,
    InTransit,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Stock {
    pub hex: String,
    pub source: Source,
    pub points: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Toe {
    pub hex: String,
    pub functions: Vec<Fire>,
    /// One complete firing. Changing functions with a carried load is
    /// outside this slice, including conversion of any leftover points.
    pub carried: Option<Fire>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Use<'a> {
    LoadFrom(&'a str),
    FireFrom(&'a str),
    FireCarried,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Order<'a> {
    Land {
        point: &'a str,
        fire: Fire,
        payment: Use<'a>,
    },
    /// Host-approved SGSU service. ID identifies the squadron for TacAir
    /// or the plane for payloads. One order covers any nonempty portion
    /// of one squadron or a single plane's entire selected payload.
    Rearm {
        id: &'a str,
        hex: &'a str,
        action: Air,
        stock: &'a str,
    },
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Ledger {
    pub stocks: BTreeMap<String, Stock>,
    pub toes: BTreeMap<String, Toe>,
}

impl Ledger {
    /// Commit together or leave all original balances and loads untouched.
    /// One use per TOE in this batch. Load and fire are separate events.
    pub fn apply(&mut self, mode: Mode, orders: &[Order<'_>]) -> Result<(), Error> {
        if mode != Mode::Detailed {
            return Err(Error::UnsupportedMode);
        }
        if orders.is_empty() {
            return Err(Error::Empty);
        }
        let mut staged = self.clone();
        let mut land = BTreeSet::new();
        let mut air = BTreeSet::new();
        for &order in orders {
            match order {
                Order::Rearm {
                    id,
                    hex,
                    action,
                    stock,
                } => {
                    let cost = price(mode, Action::Air(action), 1)?;
                    if id.is_empty() || hex.is_empty() {
                        return Err(Error::Empty);
                    }
                    if !air.insert((action == Air::TacAir, id)) {
                        return Err(Error::Duplicate);
                    }
                    debit(&mut staged.stocks, stock, hex, true, cost)?;
                }
                Order::Land {
                    point,
                    fire,
                    payment,
                } => {
                    if !land.insert(point) {
                        return Err(Error::Duplicate);
                    }
                    let toe = staged.toes.get_mut(point).ok_or(Error::UnknownPoint)?;
                    if point.is_empty() || toe.hex.is_empty() {
                        return Err(Error::Empty);
                    }
                    if !toe.functions.contains(&fire) {
                        return Err(Error::Unrated);
                    }
                    let cost = price(mode, Action::Land(fire), 1)?;
                    match payment {
                        Use::LoadFrom(stock) => {
                            if toe.carried.is_some() {
                                return Err(Error::AlreadyLoaded);
                            }
                            debit(&mut staged.stocks, stock, &toe.hex, false, cost)?;
                            toe.carried = Some(fire);
                        }
                        Use::FireFrom(stock) => {
                            debit(&mut staged.stocks, stock, &toe.hex, false, cost)?;
                        }
                        Use::FireCarried => match toe.carried {
                            None => return Err(Error::Insufficient),
                            Some(load) if load != fire => return Err(Error::DifferentLoad),
                            Some(_) => toe.carried = None,
                        },
                    }
                }
            }
        }
        *self = staged;
        Ok(())
    }
}

fn debit(
    stocks: &mut BTreeMap<String, Stock>,
    id: &str,
    hex: &str,
    air: bool,
    cost: u64,
) -> Result<(), Error> {
    if id.is_empty() {
        return Err(Error::Empty);
    }
    let stock = stocks.get_mut(id).ok_or(Error::UnknownStock)?;
    if stock.hex != hex {
        return Err(Error::WrongHex);
    }
    match stock.source {
        Source::AirFacilityDump => (),
        Source::Dump | Source::AttachedFirstLine if !air => (),
        _ => return Err(Error::IneligibleSource),
    }
    let amount = u32::try_from(cost).map_err(|_| Error::Insufficient)?;
    stock.points = stock
        .points
        .checked_sub(amount)
        .ok_or(Error::Insufficient)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use Fire::*;
    use Mode::Detailed;
    use Use::*;

    fn fixture(source: Source, points: u32) -> Ledger {
        let stock = Stock {
            hex: "B1219".into(),
            source,
            points,
        };
        let toe = Toe {
            hex: "B1219".into(),
            functions: vec![Barrage, AntiArmor],
            carried: None,
        };
        Ledger {
            stocks: [("01".into(), stock)].into(),
            toes: ["a/1", "a/2", "a/3", "b/1", "b/2", "b/3"]
                .map(|id| (id.into(), toe.clone()))
                .into(),
        }
    }

    fn gun<'a>(point: &'a str, payment: Use<'a>) -> Order<'a> {
        Order::Land {
            point,
            fire: Barrage,
            payment,
        }
    }

    fn rearm(id: &str, action: Air) -> Order<'_> {
        Order::Rearm {
            id,
            hex: "B1219",
            action,
            stock: "01",
        }
    }

    fn rejects(ledger: &mut Ledger, orders: &[Order<'_>], error: Error) {
        let before = ledger.clone();
        assert_eq!(ledger.apply(Detailed, orders), Err(error));
        assert_eq!(*ledger, before);
    }

    #[test]
    fn detailed_chart_and_september_addition() {
        use Assault::*;
        for (fire, bill) in [
            (Barrage, 12),
            (AntiArmor, 9),
            (AntiAir, 6),
            (CloseAssault(Armor), 6),
            (CloseAssault(Gun), 6),
            (CloseAssault(MachineGunInfantry), 6),
            (CloseAssault(HeavyWeaponsInfantry), 6),
            (CloseAssault(Infantry), 3),
        ] {
            assert_eq!(price(Detailed, Action::Land(fire), 3), Ok(bill));
        }
        assert_eq!(
            price(Detailed, Action::Land(Barrage), u32::MAX),
            Ok(17_179_869_180)
        );
        assert_eq!(price(Detailed, Action::Land(Barrage), 0), Err(Error::Empty));
    }

    #[test]
    fn printed_four_gun_bill_and_selective_fire() {
        // §50.14, four German 150mm TOE. Unit split is a fixture choice.
        let mut ledger = fixture(Source::Dump, 16);
        let orders = ["a/1", "a/2", "a/3", "b/1"].map(|id| gun(id, FireFrom("01")));
        assert_eq!(price(Detailed, Action::Land(Barrage), 4), Ok(16));
        ledger.apply(Detailed, &orders).unwrap();
        assert_eq!(ledger.stocks["01"].points, 0);
        rejects(&mut ledger, &orders[..1], Error::Insufficient);

        let mut short = fixture(Source::AttachedFirstLine, 15);
        rejects(&mut short, &orders, Error::Insufficient);
        short.apply(Detailed, &orders[..3]).unwrap();
        assert_eq!(short.stocks["01"].points, 3);
        short
            .apply(
                Detailed,
                &[Order::Land {
                    point: "b/1",
                    fire: AntiArmor,
                    payment: FireFrom("01"),
                }],
            )
            .unwrap();
        assert_eq!(short.stocks["01"].points, 0);
    }

    #[test]
    fn anti_air_debits_again_for_each_target_group() {
        let mut ledger = fixture(Source::AttachedFirstLine, 5);
        ledger.toes.get_mut("a/1").unwrap().functions.push(AntiAir);
        let attack = [Order::Land {
            point: "a/1",
            fire: AntiAir,
            payment: FireFrom("01"),
        }];
        for remaining in [3, 1] {
            ledger.apply(Detailed, &attack).unwrap();
            assert_eq!(ledger.stocks["01"].points, remaining);
        }
        rejects(&mut ledger, &attack, Error::Insufficient);
    }

    #[test]
    fn one_carried_firing_per_point() {
        let mut ledger = fixture(Source::Dump, 8);
        let load = gun("a/1", LoadFrom("01"));
        ledger.apply(Detailed, &[load]).unwrap();
        assert_eq!(ledger.stocks["01"].points, 4);
        rejects(&mut ledger, &[load], Error::AlreadyLoaded);
        rejects(&mut ledger, &[gun("a/2", FireCarried)], Error::Insufficient);
        rejects(
            &mut ledger,
            &[Order::Land {
                point: "a/1",
                fire: AntiArmor,
                payment: FireCarried,
            }],
            Error::DifferentLoad,
        );
        let shot = gun("a/1", FireCarried);
        rejects(&mut ledger, &[shot, shot], Error::Duplicate);
        ledger.apply(Detailed, &[shot]).unwrap();
        rejects(&mut ledger, &[shot], Error::Insufficient);
        assert_eq!(ledger.stocks["01"].points, 4);
    }

    #[test]
    fn no_convoy_or_remote_draw() {
        for source in [
            Source::SecondLineConvoy,
            Source::ThirdLineConvoy,
            Source::InTransit,
        ] {
            let mut ledger = fixture(source, u32::MAX);
            for payment in [FireFrom("01"), LoadFrom("01")] {
                rejects(&mut ledger, &[gun("a/1", payment)], Error::IneligibleSource);
            }
        }
        let mut ledger = fixture(Source::Dump, 8);
        ledger.toes.get_mut("b/1").unwrap().hex = "B1220".into();
        rejects(
            &mut ledger,
            &[gun("a/1", LoadFrom("01")), gun("b/1", FireFrom("01"))],
            Error::WrongHex,
        );
    }

    #[test]
    fn invalid_event_never_commits() {
        let mut ledger = fixture(Source::Dump, 8);
        let shot = gun("a/1", FireFrom("01"));
        for mode in [Mode::Abstract, Mode::SpecialSupply] {
            assert_eq!(ledger.apply(mode, &[shot]), Err(Error::UnsupportedMode));
            assert_eq!(ledger.stocks["01"].points, 8);
        }
        rejects(&mut ledger, &[], Error::Empty);
        rejects(
            &mut ledger,
            &[shot, gun("a/2", FireFrom("1"))],
            Error::UnknownStock,
        );
        rejects(
            &mut ledger,
            &[shot, gun("a/4", FireFrom("01"))],
            Error::UnknownPoint,
        );
        rejects(
            &mut ledger,
            &[
                shot,
                Order::Land {
                    point: "b/1",
                    fire: AntiAir,
                    payment: FireFrom("01"),
                },
            ],
            Error::Unrated,
        );
    }

    #[test]
    fn air_facility_charges_by_squadron_and_plane() {
        use Air::*;
        let orders = [
            rearm("sq", TacAir),
            rearm("1", Bombs),
            rearm("2", Torpedoes),
            rearm("3", Mines),
        ];
        for source in [Source::Dump, Source::AttachedFirstLine] {
            rejects(&mut fixture(source, 4), &orders, Error::IneligibleSource);
        }
        let mut ledger = fixture(Source::AirFacilityDump, 4);
        rejects(&mut ledger, &[orders[0], orders[0]], Error::Duplicate);
        rejects(
            &mut ledger,
            &[orders[1], rearm("1", Mines)],
            Error::Duplicate,
        );
        rejects(
            &mut ledger,
            &[orders[0], rearm("1", AirCombatOrStrafe)],
            Error::UnresolvedAirExpenditure,
        );
        ledger.apply(Detailed, &orders).unwrap();
        assert_eq!(ledger.stocks["01"].points, 0);
        rejects(&mut ledger, &[rearm("4", Bombs)], Error::Insufficient);
    }

    #[test]
    fn capture_rounding_uses_remaining_lot() {
        assert_eq!(
            [0, 1, 2, 3, 4, 5, 6, 7].map(captured),
            [0, 1, 1, 1, 2, 2, 2, 3]
        );
        assert_eq!(captured(captured(16) - 3), 1);
        assert_eq!(captured(u32::MAX), 1_431_655_765);
    }
}
