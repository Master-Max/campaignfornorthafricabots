//! One A10 battalion, one order, static friendly occupancy, normal weather.
//! One eligible non-HQ tank TOE out of two is not a shell (§9.26). The host
//! assumes no enemy, roads or other movers. Listed cells have independent
//! friendly occupants within their initial limits and are the only objectives.
//! Other cells are empty. The order ends the friendly segment.
//! This omits moving stacks, attachments, special terrain and retreats.
//! Extracted §9.4 (p. 97) and §9.28 (data/rules/land.md#rule-9-28),
//! engine/fixtures/{stacking-supply,movement-stop,commonwealth-tanks}.md.
#[allow(dead_code)] // Share the approved patch setup and planner, not its demo runner.
#[path = "route_patch.rs"]
mod patch;

use cna_bots::{movement::routing::choose, stop_status::StopStatus, Intent, Observation};
use cna_engine::{
    orders::{OrderError, RecoveryError, Request, Session},
    protocol::{Move, Reject, RepairEntry, StopReceipt, MAX_PATH_HEXES},
    referee::{StopScenario, TankProfile},
    stacking::{self, AirSite, Occupant, Position, Route, Terrain, Timing, Unit},
};

pub use patch::OWNER;
use std::collections::BTreeMap;

/// Only the bot searches. Try visible objectives in preference order, with
/// public patch neighbor order breaking path ties. Never take a partial route.
fn prefer(
    view: Observation<'_>,
    patch: &patch::PublicPatch,
    friendly_points: &BTreeMap<&str, u32>,
    goals: &[&str],
) -> Intent<'static> {
    for goal in goals {
        // §8.37 Clear cap 6, moving battalion 1. This estimate is private
        // to the practice seat and does not authorize the order.
        if !matches!(friendly_points.get(goal), Some(0..=5)) {
            continue;
        }
        let intent = choose(view, &patch.graph, &patch.totals, goal);
        if matches!(&intent, Intent::Move { path, .. } if path.last() == Some(goal)) {
            return intent;
        }
    }
    Intent::Abstain
}

type Destinations = BTreeMap<&'static str, Vec<Occupant>>;

pub struct Host {
    setup: StopScenario,
    session: Session,
    patch: patch::PublicPatch,
    destinations: Destinations,
    friendly_points: BTreeMap<&'static str, u32>,
}

fn allowed(destinations: &Destinations, path: &[&str]) -> bool {
    let Some((goal, through)) = path.split_last() else {
        return false;
    };
    let fits = |occupants: &[Occupant], timing| {
        stacking::check(
            Terrain::Clear,
            AirSite::None,
            timing,
            Route::NoClaim,
            occupants,
        )
        .is_ok()
    };
    // §9.32 permits transit through ordinary over-limit friendly ground.
    // A stop still must fit and be one of this exercise’s objectives.
    destinations
        .get(goal)
        .is_some_and(|units| fits(units, Timing::FriendlySegmentEnd))
        && through.iter().skip(1).all(|hex| {
            destinations
                .get(hex)
                .is_none_or(|units| fits(units, Timing::FriendlyTransit))
        })
}

