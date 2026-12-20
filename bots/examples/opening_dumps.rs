//! §64.3 GT1 practice before expenditure. Use the controlled public sites
//! in engine/fixtures/opening-dumps.md. No hidden positions, searching via
//! refusals, later revelation, or adjudication of §36.17 land access.
//! The host binds the authenticated Logistics side outside each request.

use cna_engine::{
    setup::{
        air_stocks::AirStocks,
        opening_dumps::{Action, Country, Error, Facts, OpeningDumps, Order, Site, Terrain, View},
        Setup, SupplySite,
    },
    Side::{self, Axis, Commonwealth},
};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Marker {
    pub front: &'static str,
    pub serial: &'static str,
}

// §4.24's shaded circle, §54.15 numbered dump counters. Provisional
// "Half circle" labels in data/semantic/counters.jsonl:821–826 (p184) and
// 1561–1564 (p185), all unreviewed. Reserve a different front per potential
// site in this exercise, independent of the owner's private packet choice.
// The same printed serial can occur on the other side.
type Candidate = (&'static str, Terrain, Marker);

const fn candidate(
    hex: &'static str,
    terrain: Terrain,
    front: &'static str,
    serial: &'static str,
) -> Candidate {
    (hex, terrain, Marker { front, serial })
}

fn sites(side: Side) -> &'static [Candidate] {
    use Terrain::*;
    // C3015 and C4017 use the conservative Other row as fixture inputs.
    // Named village_bir readings including C4507 and D3714 are provisional.
    const AXIS: &[Candidate] = &[
        candidate("C4807", MajorCity, "s05-r02-c01", "11"),
        candidate("C3015", Other, "s05-r02-c02", "12"),
        candidate("C3111", Village, "s05-r02-c03", "13"),
        candidate("C3714", Village, "s05-r02-c04", "14"),
        candidate("C4507", Village, "s05-r02-c05", "15"),
        candidate("C4017", Other, "s05-r02-c06", "16"),
    ];
    const CW: &[Candidate] = &[
        candidate("C3427", Village, "s08-r09-c01", "13"),
        candidate("D3115", Village, "s08-r09-c02", "14"),
        candidate("C4131", Village, "s08-r09-c03", "15"),
        candidate("D3714", Village, "s08-r09-c04", "16"),
    ];
    match side {
        Axis => AXIS,
        Commonwealth => CW,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublicTruck {
    FarEast,
    Sollum,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Observation {
    pub ledger: View,
    pub truck: PublicTruck,
    pub markers: BTreeMap<&'static str, Marker>,
    pub opposing: BTreeMap<&'static str, Marker>,
    pub air_limits: BTreeMap<&'static str, [u16; 4]>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Request {
    pub order: Order,
    pub marker: Option<Marker>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct History {
    pub truck: PublicTruck,
    pub accepted: Vec<(Side, Request)>,
}

pub struct Host {
    game: OpeningDumps,
    history: History,
    markers: BTreeMap<&'static str, Marker>,
}

impl Host {
    pub fn new(truck: PublicTruck) -> Self {
        let setup = Setup::opening().unwrap();
        let sites = [Axis, Commonwealth]
            .into_iter()
            .flat_map(|control| {
                sites(control).iter().map(move |&(hex, terrain, _)| Site {
                    hex: hex.into(),
                    control,
                    country: if control == Axis {
                        Country::Libya
                    } else {
                        Country::Egypt
                    },
                    terrain,
                })
            })
            .collect();
        // §60.41 fixed positions already come from Setup. Host certifies
        // that every other discretionary unit is far east of these choices.
        let additional = match truck {
            PublicTruck::FarEast => vec![],
            PublicTruck::Sollum => vec!["C4021".into()],
        };
        let facts = Facts {
            sites,
            additional_commonwealth: Some(additional),
        };
        let game = OpeningDumps::opening(&setup, AirStocks::opening(&setup), facts)
            .map_err(|(e, _)| e)
            .expect("public GT1 fixture");
        Self {
            game,
            markers: BTreeMap::new(),
            history: History {
                truck,
                accepted: vec![],
            },
        }
    }

    pub fn observe(&mut self, authenticated: Side) -> Observation {
        let seat = self.game.seat(authenticated);
        let ledger = seat.view();
        let air_limits = ledger
            .dumps
            .keys()
            .filter_map(|&h| seat.air_limits(h).map(|l| (h, l)))
            .collect();
        let visible = |&h: &&'static str| (h, self.markers[h]);
        Observation {
            truck: self.history.truck,
            markers: ledger
                .real
                .values()
                .chain(&ledger.dummies)
                .map(visible)
                .collect(),
            opposing: ledger.opposing_markers.iter().map(visible).collect(),
            air_limits,
            ledger,
        }
    }

    // Practice uses distinct sites, avoiding the unresolved stacking case.
    // Check the exact public binding before submitting a stock mutation.
    pub fn submit(&mut self, authenticated: Side, request: Request) -> Result<(), Error> {
        let binding = match (&request.order.action, request.marker) {
            (Action::Air(_), None) => None,
            (Action::Real(_) | Action::Dummy, Some(marker)) => {
                let &(hex, _, _) = sites(authenticated)
                    .iter()
                    .find(|&&(h, _, m)| h == request.order.hex && marker == m)
                    .ok_or(Error::Unavailable)?;
                if self.markers.contains_key(hex)
                    || self.markers.values().any(|m| m.front == marker.front)
                {
                    return Err(Error::Unavailable);
                }
                Some((hex, marker))
            }
            _ => return Err(Error::Unavailable),
        };
        self.game
            .seat(authenticated)
            .submit(request.order.clone())?;
        if let Some((hex, marker)) = binding {
            self.markers.insert(hex, marker);
        }
        self.history.accepted.push((authenticated, request));
        Ok(())
    }

    pub fn history(&self) -> &History {
        &self.history
    }

    pub fn replay(history: &History) -> Result<Self, Error> {
        let mut host = Self::new(history.truck);
        for (side, request) in &history.accepted {
            host.submit(*side, request.clone())?;
        }
        Ok(host)
    }
}

pub type Target = (&'static str, [u16; 4]);

pub struct Goals {
    /// Desired site totals, in priority order. Zero requests an empty decoy.
    pub markers: Vec<Target>,
    pub air: Vec<Target>,
    pub air_first: bool,
}

fn current(view: &View, hex: &str) -> [u16; 4] {
    view.dumps
        .get(hex)
        .map_or([0; 4], |d| d.points.map(Option::unwrap_or_default))
}

fn choose_marker(obs: &Observation, goals: &Goals) -> Option<Request> {
    let view = &obs.ledger;
    goals.markers.iter().find_map(|&(hex, target)| {
        let &(_, terrain, marker) = sites(view.side).iter().find(|&&(h, _, _)| h == hex)?;
        // The public §60.43 truck on C4021 is four hexes from C4017.
        if obs.markers.contains_key(hex) || (hex == "C4017" && obs.truck == PublicTruck::Sollum) {
            return None;
        }
        let action = if target == [0; 4] {
            if view.dummies_left == 0 || view.dumps.get(hex).is_some_and(|d| d.facility.is_some()) {
                return None;
            }
            Action::Dummy
        } else {
            // §54.13, p109 chart printed §54.12. Rank intact packets by
            // points useful to this goal, then by least unnecessary excess.
            let cap = match terrain {
                Terrain::MajorCity => [u16::MAX; 4],
                Terrain::Village => [2500, 8000, 3000, 1000],
                Terrain::Other => [1500, 5000, 1000, 1000],
            };
            let stock = current(view, hex);
            let (_, id) = view
                .separate
                .iter()
                .filter_map(|grant| {
                    let SupplySite::MobileDump(id) = grant.site else {
                        return None;
                    };
                    let mut useful = 0u32;
                    let mut excess = 0u32;
                    for i in 0..4 {
                        let n = grant.points[i].unwrap_or(0);
                        if n > cap[i].saturating_sub(stock[i]) {
                            return None;
                        }
                        let used = n.min(target[i].saturating_sub(stock[i]));
                        useful += u32::from(used);
                        excess += u32::from(n - used);
                    }
                    (useful > 0).then_some(((useful, std::cmp::Reverse(excess)), id))
                })
                .max()?;
            Action::Real(id.into())
        };
        Some(Request {
            marker: Some(marker),
            order: Order {
                revision: view.revision,
                hex: hex.into(),
                action,
            },
        })
    })
}

fn choose_air(obs: &Observation, goals: &Goals) -> Option<Request> {
    goals.air.iter().find_map(|&(hex, target)| {
        let limits = obs.air_limits.get(hex)?;
        let stock = current(&obs.ledger, hex);
        let points = std::array::from_fn(|i| target[i].saturating_sub(stock[i]).min(limits[i]));
        (points != [0; 4]).then(|| Request {
            marker: None,
            order: Order {
                revision: obs.ledger.revision,
                hex: hex.into(),
                action: Action::Air(points),
            },
        })
    })
}

/// Choose from one authenticated snapshot. Alternate air and marker choices
/// where feasible. A refusal stops practice immediately, with no probing.
pub fn choose(obs: &Observation, goals: &Goals) -> Option<Request> {
    if goals.air_first == obs.ledger.revision.is_multiple_of(2) {
        choose_air(obs, goals).or_else(|| choose_marker(obs, goals))
    } else {
        choose_marker(obs, goals).or_else(|| choose_air(obs, goals))
    }
}

pub fn practice(host: &mut Host, axis: &Goals, cw: &Goals) -> Result<(), Error> {
    loop {
        let mut acted = false;
        for (side, goals) in [(Axis, axis), (Commonwealth, cw)] {
            if let Some(request) = choose(&host.observe(side), goals) {
                host.submit(side, request)?;
                acted = true;
            }
        }
        if !acted {
            return Ok(());
        }
    }
}

pub fn opening_goals() -> [Goals; 2] {
    [
        Goals {
            markers: vec![
                ("C4807", [1200, 3500, 2000, 200]),
                ("C3015", [1000, 1500, 1000, 200]),
                ("C3111", [0; 4]),
                ("C3714", [0; 4]),
            ],
            air: vec![("C4507", [1200, 850, 100, 100])],
            air_first: false,
        },
        Goals {
            markers: vec![("C3427", [500, 750, 500, 0]), ("D3115", [0; 4])],
            air: vec![("C4131", [450, 750, 150, 0])],
            air_first: false,
        },
    ]
}

#[cfg(not(test))]
fn main() -> Result<(), Error> {
    let mut host = Host::new(PublicTruck::FarEast);
    let [axis, cw] = opening_goals();
    practice(&mut host, &axis, &cw)?;
    let mut replay = Host::replay(host.history())?;
    for side in [Axis, Commonwealth] {
        let view = host.observe(side);
        assert_eq!(replay.observe(side), view);
        println!("{side:?} sees opposing markers {:?}", view.opposing);
    }
    Ok(())
}
