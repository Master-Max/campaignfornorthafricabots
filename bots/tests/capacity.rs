//! Independent single-window logistics-costs.md P1–2 and C1–2/C4 exercises.
#[path = "../examples/capacity.rs"]
mod demo;

use cna_bots::capacity::{Cargo, Shipment::*};
use cna_engine::{
    airfields::{AirSeat, Allocate, Error, Facility::*, Period, Readiness},
    ports::{Direction, Port, PortStage, Supplies},
    Side::{Axis, Commonwealth},
};
use demo::{benghazi, roster, service, Harbor, FIELD, OWNER};

#[test]
fn mixed_imports_share_capacity_with_exports_and_replay() {
    let mut port = benghazi(9);
    let mut replay = port;
    let trace = port.run();
    assert_eq!(trace, benghazi(9).run());
    assert_eq!(trace.len(), 3);
    assert_eq!(
        trace[0].1,
        Some(Unload(Cargo {
            ammo: 200,
            stores: 32,
            fuel: 4,
            water: 3
        }))
    );
    assert_eq!(trace[1].0.remaining_24ths, 24);
    assert_eq!(trace[1].1, Some(LoadFuel(8)));
    assert_eq!(trace[2].0.remaining_24ths, 0);
    assert_eq!(trace[2].1, None);
    for (view, order) in trace {
        assert_eq!(replay.view(Commonwealth), Some(view));
        if let Some(order) = order {
            replay.submit(Commonwealth, order).unwrap();
        }
    }
    assert_eq!(port, replay);
    assert_eq!(port.inbound, Supplies::default());
    assert_eq!(
        port.shore,
        Supplies {
            ammo: 200,
            stores: 32,
            fuel: 5,
            water: 3
        }
    );
    assert_eq!(
        port.outbound,
        Supplies {
            fuel: 8,
            ..Default::default()
        }
    );
    let scarce = benghazi(3).run();
    assert_eq!(scarce[1].1, Some(LoadFuel(3)));
    assert_eq!(scarce[2].0.remaining_24ths, 15);
    assert_eq!(scarce[2].1, None);
}

#[test]
fn personnel_changes_the_manifest_and_excess_stays_aboard() {
    for (port, level, points, expected) in [
        (Port::Tobruk, 5, None, 1700),
        (Port::Tobruk, 5, Some(1), 1530),
        (Port::Bardia, 1, Some(0), 400),
    ] {
        let mut stage = PortStage::new(port, level).unwrap();
        if let Some(points) = points {
            stage.personnel(Direction::Unload, points).unwrap();
        }
        let mut host = Harbor::new(
            stage,
            Supplies {
                stores: 1800,
                ..Default::default()
            },
            0,
        );
        let trace = host.run();
        assert_eq!(
            trace[0].1,
            Some(Unload(Cargo {
                stores: expected,
                ..Default::default()
            }))
        );
        assert_eq!(trace[1].1, None);
        assert_eq!(
            (host.shore.stores, host.inbound.stores),
            (expected, 1800 - expected)
        );
    }
}

#[test]
fn private_port_and_excess_rejections_are_atomic() {
    let mut port = benghazi(9);
    let before = port;
    assert_eq!(port.view(Axis), None);
    assert_eq!(port.submit(Axis, LoadFuel(1)), Err("unauthorized"));
    assert!(port.submit(Commonwealth, LoadFuel(10)).is_err());
    assert_eq!(port, before);
    port.run();
    let full = port;
    assert_eq!(
        port.submit(Commonwealth, LoadFuel(1)),
        Err("handling rejected")
    );
    assert_eq!(port, full);
}

