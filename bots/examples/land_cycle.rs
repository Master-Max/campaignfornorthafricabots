//! Opposed Land-only practice on the Clear B patch. One synthetic tank and
//! fixed infantry per side. See engine/fixtures/{land-turn,opposed-land}.md,
//! §§5.2, 8.51–55 and 32.15–24. Each policy takes at most one voluntary
//! segment per portion. Its rally goal is for Reaction, not §13 retreat.
//! No combat, recovery or claim about play outside this rehearsal.
use cna_engine::{
    board::CampaignBoard,
    initiative::Choice,
    land_cycle::{Action, Boundary, LandCycle, Prompt, ReactionView, Reject, SupplyUnit, View},
    protocol::StopView,
    route::Board,
    Side,
};
use std::collections::{BTreeMap, VecDeque};

#[derive(Clone, Copy)]
pub struct Bot {
    pub objective: &'static str,
    pub rally: &'static str,
    /// Risk preference per order, in Clear entries.
    pub pace: usize,
}

#[derive(Clone, Copy)]
pub struct Bots {
    pub axis: Bot,
    pub commonwealth: Bot,
}

impl Bots {
    pub fn quiet() -> Self {
        Self {
            axis: Bot {
                objective: "B1122",
                rally: "B1219",
                pace: 1,
            },
            commonwealth: Bot {
                objective: "B1323",
                rally: "B1225",
                pace: 1,
            },
        }
    }

    /// Axis guards its supply, then Commonwealth approaches it.
    pub fn opposed(rally: &'static str) -> Self {
        Self {
            axis: Bot {
                objective: "B1221",
                rally,
                pace: 3,
            },
            commonwealth: Bot {
                objective: "B1222",
                rally: "B1125",
                pace: 4,
            },
        }
    }

    fn seat(&self, side: Side) -> Bot {
        match side {
            Side::Axis => self.axis,
            Side::Commonwealth => self.commonwealth,
        }
    }
}

// Public patch graph only. Search from the observed position, recording
// one predecessor per hex. Never request legal actions from the host.
fn route(from: &str, goal: &str, enemies: &[String; 2]) -> Option<Vec<&'static str>> {
    let map = CampaignBoard::atlas();
    let patch = Board::route_patch();
    let start = map.resolve(from).ok()?.id;
    let mut queue = VecDeque::from([start]);
    let mut parent = BTreeMap::from([(start, start)]);
    while let Some(here) = queue.pop_front() {
        if here == goal {
            let mut path = vec![here];
            let mut next = here;
            while next != start {
                next = parent[next];
                path.push(next);
            }
            path.reverse();
            return Some(path);
        }
        for (_, cell) in map.neighbors(here).ok()? {
            let next = cell.id;
            if parent.contains_key(next)
                || patch.edge_cost(here, next).is_none()
                || enemies.iter().any(|hex| hex == next)
                // Conservatively avoid even possible control from a
                // visible stack on the truck trace or during Reaction.
                || (enemies[0] == enemies[1] && patch.edge_cost(&enemies[0], next).is_some() && next != goal)
            {
                continue;
            }
            parent.insert(next, here);
            queue.push_back(next);
        }
    }
    None
}

struct Own<'a> {
    tank: &'a StopView,
    supply: Option<&'a SupplyUnit>,
    paid: bool,
    enemy: &'a [String; 2],
}

impl Own<'_> {
    fn can_pay(&self) -> bool {
        // Three 2 CP medium truck entries fit within half the basic 15 CPA.
        // Our stationary combat counter occupies the supply endpoint.
        self.paid
            || self.supply.is_some_and(|store| {
                store.fuel >= 2
                    && route(&self.tank.movement.hex, &store.hex, self.enemy)
                        .is_some_and(|path| path.len() <= 4)
            })
    }

    fn toward(&self, goal: &str, pace: usize, reacting: bool) -> Action {
        let here = &self.tank.movement.hex;
        if here == goal || !self.can_pay() {
            return Action::Pass;
        }
        let Some(route) = route(here, goal, self.enemy) else {
            return Action::Pass;
        };
        let patch = Board::route_patch();
        let mut budget = self.tank.usable_half_cp();
        let mut path = vec![here.clone()];
        for edge in route.windows(2).take(pace) {
            let cost = patch.edge_cost(edge[0], edge[1]).unwrap();
            let Some(left) = budget.checked_sub(cost.into()) else {
                break;
            };
            let adjacent = self
                .enemy
                .iter()
                .any(|enemy| patch.edge_cost(edge[1], enemy).is_some());
            if reacting && adjacent && self.enemy[0] == self.enemy[1] {
                break;
            }
            path.push(edge[1].to_string());
            budget = left;
            // Neither counter's hidden contents are needed. Stop at
            // the first potential response, even beside infantry alone.
            if !reacting && adjacent {
                break;
            }
        }
        if path.len() > 1 {
            Action::Move(path)
        } else {
            Action::Pass
        }
    }
}

