//! Trusted host API. Never expose the referee or its audit record to a client.

use crate::breakdown::{Stage, Vehicle, Weather};
use crate::calendar::CampaignDate;
use crate::equipment::{self, MovementRatings};
use crate::fuel;
use crate::movement;
use crate::protocol::{Move, Receipt, Reject, View, MAX_ID_BYTES, MAX_PATH_HEXES};
use crate::protocol::{RepairEntry, StopReceipt, StopView, Tank};
use crate::route::Board;

#[path = "transit.rs"]
pub mod transit;

const STRENGTH: u32 = 1;

/// Trusted setup and audit identity only. The §49.13 regression example
/// supplies a rate, but does not identify a tank model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TankProfile {
    Synthetic,
    A10Cruiser,
    ValentineMkII,
    ChurchillII,
}

impl TankProfile {
    // Fixed budget of the synthetic fixture and legacy Land exercises.
    pub(crate) const BASIC_CPA: u32 = 15;

    fn model(self) -> Option<equipment::Tank> {
        match self {
            Self::Synthetic => None,
            Self::A10Cruiser => Some(equipment::Tank::A10Cruiser),
            Self::ValentineMkII => Some(equipment::Tank::ValentineMkII),
            Self::ChurchillII => Some(equipment::Tank::ChurchillII),
        }
    }

    // These component fixtures have no clock. All three §4.47 rows are
    // invariant, so use opening ratings without inferring availability.
    // CampaignRoute uses the actual model and live FullClock date.
    fn fixture(self) -> MovementRatings {
        match self.model() {
            None => MovementRatings {
                cpa: Self::BASIC_CPA,
                fuel_rate: 4,
                bar: Vehicle::TankNeutral,
            },
            Some(model) => model
                .movement(CampaignDate::from_turn(1).unwrap())
                .expect("known BAR for the three Commonwealth profiles"),
        }
    }

    fn rate(self) -> u32 {
        self.fixture().fuel_rate
    }

    fn capacity(self) -> u32 {
        let ratings = self.fixture();
        fuel::capacity(ratings.cpa, ratings.fuel_rate, STRENGTH)
            .expect("whole §49.14 capacity for each fixture")
    }

    fn bar(self) -> Vehicle {
        self.fixture().bar
    }
}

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
    profile: TankProfile,
}

impl Scenario {
    /// Original synthetic rate-4 regression fixture.
    pub fn new(
        board: Board,
        owner: &str,
        origin: &str,
        available_half_cp: u32,
        onboard_fuel: u32,
    ) -> Result<Self, SetupError> {
        Self::with_profile(
            board,
            owner,
            origin,
            available_half_cp,
            onboard_fuel,
            TankProfile::Synthetic,
        )
    }

    pub fn with_profile(
        board: Board,
        owner: &str,
        origin: &str,
        available_half_cp: u32,
        onboard_fuel: u32,
        profile: TankProfile,
    ) -> Result<Self, SetupError> {
        if !valid_id(owner) {
            return Err(SetupError::InvalidOwner);
        }
        if !valid_id(origin) || !board.contains(origin) {
            return Err(SetupError::InvalidOrigin);
        }
        if available_half_cp > profile.fixture().cpa * 2 {
            return Err(SetupError::BudgetAboveBasicCpa);
        }
        if onboard_fuel > profile.capacity() {
            return Err(SetupError::TankOverfilled);
        }
        Ok(Self {
            board,
            profile,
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
            TankProfile::BASIC_CPA * 2,
            TankProfile::Synthetic.capacity(),
        )
    }
}

impl Scenario {
    fn authorize(&self, seat: &str) -> Result<(), Reject> {
        if seat != self.owner {
            return Err(Reject::WrongSeat);
        }
        Ok(())
    }

    fn prepare(
        &self,
        before: &View,
        authenticated_seat: &str,
        order: Move<'_>,
    ) -> Result<(Record, u32), Reject> {
        self.prepare_priced(before, authenticated_seat, order, Some(self.profile.rate()))
    }

