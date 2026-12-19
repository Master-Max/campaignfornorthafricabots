//! Cross-check the provisional §64.3 opening against campaign geometry.
//! §§60.31 and 60.41 establish positions, not a complete occupancy ledger.
//! Use the extracted map (data/semantic/hexes.jsonl, sheet C, p. 190).
use cna_engine::{
    board::{CampaignBoard, Direction, Grid},
    geography::{EntryCost, Features, Fill, Geography, Status},
    roster::Roster,
    route::Board,
    Side::{Axis, Commonwealth},
};
use std::collections::BTreeMap;

#[test]
fn deployed_records_resolve_to_six_physical_centers_without_losing_shared_stacks() {
    let opening = Roster::opening().unwrap();
    let atlas = CampaignBoard::atlas();
    // Each tuple counts represented counters, then all deployed records at
    // that center. Two attached tanks and two independent units at Halfaya
    // exercise opposite mistakes when grouping by location.
    let mut footprint = BTreeMap::new();
    let mut pending = Vec::new();
    for side in [Axis, Commonwealth] {
        let seat = opening.seat(side);
        for unit in seat.owned() {
            let Some(address) = unit.hex else {
                pending.push((unit.id, unit.arrives));
                continue;
            };
            let center = atlas.resolve(address).unwrap();
            assert_eq!(center.grid, Grid::Mainland);
            let counts = footprint.entry(center.id).or_insert((0, 0));
            counts.1 += 1;
            if let Some(host) = unit.attached_to {
                let parent = seat.select(&[host]).unwrap()[0];
                assert_eq!(atlas.resolve(parent.hex.unwrap()).unwrap().id, center.id);
            }
        }
        for counter in seat.represented() {
            let center = atlas.resolve(counter.hex.unwrap()).unwrap();
            footprint.get_mut(center.id).unwrap().0 += 1;
        }
    }
    assert_eq!(pending, [("s01-r08-c10", "3/10")]);
    assert_eq!(
        footprint,
        BTreeMap::from([
            ("C3020", (1, 1)),
            ("C3520", (1, 1)),
            ("C3721", (1, 1)),
            ("C3918", (1, 2)),
            ("C3922", (2, 2)),
            ("C4120", (1, 2)),
        ])
    );
}

#[test]
fn opening_counters_link_to_neighbors_with_only_evidenced_base_costs() {
    use Direction::{E, NE, NW, SE, SW, W};
    let opening = Roster::opening().unwrap();
    let atlas = CampaignBoard::atlas();
    let patch = Board::route_patch();
    let geography = Geography::atlas();
    // §60.31 also places Aresca at C3919 and 1 Libyan at C4020.
    // The p. 73 location summary distinguishes Fort Maddalena, Bir
    // Scheferzen, both Halfaya Pass centers and Sollum. Directions are
    // atlas facts, independent of whether the side is traversable.
    for (side, id, origin, direction, neighbor) in [
        (Axis, "s01-r10-c04", "C3918", E, "C3919"),
        (Axis, "s01-r01-c17", "C4120", SE, "C4020"),
        (Commonwealth, "s07-r04-c07", "C3020", W, "C3019"),
        (Commonwealth, "s07-r04-c03", "C3520", SW, "C3419"),
        (Commonwealth, "s07-r04-c08", "C3721", NE, "C3821"),
        (Commonwealth, "s07-r04-c05", "C3922", SW, "C3821"),
        (Commonwealth, "s07-r04-c09", "C3922", NW, "C4021"),
    ] {
        let seat = opening.seat(side);
        let unit = seat.select(&[id]).unwrap()[0];
        let center = atlas.resolve(unit.hex.unwrap()).unwrap();
        assert_eq!(center.id, origin, "{id}");
        let linked = atlas
            .neighbors(center.id)
            .unwrap()
            .find(|(d, _)| *d == direction)
            .map(|(_, cell)| cell.id);
        assert_eq!(linked, Some(neighbor), "{id} at {origin}");
        assert_eq!(atlas.adjacent(neighbor, origin), Ok(true));
        assert_eq!(patch.edge_cost(origin, neighbor), None);
        let price = match (origin, neighbor) {
            ("C3918", "C3919") => Some(EntryCost {
                half_cp: 4,
                half_bp: 8,
            }),
            ("C4120", "C4020") => Some(EntryCost {
                half_cp: 1,
                half_bp: 1,
            }),
            ("C3721", "C3821") => Some(EntryCost {
                half_cp: 2,
                half_bp: 4,
            }),
            _ => None,
        };
        assert_eq!(geography.motorized_cost(origin, neighbor), Ok(price));
        assert_eq!(geography.motorized_cost(neighbor, origin), Ok(price));
    }
    // The 3 RHA position touches only one of the two Halfaya centers.
    assert_eq!(atlas.adjacent("C3721", "C3922"), Ok(false));
}

