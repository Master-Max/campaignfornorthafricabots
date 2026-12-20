#[path = "../examples/opening_dumps.rs"]
mod demo;

use cna_engine::{
    setup::{
        opening_dumps::{Action, Error, Order},
        Placement, SupplySite,
    },
    Side::{self, Axis, Commonwealth},
};
use demo::{
    choose, opening_goals, practice, Goals, Host, Marker, Observation, PublicTruck, Request,
};

fn views(host: &mut Host) -> [Observation; 2] {
    [Axis, Commonwealth].map(|side| host.observe(side))
}

fn replay(host: &mut Host) {
    let history = host.history().clone();
    let mut rebuilt = Host::replay(&history).unwrap();
    assert_eq!(views(host), views(&mut rebuilt));
    assert_eq!(rebuilt.history(), &history);
}

fn reject(host: &mut Host, side: Side, request: Request, error: Error) {
    let before = views(host);
    let history = host.history().clone();
    assert_eq!(host.submit(side, request), Err(error));
    assert_eq!(views(host), before);
    assert_eq!(host.history(), &history);
}

fn run([axis, cw]: [Goals; 2]) -> Host {
    let mut host = Host::new(PublicTruck::FarEast);
    practice(&mut host, &axis, &cw).unwrap();
    assert_eq!(choose(&host.observe(Axis), &axis), None);
    assert_eq!(choose(&host.observe(Commonwealth), &cw), None);
    replay(&mut host);
    host
}

#[test]
fn private_packets_public_fronts_and_conserved_grants() {
    let mut host = run(opening_goals());
    let [axis, cw] = views(&mut host);
    assert_eq!(axis.ledger.real["Dump 1"], "C4807");
    assert_eq!(axis.ledger.real["Dump 2"], "C3015");
    assert_eq!(axis.ledger.dummies, ["C3111", "C3714"]);
    assert_eq!(cw.ledger.real["Dump I"], "C3427");
    assert_eq!(cw.ledger.dummies, ["D3115"]);
    assert_eq!(axis.opposing, cw.markers);
    assert_eq!(cw.opposing, axis.markers);
    assert_eq!(
        cw.opposing["C3015"],
        Marker {
            front: "s05-r02-c02",
            serial: "12"
        }
    );
    assert_eq!(
        axis.opposing["C3427"],
        Marker {
            front: "s08-r09-c01",
            serial: "13"
        }
    );
    assert_ne!(cw.opposing["C3111"].front, axis.opposing["C3427"].front);
    assert_eq!(
        axis.ledger.dumps["C4807"].points,
        [1200, 3500, 2000, 200].map(Some)
    );
    assert_eq!(
        axis.ledger.dumps["C4507"].points,
        [1200, 850, 100, 100].map(Some)
    );
    assert_eq!(
        cw.ledger.dumps["C4131"].points,
        [Some(450), Some(750), Some(150), None]
    );
    assert_eq!(cw.ledger.dumps["D3714"].points[2], Some(4000));
    assert_eq!(axis.ledger.separate.len(), 2);
    assert!(cw.ledger.separate.is_empty());
    for (obs, expected) in [
        (axis, [3950, 12400, 3750, 500]),
        (cw, [1950, 4500, 4650, 0]),
    ] {
        assert_eq!(obs.ledger.dummies_left, 0);
        assert!(obs
            .ledger
            .remaining_air
            .into_iter()
            .flatten()
            .all(|n| n == 0));
        // Include Tripoli and the disputed Benghazi packet once, without
        // assigning that packet to either proposed address.
        let mut total = [0; 4];
        for points in
            obs.ledger
                .dumps
                .values()
                .map(|d| d.points)
                .chain(obs.ledger.separate.iter().map(|p| {
                    assert!(matches!(
                        p.site,
                        SupplySite::Fixed(Placement::Box("Tripoli") | Placement::DisputedBenghazi)
                    ));
                    p.points
                }))
        {
            for (n, p) in total.iter_mut().zip(points) {
                *n += p.unwrap_or(0);
            }
        }
        assert_eq!(total, expected);
    }
}