    // None is reserved for a §32 Supply Unit payment staged by LandCycle.
    // The path, CP, revision and breakdown checks are shared by both modes.
    fn prepare_priced(
        &self,
        before: &View,
        authenticated_seat: &str,
        order: Move<'_>,
        onboard_rate: Option<u32>,
    ) -> Result<(Record, u32), Reject> {
        self.authorize(authenticated_seat)?;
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
        let mut half_bp = 0_u32;
        let mut costs = Vec::with_capacity(path.len() - 1);
        for pair in path.windows(2) {
            let cost = self
                .board
                .crossing(pair[0], pair[1])
                .filter(|cost| cost.half_cp > 0 && pair[0] != pair[1])
                .ok_or(Reject::UnsupportedEdge)?;
            costs.push(cost.half_cp);
            half_bp = half_bp
                .checked_add(cost.half_bp)
                .ok_or(Reject::InvalidCost)?;
        }

        // §§49.13–16. Quote once for the entire path against starting fuel.
        let cost = match onboard_rate {
            Some(rate) => {
                movement::quote(&costs, rate, STRENGTH).map_err(|_| Reject::InvalidCost)?
            }
            None => movement::Quote {
                // At most MAX_PATH_HEXES - 1 validated positive u16 entries.
                half_cp: costs.iter().copied().map(u32::from).sum(),
                fuel: 0,
            },
        };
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
        Ok((
            Record {
                seat: authenticated_seat.to_owned(),
                expected_revision: order.expected_revision,
                path: path.iter().map(|id| (*id).to_owned()).collect(),
                receipt,
            },
            half_bp,
        ))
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

    pub fn view(&self, authenticated_seat: &str) -> Result<View, Reject> {
        self.setup.authorize(authenticated_seat)?;
        Ok(self.current().clone())
    }

    /// Trusted audit access only.
    pub fn history(&self) -> &[Record] {
        self.committed.as_slice()
    }

    pub fn submit(&mut self, authenticated_seat: &str, order: Move<'_>) -> Result<Receipt, Reject> {
        let (record, _) = self
            .setup
            .prepare(self.current(), authenticated_seat, order)?;
        let receipt = record.receipt.clone();
        self.committed = Some(record);
        Ok(receipt)
    }

    /// Re-adjudicate from trusted setup and a separately retained terminal
    /// revision. The recorded receipt is evidence to check, never an input.
    pub fn replay(
        setup: Scenario,
        history: &[Record],
        terminal_revision: u64,
    ) -> Result<Self, ReplayError> {
        let mut replay = Self::new(setup);
        if let Some(record) = single_record(history, terminal_revision)? {
            record.resubmit(|seat, order| replay.submit(seat, order))?;
            if replay.history() != history {
                return Err(ReplayError::OutcomeMismatch);
            }
        }
        Ok(replay)
    }
}

fn single_record<T>(history: &[T], revision: u64) -> Result<Option<&T>, ReplayError> {
    if history.len() > 1 || history.len() as u64 != revision {
        return Err(ReplayError::HistoryLength);
    }
    Ok(history.first())
}

impl Record {
    fn resubmit<T>(
        &self,
        submit: impl FnOnce(&str, Move<'_>) -> Result<T, Reject>,
    ) -> Result<(), ReplayError> {
        if self.path.len() > MAX_PATH_HEXES {
            return Err(ReplayError::Rejected(Reject::InvalidPath));
        }
        let path: Vec<_> = self.path.iter().map(String::as_str).collect();
        submit(
            &self.seat,
            Move {
                expected_revision: self.expected_revision,
                path: &path,
            },
        )
        .map_err(ReplayError::Rejected)?;
        Ok(())
    }
}

/// Trusted fixture for one eligible non-HQ tank (§21.11, p. 45 addendum).
/// Normal weather, profile BAR, no prior movement or checks this stage.
/// The host guarantees no enemy (§21.41 origin exception excluded).
/// No trucks/cargo (§21.43), stacks, capture, towing or repair resolution.
/// Marker IDs are local to this one-stop scenario, not a campaign pool.
#[derive(Clone)]
pub struct StopScenario {
    movement: Scenario,
    marker_id: String,
    dice: [u8; 2],
}

impl StopScenario {
    pub fn new(movement: Scenario, dice: [u8; 2]) -> Result<Self, crate::breakdown::Error> {
        if !dice.iter().all(|face| (1..=6).contains(face)) {
            return Err(crate::breakdown::Error::InvalidDie);
        }
        // One possible marker. Reserve its number, with no placement until loss.
        Ok(Self {
            movement,
            dice,
            marker_id: "01".into(),
        })
    }

