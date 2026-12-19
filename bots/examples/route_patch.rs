//! Trusted host for one Commonwealth tank point's first stop on sheet B.
use cna_bots::{
    movement::routing::{choose, Graph},
    Cost, Intent, Observation,
};
use cna_engine::{
    board::CampaignBoard,
    movement::quote,
    protocol::{Move, Reject, StopReceipt, View},
    referee::{Scenario, StopReferee, StopScenario, TankProfile},
    route::Board,
};
use std::sync::LazyLock;

pub const OWNER: &str = "tank-owner";
// PDF p. 189. Board supplies the crossings, including their direction and cost.
pub const CELLS: [&str; 21] = [
    "B1119", "B1120", "B1121", "B1122", "B1123", "B1124", "B1125", "B1219", "B1220", "B1221",
    "B1222", "B1223", "B1224", "B1225", "B1319", "B1320", "B1321", "B1322", "B1323", "B1324",
    "B1325",
];

pub struct PublicPatch {
    pub graph: Graph<'static>,
    pub totals: Vec<Cost>,
}

struct PatchCache {
    board: Board,
    graph: Graph<'static>,
    prices: [Vec<Cost>; 3],
}

// Cache public geometry and whole-order quotes only. Each seat receives its
// own mutable copy so local restrictions cannot affect another game.
static PATCH: LazyLock<PatchCache> = LazyLock::new(|| {
    let atlas = CampaignBoard::atlas();
    let board = Board::route_patch();
    let entry = board.edge_cost("B1119", "B1120").unwrap();
    let mut graph = Graph::new();
    for from in CELLS {
        assert!(board.contains(from));
        let mut neighbors = Vec::new();
        for (_, cell) in atlas.neighbors(from).expect("known patch address") {
            if CELLS.binary_search(&cell.id).is_err() {
                continue;
            }
            // The atlas supplies candidates. Only the reviewed board prices a crossing.
            if let Some(cost) = board.edge_cost(from, cell.id) {
                assert_eq!(cost, entry, "expected uniform Clear crossings");
                neighbors.push(cell.id);
            }
        }
        neighbors.sort_unstable(); // Keep the original CELLS order for equal-length routes.
        graph.insert(from, neighbors);
    }
    let entries = [entry; CELLS.len() - 1];
    let prices = [2, 3, 7].map(|rate| {
        (1..=entries.len())
            .map(|n| {
                let bill = quote(&entries[..n], rate, 1).unwrap();
                Cost {
                    half_cp: bill.half_cp,
                    fuel: bill.fuel,
                }
            })
            .collect()
    });
    PatchCache {
        board,
        graph,
        prices,
    }
});

pub fn setup(
    profile: TankProfile,
    origin: &str,
    half_cp: u32,
    fuel: u32,
    dice: [u8; 2],
) -> (StopScenario, PublicPatch) {
    // §4.47 p. 138. The engine keeps its profile rates private.
    let prices = match profile {
        TankProfile::A10Cruiser => &PATCH.prices[0],
        TankProfile::ValentineMkII => &PATCH.prices[1],
        TankProfile::ChurchillII => &PATCH.prices[2],
        TankProfile::Synthetic => panic!("expected a Commonwealth profile"),
    };
    let scenario =
        Scenario::with_profile(PATCH.board.clone(), OWNER, origin, half_cp, fuel, profile).unwrap();
    (
        StopScenario::new(scenario, dice).unwrap(),
        PublicPatch {
            graph: PATCH.graph.clone(),
            totals: prices.clone(),
        },
    )
}

impl PublicPatch {
    pub fn plan(&self, view: &View, goal: &str) -> Intent<'static> {
        choose(
            Observation {
                revision: view.revision,
                hex: &view.hex,
                remaining_half_cp: view.remaining_half_cp,
                onboard_fuel: view.onboard_fuel,
                segment_closed: view.segment_closed,
            },
            &self.graph,
            &self.totals,
            goal,
        )
    }
}

/// Project only the authenticated seat's view into the bot's input.
pub fn observe(
    game: &StopReferee,
    seat: &str,
) -> Result<cna_bots::stop_status::StopStatus, Reject> {
    let view = game.view(seat)?;
    Ok(cna_bots::stop_status::StopStatus {
        usable_half_cp: view.usable_half_cp(),
        remaining_half_cp: view.movement.remaining_half_cp,
        mobile: view.tank.mobile,
        broken: view.tank.broken,
        segment_closed: view.movement.segment_closed,
        hex: view.movement.hex,
    })
}

pub fn submit(
    game: &mut StopReferee,
    seat: &str,
    intent: &Intent<'_>,
) -> Result<Option<StopReceipt>, Reject> {
    match intent {
        Intent::Abstain => Ok(None),
        Intent::Move {
            expected_revision,
            path,
        } => game
            .submit(
                seat,
                Move {
                    expected_revision: *expected_revision,
                    path,
                },
            )
            .map(Some),
    }
}

pub fn main() {
    for profile in [
        TankProfile::A10Cruiser,
        TankProfile::ValentineMkII,
        TankProfile::ChurchillII,
    ] {
        let (scenario, patch) = setup(profile, "B1119", 30, 6, [5, 4]);
        let mut game = StopReferee::new(scenario.clone());
        let intent = patch.plan(&game.view(OWNER).unwrap().movement, "B1325");
        let result = submit(&mut game, OWNER, &intent).unwrap();
        let after = game.view(OWNER).unwrap();
        if let Some(receipt) = result {
            let replay =
                StopReferee::replay(scenario, game.history(), after.movement.revision).unwrap();
            assert_eq!(replay.view(OWNER).unwrap(), after);
            let status = observe(&game, OWNER).unwrap();
            assert_eq!(observe(&replay, OWNER).unwrap(), status);
            println!(
                "{profile:?} {intent:?} spent {} fuel, {status:?}, replay matched",
                receipt.movement.spent_fuel
            );
        } else {
            assert!(game.history().is_empty());
            println!("{profile:?} abstained");
        }
    }
}
