//! Trusted host API. Never expose the referee or its audit record to a client.

use crate::movement;
use crate::protocol::{Move, Receipt, Reject, View, MAX_ID_BYTES, MAX_PATH_HEXES};
use crate::route::Board;

const BASIC_CPA: u32 = 15;
const RATE: u32 = 4;
const STRENGTH: u32 = 1;
const CAPACITY: u32 = BASIC_CPA / 5 * RATE; // §49.14, exact for this tank.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupError {
    InvalidOwner,
    InvalidOrigin,
    BudgetAboveBasicCpa,
    TankOverfilled,
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= MAX_ID_BYTES
}

/// A pre-cleared board and a tank already eligible to move. The host chooses
/// how much of the basic CPA is available in this segment.
#[derive(Clone)]
pub struct Scenario {
    board: Board,
    owner: String,
    initial: View,
}

impl Scenario {
    pub fn new(
        board: Board,
        owner: &str,
        origin: &str,
        available_half_cp: u32,
        onboard_fuel: u32,
    ) -> Result<Self, SetupError> {
        if !valid_id(owner) {
            return Err(SetupError::InvalidOwner);
        }
        if !valid_id(origin) || !board.contains(origin) {
            return Err(SetupError::InvalidOrigin);
        }
        if available_half_cp > BASIC_CPA * 2 {
            return Err(SetupError::BudgetAboveBasicCpa);
        }
        if onboard_fuel > CAPACITY {
            return Err(SetupError::TankOverfilled);
        }
        Ok(Self {
            board,
            owner: owner.to_owned(),
            initial: View {
                revision: 0,
                hex: origin.to_owned(),
                remaining_half_cp: available_half_cp,
                onboard_fuel,
                segment_closed: false,
            },
        })
    }

    pub fn example(owner: &str) -> Result<Self, SetupError> {
        Self::new(
            Board::example(),
            owner,
            Board::example_path()[0],
            BASIC_CPA * 2,
            CAPACITY,
        )
    }
}

/// Owned audit copy of the accepted intent, authenticated actor and outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub seat: String,
    pub expected_revision: u64,
    pub path: Vec<String>,
    pub receipt: Receipt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplayError {
    HistoryLength,
    Rejected(Reject),
    OutcomeMismatch,
}

/// The only state transition is None -> Some(committed move). The record
/// holds the resulting position and balances, so a history update cannot
/// diverge from a separate mutable copy of the unit.
pub struct Referee {
    setup: Scenario,
    committed: Option<Record>,
}

impl Referee {
    pub fn new(setup: Scenario) -> Self {
        Self {
            setup,
            committed: None,
        }
    }

    fn current(&self) -> &View {
        self.committed
            .as_ref()
            .map_or(&self.setup.initial, |r| &r.receipt.after)
    }

    fn authorize(&self, seat: &str) -> Result<(), Reject> {
        if seat != self.setup.owner {
            return Err(Reject::WrongSeat);
        }
        Ok(())
    }

    pub fn view(&self, authenticated_seat: &str) -> Result<View, Reject> {
        self.authorize(authenticated_seat)?;
        Ok(self.current().clone())
    }

    /// Trusted audit access only.
    pub fn history(&self) -> &[Record] {
        self.committed.as_slice()
    }

    pub fn submit(&mut self, authenticated_seat: &str, order: Move<'_>) -> Result<Receipt, Reject> {
        self.authorize(authenticated_seat)?;
        let before = self.current();
        if order.expected_revision != before.revision {
            return Err(Reject::StaleRevision);
        }
        if before.segment_closed {
            return Err(Reject::SegmentClosed);
        }
        let path = order.path;
        if !(2..=MAX_PATH_HEXES).contains(&path.len()) || !path.iter().all(|id| valid_id(id)) {
            return Err(Reject::InvalidPath);
        }
        if path[0] != before.hex {
            return Err(Reject::WrongOrigin);
        }

        // §§8.0, 8.13, 8.31–33. Only the board can price a directed step.
        let mut costs = Vec::with_capacity(path.len() - 1);
        for pair in path.windows(2) {
            let cost = self
                .setup
                .board
                .edge_cost(pair[0], pair[1])
                .filter(|&cost| cost > 0 && pair[0] != pair[1])
                .ok_or(Reject::UnsupportedEdge)?;
            costs.push(cost);
        }

        // §§49.13–16. Quote once for the entire path against starting fuel.
        let cost = movement::quote(&costs, RATE, STRENGTH).map_err(|_| Reject::InvalidCost)?;
        let remaining_half_cp = before
            .remaining_half_cp
            .checked_sub(cost.half_cp)
            .ok_or(Reject::OverBudget)?;
        let onboard_fuel = before
            .onboard_fuel
            .checked_sub(cost.fuel)
            .ok_or(Reject::InsufficientFuel)?;
        let receipt = Receipt {
            spent_half_cp: cost.half_cp,
            spent_fuel: cost.fuel,
            after: View {
                revision: 1,
                hex: path[path.len() - 1].to_owned(),
                remaining_half_cp,
                onboard_fuel,
                segment_closed: true,
            },
        };
        self.committed = Some(Record {
            seat: authenticated_seat.to_owned(),
            expected_revision: order.expected_revision,
            path: path.iter().map(|id| (*id).to_owned()).collect(),
            receipt: receipt.clone(),
        });
        Ok(receipt)
    }

    /// Re-adjudicate from trusted setup and a separately retained terminal
    /// revision. The recorded receipt is evidence to check, never an input.
    pub fn replay(
        setup: Scenario,
        history: &[Record],
        terminal_revision: u64,
    ) -> Result<Self, ReplayError> {
        if history.len() > 1 || history.len() as u64 != terminal_revision {
            return Err(ReplayError::HistoryLength);
        }
        let mut replay = Self::new(setup);
        if let [record] = history {
            if record.path.len() > MAX_PATH_HEXES {
                return Err(ReplayError::Rejected(Reject::InvalidPath));
            }
            let path: Vec<_> = record.path.iter().map(String::as_str).collect();
            let receipt = replay
                .submit(
                    &record.seat,
                    Move {
                        expected_revision: record.expected_revision,
                        path: &path,
                    },
                )
                .map_err(ReplayError::Rejected)?;
            if receipt != record.receipt {
                return Err(ReplayError::OutcomeMismatch);
            }
        }
        Ok(replay)
    }
}
