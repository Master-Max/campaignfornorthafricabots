//! §64.75 (extracted campaign notes, p. 89) and campaign-boundaries.md.
//! Host facts vary independently of the authenticated submitting seat.

use cna_engine::victory::*;
use cna_engine::Side::{Axis, Commonwealth};
use WithdrawalError::{InvalidDeparture, InvalidHistory, Unauthorized};

const UNIT: Withdrawal = Withdrawal {
    unit: "01",
    mandatory: false,
    formation: Formation::CombatBattalion,
    arm: Arm::Infantry,
    stage_start: Origin::Cairo,
    toe: 75,
    maximum_toe: 100,
    weeks_gone: 0,
    returned: false,
    months_since_return: None,
};

fn finish(records: &[Withdrawal<'_>], mp: u32) -> Result<Outcome, Error> {
    evaluate(
        Checkpoint {
            start: Start::ItalianOffensive,
            turn: 111,
            stage: 3,
            stage_completed: true,
        },
        Position {
            held_both_for_full_turn: false,
            axis: &[AxisUnit {
                kind: UnitKind::Combat,
                capital_occupant: false,
                truck_mp: Some(mp),
            }],
        },
        Some(Ledgers {
            occupants: &[Occupant {
                place: Place::Tobruk,
                side: Axis,
                combat: true,
                toe: 1,
                stores_weeks: 1,
                water_weeks: 1,
                firings: 3,
                movement_cp: 20,
            }],
            production: &[Production {
                side: Commonwealth,
                kind: ReplacementKind::Other,
                allotted: 35,
                used: 18,
            }],
            withdrawals: records,
        }),
    )
}

fn check_score(ledger: &WithdrawalLedger<'_>, half_points: i128) {
    assert_eq!(
        finish(ledger.records(), 60),
        Ok(Outcome::Scored {
            axis: Score {
                geographical_vp: 200,
                ..Score::default()
            },
            commonwealth: Score {
                replacement_vp: 17,
                withdrawal_half_vp: half_points,
                ..Score::default()
            },
            verdict: Verdict::Victory(Axis, Level::Smashing),
        })
    );
}

#[test]
fn rejected_proposals_leave_independent_points_and_next_departure_intact() {
    let mut ledger = WithdrawalLedger::new("CW");
    let first = ledger
        .submit(Commonwealth, "CW", Commonwealth, UNIT)
        .unwrap();
    ledger.record_weeks(first, 1).unwrap();
    let other = Withdrawal {
        unit: "1",
        stage_start: Origin::Alexandria,
        ..UNIT
    };
    let before = ledger.clone();
    for invalid in [
        Withdrawal { toe: 74, ..other },
        Withdrawal {
            formation: Formation::Company,
            ..other
        },
        Withdrawal {
            arm: Arm::AntiAircraft,
            ..other
        },
        Withdrawal {
            stage_start: Origin::Elsewhere,
            ..other
        },
        Withdrawal {
            mandatory: true,
            ..other
        },
        Withdrawal {
            weeks_gone: 1,
            ..other
        },
        Withdrawal {
            returned: true,
            ..other
        },
        Withdrawal {
            maximum_toe: 0,
            ..other
        },
        Withdrawal { toe: 101, ..other },
        Withdrawal { unit: "", ..other },
    ] {
        assert_eq!(
            ledger.submit(Commonwealth, "CW", Commonwealth, invalid),
            Err(InvalidDeparture)
        );
        assert_eq!(ledger, before);
        check_score(&ledger, 1);
    }
    let next = ledger
        .submit(Commonwealth, "CW", Commonwealth, other)
        .unwrap();
    assert_eq!(next, 1);
    ledger.record_weeks(next, 7).unwrap();
    check_score(&ledger, 7);
}

#[test]
fn returns_close_one_absence_and_never_reset_the_gross_cap() {
    let mut ledger = WithdrawalLedger::new("CW");
    let first = ledger
        .submit(Commonwealth, "CW", Commonwealth, UNIT)
        .unwrap();
    let again = Withdrawal {
        months_since_return: Some(6),
        ..UNIT
    };
    assert_eq!(
        ledger.submit(Commonwealth, "CW", Commonwealth, again),
        Err(InvalidHistory)
    );
    ledger.record_weeks(first, 6).unwrap();
    check_score(&ledger, 6);
    assert_eq!(
        ledger.return_unit(Commonwealth, "CW", first, 5),
        Err(InvalidHistory)
    );
    ledger.return_unit(Commonwealth, "CW", first, 6).unwrap();
    check_score(&ledger, 2);
    let before = ledger.clone();
    for months_since_return in [None, Some(0), Some(5)] {
        assert_eq!(
            ledger.submit(
                Commonwealth,
                "CW",
                Commonwealth,
                Withdrawal {
                    months_since_return,
                    ..UNIT
                }
            ),
            Err(InvalidHistory)
        );
        assert_eq!(ledger, before);
    }
    let second = ledger
        .submit(Commonwealth, "CW", Commonwealth, again)
        .unwrap();
    let before = ledger.clone();
    assert_eq!(
        ledger.return_unit(Commonwealth, "CW", first, 6),
        Err(InvalidHistory)
    );
    assert_eq!(ledger.record_weeks(first, 7), Err(InvalidHistory));
    assert_eq!(ledger, before);
    ledger.record_weeks(second, 7).unwrap();
    check_score(&ledger, 2);
    ledger.return_unit(Commonwealth, "CW", second, 7).unwrap();
    check_score(&ledger, -2);
}

#[test]
fn authority_precedes_private_validation() {
    let mut ledger = WithdrawalLedger::new("CW");
    assert_eq!(
        ledger.submit(Commonwealth, "CW", Axis, UNIT),
        Err(InvalidDeparture)
    );
    let first = ledger
        .submit(Commonwealth, "CW", Commonwealth, UNIT)
        .unwrap();
    let before = ledger.clone();
    for (side, actor) in [(Axis, "CW"), (Commonwealth, "other"), (Commonwealth, "")] {
        for w in [
            UNIT,
            Withdrawal {
                unit: "unknown",
                toe: 0,
                ..UNIT
            },
        ] {
            assert_eq!(
                ledger.submit(side, actor, Commonwealth, w),
                Err(Unauthorized)
            );
        }
        for index in [first, usize::MAX] {
            assert_eq!(ledger.return_unit(side, actor, index, 7), Err(Unauthorized));
        }
        assert_eq!(ledger, before);
    }
}

#[test]
fn trusted_history_still_fails_closed_after_automatic_checks() {
    let bad = Withdrawal { toe: 74, ..UNIT };
    assert_eq!(finish(&[bad], 60), Err(Error::InvalidWithdrawal));
    assert_eq!(finish(&[UNIT, UNIT], 60), Err(Error::InvalidReturnHistory));
    assert_eq!(finish(&[bad], 61), Ok(Outcome::Automatic(Commonwealth)));
    let track = Withdrawal {
        mandatory: true,
        returned: true,
        weeks_gone: 7,
        ..bad
    };
    assert_eq!(finish(&[track, UNIT], 60), finish(&[UNIT], 60));
}