#[test]
fn halfaya_deployment_is_precise_even_though_the_pass_is_one_named_place() {
    let roster = Roster::opening().unwrap();
    let commonwealth = roster.seat(Commonwealth);
    let map = Geography::atlas();
    let deployed = commonwealth
        .select(&["s07-r04-c05", "s07-r04-c09"])
        .unwrap();
    let east = map.hex("C3922").unwrap();
    let west = map.hex("C3821").unwrap();
    assert_eq!(east.place, Some("Halfaya Pass"));
    assert_eq!(west.place, east.place);
    assert_ne!(east.cell.id, west.cell.id);
    for unit in deployed {
        assert_eq!(map.hex(unit.hex.unwrap()).unwrap().cell.id, east.cell.id);
    }
    // Neither the observed shoreline nor §60.41 placement establishes a pass price.
    assert_eq!(east.fill, Fill::Observed("coast"));
    let Features::Assessed(reading) = map.side(east.cell.id, west.cell.id).unwrap() else {
        panic!("expected paired Halfaya side evidence")
    };
    assert_eq!(reading.high_side, Some(west.cell.id));
    assert!(reading.uncertain);
    for kind in ["slope", "track"] {
        assert!(reading.marks.contains(&kind));
        assert!(reading
            .prior
            .iter()
            .any(|mark| mark.kind == kind && mark.status == Status::Candidate));
    }
}

#[test]
fn larger_opening_adds_units_but_only_one_first_line_pool_at_halfaya() {
    use cna_engine::setup::{Placement, Setup};
    use std::collections::BTreeSet;

    let opening = Roster::opening().unwrap();
    let setup = Setup::opening().unwrap();
    let owner = setup.seat(Commonwealth);
    let center = Geography::atlas().hex("C3922").unwrap().cell.id;
    let sample: BTreeSet<_> = opening
        .seat(Commonwealth)
        .represented()
        .filter(|unit| unit.hex == Some(center))
        .map(|unit| unit.id)
        .collect();
    let deployed: BTreeSet<_> = owner
        .owned()
        .filter(|unit| unit.placement == Placement::Hex(center))
        .map(|unit| unit.front().unwrap())
        .collect();
    // §60.41 also locates the 3rd Coldstream Guards and 7th Medium
    // Artillery here. A smaller selection is no proof of unoccupied space.
    assert!(sample.is_subset(&deployed));
    assert_eq!(
        deployed.difference(&sample).copied().collect::<Vec<_>>(),
        ["s07-r05-c19", "s07-r08-c16"]
    );
    let pools: Vec<_> = owner
        .first_line()
        .filter(|pool| pool.location == Placement::Hex(center))
        .map(|pool| (pool.light, pool.medium, pool.heavy))
        .collect();
    assert_eq!(pools, [(0, 15, 5)]);
}

#[test]
fn italian_organization_and_arrival_do_not_supply_opening_hexes() {
    use cna_engine::board::LookupError;
    use cna_engine::setup::{Placement, Setup};

    let opening = Roster::opening().unwrap();
    let setup = Setup::opening().unwrap();
    let owner = setup.seat(Axis);
    // §60.31 deploys Aresca separately from its temporarily attached tanks.
    let regiment = owner.find("s02-r05-c10").unwrap();
    assert_eq!(regiment.placement, Placement::Hex("C3919"));
    let sample = opening.seat(Axis);
    let tanks: Vec<_> = sample
        .owned()
        .filter(|u| u.regiment == Some("Aresca"))
        .collect();
    assert_eq!(tanks.len(), 2);
    for tank in tanks {
        let placed = owner.find(tank.id).unwrap();
        assert_eq!(placed.formation, Some("Aresca/LTC"));
        assert_ne!(placed.placement, regiment.placement);
        assert_ne!(placed.attached_to, Some(regiment.name));
    }
    // §§20.14–15. The 61st Sirte HQ has a future entry box, not a
    // starting position or a hex with navigable sides.
    let pending = sample.owned().find(|u| u.hex.is_none()).unwrap().id;
    let Placement::Deferred { default_entry, .. } = owner.find(pending).unwrap().placement else {
        panic!("expected a deferred arrival")
    };
    let map = Geography::atlas();
    assert_eq!(map.map_box(default_entry).unwrap().kind, "off_map_land");
    assert_eq!(map.hex(default_entry), Err(LookupError::OffMapBox));
}