#[test]
fn damaged_field_prioritizes_regular_need_then_reserves_and_replays() {
    let units = roster(&[(1, 0), (9, 3), (4, 1), (8, 0), (6, 0), (6, 1)]);
    let field = Airfield { level: 3 };
    let (state, trace) = service(field, units.clone()).unwrap();
    assert_eq!(
        service(field, units.clone()).unwrap(),
        (state.clone(), trace.clone())
    );
    assert_eq!(
        trace
            .iter()
            .map(|(_, o)| o.as_ref().map(|a| a.sgsu.as_str()))
            .collect::<Vec<_>>(),
        [Some("S1"), Some("S3"), Some("S5"), None]
    );
    assert_eq!(trace[3].0.free_levels, 0);
    let mut replay = Readiness::new(
        FIELD.into(),
        OWNER,
        field,
        Period::From1940ThroughJune1941,
        units.clone(),
    )
    .unwrap();
    for (_, order) in &trace {
        if let Some(order) = order {
            replay.allocate(OWNER, order).unwrap();
        }
    }
    assert_eq!(replay, state);
    let ids = state.allocations(OWNER).unwrap();
    assert_eq!(ids.len(), 12 + 8 + 7);
    for (i, s) in units.iter().enumerate() {
        for p in &s.planes {
            assert_eq!(ids.contains(&p.id), [1, 3, 5].contains(&i));
        }
    }
    let (_, small) = service(Airfield { level: 1 }, units).unwrap();
    assert_eq!(small[1].1, None);
    let (_, changed) = service(field, roster(&[(9, 3), (2, 1), (9, 3)])).unwrap();
    assert_eq!(changed[0].1.as_ref().unwrap().sgsu, "S0");
}

#[test]
fn no_ground_crew_destroyed_field_and_strip_stop_without_probing() {
    for (facility, units) in [
        (Airfield { level: 6 }, vec![]),
        (Airfield { level: 0 }, roster(&[(1, 0)])),
    ] {
        let (state, trace) = service(facility, units).unwrap();
        assert_eq!(trace.len(), 1);
        assert!(trace[0].1.is_none());
        assert!(state.allocations(OWNER).unwrap().is_empty());
    }
    let (strip, trace) = service(LandingStrip { intact: true }, roster(&[(9, 3)])).unwrap();
    assert_eq!(strip.allocations(OWNER).unwrap().len(), 12);
    assert_eq!(trace[1].1, None);
}

#[test]
fn unauthorized_or_excess_work_never_changes_allocations() {
    let (mut state, _) = service(Airfield { level: 1 }, roster(&[(2, 0), (1, 0)])).unwrap();
    let before = state.clone();
    let order = Allocate {
        facility: FIELD.into(),
        sgsu: "S1".into(),
        planes: vec!["S1-0".into()],
    };
    assert_eq!(
        state.allocations(AirSeat::Commonwealth),
        Err(Error::Unauthorized)
    );
    assert_eq!(
        state.allocate(AirSeat::Commonwealth, &order),
        Err(Error::Unauthorized)
    );
    assert_eq!(state.allocate(OWNER, &order), Err(Error::NoCapacity));
    assert_eq!(state, before);
    assert_eq!(
        service(UpgradingStrip, vec![]),
        Err(Error::UnavailableDuringUpgrade)
    );
    assert_eq!(
        service(LandingStrip { intact: true }, roster(&[(1, 0), (1, 0)])),
        Err(Error::UnsupportedStripOccupancy)
    );
    assert_eq!(
        service(Airfield { level: 6 }, roster(&[(9, 4)])),
        Err(Error::ReserveLimit)
    );
}

#[test]
fn stops_with_stock_when_no_whole_point_fits() {
    let mut port = Harbor::new(
        PortStage::new(Port::Bardia, 1).unwrap(),
        Supplies {
            stores: 399,
            fuel: 7,
            water: 1,
            ammo: 0,
        },
        0,
    );
    let trace = port.run();
    assert_eq!(trace.len(), 2);
    assert_eq!(trace[1].0.remaining_24ths, 3);
    assert_eq!(trace[1].1, None);
    assert_eq!(port.inbound.water, 1);
    assert_eq!(port.shore.water, 0);
}