#[test]
fn swapping_either_owners_contents_preserves_every_opposing_observation() {
    for (owner, start) in [(Axis, 1), (Commonwealth, 0)] {
        let original = opening_goals();
        let mut swapped = opening_goals();
        let index = usize::from(owner == Commonwealth);
        let goals = &mut swapped[index].markers;
        (goals[start].1, goals[start + 1].1) = (goals[start + 1].1, goals[start].1);
        let mut a = Host::new(PublicTruck::FarEast);
        let mut b = Host::new(PublicTruck::FarEast);
        loop {
            let left = choose(&a.observe(owner), &original[index]);
            let right = choose(&b.observe(owner), &swapped[index]);
            assert_eq!(left.is_some(), right.is_some());
            let (Some(left), Some(right)) = (left, right) else {
                break;
            };
            a.submit(owner, left).unwrap();
            b.submit(owner, right).unwrap();
            assert_eq!(a.observe(owner.other()), b.observe(owner.other()));
        }
        assert_ne!(a.observe(owner).ledger.real, b.observe(owner).ledger.real);
        assert_ne!(a.observe(owner).ledger.dumps, b.observe(owner).ledger.dumps);
        assert_eq!(a.observe(owner).markers, b.observe(owner).markers);
        replay(&mut a);
        replay(&mut b);
    }
}

#[test]
fn both_allocation_orders_use_the_live_merged_shortfall() {
    let mut snapshots = vec![];
    for air_first in [true, false] {
        let [mut axis, mut cw] = opening_goals();
        axis.markers[0] = ("C4507", [2200, 2350, 1600, 300]);
        cw.markers[0] = ("C4131", [950, 1500, 650, 0]);
        axis.air = vec![("C4507", [2200, 2350, 1600, 300])];
        cw.air = vec![("C4131", [950, 1500, 650, 0])];
        axis.air_first = air_first;
        cw.air_first = air_first;
        let mut host = run([axis, cw]);
        for (_, first) in host.history().accepted.iter().take(2) {
            assert_eq!(matches!(first.order.action, Action::Air(_)), air_first);
        }
        let [a, c] = views(&mut host);
        assert_eq!(
            a.ledger.dumps["C4507"].points,
            [2200, 2350, 1600, 300].map(Some)
        );
        assert_eq!(
            c.ledger.dumps["C4131"].points,
            [Some(950), Some(1500), Some(650), None]
        );
        snapshots.push([a, c]);
    }
    assert_eq!(snapshots[0], snapshots[1]);

    let [mut axis, mut cw] = opening_goals();
    axis.markers[0] = ("C4507", [2200, 2350, 1600, 300]);
    axis.air = vec![("C4507", [1200, 1800, 1510, 210]), ("B5504", [u16::MAX; 4])];
    cw.markers[0] = ("C4131", [950, 1500, 650, 0]);
    cw.air = vec![("C4131", [750, 1250, 640, 0]), ("D3416", [u16::MAX; 4])];
    let mut host = run([axis, cw]);
    let [a, c] = views(&mut host);
    assert_eq!(
        a.ledger.dumps["C4507"].points,
        [1200, 1800, 1510, 210].map(Some)
    );
    assert_eq!(
        a.ledger.dumps["B5504"].points,
        [1000, 550, 90, 90].map(Some)
    );
    assert_eq!(
        c.ledger.dumps["C4131"].points,
        [Some(750), Some(1250), Some(640), None]
    );
    assert_eq!(
        c.ledger.dumps["D3416"].points,
        [Some(200), Some(250), Some(10), None]
    );
}

