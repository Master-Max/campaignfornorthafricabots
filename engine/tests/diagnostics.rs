use cna_engine::breakdown::Error as Breakdown;
use cna_engine::diagnostics::{explain_order, explain_transit, Explanation};
use cna_engine::orders::{OrderError, Request, Session};
use cna_engine::protocol::{Move, Reject, MAX_ID_BYTES, MAX_PATH_HEXES};
use cna_engine::referee::transit::{Error, FuelPolicy, Setup, Transit, Window};
use cna_engine::referee::{Scenario, StopScenario, TankProfile};

fn check(result: Explanation, code: &str) {
    assert_eq!(result.code, code);
    assert!(!result.rule.is_empty());
    assert!(!result.reason.is_empty());
    assert!(!result.hint.is_empty());
}

#[test]
fn codes_are_stable_and_shared_for_common_rejections() {
    for (reject, code) in [
        (Reject::WrongSeat, "wrong_seat"),
        (Reject::StaleRevision, "stale_revision"),
        (Reject::SegmentClosed, "segment_closed"),
        (Reject::InvalidPath, "invalid_path"),
        (Reject::WrongOrigin, "wrong_origin"),
        (Reject::UnsupportedEdge, "unsupported_edge"),
        (Reject::InvalidCost, "invalid_cost"),
        (Reject::OverBudget, "over_budget"),
        (Reject::InsufficientFuel, "insufficient_fuel"),
    ] {
        let result = explain_order(OrderError::Rejected(reject));
        check(result, code);
        assert_eq!(result, explain_transit(Error::Movement(reject)));
    }
    check(
        explain_order(OrderError::InvalidRequestId),
        "invalid_request_id",
    );
    check(
        explain_order(OrderError::RequestIdConflict),
        "request_id_conflict",
    );
    check(explain_transit(Error::InvalidWindow), "invalid_window");
    check(explain_transit(Error::Ineligible), "ineligible");
}

#[test]
fn all_breakdown_failures_have_one_public_explanation() {
    let public = explain_transit(Error::Breakdown(Breakdown::MissingDice));
    check(public, "breakdown_unresolved");
    for detail in [
        Breakdown::UnexpectedDice,
        Breakdown::InvalidDie,
        Breakdown::AmbiguousThird,
        Breakdown::AmbiguousRepeatAtCap,
        Breakdown::Overflow,
        Breakdown::NoMobilePoints,
    ] {
        assert_eq!(explain_transit(Error::Breakdown(detail)), public);
    }
}

fn host() -> Transit {
    Transit::new(Setup {
        owner: "01".into(),
        origin: "B1219".into(),
        profile: TankProfile::ValentineMkII,
        remaining_half_cp: 30,
        onboard_fuel: 3,
        fuel_policy: FuelPolicy::RequireAgreement,
        dice: vec![[4, 3]],
    })
    .unwrap()
}

fn window(ordinal: u64) -> Window {
    Window {
        ordinal,
        eligible: true,
        blocked: vec![],
        must_stop: vec![],
    }
}

fn order<'a>(expected_revision: u64, path: &'a [&'a str]) -> Move<'a> {
    Move {
        expected_revision,
        path,
    }
}

#[test]
fn wrong_seat_cannot_distinguish_revision_window_or_path_validity() {
    let mut game = host();
    let denied = explain_transit(game.submit("1", order(0, &[])).unwrap_err());
    check(denied, "wrong_seat");
    game.open(window(1)).unwrap();
    for intent in [order(0, &[]), order(1, &["B1219", "B1220"])] {
        assert_eq!(
            explain_transit(game.submit("1", intent).unwrap_err()),
            denied
        );
    }
    let mut session =
        Session::new(StopScenario::new(Scenario::example("01").unwrap(), [6, 6]).unwrap());
    let error = session.seat("1").err().unwrap();
    assert_eq!(explain_order(OrderError::Rejected(error)), denied);
}

#[test]
fn neither_the_restriction_nor_its_position_changes_the_response() {
    let public = explain_transit(Error::Blocked);
    check(public, "blocked");
    let intent = order(1, &["B1219", "B1220", "B1221"]);
    for (blocked, must_stop) in [
        (vec!["B1220".into()], vec![]),
        (vec!["B1221".into()], vec![]),
        (vec![], vec!["B1220".into()]),
    ] {
        let mut game = host();
        game.open(Window {
            blocked,
            must_stop,
            ..window(1)
        })
        .unwrap();
        assert_eq!(
            explain_transit(game.submit("01", intent).unwrap_err()),
            public
        );
    }
}

#[test]
fn strict_billing_separates_a_disputed_total_from_two_unaffordable_totals() {
    let mut game = host();
    game.open(window(1)).unwrap();
    game.submit("01", order(1, &["B1219", "B1220"])).unwrap();
    game.open(window(2)).unwrap();
    // §§49.15–16. With 3 FP initially, 2 + 2 CP costs 3 or 6 FP.
    // At 2 + 4 CP both interpretations need 6 FP.
    let path = ["B1220", "B1221", "B1222"];
    let disputed = explain_transit(game.submit("01", order(3, &path[..2])).unwrap_err());
    check(disputed, "unresolved_fuel_segments");
    assert_eq!(disputed.rule, "fuel/segments");
    let short = explain_transit(game.submit("01", order(3, &path)).unwrap_err());
    check(short, "insufficient_fuel");
    assert_eq!(short.rule, "49.13");
}

#[test]
fn malformed_requests_are_distinct_from_unsupported_steps() {
    let mut session =
        Session::new(StopScenario::new(Scenario::example("01").unwrap(), [1, 1]).unwrap());
    let mut seat = session.seat("01").unwrap();
    let oversized = "é".repeat(MAX_ID_BYTES / 2 + 1);
    let long = ["B1219"; MAX_PATH_HEXES + 1];
    let path = ["B1219", "B1220"];
    for (id, path, code) in [
        ("", path.as_slice(), "invalid_request_id"),
        (oversized.as_str(), &path, "invalid_request_id"),
        ("001", &[], "invalid_path"),
        ("001", &long, "invalid_path"),
        ("001", &["B1219", ""], "invalid_path"),
        ("001", &["B1219", &oversized], "invalid_path"),
        ("001", &["B1219", "B1219"], "unsupported_edge"),
        ("001", &["B1219", "B1222"], "unsupported_edge"),
    ] {
        let error = seat
            .submit(Request {
                id,
                intent: order(0, path),
            })
            .unwrap_err();
        check(explain_order(error), code);
    }
}
