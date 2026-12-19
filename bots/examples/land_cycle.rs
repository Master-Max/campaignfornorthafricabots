//! Opposed Land-only practice on the Clear B patch. One synthetic tank and
//! fixed infantry per side. See engine/fixtures/{land-turn,opposed-land}.md,
//! §§5.2, 8.23, 8.51–55, 10.16 and 32.15–24. The original runs take one
//! voluntary segment per portion. FollowUp uses owner reports to decide
//! whether to repeat. Rally goals apply only to Reaction.
//! No combat, recovery or claim about play outside this rehearsal.
use cna_engine::{
    board::CampaignBoard,
    initiative::Choice,
    land_cycle::{
        Action, Boundary, Feedback, LandCycle, Prompt, ReactionView, Reject, Setup, SupplyUnit,
        View,
    },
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
    stationary: Option<&'a str>,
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
            let adjacent = self.enemy.iter().any(|enemy| {
                Some(enemy.as_str()) != self.stationary && patch.edge_cost(edge[1], enemy).is_some()
            });
            if reacting && adjacent && self.enemy[0] == self.enemy[1] {
                break;
            }
            path.push(edge[1].to_string());
            budget = left;
            // Stop at the first potential response. With no previous
            // observation, either counter could be mobile.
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
    fn decide(self, view: &View, reports: Option<&Reports>) -> Action {
        let own = Own {
            tank: &view.tank,
            supply: view.supply.as_ref(),
            paid: view.paid,
            enemy: &view.enemy_hexes,
            stationary: reports.and_then(|r| r.stationary(&view.enemy_hexes)),
        };
        match view.prompt {
            // Let the other side go first to observe any displacement.
            Prompt::Order if reports.is_some() => Action::Order(Choice::Second),
            Prompt::Order => Action::Order(
                if own.can_pay() && self.objective != view.tank.movement.hex {
                    Choice::First
                } else {
                    Choice::Second
                },
            ),
            Prompt::Movement if reports.is_some() => {
                let [tank, foot] = view.start_control.as_ref().unwrap();
                // Guard the store when the foot counter reports a neighbor.
                // Advance cautiously from an explicitly clear tank start.
                if foot.by_counter.iter().any(Option::is_some)
                    || tank.by_counter.contains(&Some(true))
                {
                    return Action::Pass;
                }
                let pace = if tank.by_counter.contains(&Some(false)) {
                    self.pace.min(1)
                } else {
                    self.pace
                };
                own.toward(self.objective, pace, false)
            }
            Prompt::Movement => own.toward(self.objective, self.pace, false),
            Prompt::Continue { may_repeat: true }
                if reports.is_some_and(|r| r.clear_entry)
                    && self.objective != view.tank.movement.hex =>
            {
                Action::Repeat
            }
            Prompt::Continue { .. } => Action::Finish,
        }
    }

    pub fn react(self, view: &ReactionView) -> Action {
        Own {
            tank: &view.tank,
            supply: view.supply.as_ref(),
            paid: view.paid,
            enemy: &view.enemy_hexes,
            stationary: None,
        }
        .toward(self.rally, self.pace, true)
    }
}

// One private memory per seat, populated only from that seat's own prompts
// and accepted phasing feedback. No audit, dice or private unit identities.
#[derive(Default)]
struct Reports {
    first_sighting: Option<[String; 2]>,
    clear_entry: bool,
}

impl Reports {
    fn stationary<'a>(&self, current: &'a [String; 2]) -> Option<&'a str> {
        // This fixture has exactly one stationary counter. If the two
        // public pairs differ, only the shared location can be stationary.
        let first = self.first_sighting.as_ref()?;
        if first == current || current[0] == current[1] {
            return None;
        }
        current
            .iter()
            .find(|hex| first.contains(hex))
            .map(String::as_str)
    }

    fn observe(&mut self, view: &View, feedback: &Feedback) {
        self.first_sighting
            .get_or_insert_with(|| view.enemy_hexes.clone());
        // Never carry a pre-Reaction answer across the defender's reply.
        self.clear_entry = !feedback.pending_response
            && feedback
                .entry_control
                .iter()
                .any(|at| at.by_counter.contains(&Some(false)))
            && !feedback
                .entry_control
                .iter()
                .any(|at| at.by_counter.contains(&Some(true)));
    }
}

#[derive(Default)]
pub struct FollowUp {
    axis: Reports,
    commonwealth: Reports,
}

/// The same goal and opening advance, with a near or distant opposing store.
pub fn crossing(foot: &str) -> (Setup, Bots) {
    let mut setup = Setup::practice();
    setup.axis.foot = "B1220".into();
    setup.axis.supply.as_mut().unwrap().hex = setup.axis.foot.clone();
    setup.commonwealth.tank = "B1224".into();
    setup.commonwealth.foot = foot.into();
    setup.commonwealth.supply.as_mut().unwrap().hex = foot.into();
    let bots = Bots {
        axis: Bot {
            objective: "B1225",
            rally: "B1219",
            pace: 4,
        },
        commonwealth: Bot {
            objective: "B1125",
            rally: "B1125",
            pace: 2,
        },
    };
    (setup, bots)
}

pub fn step(game: &mut LandCycle, bots: Bots) -> Result<bool, Reject> {
    dispatch(game, bots, None)
}

/// Host dispatch. A rejection ends the run immediately, retaining the
/// attempted order in the referee's private audit. Never resend or auto-pass.
pub fn dispatch(
    game: &mut LandCycle,
    bots: Bots,
    follow: Option<&mut FollowUp>,
) -> Result<bool, Reject> {
    if let Some(side) = game.actor() {
        let view = game.view(side).unwrap();
        let reports = follow.map(|pair| match side {
            Side::Axis => &mut pair.axis,
            Side::Commonwealth => &mut pair.commonwealth,
        });
        let action = bots.seat(side).decide(&view, reports.as_deref());
        let feedback = game.submit(side, view.revision, action)?;
        if let Some(reports) = reports {
            reports.observe(&view, &feedback);
        }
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
    for foot in ["B1322", "B1325"] {
        let (setup, bots) = crossing(foot);
        let mut game = LandCycle::new(setup.clone()).unwrap();
        let mut follow = FollowUp::default();
        let mut attempts = 0;
        println!("\nFollow-up with an opposing counter at {foot}");
        while dispatch(&mut game, bots, Some(&mut follow)).unwrap() {
            attempts += 1;
            if let Some(view) = game.view(Side::Axis) {
                if matches!(view.prompt, Prompt::Movement) {
                    println!(
                        "  {:?}  Axis starts a segment at {}",
                        view.stage, view.tank.movement.hex
                    );
                }
            }
        }
        let replay = LandCycle::replay_complete(setup, game.audit(), attempts).unwrap();
        assert_eq!(replay.boundary(), Some(Boundary::TurnEnd));
    }
}
