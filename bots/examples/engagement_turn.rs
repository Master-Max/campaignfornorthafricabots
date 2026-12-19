//! Private host rehearsal of engine/fixtures/engagement-turn.md (§§5.2,
//! 6.24, 7.12, 32.23). Reuse the live opening and both seat ledgers.
//! Fixed Axis initiative, ordinary weather and no arrivals. No new
//! contact, resupply, or claim about the next turn.
#[allow(dead_code)]
#[path = "engagement_review.rs"]
mod opening;

use cna_engine::{
    engagement::{turn::Turn, Reject},
    Side::{Axis, Commonwealth},
};

pub mod policy {
    use cna_engine::{
        engagement::turn::{Action, Prompt, View},
        route::Board,
        Side,
    };

    #[derive(Clone, Copy)]
    pub struct Bot {
        pub owner: Side,
        pub objective: &'static str,
        pub fuel_reserve: u32,
        pub rest_first: bool,
    }

    impl Bot {
        /// A depleted stack falls back to its own store. Reaching it
        /// supplies no new ammunition in this exercise.
        fn goal(self, view: &View) -> Option<usize> {
            let store = &view.supply.as_ref()?.unit;
            if store.fuel <= self.fuel_reserve || (self.rest_first && view.foot.cohesion < 0) {
                return None;
            }
            let goal = if store.ammo == 0 {
                &store.hex
            } else {
                self.objective
            };
            position(goal).filter(|_| view.hex != goal)
        }

        pub fn decide(self, view: &View) -> Option<Action> {
            if self.owner != view.side {
                return None;
            }
            match &view.prompt {
                // Take the first opportunity when pursuing an objective.
                // Reconsider after the other portion using the live menu.
                Prompt::Order => Some(if self.goal(view).is_some() {
                    Action::First
                } else {
                    Action::Second
                }),
                Prompt::Movement(steps) => {
                    let advance = self.goal(view).and_then(|goal| {
                        let distance = position(view.hex)?.abs_diff(goal);
                        let fuel = view.supply.as_ref()?.unit.fuel;
                        steps.iter().find(|step| {
                            position(step.to).is_some_and(|p| p.abs_diff(goal) < distance)
                                && fuel
                                    .checked_sub(step.fuel)
                                    .is_some_and(|left| left >= self.fuel_reserve)
                        })
                    });
                    Some(advance.map_or(Action::Hold, |step| Action::Move(step.to)))
                }
                Prompt::Wait | Prompt::Done => None,
            }
        }
    }

    fn position(hex: &str) -> Option<usize> {
        Board::example_path().iter().position(|&id| id == hex)
    }
}

use policy::Bot;

#[derive(Clone, Copy)]
pub struct Bots {
    pub axis: Bot,
    pub commonwealth: Bot,
}

impl Default for Bots {
    fn default() -> Self {
        let plan = |owner, objective| Bot {
            owner,
            objective,
            fuel_reserve: 1,
            rest_first: true,
        };
        Self {
            axis: plan(Axis, "B1221"),
            commonwealth: plan(Commonwealth, "B1223"),
        }
    }
}

/// The host supplies only the matching seat projection to each policy.
/// A failed submission stops the run without substituting another order.
pub fn step(turn: &mut Turn, bots: Bots) -> Result<bool, Reject> {
    for (owner, bot) in [(Axis, bots.axis), (Commonwealth, bots.commonwealth)] {
        let mut seat = turn.seat(owner);
        let view = seat.view();
        if let Some(action) = bot.decide(&view) {
            seat.submit(view.revision, action)?;
            return Ok(true);
        }
    }
    Ok(false)
}

/// The returned host record retains the opening events (including draws)
/// and six later orders. Replay needs neither the policies nor their goals.
pub fn play(axis_ammo_reserve: u32, bots: Bots) -> Turn {
    let opening = opening::play(axis_ammo_reserve, Axis);
    let mut turn = Turn::from_stage(opening).unwrap();
    while step(&mut turn, bots).unwrap() {}
    assert_eq!(turn.orders().len(), 6);
    assert_eq!(
        Turn::replay_complete(turn.events(), turn.orders()).unwrap(),
        turn
    );
    turn
}

#[cfg(not(test))]
fn main() {
    println!("Private host review · one Land turn");
    for reserve in [0, 4] {
        let mut turn = play(reserve, Bots::default());
        println!("\nOpening Axis ammo reserve {reserve}");
        for order in turn.orders() {
            println!("  {}  {:?} {:?}", order.revision, order.side, order.action);
        }
        for owner in [Axis, Commonwealth] {
            let view = turn.seat(owner).view();
            let store = view.supply.unwrap().unit;
            println!(
                "  End {owner:?} {} · gun TOE {} · foot cohesion {} · Ammo {} · Fuel {}",
                view.hex, view.gun.toe, view.foot.cohesion, store.ammo, store.fuel
            );
        }
    }
}
