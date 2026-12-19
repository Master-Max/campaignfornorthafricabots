//! In-memory, single-stop session. The host authenticates the actor and gives
//! policy only a Seat. Request IDs are scoped to this session. Equality covers
//! the typed intent (including revision and exact string bytes), with no wire
//! encoding, normalization or persistent storage implied.

use crate::protocol::{Move, Reject, StopReceipt, StopView, MAX_ID_BYTES};
use crate::referee::{ReplayError, StopRecord, StopReferee, StopScenario};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Request<'a> {
    pub id: &'a str,
    pub intent: Move<'a>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderError {
    InvalidRequestId,
    RequestIdConflict,
    Rejected(Reject),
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

    pub fn submit(&mut self, request: Request<'_>) -> Result<StopReceipt, OrderError> {
        if request.id.is_empty() || request.id.len() > MAX_ID_BYTES {
            return Err(OrderError::InvalidRequestId);
        }
        if self.session.request_id.as_deref() == Some(request.id) {
            let stop = &self.session.referee.history()[0];
            let order = &stop.movement;
            if order.expected_revision != request.intent.expected_revision
                || order.path != request.intent.path
            {
                return Err(OrderError::RequestIdConflict);
            }
            return Ok(StopReceipt {
                movement: order.receipt.clone(),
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
