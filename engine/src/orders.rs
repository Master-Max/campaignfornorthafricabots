//! In-memory, single-stop session. The host authenticates the actor and gives
//! policy only a Seat. Request IDs are scoped to this session. Equality covers
//! the typed intent (including revision and exact string bytes), with no wire
//! encoding, normalization or persistent storage implied.

use crate::protocol::{Move, Reject, RepairEntry, StopReceipt, StopView, MAX_ID_BYTES};
use crate::referee::{ReplayError, StopRecord, StopReferee, StopScenario};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Request<'a, T = Move<'a>> {
    pub id: &'a str,
    pub intent: T,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderError<E = Reject> {
    InvalidRequestId,
    RequestIdConflict,
    Rejected(E),
}

impl<T> Request<'_, T> {
    /// Supply only the authenticated owner's accepted record for this session.
    /// Check before phase/revision gates, including after trusted replay. The
    /// comparison must cover the complete original intent, including revision.
    pub fn retry<R, E>(
        &self,
        accepted: Option<(&str, R)>,
        same: impl FnOnce(&T, &R) -> bool,
    ) -> Result<Option<R>, OrderError<E>> {
        if self.id.is_empty() || self.id.len() > MAX_ID_BYTES {
            return Err(OrderError::InvalidRequestId);
        }
        match accepted {
            Some((id, record)) if id == self.id => {
                if !same(&self.intent, &record) {
                    return Err(OrderError::RequestIdConflict);
                }
                Ok(Some(record))
            }
            _ => Ok(None),
        }
    }
}

/// Host journal entry, including private draw evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub request_id: String,
    pub stop: StopRecord,
}

#[derive(Clone, PartialEq, Eq)]
struct Accepted {
    id: String,
    actor: String,
    revision: u64,
    path: Vec<String>,
}

/// Retain independently at commit time. Trust comes from the host's storage,
/// with no protection against replacement of both checkpoint and journal.
#[derive(Clone, PartialEq, Eq)]
pub struct Checkpoint(Option<Accepted>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryError {
    OrderMismatch,
    Replay(ReplayError),
}

/// Host only. The referee owns the sole receipt and draw record.
pub struct Session {
    referee: StopReferee,
    request_id: Option<String>,
}

/// Policy capability, bound by the host before any request is inspected.
pub struct Seat<'a> {
    session: &'a mut Session,
    actor: &'a str,
}

impl Session {
    pub fn new(setup: StopScenario) -> Self {
        Self {
            referee: StopReferee::new(setup),
            request_id: None,
        }
    }

    pub fn seat<'a>(&'a mut self, authenticated_actor: &'a str) -> Result<Seat<'a>, Reject> {
        self.referee.view(authenticated_actor)?;
        Ok(Seat {
            session: self,
            actor: authenticated_actor,
        })
    }

    pub fn checkpoint(&self) -> Checkpoint {
        Checkpoint(self.request_id.as_ref().map(|id| {
            let order = &self.referee.history()[0].movement;
            Accepted {
                id: id.clone(),
                actor: order.seat.clone(),
                revision: order.expected_revision,
                path: order.path.clone(),
            }
        }))
    }

    pub fn history(&self) -> Vec<Entry> {
        self.request_id
            .iter()
            .map(|id| Entry {
                request_id: id.clone(),
                stop: self.referee.history()[0].clone(),
            })
            .collect()
    }

    /// Supply the original setup (including dice) and trusted checkpoint
    /// separately from the journal. A matching outcome alone cannot prove
    /// which of two equivalent paths the seat submitted.
    pub fn recover(
        setup: StopScenario,
        checkpoint: &Checkpoint,
        history: &[Entry],
    ) -> Result<Self, RecoveryError> {
        match (&checkpoint.0, history) {
            (None, []) => Ok(Self::new(setup)),
            (Some(original), [entry]) => {
                let order = &entry.stop.movement;
                if original.id != entry.request_id
                    || original.actor != order.seat
                    || original.revision != order.expected_revision
                    || original.path != order.path
                {
                    return Err(RecoveryError::OrderMismatch);
                }
                let referee = StopReferee::replay(setup, std::slice::from_ref(&entry.stop), 1)
                    .map_err(RecoveryError::Replay)?;
                Ok(Self {
                    referee,
                    request_id: Some(original.id.clone()),
                })
            }
            _ => Err(RecoveryError::OrderMismatch),
        }
    }
}

