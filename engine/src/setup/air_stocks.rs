//! §64.3 GT1 detailed opening only. The host creates one ledger from Setup,
//! binds each seat and retains the joint journal for replay. Seat::supplies
//! in the parent module is the immutable source manifest, never a second
//! balance to spend. No truck loads (September 110), dummy or mobile placement,
//! consumption, §36.17 emergency ruling, or later changes of control.
//!
//! §59.52 combines fixed and air points even though subsequent land access
//! remains disputed. §§36.0–4 distinguish facility types. For §60.34 we
//! conservatively use only the Airfields list, despite similar operating
//! rules for strips and basins. §60.44 permits the broader Air Facilities.

use super::{Placement, Setup, Supply, SupplySite};
use crate::board::{CampaignBoard, Grid};
use crate::Side;
use std::collections::BTreeMap;

/// Ammo, fuel, stores, water as in Supply. An absent figure stays absent
/// until credited. An exhausted finite amount is Some(0).
pub type Points = [Option<u16>; 4];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Facility {
    Airfield,
    LandingStrip,
    Basin,
    AlightingArea,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Dump {
    pub facility: Option<Facility>,
    pub points: Points,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View {
    pub side: Side,
    pub revision: usize,
    pub remaining: Points,
    /// One total per canonical hex, including empty §59.52 facility dumps.
    pub dumps: BTreeMap<&'static str, Dump>,
    pub unlimited: Vec<&'static str>,
    /// Mobile pools, Tripoli box and unresolved Benghazi kept off this map.
    pub separate: Vec<Supply>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Order {
    pub revision: usize,
    pub hex: String,
    /// Zero skips that resource, including omitted Commonwealth water.
    pub points: [u16; 4],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Stale,
    Unavailable,
    InvalidAmount,
}

pub struct AirStocks {
    axis: View,
    commonwealth: View,
    journal: Vec<(Side, Order)>,
}

pub struct Seat<'a> {
    view: &'a mut View,
    journal: &'a mut Vec<(Side, Order)>,
}

// §60.5 p79, including hex-only entries on the Libya B and Egypt D sheets.
// C-sheet ownership also supported by §§60.31, 60.34, 60.41 and 60.44.
// Exclude Amiriya (E2212 vs map E3212), Alexandria basin E3614 (coast
// unconfirmed, §36.3), uncertified border sites and all off-map
// entries, even those with map references. No inferred location corrections.
fn facilities(side: Side) -> &'static [(Facility, &'static [&'static str])] {
    use Facility::*;
    match side {
        Side::Axis => &[
            (
                Airfield,
                &[
                    "A4130", "A4728", "A4829", "B5504", "B5526", "B5825", "C3019", "C4507",
                ],
            ),
            (LandingStrip, &["C4321", "C4807"]),
            (Basin, &["B5331"]),
            (AlightingArea, &["B5925"]),
        ],
        Side::Commonwealth => &[
            (
                Airfield,
                &[
                    "D3714", "E2132", "E2133", "E3512", "E3613", "E3714", "E3815",
                ],
            ),
            (
                LandingStrip,
                &[
                    "C3926", "C4131", "D3227", "D3231", "D3323", "D3416", "D3418", "D3516",
                    "D3520", "D3903", "E3007", "E3109",
                ],
            ),
        ],
    }
}

impl View {
    fn opening(setup: &Setup, side: Side) -> Self {
        let mut dumps = BTreeMap::new();
        let mut unlimited = Vec::new();
        let mut separate = Vec::new();
        let mut pool = None;
        for &supply in setup.seat(side).supplies() {
            match supply.site {
                SupplySite::AirFacilities => assert!(pool.replace(supply.points).is_none()),
                SupplySite::Unlimited(base) => unlimited.push(base),
                SupplySite::Fixed(Placement::Hex(hex)) => {
                    let dump = Dump {
                        facility: None,
                        points: supply.points,
                    };
                    assert!(dumps.insert(hex, dump).is_none());
                }
                SupplySite::Fixed(_) | SupplySite::MobileDump(_) => separate.push(supply),
            }
        }
        for &(kind, hexes) in facilities(side) {
            for &hex in hexes {
                let cell = CampaignBoard::atlas().resolve(hex).expect("§60.5 hex");
                assert_eq!((cell.grid, cell.id), (Grid::Mainland, hex));
                let dump = dumps.entry(hex).or_insert(Dump {
                    facility: None,
                    points: [None; 4],
                });
                assert!(dump.facility.replace(kind).is_none());
            }
        }
        Self {
            side,
            revision: 0,
            remaining: pool.expect("opening air pool"),
            dumps,
            unlimited,
            separate,
        }
    }

    /// Upper bounds for one transfer. None hides the distinction between
    /// unknown, enemy and ineligible sites. No enumeration of point splits.
    pub fn limits(&self, hex: &str) -> Option<[u16; 4]> {
        let dump = self.dumps.get(hex)?;
        let facility = dump.facility?;
        if self.side == Side::Axis && facility != Facility::Airfield {
            return None;
        }
        let mut limits = self.remaining.map(|p| p.unwrap_or(0));
        // §54.13, chart printed 54.12 p109. Outside Alexandria, use the
        // lower Other Terrain limit for unconfirmed settlements. D3516
        // has a village_bir in data/features/points.jsonl despite no name.
        // Preserve D3714's §60.44 opening 4000 Stores despite the 3000
        // limit, allowing no increase in Stores pending adjudication.
        if !matches!(hex, "E3613" | "E3714") {
            let capacities = match hex {
                "B5825" | "D3231" | "D3416" | "D3903" => [1500u16, 5000, 1000, 1000],
                _ => [2500, 8000, 3000, 1000],
            };
            for (i, capacity) in capacities.into_iter().enumerate() {
                limits[i] = limits[i].min(capacity.saturating_sub(dump.points[i].unwrap_or(0)));
            }
        }
        Some(limits)
    }
}

impl AirStocks {
    pub fn opening(setup: &Setup) -> Self {
        Self {
            axis: View::opening(setup, Side::Axis),
            commonwealth: View::opening(setup, Side::Commonwealth),
            journal: Vec::new(),
        }
    }

    pub fn seat(&mut self, authenticated: Side) -> Seat<'_> {
        let view = match authenticated {
            Side::Axis => &mut self.axis,
            Side::Commonwealth => &mut self.commonwealth,
        };
        Seat {
            view,
            journal: &mut self.journal,
        }
    }

    pub fn journal(&self) -> &[(Side, Order)] {
        &self.journal
    }

    pub fn replay(setup: &Setup, journal: &[(Side, Order)]) -> Result<Self, Error> {
        let mut stocks = Self::opening(setup);
        for (side, order) in journal {
            stocks.seat(*side).allocate(order.clone())?;
        }
        Ok(stocks)
    }
}

impl Seat<'_> {
    pub fn view(&self) -> &View {
        self.view
    }

    pub fn allocate(&mut self, order: Order) -> Result<(), Error> {
        if order.revision != self.view.revision {
            return Err(Error::Stale);
        }
        let limits = self.view.limits(&order.hex).ok_or(Error::Unavailable)?;
        if order.points == [0; 4] || order.points.into_iter().zip(limits).any(|(n, max)| n > max) {
            return Err(Error::InvalidAmount);
        }

        // All checks precede mutation. The finite opening totals plus
        // the largest fixed stock fit in u16 for every resource.
        let dump = self.view.dumps.get_mut(order.hex.as_str()).unwrap();
        for (i, amount) in order.points.into_iter().enumerate() {
            if amount > 0 {
                *self.view.remaining[i].as_mut().unwrap() -= amount;
                *dump.points[i].get_or_insert(0) += amount;
            }
        }
        self.view.revision += 1;
        self.journal.push((self.view.side, order));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Side::*;

    fn order(revision: usize, hex: &str, points: [u16; 4]) -> Order {
        Order {
            revision,
            hex: hex.into(),
            points,
        }
    }

    #[test]
    fn fixed_stocks_are_seeded_once_and_other_sources_stay_separate() {
        let setup = Setup::opening().unwrap();
        let mut stocks = AirStocks::opening(&setup);
        let seat = stocks.seat(Axis);
        let axis = seat.view();
        assert_eq!(
            axis.remaining,
            [Some(1200), Some(850), Some(100), Some(100)]
        );
        assert_eq!(
            axis.dumps["B5925"],
            Dump {
                facility: Some(Facility::AlightingArea),
                points: [None, Some(250), Some(50), None],
            }
        );
        assert_eq!(axis.dumps["C0716"].facility, None);
        assert_eq!(
            axis.dumps["C4807"].points,
            [Some(200), Some(2000), Some(500), None]
        );
        assert_eq!(axis.dumps["C4321"].facility, Some(Facility::LandingStrip));
        assert_eq!(axis.dumps["C4507"].points, [None; 4]);
        assert!(axis.unlimited.is_empty());
        assert_eq!(axis.separate.len(), 4);
        assert!(axis
            .separate
            .iter()
            .any(|s| s.site == SupplySite::Fixed(Placement::DisputedBenghazi)));
        assert!(axis
            .separate
            .iter()
            .any(|s| s.site == SupplySite::Fixed(Placement::Box("Tripoli"))));
        for hex in ["A4827", "B4827", "Tripoli", "D3714"] {
            assert!(!axis.dumps.contains_key(hex));
        }

        let seat = stocks.seat(Commonwealth);
        let cw = seat.view();
        assert_eq!(cw.remaining, [Some(200), Some(250), Some(50), None]);
        assert_eq!(cw.unlimited, ["Cairo", "Alexandria"]);
        assert_eq!(cw.separate.len(), 1);
        assert_eq!(cw.separate[0].site, SupplySite::MobileDump("Dump I"));
        assert!(!cw.dumps.contains_key("B5925"));
    }

    #[test]
    fn independent_revisions_split_each_pool_merge_and_replay() {
        let setup = Setup::opening().unwrap();
        let mut stocks = AirStocks::opening(&setup);
        let before = stocks.seat(Commonwealth).view().clone();
        stocks
            .seat(Axis)
            .allocate(order(0, "C4507", [1200, 0, 0, 40]))
            .unwrap();
        assert_eq!(stocks.seat(Commonwealth).view(), &before);
        let axis = stocks.seat(Axis).view().clone();
        assert_eq!(
            axis.dumps["C4507"].points,
            [Some(1200), None, None, Some(40)]
        );
        assert_eq!(axis.remaining, [Some(0), Some(850), Some(100), Some(60)]);

        let mut cw = stocks.seat(Commonwealth);
        cw.allocate(order(0, "C4131", [10, 20, 50, 0])).unwrap();
        assert_eq!(
            cw.view().dumps["C4131"].points,
            [Some(260), Some(520), Some(150), None]
        );
        assert_eq!(cw.view().limits("D3714"), Some([190, 230, 0, 0]));
        cw.allocate(order(1, "D3714", [190, 200, 0, 0])).unwrap();
        cw.allocate(order(2, "D3714", [0, 10, 0, 0])).unwrap();
        assert_eq!(
            cw.view().dumps["D3714"].points,
            [Some(1190), Some(3210), Some(4000), None]
        );
        cw.allocate(order(3, "E3613", [0, 20, 0, 0])).unwrap();
        assert_eq!(
            cw.view().dumps["E3613"].points,
            [None, Some(20), None, None]
        );
        assert_eq!(cw.view().unlimited, before.unlimited);
        assert_eq!(cw.view().remaining, [Some(0), Some(0), Some(0), None]);
        assert_eq!(cw.view().dumps.len(), before.dumps.len());

        assert_eq!(stocks.seat(Axis).view(), &axis);
        let mut seat = stocks.seat(Axis);
        seat.allocate(order(1, "A4829", [0, 850, 100, 60])).unwrap();
        assert_eq!(seat.view().remaining, [Some(0); 4]);
        assert_eq!(seat.view().limits("C4507"), Some([0; 4]));
        assert_eq!(stocks.journal().len(), 6);
        let mut replay = AirStocks::replay(&setup, stocks.journal()).unwrap();
        assert_eq!(replay.journal(), stocks.journal());
        for side in [Axis, Commonwealth] {
            assert_eq!(replay.seat(side).view(), stocks.seat(side).view());
        }
        assert!(matches!(
            AirStocks::replay(&setup, &stocks.journal()[2..]),
            Err(Error::Stale)
        ));
    }

    #[test]
    fn entire_pool_fits_at_each_supported_destination_except_matruh_stores() {
        let setup = Setup::opening().unwrap();
        for (side, count) in [(Axis, 8), (Commonwealth, 19)] {
            let mut initial = AirStocks::opening(&setup);
            let seat = initial.seat(side);
            let view = seat.view();
            let mut destinations = 0;
            for (&hex, dump) in &view.dumps {
                let Some(points) = view.limits(hex) else {
                    continue;
                };
                destinations += 1;
                let mut stocks = AirStocks::opening(&setup);
                let mut owner = stocks.seat(side);
                owner.allocate(order(0, hex, points)).unwrap();
                let after = owner.view();
                for (i, amount) in points.into_iter().enumerate() {
                    let left = if (hex, i) == ("D3714", 2) { 50 } else { 0 };
                    assert_eq!(after.remaining[i], view.remaining[i].map(|_| left));
                    assert_eq!(
                        after.dumps[hex].points[i].unwrap_or(0),
                        dump.points[i].unwrap_or(0) + amount
                    );
                    assert_eq!(amount + left, view.remaining[i].unwrap_or(0));
                }
                assert_eq!(after.limits(hex), Some([0; 4]));
            }
            assert_eq!(destinations, count);
        }
    }

    #[test]
    fn hex_only_facilities_take_owner_stock_and_replay() {
        let setup = Setup::opening().unwrap();
        let mut stocks = AirStocks::opening(&setup);
        for (side, hex, kind) in [
            (Axis, "B5825", Facility::Airfield),
            (Commonwealth, "D3231", Facility::LandingStrip),
            (Commonwealth, "D3416", Facility::LandingStrip),
            (Commonwealth, "D3516", Facility::LandingStrip),
            (Commonwealth, "D3903", Facility::LandingStrip),
        ] {
            let enemy = if side == Axis { Commonwealth } else { Axis };
            assert_eq!(stocks.seat(enemy).view().limits(hex), None);
            let mut seat = stocks.seat(side);
            assert_eq!(seat.view().dumps[hex].facility, Some(kind));
            let revision = seat.view().revision;
            seat.allocate(order(revision, hex, [1, 0, 0, 0])).unwrap();
            assert_eq!(seat.view().dumps[hex].points[0], Some(1));
        }
        let mut replay = AirStocks::replay(&setup, stocks.journal()).unwrap();
        for side in [Axis, Commonwealth] {
            assert_eq!(stocks.seat(side).view(), replay.seat(side).view());
        }
    }

    #[test]
    fn no_partial_credit_no_retry_and_no_enemy_probe() {
        let setup = Setup::opening().unwrap();
        let mut stocks = AirStocks::opening(&setup);
        let first = order(0, "C4131", [5, 10, 1, 0]);
        stocks.seat(Commonwealth).allocate(first.clone()).unwrap();
        let before = stocks.seat(Commonwealth).view().clone();
        let axis = stocks.seat(Axis).view().clone();
        let mut cw = stocks.seat(Commonwealth);
        assert_eq!(cw.allocate(first.clone()), Err(Error::Stale));
        for points in [
            [0; 4],
            [196, 0, 0, 0],
            [1, 241, 0, 0],
            [1, 1, 50, 0],
            [1, 1, 1, 1],
            [0, u16::MAX, 0, 0],
        ] {
            assert_eq!(
                cw.allocate(order(1, "C4131", points)),
                Err(Error::InvalidAmount)
            );
        }
        assert_eq!(
            cw.allocate(order(1, "D3714", [1, 1, 1, 0])),
            Err(Error::InvalidAmount)
        );
        for hex in [
            "C4507", "E2212", "E3212", "E3614", "E3433", "E1833", "E4033", "E1730", "Tripoli",
            "unknown",
        ] {
            assert_eq!(
                cw.allocate(order(1, hex, [1, 0, 0, 0])),
                Err(Error::Unavailable)
            );
        }
        assert_eq!(cw.view(), &before);
        let mut seat = stocks.seat(Axis);
        for hex in [
            "C4131", "C4321", "C4807", "B5925", "B5331", "C0716", "A4827", "B4827", "Tunis",
            "Tripoli", "unknown",
        ] {
            assert_eq!(
                seat.allocate(order(0, hex, [1, 0, 0, 0])),
                Err(Error::Unavailable)
            );
        }
        assert_eq!(seat.view(), &axis);
        assert_eq!(stocks.journal(), &[(Commonwealth, first)]);
    }
}