    /// Use the host's numbered counter instead. Preserve leading zeroes.
    pub fn with_marker_id(mut self, id: &str) -> Result<Self, InvalidMarkerId> {
        if !valid_id(id) || !id.bytes().all(|b| b.is_ascii_digit()) {
            return Err(InvalidMarkerId);
        }
        self.marker_id = id.to_owned();
        Ok(self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidMarkerId;

/// Host-only evidence. Keep the scripted pair independently for replay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StopRecord {
    pub profile: TankProfile,
    pub movement: Record,
    pub dice: [u8; 2],
    /// Number of ordered pairs consumed, not individual faces.
    pub draw_count: u8,
    pub column: u8,
    pub raw_percent: u8,
    pub repair: Option<RepairEntry>,
    pub tank: Tank,
}

pub struct StopReferee {
    setup: StopScenario,
    committed: Option<StopRecord>,
}

impl StopReferee {
    pub fn new(setup: StopScenario) -> Self {
        Self {
            setup,
            committed: None,
        }
    }

    fn current(&self) -> &View {
        self.committed
            .as_ref()
            .map_or(&self.setup.movement.initial, |r| &r.movement.receipt.after)
    }

    pub fn view(&self, authenticated_seat: &str) -> Result<StopView, Reject> {
        self.setup.movement.authorize(authenticated_seat)?;
        Ok(StopView {
            movement: self.current().clone(),
            tank: self.committed.as_ref().map_or(
                Tank {
                    cumulative_half_bp: 0,
                    mobile: STRENGTH,
                    broken: 0,
                },
                |r| r.tank,
            ),
        })
    }

    /// Only the authenticated owner can inspect marker contents. The marker
    /// and sheet share a single entry in the committed record (§§21.41–42).
    pub fn repair(&self, authenticated_seat: &str) -> Result<Option<RepairEntry>, Reject> {
        self.setup.movement.authorize(authenticated_seat)?;
        Ok(self.committed.as_ref().and_then(|r| r.repair.clone()))
    }

    /// Trusted audit access only. A pair is spent exactly when a record exists.
    pub fn history(&self) -> &[StopRecord] {
        self.committed.as_slice()
    }

    pub fn submit(
        &mut self,
        authenticated_seat: &str,
        order: Move<'_>,
    ) -> Result<StopReceipt, Reject> {
        let (movement, half_bp) =
            self.setup
                .movement
                .prepare(self.current(), authenticated_seat, order)?;
        // §§21.23–27. Even the shortest legal route earns 4 BP, so this
        // first stop always rolls once. Never roll on an intermediate entry.
        let profile = self.setup.movement.profile;
        let stop = Stage::new(profile.bar(), Weather::Normal, STRENGTH)
            .and_then(|stage| stage.stop(half_bp))
            .map_err(|_| Reject::InvalidCost)?;
        let column = stop.roll_column().ok_or(Reject::InvalidCost)?;
        let dice = self.setup.dice;
        let (result, raw_percent) = stop
            .resolve_with_percent(Some(dice))
            .map_err(|_| Reject::InvalidCost)?;
        let tank = Tank {
            cumulative_half_bp: result.next.half_bp(),
            mobile: result.next.mobile(),
            broken: result.broken,
        };
        let receipt = StopReceipt {
            movement: movement.receipt.clone(),
            tank,
        };
        // Place at cessation only, after §21.35 ignores singleton 10%.
        let repair = (tank.broken != 0).then(|| RepairEntry {
            marker_id: self.setup.marker_id.clone(),
            location: movement.receipt.after.hex.clone(),
            vehicle_type: "Tank",
            state: "Broken down",
            broken_toe_points: tank.broken,
        });
        self.committed = Some(StopRecord {
            repair,
            raw_percent,
            draw_count: 1,
            profile,
            movement,
            dice,
            column,
            tank,
        });
        Ok(receipt)
    }

    /// Recompute from the independently supplied pair, including checks where
    /// different dice or columns break the same number of strength points.
    pub fn replay(
        setup: StopScenario,
        history: &[StopRecord],
        terminal_revision: u64,
    ) -> Result<Self, ReplayError> {
        let mut replay = Self::new(setup);
        if let Some(record) = single_record(history, terminal_revision)? {
            record
                .movement
                .resubmit(|seat, order| replay.submit(seat, order))?;
            if replay.history() != history {
                return Err(ReplayError::OutcomeMismatch);
            }
        }
        Ok(replay)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::LAST_TURN;

    #[test]
    fn clockless_profiles_match_their_equipment_throughout_the_campaign() {
        use equipment::Tank as Model;
        assert_eq!(TankProfile::Synthetic.model(), None);
        for (profile, model) in [
            (TankProfile::A10Cruiser, Model::A10Cruiser),
            (TankProfile::ValentineMkII, Model::ValentineMkII),
            (TankProfile::ChurchillII, Model::ChurchillII),
        ] {
            assert_eq!(profile.model(), Some(model));
            for turn in 1..=LAST_TURN {
                let date = CampaignDate::from_turn(turn).unwrap();
                assert_eq!(Some(profile.fixture()), model.movement(date));
            }
        }
    }
}