impl Host {
    pub fn new(
        origin: &str,
        targets: &[(&'static str, &[Unit])],
        half_cp: u32,
        fuel: u32,
        dice: [u8; 2],
    ) -> Self {
        let (setup, patch) = patch::setup(TankProfile::A10Cruiser, origin, half_cp, fuel, dice);
        let setup = setup.with_marker_id("016").unwrap();
        let mut destinations = Destinations::new();
        let mut friendly_points = BTreeMap::new();
        for &(hex, friends) in targets {
            // Static, owner-visible stacking values from §9.4 and §9.28.
            // No paths, legality checks, enemies or host rolls in this projection.
            let points = friends
                .iter()
                .map(|unit| match unit {
                    Unit::Division => 5,
                    Unit::Battalion | Unit::BrigadeShell | Unit::BattleGroupShell => 1,
                    Unit::BattalionShell { assigned: false } => 0,
                    _ => panic!("unsupported friendly class in fixture"),
                })
                .sum();
            friendly_points.insert(hex, points);
            let units = friends
                .iter()
                .copied()
                .chain([Unit::Battalion])
                .map(|unit| Occupant {
                    unit,
                    position: Position::OffRoute,
                })
                .collect();
            assert!(
                destinations.insert(hex, units).is_none(),
                "duplicate host destination"
            );
        }
        Self {
            session: Session::new(setup.clone()),
            setup,
            patch,
            destinations,
            friendly_points,
        }
    }

    pub fn plan(&mut self, actor: &str, goals: &[&str]) -> Result<Intent<'static>, Reject> {
        let view = self.session.seat(actor)?.view()?.movement;
        Ok(prefer(
            Observation {
                revision: view.revision,
                hex: &view.hex,
                remaining_half_cp: view.remaining_half_cp,
                onboard_fuel: view.onboard_fuel,
                segment_closed: view.segment_closed,
            },
            &self.patch,
            &self.friendly_points,
            goals,
        ))
    }

    pub fn submit(
        &mut self,
        actor: &str,
        id: &str,
        intent: &Intent<'_>,
    ) -> Result<Option<StopReceipt>, OrderError> {
        let mut seat = self.session.seat(actor).map_err(OrderError::Rejected)?;
        let Intent::Move {
            expected_revision,
            path,
        } = intent
        else {
            return Ok(None);
        };
        // Recheck the same immutable snapshot on retries. The authenticated
        // engine seat validates every edge and recomputes the bill on commit.
        if path.len() > MAX_PATH_HEXES || !allowed(&self.destinations, path) {
            return Err(OrderError::Rejected(Reject::InvalidPath));
        }
        seat.submit(Request {
            id,
            intent: Move {
                expected_revision: *expected_revision,
                path,
            },
        })
        .map(Some)
    }

    pub fn observe(&mut self, actor: &str) -> Result<(StopStatus, Option<RepairEntry>), Reject> {
        let seat = self.session.seat(actor)?;
        let view = seat.view()?;
        let status = StopStatus {
            usable_half_cp: view.usable_half_cp(),
            remaining_half_cp: view.movement.remaining_half_cp,
            mobile: view.tank.mobile,
            broken: view.tank.broken,
            segment_closed: view.movement.segment_closed,
            hex: view.movement.hex,
        };
        Ok((status, seat.repair()?))
    }

    pub fn recover(&mut self) -> Result<(), RecoveryError> {
        let checkpoint = self.session.checkpoint();
        let journal = self.session.history();
        self.session = Session::recover(self.setup.clone(), &checkpoint, &journal)?;
        Ok(())
    }

    // Host-side assertion only. No journal or dice in the policy interface.
    pub fn counts(&self) -> (usize, usize) {
        let history = self.session.history();
        (
            history.len(),
            history.iter().map(|e| usize::from(e.stop.draw_count)).sum(),
        )
    }
}

pub fn main() {
    let goals = ["B1324", "B1121"];
    for (label, friends, fuel) in [
        ("available", &[Unit::Division][..], 6),
        ("full", &[Unit::Division, Unit::BrigadeShell][..], 6),
        ("limited fuel", &[Unit::Division][..], 2),
    ] {
        let targets = [(goals[0], friends), (goals[1], &[][..])];
        let mut host = Host::new("B1119", &targets, 30, fuel, [5, 4]);
        let intent = host.plan(OWNER, &goals).unwrap();
        let receipt = host.submit(OWNER, "001", &intent).unwrap().unwrap();
        host.recover().unwrap();
        assert_eq!(host.submit(OWNER, "001", &intent).unwrap(), Some(receipt));
        assert_eq!(host.counts(), (1, 1));
        let (status, repair) = host.observe(OWNER).unwrap();
        println!("{label} · owner after recovery · {intent:?} · {status:?} · {repair:?}");
    }
}