impl Bot {
    pub fn decide(self, view: &View) -> Action {
        let own = Own {
            tank: &view.tank,
            supply: view.supply.as_ref(),
            paid: view.paid,
            enemy: &view.enemy_hexes,
        };
        match view.prompt {
            Prompt::Order => Action::Order(
                if own.can_pay() && self.objective != view.tank.movement.hex {
                    Choice::First
                } else {
                    Choice::Second
                },
            ),
            Prompt::Movement => own.toward(self.objective, self.pace, false),
            Prompt::Continue { .. } => Action::Finish,
        }
    }

    pub fn react(self, view: &ReactionView) -> Action {
        Own {
            tank: &view.tank,
            supply: view.supply.as_ref(),
            paid: view.paid,
            enemy: &view.enemy_hexes,
        }
        .toward(self.rally, self.pace, true)
    }
}

/// Host dispatch. A rejection ends the run immediately, retaining the
/// attempted order in the referee's private audit. Never resend or auto-pass.
pub fn step(game: &mut LandCycle, bots: Bots) -> Result<bool, Reject> {
    if let Some(side) = game.actor() {
        let view = game.view(side).unwrap();
        game.submit(side, view.revision, bots.seat(side).decide(&view))?;
    } else if let Some(side) = game.reaction_actor() {
        let view = game.reaction_view(side).unwrap();
        game.respond(side, view.revision, bots.seat(side).react(&view))?;
    } else {
        return Ok(false);
    }
    Ok(true)
}

pub fn run(game: &mut LandCycle, bots: Bots) -> Result<Boundary, Reject> {
    while step(game, bots)? {}
    Ok(game.boundary().expect("turn end or unsupported work"))
}

#[cfg(not(test))]
fn main() {
    use cna_engine::land_cycle::Setup;
    println!("Land practice only. The referee stops before unresolved work.");
    for (name, bots) in [
        ("Quiet", Bots::quiet()),
        ("Hold", Bots::opposed("B1221")),
        ("Withdraw", Bots::opposed("B1220")),
    ] {
        let setup = Setup::practice();
        let mut game = LandCycle::new(setup.clone()).unwrap();
        let mut attempts = 0;
        println!("\n{name}");
        // Show only locations, through the seats' own observations. Use
        // the same dispatcher for the first offer and for later decisions.
        while let Some(side) = game.actor() {
            let view = game.view(side).unwrap();
            if matches!(view.prompt, Prompt::Continue { .. }) {
                println!("  {:?}  {side:?} at {}", view.stage, view.tank.movement.hex);
            }
            step(&mut game, bots).expect("bot proposal rejected");
            attempts += 1;
        }
        if let Some(defender) = game.reaction_actor() {
            let observer = defender.other();
            step(&mut game, bots).expect("Reaction rejected");
            attempts += 1;
            let counters = game
                .view(observer)
                .map(|v| v.enemy_hexes)
                .or_else(|| game.settled_view(observer).map(|v| v.enemy_hexes))
                .unwrap();
            let [a, b] = counters;
            if a == b {
                println!("  First approach answered. Both {defender:?} counters remain at {a}.");
            } else {
                println!("  First approach answered. {defender:?} counters at {a} and {b}.");
            }
        }
        while step(&mut game, bots).expect("bot proposal rejected") {
            attempts += 1;
        }
        let end = game.boundary().expect("turn end or unsupported work");
        let replay = LandCycle::replay_complete(setup, game.audit(), attempts).unwrap();
        assert_eq!(replay.boundary(), Some(end));
        match end {
            Boundary::TurnEnd => println!("  All three stages completed."),
            Boundary::AfterStop { reaction_check: true, .. } if name == "Withdraw" => println!(
                "  In stage two Axis returns to B1221 and forms a new zone of control.\n  §8.53(c) leaves eligibility unresolved on this second approach. No reply requested."
            ),
            Boundary::AfterStop { enemy_control: true, .. } => println!(
                "  Control remains after the reply. Suspended before required combat."
            ),
            _ => println!("  Suspended before unsupported work."),
        }
    }
}
