//! §5.2 and §§32.41–47, full §64.2 opening through GT 111. The private
//! host certifies a pre-start Axis column, dice, the Commonwealth arrival
//! stage and space across eligible city hexes (§32.14). Script all other
//! clock work. No shorter opening, stock movements, Axis shipping or early
//! victory. Cumulative receipts exclude §60.92C initial stocks.

#[allow(dead_code)] // Share the existing Cairo preference without its standalone runner.
#[path = "supply_plan.rs"]
mod ordinary;
pub use ordinary::policy::Goal;

use cna_engine::{
    calendar::LAST_TURN,
    clock::{Decision, Required, Stage, Work},
    supply_plan::{
        arrivals::{Arrivals, Error, HostAction, Opening, Order, Pending, View},
        due_date,
    },
    Side::{Axis, Commonwealth},
};

/// The policy sees only the current Commonwealth observation. The ordinary
/// preference already respects the upper limit, including Alexandria space.
/// When Cairo has fewer places, send at least the displayed minimum instead.
pub fn choose(goal: Goal, view: View) -> Option<Order> {
    let split = goal.choose(view.arrival?)?;
    Some(Order {
        revision: view.revision,
        turn: split.turn,
        alexandria: split.alexandria.max(view.min_alexandria),
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Input {
    Host(u64, HostAction),
    Owner(Order),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Record {
    pub input: Input,
    pub observed: View,
    pub pending: Option<Pending>,
}

/// Private rehearsal log. Only Record::observed is an owner projection.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Practice {
    pub opening: Opening,
    pub game: Arrivals,
    pub records: Vec<Record>,
}

impl Practice {
    pub fn new(opening: Opening) -> Result<Self, Error> {
        Ok(Self {
            opening,
            game: Arrivals::full_campaign(opening)?,
            records: Vec::new(),
        })
    }

    pub fn observe(&mut self) -> View {
        self.game.seat(Commonwealth).unwrap().view()
    }

    pub fn record(&mut self, input: Input) -> Result<(), Error> {
        match input {
            Input::Host(revision, action) => self.game.apply(revision, action)?,
            Input::Owner(order) => self.game.seat(Commonwealth).unwrap().submit(order)?,
        }
        let observed = self.observe();
        self.records.push(Record {
            input,
            observed,
            pending: self.game.axis_pending(),
        });
        Ok(())
    }

    /// Replay from accepted inputs alone, without the policy or host script.
    pub fn replay_matches(&self) -> bool {
        let Ok(mut replay) = Self::new(self.opening) else {
            return false;
        };
        for record in &self.records {
            if replay.record(record.input).is_err() || replay.records.last() != Some(record) {
                return false;
            }
        }
        replay.game == self.game
    }
}

pub fn opening(axis_die: u8) -> Opening {
    Opening {
        axis_gt2: Some(("B", axis_die)),
        commonwealth_gt2_4: [Some(6), Some(1), Some(3)],
    }
}

// The script uses one cycle per side. Initiative is an assumed host result.
// Table examples follow engine/fixtures/supply-plan.md. No dice beyond
// each side's horizon. Per-city room is a fresh adjudicated fact each week.
fn scripted(game: &Arrivals, axis_die: u8) -> Option<HostAction> {
    use HostAction::*;
    let date = game.turn();
    let week = date.turn();
    Some(match game.clock().required() {
        Required::DetermineInitiative => Initiative(Axis),
        Required::ChooseOrder(side) => Decide(side, Decision::First),
        Required::ChooseCycle(side) => Decide(side, Decision::Finish),
        Required::Host(Work::ConvoySchedule) => Plan {
            axis: due_date(date, Axis).map(|_| axis_die),
            commonwealth: due_date(date, Commonwealth).map(|_| if week == 79 { 5 } else { 6 }),
            window: (week > 1).then_some(match week % 3 {
                1 => Stage::First,
                2 => Stage::Second,
                _ => Stage::Third,
            }),
        },
        Required::Host(Work::ConvoyArrival) if game.needs_space() => {
            let (cairo_free, alexandria_free) = match week {
                32 => (3, 1),
                84 => (5, 2),
                85 => (7, 1),
                _ => (7, 2),
            };
            Open {
                cairo_free,
                alexandria_free,
            }
        }
        Required::Host(work) => Complete(work),
        Required::TurnEnd if week == LAST_TURN => return None,
        Required::TurnEnd => Advance,
    })
}

pub fn practice(goal: Goal, axis_die: u8) -> Result<Practice, Error> {
    let mut host = Practice::new(opening(axis_die))?;
    loop {
        let view = host.observe();
        let input = if let Some(order) = choose(goal, view) {
            Input::Owner(order)
        } else if let Some(action) = scripted(&host.game, axis_die) {
            Input::Host(host.game.revision(), action)
        } else {
            return Ok(host);
        };
        host.record(input)?;
    }
}

#[cfg(not(test))]
fn main() {
    println!("Private Land rehearsal. The host certifies city room. Axis cargo stays pending.");
    for keep_in_cairo in [3, 7] {
        let host = practice(Goal { keep_in_cairo }, 6).unwrap();
        assert!(host.replay_matches());
        println!("Cairo goal {keep_in_cairo} per receipt. Replay matched through GT 111.");
        for record in &host.records {
            let view = record.observed;
            let t = view.turn.turn();
            let cumulative = view.receipts.cairo + view.receipts.alexandria;
            match record.input {
                Input::Host(_, HostAction::Advance) if t == 32 => {
                    println!("GT 32 begins with {cumulative} cumulative receipts.");
                }
                Input::Host(_, HostAction::Complete(Work::ConvoyArrival)) if t == 31 => {
                    println!(
                        "GT 31 after {:?} arrival, {cumulative} cumulative receipts.",
                        view.stage.unwrap()
                    );
                }
                Input::Owner(_) | Input::Host(_, HostAction::Open { .. })
                    if matches!(t, 2 | 31 | 32 | 83 | 84 | 85 | 111) =>
                {
                    if let Some(receipt) = view.arrival.and_then(|arrival| arrival.received) {
                        let label = if view.min_alexandria > 0 {
                            " (Cairo room limited)"
                        } else {
                            ""
                        };
                        println!(
                            "GT {t} {:?} stage, {} Cairo, {} Alexandria{label}",
                            view.stage.unwrap(),
                            receipt.cairo,
                            receipt.alexandria
                        );
                    }
                }
                _ => {}
            }
        }
    }
}