#[test]
fn choose_smallest_useful_packet_skip_excess_stores_and_avoid_the_public_truck() {
    let [mut axis, mut cw] = opening_goals();
    axis.markers = vec![
        ("C3015", [u16::MAX; 4]),
        ("C4017", [0; 4]),
        ("C4507", [0; 4]),
        ("C3111", [0; 4]),
        ("C3714", [0; 4]),
    ];
    cw.markers = vec![("D3714", [u16::MAX; 4]), ("D3115", [1; 4])];
    cw.air = vec![("D3714", [1000, 3000, 5000, 0])];
    for truck in [PublicTruck::FarEast, PublicTruck::Sollum] {
        let mut host = Host::new(truck);
        practice(&mut host, &axis, &cw).unwrap();
        let [a, c] = views(&mut host);
        assert_eq!(a.ledger.real["Dump 2"], "C3015");
        assert!(!a.ledger.real.contains_key("Dump 1"));
        assert!(!a.ledger.dummies.contains(&"C4507"));
        assert_eq!(
            a.ledger.dummies.contains(&"C4017"),
            truck == PublicTruck::FarEast
        );
        assert_eq!(
            a.ledger.dummies.contains(&"C3714"),
            truck == PublicTruck::Sollum
        );
        assert_eq!(c.ledger.real["Dump I"], "D3115");
        assert_eq!(c.ledger.dumps["D3714"].points[2], Some(4000));
        assert_eq!(
            c.ledger.remaining_air,
            [Some(200), Some(250), Some(50), None]
        );
        assert!(choose(&a, &axis).is_none());
        replay(&mut host);
    }
}

#[test]
fn unauthenticated_bindings_and_engine_refusals_are_atomic_and_rechecked_on_replay() {
    let [mut axis, cw] = opening_goals();
    let mut host = Host::new(PublicTruck::FarEast);
    let first = choose(&host.observe(Axis), &axis).unwrap();
    let enemy = choose(&host.observe(Commonwealth), &cw).unwrap();
    reject(&mut host, Commonwealth, first.clone(), Error::Unavailable);
    for marker in [
        None,
        enemy.marker,
        Some(Marker {
            front: "s05-r02-c01",
            serial: "12",
        }),
        Some(Marker {
            front: "s05-r02-c02",
            serial: "11",
        }),
    ] {
        reject(
            &mut host,
            Axis,
            Request {
                marker,
                ..first.clone()
            },
            Error::Unavailable,
        );
    }
    let mut stale = first.clone();
    stale.order.revision += 1;
    reject(&mut host, Axis, stale, Error::Stale);
    axis.markers.remove(0);
    let small = choose(&host.observe(Axis), &axis).unwrap();
    let mut overflow = small.clone();
    overflow.order.action = Action::Real("Dump 1".into());
    reject(&mut host, Axis, overflow, Error::Capacity);
    host.submit(Axis, small.clone()).unwrap();
    let mut reuse = small;
    reuse.order.revision = 1;
    reuse.order.action = Action::Dummy;
    reject(&mut host, Axis, reuse, Error::Unavailable);
    let air = choose(&host.observe(Axis), &axis).unwrap();
    assert!(air.marker.is_none());
    reject(
        &mut host,
        Axis,
        Request {
            marker: first.marker,
            ..air.clone()
        },
        Error::Unavailable,
    );
    host.submit(Axis, air).unwrap();
    replay(&mut host);
    let mut forged = host.history().clone();
    forged.accepted[0].1.marker = first.marker;
    assert!(matches!(Host::replay(&forged), Err(Error::Unavailable)));

    let mut blocked = Host::new(PublicTruck::Sollum);
    axis.markers = vec![("C4017", [0; 4])];
    axis.air.clear();
    assert_eq!(choose(&blocked.observe(Axis), &axis), None);
    // Explicit negative fixture, never a policy probe.
    reject(
        &mut blocked,
        Axis,
        Request {
            order: Order {
                revision: 0,
                hex: "C4017".into(),
                action: Action::Dummy,
            },
            marker: Some(Marker {
                front: "s05-r02-c06",
                serial: "16",
            }),
        },
        Error::Unavailable,
    );
}
