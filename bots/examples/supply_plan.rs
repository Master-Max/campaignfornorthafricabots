//! Ordinary Land supply planning (§§32.41–47, engine/fixtures/supply-plan.md).
//! A continuous exercise starting at GT 17 with no earlier plans in scope.
//! No scenario setup, priming, stage timing, sailing or credit of Axis cargo.
//! The host keeps the dice, future plans and convoy reports private.

use cna_engine::{
    calendar::{CampaignDate, LAST_TURN},
    supply_plan::{due_date, Order, Plan, Schedule, View},
    Side::{Axis, Commonwealth},
};

pub mod policy {
    use cna_engine::supply_plan::{Order, View};

    /// Keep this many of the current receipt in Cairo if possible, then
    /// send as much as permitted to Alexandria. No accumulated city stocks.
    #[derive(Clone, Copy)]
    pub struct Goal {
        pub keep_in_cairo: u8,
    }

    impl Goal {
        pub fn choose(self, view: View) -> Option<Order> {
            view.received.is_none().then(|| Order {
                turn: view.turn,
                alexandria: view
                    .max_alexandria
                    .min(view.units.saturating_sub(self.keep_in_cairo)),
            })
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Draws {
    pub turn: CampaignDate,
    pub axis: Option<u8>,
    pub commonwealth: Option<u8>,
}

/// Owner transcript from the designated arrival window. Up to three
/// units are automatically placed in Cairo without consulting the policy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Placement {
    pub offered: View,
    pub order: Option<Order>,
    pub settled: View,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HostTurn {
    pub draws: Draws,
    pub axis_plan: Option<Plan>,
    pub commonwealth_plan: Option<Plan>,
    pub axis_pending: Option<Plan>,
    pub placement: Option<Placement>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Host {
    start: CampaignDate,
    schedule: Schedule,
    pub turns: Vec<HostTurn>,
}

impl Host {
    pub fn new(start: CampaignDate) -> Self {
        Self {
            start,
            schedule: Schedule::new(start),
            turns: Vec::new(),
        }
    }

    /// Stage a complete Game-Turn. The schedule accepts independent plans,
    /// so this host additionally requires every eligible roll before advance.
    fn step(&mut self, draws: Draws, choose: impl FnOnce(View) -> Option<Order>) -> Option<()> {
        let mut next = self.schedule.clone();
        if !self.turns.is_empty() {
            next.advance().ok()?;
        }
        if draws.turn != next.turn()
            || draws.axis.is_some() != due_date(draws.turn, Axis).is_some()
            || draws.commonwealth.is_some() != due_date(draws.turn, Commonwealth).is_some()
        {
            return None;
        }
        let axis_plan = draws.axis.map(|d| next.plan(Axis, d)).transpose().ok()?;
        let commonwealth_plan = draws
            .commonwealth
            .map(|d| next.plan(Commonwealth, d))
            .transpose()
            .ok()?;
        let axis_pending = next.axis_pending();
        let placement = if let Some(mut seat) = next.seat(Commonwealth) {
            let offered = seat.view();
            let order = if offered.received.is_none() {
                let answer = choose(offered)?;
                if !seat.submit(answer) {
                    return None;
                }
                Some(answer)
            } else {
                None
            };
            Some(Placement {
                offered,
                order,
                settled: seat.view(),
            })
        } else {
            None
        };
        self.turns.push(HostTurn {
            draws,
            axis_plan,
            commonwealth_plan,
            axis_pending,
            placement,
        });
        self.schedule = next;
        Some(())
    }

    pub fn play(&mut self, draws: Draws, goal: policy::Goal) -> bool {
        self.step(draws, |view| goal.choose(view)).is_some()
    }

    /// Rebuild from the original host inputs and submitted orders. Require
    /// identical observations, receipts, pending convoys and final schedule.
    pub fn replay_matches(&self) -> bool {
        let mut replay = Self::new(self.start);
        for turn in &self.turns {
            let recorded = turn.placement.and_then(|p| p.order);
            if replay.step(turn.draws, |_| recorded).is_none() {
                return false;
            }
        }
        replay == *self
    }
}

/// Private, fixed host script. Use the same Commonwealth faces in paired
/// runs with different Axis rolls. Stop drawing before each horizon closes.
pub fn practice(goal: policy::Goal, axis_die: u8) -> Host {
    let start = CampaignDate::from_turn(17).unwrap();
    let mut host = Host::new(start);
    for t in start.turn()..=LAST_TURN {
        let turn = CampaignDate::from_turn(t).unwrap();
        let draws = Draws {
            turn,
            axis: due_date(turn, Axis).map(|_| axis_die),
            commonwealth: due_date(turn, Commonwealth).map(|_| match t {
                78 | 79 => 5,
                _ => 6,
            }),
        };
        assert!(host.play(draws, goal));
    }
    host
}

#[cfg(not(test))]
fn main() {
    println!("Private host report, ordinary plans from GT 17. No setup or convoy delivery.");
    for keep_in_cairo in [3, 5] {
        let host = practice(policy::Goal { keep_in_cairo }, 6);
        assert!(host.replay_matches());
        println!("Cairo goal {keep_in_cairo} per receipt. Replay matched.");
        for turn in &host.turns {
            let t = turn.draws.turn.turn();
            if matches!(t, 30 | 31 | 82 | 83 | 111) {
                let p = turn.placement.unwrap();
                let r = p.settled.received.unwrap();
                println!(
                    "GT {t} Commonwealth received {} in Cairo and {} in Alexandria",
                    r.cairo, r.alexandria
                );
            }
        }
        for plan in host.turns.iter().filter_map(|t| t.axis_pending) {
            if matches!(plan.due.turn(), 19 | 35 | 37 | 111) {
                println!(
                    "GT {} Axis convoy pending, up to {} units",
                    plan.due.turn(),
                    plan.units
                );
            }
        }
    }
}
