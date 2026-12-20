//! Ordinary friendly movement (§§8.0, 8.11–14, 8.33–34, 9, pp.13–17).
//! One owner and a complete patch of canonical hexes. The host supplies one
//! record per independently represented counter, including detached units.
//! Collapse attached children into their parent (§9.21). No reorganization,
//! splitting a formation, retreat, simplified rules or changes of strength.
//! One common route at most per hex. A stack follows one path together.
//! Each order ends with all units stopped. This excludes the unresolved
//! §§9.31–32 exchange where another stack is still moving at that instant
//! (fixtures/occupancy-reserve.md). No simultaneous independent swaps.
//!
//! Only give policy the authenticated view (§§3.61–62 addenda, p.45).
//! The host separately approves the exact order and retains all private
//! evidence. Occupancy never authorizes movement or spends resources.

pub mod opening;

use crate::stacking::{self, AirSite, Occupant, Position, Route, Terrain, Timing, Unit, Usage};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hex {
    pub id: String,
    pub terrain: Terrain,
    pub site: AirSite,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Member {
    pub id: String,
    pub hex: String,
    pub occupant: Occupant,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Entry {
    pub hex: String,
    /// NoClaim means actual off-route entry, including a legal bypass.
    /// A failed route claim never silently falls back to terrain pricing.
    pub route: Route,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Order {
    pub expected_revision: u64,
    pub members: Vec<String>,
    pub origin: String,
    /// Every entered hex in order, ending with the only stop.
    pub entries: Vec<Entry>,
}

/// Host attestations for this whole order, never supplied by the seat.
/// Withhold approval on unknown facts, unsupported timing or exceptions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Clearance {
    /// Consecutive legal edges, correct route and access for every member.
    pub geography: bool,
    /// Eligibility, §9.34 integrity, pricing and resources for this exact path.
    pub pricing: bool,
    /// Enemy occupation, control and any mandatory stop respected.
    pub contact: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    WrongSeat,
    InvalidSetup,
    StaleRevision,
    InvalidSelection,
    InvalidPath,
    Unsupported,
    Stacking(stacking::Error),
    RevisionOverflow,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View {
    pub revision: u64,
    pub hexes: Vec<Hex>,
    pub members: Vec<Member>,
}

pub struct Occupancy {
    owner: String,
    current: View,
}

impl View {
    fn validate_inventory(&self) -> Result<(), Error> {
        let mut locations = BTreeSet::new();
        let mut ids = BTreeSet::new();
        if self.hexes.is_empty()
            || self
                .hexes
                .iter()
                .any(|h| h.id.trim().is_empty() || !locations.insert(&h.id))
            || self.members.iter().any(|m| {
                m.id.trim().is_empty() || !ids.insert(&m.id) || !locations.contains(&m.hex)
            })
        {
            return Err(Error::InvalidSetup);
        }
        Ok(())
    }

    fn usage(&self, hex: &Hex, timing: Timing, route: Route) -> Result<Usage, Error> {
        let present: Vec<_> = self
            .members
            .iter()
            .filter(|m| m.hex == hex.id)
            .map(|m| m.occupant)
            .collect();
        stacking::check(hex.terrain, hex.site, timing, route, &present).map_err(Error::Stacking)
    }
}

impl Occupancy {
    pub fn new(owner: &str, hexes: Vec<Hex>, members: Vec<Member>) -> Result<Self, Error> {
        if owner.trim().is_empty() {
            return Err(Error::InvalidSetup);
        }
        let current = View {
            revision: 0,
            hexes,
            members,
        };
        current.validate_inventory()?;
        for hex in &current.hexes {
            current.usage(hex, Timing::AllStopped, Route::NoClaim)?;
        }
        Ok(Self {
            owner: owner.to_owned(),
            current,
        })
    }

    pub fn view(&self, actor: &str) -> Result<&View, Error> {
        if actor != self.owner {
            return Err(Error::WrongSeat);
        }
        Ok(&self.current)
    }

    /// Host only. Check every entry before changing any authoritative record.
    pub fn apply(
        &mut self,
        actor: &str,
        order: &Order,
        clearance: Clearance,
    ) -> Result<Usage, Error> {
        let view = self.view(actor)?;
        if !clearance.geography || !clearance.pricing || !clearance.contact {
            return Err(Error::Unsupported);
        }
        let usage = view.check(order)?;
        let revision = view
            .revision
            .checked_add(1)
            .ok_or(Error::RevisionOverflow)?;
        let stop = order.entries.last().ok_or(Error::InvalidPath)?;
        for member in &mut self.current.members {
            if order.members.contains(&member.id) {
                member.hex.clone_from(&stop.hex);
                member.occupant.position = stop.position();
            }
        }
        self.current.revision = revision;
        Ok(usage)
    }
}

impl Entry {
    fn position(&self) -> Position {
        match self.route {
            Route::NoClaim => Position::OffRoute,
            Route::MotorizedRoad | Route::MotorizedTrack => Position::OnRoute,
            Route::SplitToEvade => unreachable!("rejected before placement"),
        }
    }
}

impl View {
    /// Preview just the friendly stacking consequences of one proposed order.
    /// The host repeats this on its current copy. No enemy or price oracle.
    pub fn check(&self, order: &Order) -> Result<Usage, Error> {
        if self.revision != order.expected_revision {
            return Err(Error::StaleRevision);
        }
        let selected: BTreeSet<_> = order.members.iter().collect();
        if selected.is_empty() || selected.len() != order.members.len() {
            return Err(Error::InvalidSelection);
        }
        let movers: Vec<_> = self
            .members
            .iter()
            .filter(|m| selected.contains(&m.id))
            .collect();
        if movers.len() != selected.len() || movers.iter().any(|m| m.hex != order.origin) {
            return Err(Error::InvalidSelection);
        }
        // Fixed site exemptions (§9.16), independent truck phases (§8.18),
        // construction and non-land records can be present but cannot travel
        // as ordinary movers. Unsupported classes already fail at setup.
        if movers.iter().any(|m| {
            m.occupant.position == Position::UnderConstruction
                || matches!(
                    m.occupant.unit,
                    Unit::AssignedGarrison
                        | Unit::PureAa { .. }
                        | Unit::Marker
                        | Unit::Air
                        | Unit::FirstLineTrucks
                        | Unit::Convoy(_)
                        | Unit::Replacements(_)
                )
        }) {
            return Err(Error::Unsupported);
        }
        let mut from = &order.origin;
        let mut result = None;
        for (i, entry) in order.entries.iter().enumerate() {
            if from == &entry.hex {
                return Err(Error::InvalidPath);
            }
            let hex = self
                .hexes
                .iter()
                .find(|h| h.id == entry.hex)
                .ok_or(Error::InvalidPath)?;
            if entry.route == Route::SplitToEvade {
                return Err(Error::Stacking(stacking::Error::SplitToEvade));
            }
            // Exclude movers even when looping back to their original hex.
            // All other records stay put. Removing a subset cannot increase
            // any of the supported source-hex counts.
            let present: Vec<_> = self
                .members
                .iter()
                .filter(|m| m.hex == entry.hex && !selected.contains(&m.id))
                .map(|m| m.occupant)
                .chain(movers.iter().map(|m| Occupant {
                    unit: m.occupant.unit,
                    position: entry.position(),
                }))
                .collect();
            let timing = if i + 1 == order.entries.len() {
                Timing::AllStopped
            } else {
                Timing::FriendlyTransit
            };
            result = Some(
                stacking::check(hex.terrain, hex.site, timing, entry.route, &present)
                    .map_err(Error::Stacking)?,
            );
            from = &entry.hex;
        }
        result.ok_or(Error::InvalidPath)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stacking::Error::{RouteBenefitDenied, TerrainLimit, TransitCompanyTiming};
    use Unit::{Battalion, Division, StandardBrigade};

    const OK: Clearance = Clearance {
        geography: true,
        pricing: true,
        contact: true,
    };

    fn member(id: &str, hex: &str, unit: Unit) -> Member {
        Member {
            id: id.into(),
            hex: hex.into(),
            occupant: Occupant {
                unit,
                position: Position::OffRoute,
            },
        }
    }

    fn setup(members: Vec<Member>) -> Result<Occupancy, Error> {
        let hexes = ["A", "B", "C"]
            .into_iter()
            .map(|id| Hex {
                id: id.into(),
                terrain: Terrain::Clear,
                site: AirSite::None,
            })
            .collect();
        Occupancy::new("owner", hexes, members)
    }

    fn order(revision: u64, ids: &[&str], origin: &str, path: &[&str]) -> Order {
        Order {
            expected_revision: revision,
            members: ids.iter().map(|s| s.to_string()).collect(),
            origin: origin.into(),
            entries: path
                .iter()
                .map(|hex| Entry {
                    hex: hex.to_string(),
                    route: Route::NoClaim,
                })
                .collect(),
        }
    }

    fn full() -> Occupancy {
        setup(vec![
            member("01", "A", Battalion),
            member("02", "B", Division),
            member("03", "B", Battalion),
        ])
        .unwrap()
    }

    fn reject(state: &mut Occupancy, intent: &Order, error: Error) {
        let before = state.view("owner").unwrap().clone();
        assert_eq!(state.apply("owner", intent, OK), Err(error));
        assert_eq!(state.view("owner"), Ok(&before));
    }

    #[test]
    fn departure_changes_arrival_and_preserves_the_complete_inventory() {
        // §8.37 Clear, §§9.21, 9.31. A separately represented battalion
        // leaves the parent counter intact, independently of its assignment.
        let mut state = full();
        let mut expected = state.view("owner").unwrap().clone();
        let mut arrival = order(0, &["01"], "A", &["B"]);
        reject(&mut state, &arrival, Error::Stacking(TerrainLimit));
        state
            .apply("owner", &order(0, &["03"], "B", &["C"]), OK)
            .unwrap();
        reject(&mut state, &arrival, Error::StaleRevision);
        arrival.expected_revision = 1;
        assert_eq!(
            state.view("owner").unwrap().check(&arrival).unwrap().points,
            6
        );
        assert_eq!(state.apply("owner", &arrival, OK).unwrap().points, 6);
        expected.members[0].hex = "B".into();
        expected.members[2].hex = "C".into();
        expected.revision = 2;
        assert_eq!(state.view("owner"), Ok(&expected));
        reject(
            &mut state,
            &order(2, &["03"], "C", &["B"]),
            Error::Stacking(TerrainLimit),
        );
    }

    #[test]
    fn through_seven_and_back_counts_the_whole_stack_exactly_once() {
        // §§8.0, 9.31–32. No intermediate stop, no partial placement.
        let mut state = setup(vec![
            member("1", "A", StandardBrigade),
            member("2", "A", Battalion),
            member("3", "B", StandardBrigade),
            member("4", "B", StandardBrigade),
            member("5", "C", Division),
        ])
        .unwrap();
        let stack = ["1", "2"];
        reject(
            &mut state,
            &order(0, &stack, "A", &["B"]),
            Error::Stacking(TerrainLimit),
        );
        reject(
            &mut state,
            &order(0, &stack, "A", &["B", "C"]),
            Error::Stacking(TerrainLimit),
        );
        let back = order(0, &stack, "A", &["B", "A"]);
        assert_eq!(state.apply("owner", &back, OK).unwrap().points, 3);
        state
            .apply("owner", &order(1, &["3"], "B", &["A"]), OK)
            .unwrap();
        let moved = order(2, &stack, "A", &["B"]);
        assert_eq!(state.apply("owner", &moved, OK).unwrap().points, 5);
        let view = state.view("owner").unwrap();
        assert_eq!(
            view.members
                .iter()
                .map(|m| m.hex.as_str())
                .collect::<Vec<_>>(),
            ["B", "B", "A", "B", "C"]
        );
    }

    #[test]
    fn stopped_route_users_persist_and_bypass_needs_separate_clearance() {
        // §9.33 and §8.37 note 7. Four points stop on route, then
        // two more try to pass. The off-route unit is excluded.
        for route in [Route::MotorizedRoad, Route::MotorizedTrack] {
            let mut state = setup(vec![
                member("1", "A", StandardBrigade),
                member("2", "A", StandardBrigade),
                member("3", "C", StandardBrigade),
                member("4", "B", Battalion),
            ])
            .unwrap();
            let mut stop = order(0, &["1", "2"], "A", &["B"]);
            stop.entries[0].route = route;
            assert_eq!(
                state.apply("owner", &stop, OK).unwrap().route_halves,
                Some(8)
            );
            let mut passage = order(1, &["3"], "C", &["B", "A"]);
            passage.entries[0].route = route;
            reject(&mut state, &passage, Error::Stacking(RouteBenefitDenied));
            passage.entries[0].route = Route::NoClaim;
            let before = state.current.clone();
            assert_eq!(
                state.apply(
                    "owner",
                    &passage,
                    Clearance {
                        pricing: false,
                        ..OK
                    }
                ),
                Err(Error::Unsupported)
            );
            assert_eq!(state.current, before);
            state.apply("owner", &passage, OK).unwrap();
            assert_eq!(
                state.current.members[2].occupant.position,
                Position::OffRoute
            );
        }
    }

    #[test]
    fn sixth_independent_company_in_transit_preserves_the_checker_dispute() {
        let company = Unit::ZeroCompanyOrBattery {
            assigned_or_attached: false,
        };
        let mut state = setup(
            (0..6)
                .map(|n| member(&n.to_string(), if n == 0 { "A" } else { "B" }, company))
                .collect(),
        )
        .unwrap();
        reject(
            &mut state,
            &order(0, &["0"], "A", &["B", "C"]),
            Error::Stacking(TransitCompanyTiming),
        );
    }

    // fixtures/occupancy-reserve.md, Road. Keep price and access external.
    #[test]
    fn a_vacated_road_place_restores_the_fifth_claim() {
        let mut members = Vec::new();
        for id in ["1", "2", "3", "4"] {
            let mut unit = member(id, "B", Battalion);
            unit.occupant.position = Position::OnRoute;
            members.push(unit);
        }
        members.push(member("5", "A", Battalion));
        members.push(member("6", "C", Battalion));
        let mut state = setup(members).unwrap();
        let mut fifth = order(0, &["5"], "A", &["B"]);
        fifth.entries[0].route = Route::MotorizedRoad;
        assert_eq!(
            state.apply("owner", &fifth, OK).unwrap().route_halves,
            Some(10)
        );
        let mut sixth = order(1, &["6"], "C", &["B"]);
        sixth.entries[0].route = Route::MotorizedRoad;
        reject(&mut state, &sixth, Error::Stacking(RouteBenefitDenied));
        let bypass = order(1, &["6"], "C", &["B"]);
        assert_eq!(
            state.view("owner").unwrap().check(&bypass).unwrap().points,
            6
        );
        state
            .apply("owner", &order(1, &["2"], "B", &["A"]), OK)
            .unwrap();
        sixth.expected_revision = 2;
        assert_eq!(
            state.apply("owner", &sixth, OK).unwrap().route_halves,
            Some(10)
        );
    }

    #[test]
    fn independent_company_limit_at_capacity_exempts_major_city() {
        for terrain in [Terrain::Clear, Terrain::MajorCity] {
            let mut members = vec![member("D", "B", Division), member("B", "B", Battalion)];
            if terrain == Terrain::MajorCity {
                members.push(member("S", "B", StandardBrigade));
            }
            for id in ["1", "2", "3", "4", "5", "6"] {
                members.push(member(
                    id,
                    if id == "6" { "A" } else { "B" },
                    Unit::ZeroCompanyOrBattery {
                        assigned_or_attached: false,
                    },
                ));
            }
            let hexes = ["A", "B"]
                .into_iter()
                .map(|id| Hex {
                    id: id.into(),
                    terrain,
                    site: AirSite::None,
                })
                .collect();
            let mut state = Occupancy::new("owner", hexes, members).unwrap();
            let intent = order(0, &["6"], "A", &["B"]);
            if terrain == Terrain::MajorCity {
                let usage = state.apply("owner", &intent, OK).unwrap();
                assert_eq!(
                    (usage.points, usage.independent_companies_or_batteries),
                    (8, 6)
                );
            } else {
                reject(
                    &mut state,
                    &intent,
                    Error::Stacking(stacking::Error::CompanyLimit),
                );
            }
        }
    }

    #[test]
    fn unknown_duplicate_stale_and_unsupported_inputs_are_atomic() {
        let mut state = full();
        let initial = state.current.clone();
        assert!(matches!(
            setup(vec![
                member("01", "A", Battalion),
                member("01", "B", Battalion)
            ]),
            Err(Error::InvalidSetup)
        ));
        assert!(matches!(
            setup(vec![member("01", "?", Battalion)]),
            Err(Error::InvalidSetup)
        ));
        for ids in [&[][..], &["?"][..], &["01", "01"], &["01", "02"], &["03"]] {
            reject(
                &mut state,
                &order(0, ids, "A", &["C"]),
                Error::InvalidSelection,
            );
        }
        for path in [&[][..], &["A"][..], &["B", "?"], &["B", "B"]] {
            reject(
                &mut state,
                &order(0, &["01"], "A", path),
                Error::InvalidPath,
            );
        }
        let intent = order(0, &["01"], "A", &["B", "C"]);
        assert_eq!(state.view("other"), Err(Error::WrongSeat));
        assert_eq!(state.apply("other", &intent, OK), Err(Error::WrongSeat));
        for clearance in [
            Clearance {
                geography: false,
                ..OK
            },
            Clearance {
                pricing: false,
                ..OK
            },
            Clearance {
                contact: false,
                ..OK
            },
        ] {
            assert_eq!(
                state.apply("owner", &intent, clearance),
                Err(Error::Unsupported)
            );
        }
        assert_eq!(state.current, initial);
        let mut exception = setup(vec![member("G", "A", Unit::AssignedGarrison)]).unwrap();
        reject(
            &mut exception,
            &order(0, &["G"], "A", &["B"]),
            Error::Unsupported,
        );
    }
}
