//! Static explanations for order and transit errors. Match on `code` for
//! automation. The wording can change. Never attach the underlying host
//! error, window, order or history when forwarding an explanation to a seat.

use crate::orders::OrderError;
use crate::protocol::Reject;
use crate::referee::transit::Error;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Explanation {
    /// Stable across both entry points for the same rejection.
    pub code: &'static str,
    /// Relevant case number(s), ambiguity ID, or `protocol` for engine checks.
    pub rule: &'static str,
    pub reason: &'static str,
    pub hint: &'static str,
}

fn explanation(
    code: &'static str,
    rule: &'static str,
    reason: &'static str,
    hint: &'static str,
) -> Explanation {
    Explanation {
        code,
        rule,
        reason,
        hint,
    }
}

/// Explain an authenticated single-stop request or its movement rejection.
pub fn explain_order(error: OrderError) -> Explanation {
    match error {
        OrderError::InvalidRequestId => explanation(
            "invalid_request_id",
            "protocol",
            "The request ID is empty or too long.",
            "Use a request ID of 1 to 64 bytes.",
        ),
        OrderError::RequestIdConflict => explanation(
            "request_id_conflict",
            "protocol",
            "This request ID was accepted with a different revision or path.",
            "Retry with the original revision and path, or use a new ID for a new request.",
        ),
        OrderError::Rejected(reject) => movement(reject),
    }
}

/// Explain transit without identifying a restricted hex, cause or draw.
pub fn explain_transit(error: Error) -> Explanation {
    match error {
        Error::Movement(reject) => movement(reject),
        Error::InvalidWindow => explanation(
            "invalid_window",
            "protocol",
            "The movement window request is invalid.",
            "Have the host check the open or close sequence and the fixture's map bounds.",
        ),
        Error::Ineligible => explanation(
            "ineligible",
            "8.23, 21.44",
            "The unit cannot move in this window.",
            "Wait for the host to authorize movement.",
        ),
        Error::Blocked => explanation(
            "blocked",
            "8.13, 8.14",
            "The route is blocked for this move.",
            "Choose a different route or destination using your seat view.",
        ),
        Error::UnresolvedFuelSegments => explanation(
            "unresolved_fuel_segments",
            "fuel/segments",
            "Rounding fuel per segment and across segments gives different totals.",
            "Choose a route where both bills agree or ask the host to settle the fuel policy.",
        ),
        Error::Breakdown(_) => explanation(
            "breakdown_unresolved",
            "21.24",
            "The referee could not resolve the breakdown check.",
            "Have the host review the stop before retrying.",
        ),
    }
}

fn movement(reject: Reject) -> Explanation {
    match reject {
        Reject::WrongSeat => explanation(
            "wrong_seat",
            "protocol",
            "This seat is not authorized.",
            "Check the authenticated seat with the host.",
        ),
        Reject::StaleRevision => explanation(
            "stale_revision",
            "protocol",
            "The order revision differs from the current revision.",
            "Refresh your seat view and plan again using its revision.",
        ),
        Reject::SegmentClosed => explanation(
            "segment_closed",
            "8.11",
            "No movement segment is open for this order.",
            "Submit a new move only when your seat view shows an open segment.",
        ),
        Reject::InvalidPath => explanation(
            "invalid_path",
            "protocol",
            "The path length or a hex ID length is outside the protocol limits.",
            "Send 2 to 31 hex IDs including the origin, each 1 to 64 bytes.",
        ),
        Reject::WrongOrigin => explanation(
            "wrong_origin",
            "protocol",
            "The path starts outside the unit's current hex.",
            "Use the exact current hex ID from your seat view as the first entry.",
        ),
        Reject::UnsupportedEdge => explanation(
            "unsupported_edge",
            "8.13",
            "The fixture does not support a step in this path.",
            "Use adjacent hexes on the fixture board and remove consecutive duplicates.",
        ),
        Reject::InvalidCost => explanation(
            "invalid_cost",
            "protocol",
            "The referee could not calculate the move or resolve the stop.",
            "Have the host check the fixture inputs before retrying.",
        ),
        Reject::OverBudget => explanation(
            "over_budget",
            "8.31",
            "The move exceeds the fixture's remaining CP allowance.",
            "Choose a route within the remaining budget. Two half CP equal one CP.",
        ),
        Reject::InsufficientFuel => explanation(
            "insufficient_fuel",
            "49.13",
            "The onboard fuel cannot cover this move under the fixture's billing policy.",
            "Choose a route that uses fewer five-CP fuel groups.",
        ),
    }
}