impl Seat<'_> {
    pub fn view(&self) -> Result<StopView, Reject> {
        self.session.referee.view(self.actor)
    }

    /// The owner's numbered breakdown marker and partial repair sheet entry.
    pub fn repair(&self) -> Result<Option<RepairEntry>, Reject> {
        self.session.referee.repair(self.actor)
    }

    pub fn submit(&mut self, request: Request<'_>) -> Result<StopReceipt, OrderError> {
        let accepted = self
            .session
            .request_id
            .as_deref()
            .zip(self.session.referee.history().first());
        if let Some(stop) = request.retry(accepted, |intent, stop| {
            stop.movement.expected_revision == intent.expected_revision
                && stop.movement.path == intent.path
        })? {
            return Ok(StopReceipt {
                movement: stop.movement.receipt.clone(),
                tank: stop.tank,
            });
        }

        // StopReferee validates path bounds, revision and movement before
        // committing. No fallible validation follows its success.
        let id = request.id.to_owned();
        let receipt = self
            .session
            .referee
            .submit(self.actor, request.intent)
            .map_err(OrderError::Rejected)?;
        self.session.request_id = Some(id);
        Ok(receipt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::MAX_PATH_HEXES;
    use crate::referee::Scenario;
    use crate::route::Board;

    const OWNER: &str = "01";
    const PATH: &[&str] = &["B1220", "B1219", "B1220"];
    const OTHER: &[&str] = &["B1220", "B1221", "B1220"];

    fn setup() -> StopScenario {
        let movement = Scenario::new(Board::example(), OWNER, PATH[0], 30, 12).unwrap();
        StopScenario::new(movement, [2, 5]).unwrap()
    }

    fn request<'a>(id: &'a str, revision: u64, path: &'a [&'a str]) -> Request<'a> {
        Request {
            id,
            intent: Move {
                expected_revision: revision,
                path,
            },
        }
    }

    #[test]
    fn only_authenticated_exact_retries_return_the_receipt() {
        let mut session = Session::new(setup());
        assert_eq!(session.seat("1").err(), Some(Reject::WrongSeat));
        let req = request("001", 0, PATH);
        let receipt = session.seat(OWNER).unwrap().submit(req).unwrap();
        let journal = session.history();
        assert_eq!(journal.len(), 1);
        assert_eq!(journal[0].stop.dice, [2, 5]);
        assert_eq!(session.seat("1").err(), Some(Reject::WrongSeat));
        let mut seat = session.seat(OWNER).unwrap();
        let after = seat.view().unwrap();
        assert_eq!(after.movement.revision, 1);
        for changed in [request("001", 0, OTHER), request("001", 1, PATH)] {
            assert_eq!(seat.submit(changed), Err(OrderError::RequestIdConflict));
        }
        for (revision, error) in [(0, Reject::StaleRevision), (1, Reject::SegmentClosed)] {
            assert_eq!(
                seat.submit(request("1", revision, PATH)),
                Err(OrderError::Rejected(error))
            );
        }
        for _ in 0..2 {
            assert_eq!(seat.submit(req).unwrap(), receipt);
        }
        assert_eq!(seat.view().unwrap(), after);
        assert_eq!(session.history(), journal);
    }

    #[test]
    fn broken_stop_retries_preserve_the_owners_marker_before_and_after_recovery() {
        // fixtures/movement-stop.md: one Clear entry, 4 BP, ordered 65 breaks the tank.
        let setup = StopScenario::new(Scenario::example(OWNER).unwrap(), [6, 5])
            .unwrap()
            .with_marker_id("016")
            .unwrap();
        let mut session = Session::new(setup.clone());
        let req = request("001", 0, &["B1219", "B1220"]);
        assert_eq!(session.seat("1").err(), Some(Reject::WrongSeat));
        let mut seat = session.seat(OWNER).unwrap();
        assert_eq!(seat.repair(), Ok(None));
        let receipt = seat.submit(req).unwrap();
        assert_eq!(receipt.movement.after.remaining_half_cp, 26);
        assert_eq!(receipt.usable_half_cp(), 0);
        let marker = RepairEntry {
            marker_id: "016".into(),
            location: "B1220".into(),
            vehicle_type: "Tank",
            state: "Broken down",
            broken_toe_points: 1,
        };
        let checkpoint = session.checkpoint();
        let journal = session.history();
        assert_eq!(journal.len(), 1);
        assert_eq!(journal[0].stop.draw_count, 1);
        assert_eq!(journal[0].stop.dice, [6, 5]);
        assert_eq!(journal[0].stop.repair.as_ref(), Some(&marker));
        let check_retry = |session: &mut Session| {
            assert_eq!(session.seat("1").err(), Some(Reject::WrongSeat));
            let mut seat = session.seat(OWNER).unwrap();
            let before = seat.view().unwrap();
            assert_eq!(before.usable_half_cp(), 0);
            assert_eq!(seat.repair().unwrap().as_ref(), Some(&marker));
            assert_eq!(seat.submit(req).unwrap(), receipt);
            assert_eq!(seat.view().unwrap(), before);
            assert_eq!(seat.repair().unwrap().as_ref(), Some(&marker));
            assert_eq!(session.history(), journal);
            assert!(session.checkpoint() == checkpoint);
        };
        check_retry(&mut session);
        let mut restored = Session::recover(setup, &checkpoint, &journal).unwrap();
        check_retry(&mut restored);
    }

    #[test]
    fn stationary_step_and_fuel_shortfall_leave_the_entire_session_open() {
        // Six Clear entries cost 12 CP and 12 grouped Fuel. Start with all
        // 15 CP but only 8 Fuel, enough for the five-entry prefix.
        let path = Board::example_path();
        let movement = Scenario::new(Board::example(), OWNER, path[0], 30, 8).unwrap();
        let mut session = Session::new(StopScenario::new(movement, [6, 6]).unwrap());
        let checkpoint = session.checkpoint();
        let before = session.seat(OWNER).unwrap().view().unwrap();
        for (attempt, reason) in [
            (
                request("001", 0, &["B1219", "B1220", "B1220"]),
                Reject::UnsupportedEdge,
            ),
            (request("001", 0, path), Reject::InsufficientFuel),
        ] {
            let mut seat = session.seat(OWNER).unwrap();
            assert_eq!(seat.submit(attempt), Err(OrderError::Rejected(reason)));
            assert_eq!(seat.view().unwrap(), before);
            assert_eq!(seat.repair(), Ok(None));
            assert!(session.history().is_empty());
            assert!(session.checkpoint() == checkpoint);
        }
        let mut seat = session.seat(OWNER).unwrap();
        let receipt = seat.submit(request("001", 0, &path[..6])).unwrap();
        assert_eq!(receipt.movement.after.onboard_fuel, 0);
        assert_eq!(session.history().len(), 1);
        assert_eq!(session.history()[0].stop.draw_count, 1);
    }

    #[test]
    fn rejected_attempts_leave_no_draw_or_reserved_id() {
        let mut session = Session::new(setup());
        let empty = session.checkpoint();
        let before = session.seat(OWNER).unwrap().view().unwrap();
        let id = "é".repeat(MAX_ID_BYTES / 2);
        let oversized = format!("{id}x");
        let long_path = ["B1220"; MAX_PATH_HEXES + 1];
        for (req, error) in [
            (request("", 0, PATH), OrderError::InvalidRequestId),
            (request(&oversized, 0, PATH), OrderError::InvalidRequestId),
            (
                request(&id, 1, PATH),
                OrderError::Rejected(Reject::StaleRevision),
            ),
            (
                request(&id, 0, &long_path),
                OrderError::Rejected(Reject::InvalidPath),
            ),
            (
                request(&id, 0, &["B1220", "B1221", "B1225"]),
                OrderError::Rejected(Reject::UnsupportedEdge),
            ),
        ] {
            let mut seat = session.seat(OWNER).unwrap();
            assert_eq!(seat.submit(req), Err(error));
            assert_eq!(seat.view().unwrap(), before);
            assert!(session.history().is_empty());
            assert!(session.checkpoint() == empty);
        }
        session
            .seat(OWNER)
            .unwrap()
            .submit(request(&id, 0, PATH))
            .unwrap();
        assert_eq!(session.history()[0].request_id, id);
    }

    #[test]
    fn recovery_restores_deduplication_and_rejects_substitution() {
        let mut session = Session::new(setup());
        let empty = session.checkpoint();
        session = Session::recover(setup(), &empty, &[]).unwrap();
        let req = request("001", 0, PATH);
        let receipt = session.seat(OWNER).unwrap().submit(req).unwrap();
        let original = session.checkpoint();
        let history = session.history();
        let mut restored = Session::recover(setup(), &original, &history).unwrap();
        assert_eq!(restored.seat(OWNER).unwrap().submit(req).unwrap(), receipt);
        assert_eq!(restored.history(), history);
        assert!(restored.checkpoint() == original);

        let mut alternate = Session::new(setup());
        assert_eq!(
            alternate
                .seat(OWNER)
                .unwrap()
                .submit(request("001", 0, OTHER))
                .unwrap(),
            receipt
        );
        let mismatch = Some(RecoveryError::OrderMismatch);
        assert_eq!(
            Session::recover(setup(), &original, &alternate.history()).err(),
            mismatch
        );
        assert_eq!(Session::recover(setup(), &empty, &history).err(), mismatch);
        assert_eq!(Session::recover(setup(), &original, &[]).err(), mismatch);
        assert_eq!(
            Session::recover(
                setup(),
                &original,
                &[history[0].clone(), history[0].clone()]
            )
            .err(),
            mismatch
        );
        let mut changed = history.clone();
        changed[0].request_id = "1".into();
        assert_eq!(
            Session::recover(setup(), &original, &changed).err(),
            mismatch
        );
        let mut changed = history;
        changed[0].stop.dice.reverse();
        assert_eq!(
            Session::recover(setup(), &original, &changed).err(),
            Some(RecoveryError::Replay(ReplayError::OutcomeMismatch))
        );
    }
}
