//! Independent cases in fixtures/opening-stack.md. OK stands for external
//! host clearance of an individual order, not evidence of movement authority.
use super::*;
use crate::{
    occupancy::Occupancy,
    stacking::Error::{DisputedTerrain, RouteBenefitDenied, TerrainLimit},
    Side::{Axis, Commonwealth},
};
use Approach::{Bypass, Track};
use Traffic::{FootOnly, IncludesVehicles};

const RNF: &str = "s07-r06-c15";
const RHA: &str = "s07-r04-c08";
const OK: Clearance = Clearance {
    geography: true,
    pricing: true,
    contact: true,
};

fn order(revision: u64, front: &str, approach: Approach) -> Order {
    Order {
        expected_revision: revision,
        front: front.into(),
        approach,
    }
}

fn blockers(track: usize, off: usize) -> Vec<Member> {
    (0..track + off)
        .map(|n| Member {
            id: format!("friendly-{n}"),
            hex: TO.into(),
            occupant: Occupant {
                unit: Unit::Battalion,
                position: if n < track {
                    Position::OnRoute
                } else {
                    Position::OffRoute
                },
            },
        })
        .collect()
}

fn reject(state: &mut Opening, order: Order, traffic: Traffic, err: Error) {
    let before = state.current.clone();
    let journal = state.journal().to_vec();
    assert_eq!(state.apply(Commonwealth, order, traffic, OK), Err(err));
    assert_eq!(state.current, before);
    assert_eq!(state.journal(), journal);
}

#[test]
fn only_the_printed_pair_can_depart_without_deciding_the_village_limit() {
    let setup = Setup::opening().unwrap();
    let mut state = Opening::new(&setup, vec![]).unwrap();
    let start = state.view(Commonwealth).unwrap().clone();
    assert_eq!(start.members.len(), 2);
    for (id, unit) in [(RNF, Unit::Battalion), (RHA, Unit::Artillery)] {
        assert!(start
            .members
            .iter()
            .any(|m| m.id == id && m.hex == FROM && m.occupant.unit == unit));
    }
    assert_eq!(start.hexes[0].terrain, Terrain::VillageBirOasis);
    assert!(matches!(
        Occupancy::new("owner", start.hexes.clone(), start.members.clone()),
        Err(Error::Stacking(DisputedTerrain))
    ));
    let first = order(0, RNF, Track);
    let preview = state
        .preview(Commonwealth, &first, IncludesVehicles)
        .unwrap();
    assert_eq!(state.current, start);
    assert!(state.journal().is_empty());
    assert_eq!(
        state.apply(Commonwealth, first.clone(), IncludesVehicles, OK),
        Ok(preview.clone())
    );
    assert_eq!(
        preview.base,
        EntryCost {
            half_cp: 2,
            half_bp: 4
        }
    );
    assert_eq!(preview.destination.points, 1);
    let mut expected = start;
    expected.revision = 1;
    expected
        .members
        .iter_mut()
        .find(|m| m.id == RNF)
        .unwrap()
        .hex = TO.into();
    assert_eq!(state.current, expected);
    reject(&mut state, first, IncludesVehicles, Error::StaleRevision);
    reject(
        &mut state,
        order(1, RNF, Bypass),
        IncludesVehicles,
        Error::InvalidSelection,
    );
    let second = state
        .apply(Commonwealth, order(1, RHA, Track), IncludesVehicles, OK)
        .unwrap();
    expected.revision = 2;
    expected
        .members
        .iter_mut()
        .find(|m| m.id == RHA)
        .unwrap()
        .hex = TO.into();
    assert_eq!(state.current, expected);
    assert_eq!(second.destination.points, 2);
    assert_eq!(second.destination.route_halves, Some(4));
    let replay = Opening::replay(&setup, vec![], state.journal(), 2).unwrap();
    assert_eq!(replay.current, expected);
    assert_eq!(replay.journal(), state.journal());
    assert!(Opening::replay(&setup, vec![], &state.journal()[..1], 2).is_err());
    let mut changed = state.journal().to_vec();
    changed[1].receipt.base.half_cp += 1;
    assert!(Opening::replay(&setup, vec![], &changed, 2).is_err());
}

#[test]
fn foot_stop_blocks_later_guns_until_an_explicit_clear_bypass() {
    let setup = Setup::opening().unwrap();
    let mut state = Opening::new(&setup, blockers(4, 0)).unwrap();
    let foot = state
        .apply(Commonwealth, order(0, RNF, Track), FootOnly, OK)
        .unwrap();
    assert_eq!(foot.base.half_cp, 2);
    assert_eq!(foot.destination.points, 5);
    reject(
        &mut state,
        order(1, RHA, Track),
        IncludesVehicles,
        Error::Stacking(RouteBenefitDenied),
    );
    let stop = state
        .apply(Commonwealth, order(1, RHA, Bypass), IncludesVehicles, OK)
        .unwrap();
    assert_eq!(
        stop.base,
        EntryCost {
            half_cp: 4,
            half_bp: 8
        }
    );
    assert_eq!(stop.destination.points, 6);
    assert_eq!(stop.destination.route_halves, None);
    for (id, position) in [(RNF, Position::OnRoute), (RHA, Position::OffRoute)] {
        assert!(stop
            .after
            .members
            .iter()
            .any(|m| m.id == id && m.hex == TO && m.occupant.position == position));
    }
    let replay = Opening::replay(&setup, blockers(4, 0), state.journal(), 2).unwrap();
    assert_eq!(replay.current, state.current);
    assert!(Opening::replay(&setup, blockers(3, 0), state.journal(), 2).is_err());
}

