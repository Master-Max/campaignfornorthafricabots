//! Printed §8.37 (PDF p. 70), Clear / Mot: 2 CP for each entry.
//! §§49.13–16 (PDF p. 67): one tank TOE point at rate 4, basic CPA 15
//! (capacity 12). Only onboard fuel is available at the starting hex.
//! Eligibility, clear crossings in either direction and one order per segment
//! are fixture assumptions. No refuelling or carry between segments.

use cna_engine::protocol::{Move, Receipt, Reject, View};
use cna_engine::referee::{Record, Referee, ReplayError, Scenario};
use cna_engine::route::Board;

const OWNER: &str = "01";
const OTHER: &str = "1";

// Hand totals (entries, half CP, Fuel). Count each entry even on returning
// to the origin. Apply §49.13's fraction clause once to the entire trip.
// Six entries reproduce the printed 12 CP / 12 Fuel example. Eight would
// exceed both fixture limits, so only rejection is observable in that row.
const BILLS: [(usize, u32, u32); 8] = [
    (1, 4, 4),
    (2, 8, 4),
    (3, 12, 8),
    (4, 16, 8),
    (5, 20, 8),
    (6, 24, 12),
    (7, 28, 12),
    (8, 32, 16),
];

const OUT_AND_BACK: [&str; 9] = [
    "B1219", "B1220", "B1221", "B1222", "B1223", "B1224", "B1225", "B1224", "B1223",
];
const REVERSALS: [&str; 9] = [
    "B1219", "B1220", "B1219", "B1220", "B1219", "B1220", "B1219", "B1220", "B1219",
];

fn check_state(server: &Referee, view: &View, records: &[Record]) {
    assert_eq!(server.view(OWNER).unwrap(), *view);
    assert_eq!(server.view(OTHER), Err(Reject::WrongSeat));
    assert_eq!(server.history(), records);
}

fn exercise(path: &[&str], budget: u32, fuel: u32, half_cp: u32, bill: u32) {
    let setup = Scenario::new(Board::example(), OWNER, path[0], budget, fuel).unwrap();
    let mut server = Referee::new(setup.clone());
    let initial = View {
        revision: 0,
        hex: path[0].into(),
        remaining_half_cp: budget,
        onboard_fuel: fuel,
        segment_closed: false,
    };
    let order = Move {
        expected_revision: 0,
        path,
    };
    check_state(&server, &initial, &[]);
    assert_eq!(server.submit(OTHER, order), Err(Reject::WrongSeat));
    check_state(&server, &initial, &[]);

    // When both balances are short, CP takes priority in this API only.
    let expected = if budget < half_cp {
        Err(Reject::OverBudget)
    } else if fuel < bill {
        Err(Reject::InsufficientFuel)
    } else {
        Ok(Receipt {
            spent_half_cp: half_cp,
            spent_fuel: bill,
            after: View {
                revision: 1,
                hex: path.last().unwrap().to_string(),
                remaining_half_cp: budget - half_cp,
                onboard_fuel: fuel - bill,
                segment_closed: true,
            },
        })
    };
    assert_eq!(
        server.submit(OWNER, order),
        expected,
        "{path:?}, half CP={budget}, Fuel={fuel}"
    );
    let mut history = Vec::new();
    if let Ok(receipt) = expected {
        history.push(Record {
            seat: OWNER.into(),
            expected_revision: 0,
            path: path.iter().map(|id| id.to_string()).collect(),
            receipt,
        });
    }
    let terminal = history
        .first()
        .map_or(&initial, |record| &record.receipt.after);
    check_state(&server, terminal, &history);
    for _ in 0..2 {
        let replay = Referee::replay(setup.clone(), server.history(), terminal.revision).unwrap();
        check_state(&replay, terminal, &history);
    }
}

#[test]
fn clear_entries_across_all_starting_balances() {
    for route in [&OUT_AND_BACK, &REVERSALS] {
        for (entries, half_cp, bill) in BILLS {
            for budget in 0..=30 {
                for fuel in 0..=12 {
                    exercise(&route[..=entries], budget, fuel, half_cp, bill);
                }
            }
        }
    }
}

#[test]
fn provisional_single_crossing_with_two_cp_and_two_fuel_is_rejected() {
    // Printed §49.19 (PDF p. 106), 2 CP / rate 4, gives 1.6 Fuel.
    // Two Fuel would suffice there. §49.13's fraction clause charges 4.
    let setup = Scenario::new(Board::example(), OWNER, "B1219", 4, 2).unwrap();
    let mut server = Referee::new(setup);
    let before = server.view(OWNER).unwrap();
    let order = Move {
        expected_revision: 0,
        path: &OUT_AND_BACK[..=1],
    };
    assert_eq!(server.submit(OWNER, order), Err(Reject::InsufficientFuel));
    check_state(&server, &before, &[]);
}

#[test]
fn replay_checks_each_field_and_the_single_record_limit() {
    use ReplayError::{HistoryLength, OutcomeMismatch, Rejected};
    let setup = Scenario::new(Board::example(), OWNER, "B1219", 30, 12).unwrap();
    let mut server = Referee::new(setup.clone());
    server
        .submit(
            OWNER,
            Move {
                expected_revision: 0,
                path: &OUT_AND_BACK[..=3],
            },
        )
        .unwrap();
    let original = &server.history()[0];
    let reject = |records: &[Record], revision, error| {
        assert_eq!(
            Referee::replay(setup.clone(), records, revision).err(),
            Some(error)
        );
    };
    reject(&[], 1, HistoryLength);
    reject(server.history(), 0, HistoryLength);
    reject(&[original.clone(), original.clone()], 2, HistoryLength);

    let corrupt = |edit: fn(&mut Record), error| {
        let mut record = original.clone();
        edit(&mut record);
        reject(&[record], 1, error);
    };
    corrupt(|r| r.seat = OTHER.into(), Rejected(Reject::WrongSeat));
    corrupt(|r| r.expected_revision = 1, Rejected(Reject::StaleRevision));
    corrupt(
        |r| r.path[1] = "B1225".into(),
        Rejected(Reject::UnsupportedEdge),
    );
    // A legal last step in the opposite direction changes only the destination.
    corrupt(|r| r.path[3] = "B1220".into(), OutcomeMismatch);
    corrupt(|r| r.receipt.spent_half_cp += 1, OutcomeMismatch);
    corrupt(|r| r.receipt.spent_fuel += 1, OutcomeMismatch);
    corrupt(|r| r.receipt.after.revision = 0, OutcomeMismatch);
    corrupt(|r| r.receipt.after.hex = "B1220".into(), OutcomeMismatch);
    corrupt(|r| r.receipt.after.remaining_half_cp += 1, OutcomeMismatch);
    corrupt(|r| r.receipt.after.onboard_fuel += 1, OutcomeMismatch);
    corrupt(|r| r.receipt.after.segment_closed = false, OutcomeMismatch);
}
