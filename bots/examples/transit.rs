//! Trusted host for engine/fixtures/transit.md. Each renewed window assumes
//! §8.23 proximity, no contact charge and normal weather in the same stage.
//! Only the owner view and public patch reach the practice seat.
#[path = "../src/transit.rs"]
mod policy;

use cna_bots::{movement::routing::Graph, Intent, Observation};
use cna_engine::{
    board::CampaignBoard,
    protocol::{Move, StopView},
    referee::{
        transit::{Error, FuelPolicy, Setup, Transit, Window},
        TankProfile::{self, A10Cruiser, ValentineMkII},
    },
    route::Board,
};
use policy::Driver;

pub const OWNER: &str = "tank-owner";

pub fn setup(profile: TankProfile, dice: Vec<[u8; 2]>) -> Setup {
    Setup {
        owner: OWNER.into(),
        origin: "B1219".into(),
        profile,
        remaining_half_cp: 30,
        onboard_fuel: 3 * rate(profile),
        fuel_policy: FuelPolicy::ProvisionalPerSegment,
        dice,
    }
}

fn rate(profile: TankProfile) -> u32 {
    match profile {
        A10Cruiser => 2,
        ValentineMkII => 3,
        _ => panic!("expected a transit fixture tank"),
    }
}

// Traverse public adjacency once, independently of any seat or goal.
fn topology() -> Graph<'static> {
    let atlas = CampaignBoard::atlas();
    let board = Board::route_patch();
    let mut graph = Graph::new();
    let mut pending = vec!["B1219"];
    while let Some(hex) = pending.pop() {
        if graph.contains_key(hex) {
            continue;
        }
        let neighbors: Vec<_> = atlas
            .neighbors(hex)
            .unwrap()
            .map(|(_, cell)| cell.id)
            .filter(|id| board.edge_cost(hex, id) == Some(4))
            .collect();
        pending.extend(neighbors.iter().copied());
        graph.insert(hex, neighbors);
    }
    graph
}

fn observe(view: &StopView) -> Observation<'_> {
    Observation {
        revision: view.movement.revision,
        hex: &view.movement.hex,
        remaining_half_cp: view.usable_half_cp(),
        onboard_fuel: view.movement.onboard_fuel,
        segment_closed: view.movement.segment_closed,
    }
}

pub fn window(ordinal: u64) -> Window {
    Window {
        ordinal,
        eligible: true,
        blocked: vec![],
        must_stop: vec![],
    }
}

/// Private exercise log. Retain even rejected commands, which do not appear
/// in the referee's committed history.
#[derive(Debug, PartialEq, Eq)]
pub struct Decision {
    pub intent: Intent<'static>,
    pub result: Result<(), Error>,
}

pub(crate) fn apply(game: &mut Transit, ordinal: u64, intent: &Intent<'_>) -> Result<(), Error> {
    match intent {
        Intent::Abstain => game.close(ordinal),
        Intent::Move {
            expected_revision,
            path,
        } => game
            .submit(
                OWNER,
                Move {
                    expected_revision: *expected_revision,
                    path,
                },
            )
            .map(|_| ()),
    }
}

pub struct Run {
    pub game: Transit,
    pub decisions: Vec<Decision>,
}

pub fn play(setup: Setup, goal: &str, pace: usize, offers: &[Window]) -> Run {
    let driver = Driver {
        goal,
        pace,
        rate: rate(setup.profile),
    };
    let map = topology();
    let mut game = Transit::new(setup.clone()).unwrap();
    let mut decisions = Vec::new();
    let mut opened = Vec::new();
    for offer in offers {
        let before = game.view(OWNER).unwrap();
        if before.tank.mobile == 0 {
            break;
        }
        game.open(offer.clone()).unwrap();
        opened.push(offer.clone());
        let mut local = map.clone();
        let mut intent = driver.decide(observe(&game.view(OWNER).unwrap()), &local);
        loop {
            let result = apply(&mut game, offer.ordinal, &intent);
            decisions.push(Decision { intent, result });
            match result {
                Err(Error::Blocked) => {
                    let view = game.view(OWNER).unwrap();
                    intent = driver.after_block(
                        observe(&view),
                        &mut local,
                        &decisions.last().unwrap().intent,
                    );
                }
                Ok(()) => break,
                Err(error) => panic!("unexpected fixture rejection {error:?}"),
            }
        }
        if decisions.last().unwrap().intent == Intent::Abstain {
            break;
        }
    }

    // Re-submit the recorded decisions without consulting today's policy.
    // A blocked attempt leaves the same window open for the next decision.
    let mut restored = Transit::new(setup.clone()).unwrap();
    let mut tape = decisions.iter();
    for offer in &opened {
        restored.open(offer.clone()).unwrap();
        loop {
            let decision = tape.next().unwrap();
            let actual = apply(&mut restored, offer.ordinal, &decision.intent);
            assert_eq!(actual, decision.result);
            if actual.is_ok() {
                break;
            }
        }
    }
    assert!(tape.next().is_none());
    assert_eq!(restored.history(), game.history());
    let after = game.view(OWNER).unwrap();
    let replay = Transit::replay(setup, &opened, game.history(), after.movement.revision).unwrap();
    assert_eq!(replay.view(OWNER).unwrap(), after);
    assert_eq!(replay.history(), game.history());
    Run { game, decisions }
}

#[cfg_attr(test, allow(dead_code))]
pub fn main() {
    let offers = [1, 2, 3, 4].map(window);
    for profile in [A10Cruiser, ValentineMkII] {
        for (pace, dice) in [
            (1, vec![[1, 1], [6, 2]]),
            (5, vec![[1, 1], [5, 4]]),
            (1, vec![[6, 6]]),
        ] {
            let run = play(setup(profile, dice), "B1225", pace, &offers);
            for decision in run.decisions {
                println!("{profile:?} {decision:?}");
            }
            println!("{:?}, replay matched", run.game.view(OWNER).unwrap());
        }
    }
}