#[test]
fn vehicle_claim_uses_five_track_points_and_stop_uses_six_ground_points() {
    let setup = Setup::opening().unwrap();
    let mut state = Opening::new(&setup, blockers(4, 1)).unwrap();
    let guns = state
        .apply(Commonwealth, order(0, RHA, Track), IncludesVehicles, OK)
        .unwrap();
    assert_eq!(guns.destination.points, 6);
    assert_eq!(guns.destination.route_halves, Some(10));
    assert_eq!(guns.base.half_cp, 2);
    assert!(guns
        .after
        .members
        .iter()
        .any(|m| m.id == RNF && m.hex == FROM));
    reject(
        &mut state,
        order(1, RNF, Bypass),
        FootOnly,
        Error::Stacking(TerrainLimit),
    );
    let mut full = Opening::new(&setup, blockers(0, 6)).unwrap();
    for approach in [Track, Bypass] {
        reject(
            &mut full,
            order(0, RHA, approach),
            IncludesVehicles,
            Error::Stacking(TerrainLimit),
        );
    }
    let mut track = Opening::new(&setup, blockers(5, 0)).unwrap();
    reject(
        &mut track,
        order(0, RNF, Track),
        IncludesVehicles,
        Error::Stacking(RouteBenefitDenied),
    );
    assert_eq!(
        track
            .apply(Commonwealth, order(0, RNF, Track), FootOnly, OK)
            .unwrap()
            .destination
            .points,
        6
    );
}

#[test]
fn convoy_fraction_consumes_only_track_space() {
    let setup = Setup::opening().unwrap();
    for (trucks, halves) in [(5, Some(9)), (6, Some(10)), (11, None)] {
        let mut traffic = blockers(4, 0);
        traffic[0].occupant.unit = Unit::Convoy(trucks);
        let mut state = Opening::new(&setup, traffic).unwrap();
        let guns = order(0, RHA, Track);
        if halves.is_none() {
            reject(
                &mut state,
                guns,
                IncludesVehicles,
                Error::Stacking(RouteBenefitDenied),
            );
        } else {
            let usage = state
                .apply(Commonwealth, guns, IncludesVehicles, OK)
                .unwrap()
                .destination;
            assert_eq!((usage.route_halves, usage.points), (halves, 4));
        }
    }
}

#[test]
fn owner_gate_precedes_private_validation_and_denials_leave_no_record() {
    let setup = Setup::opening().unwrap();
    let mut state = Opening::new(&setup, blockers(1, 0)).unwrap();
    let initial = state.current.clone();
    let invalid = order(77, "unknown", Track);
    assert_eq!(state.view(Axis), Err(Error::WrongSeat));
    assert_eq!(
        state.preview(Axis, &invalid, FootOnly),
        Err(Error::WrongSeat)
    );
    assert_eq!(
        state.apply(Axis, invalid, FootOnly, OK),
        Err(Error::WrongSeat)
    );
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
            state.apply(
                Commonwealth,
                order(0, RHA, Track),
                IncludesVehicles,
                clearance
            ),
            Err(Error::Unsupported)
        );
    }
    assert_eq!(state.current, initial);
    assert!(state.journal().is_empty());
    reject(
        &mut state,
        order(0, RHA, Track),
        FootOnly,
        Error::Unsupported,
    );
    for id in ["unknown", "friendly-0", "s01-r01-c01"] {
        reject(
            &mut state,
            order(0, id, Track),
            IncludesVehicles,
            Error::InvalidSelection,
        );
    }
}

#[test]
fn host_cannot_add_an_origin_blocker_reuse_a_front_or_seed_overstacking() {
    let setup = Setup::opening().unwrap();
    let mut extra = blockers(1, 0);
    extra[0].hex = FROM.into();
    assert!(matches!(
        Opening::new(&setup, extra),
        Err(Error::InvalidSetup)
    ));
    let mut duplicate = blockers(1, 0);
    duplicate[0].id = RHA.into();
    assert!(matches!(
        Opening::new(&setup, duplicate),
        Err(Error::InvalidSetup)
    ));
    assert!(matches!(
        Opening::new(&setup, blockers(4, 3)),
        Err(Error::Stacking(TerrainLimit))
    ));
}
