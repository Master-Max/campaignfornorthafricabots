//! Sparse, certified snapshots from engine/fixtures/campaign-boundaries.md.
//! §§29.1, 64.2, 64.71–76 and September 063/064. No intervening play,
//! map occupation, convoy search, setup, placement or elapsed time inferred.
//! One trusted Commonwealth seat controls a single illustrative battalion.
use cna_engine::{
    calendar::{CampaignDate, LAST_TURN},
    victory::*,
    weather::{self, Area, Reading, SeasonBasis, Section, Weather},
    Side::{self, Axis, Commonwealth},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Unit {
    pub id: &'static str,
    pub formation: Formation,
    pub arm: Arm,
    pub stage_start: Origin,
    pub toe: u32,
    pub maximum: u32,
    pub mandatory: bool,
    pub months_since_return: Option<u32>,
}

pub const CAIRO: Unit = Unit {
    id: "01",
    formation: Formation::CombatBattalion,
    arm: Arm::Infantry,
    stage_start: Origin::Cairo,
    toe: 75,
    maximum: 100,
    mandatory: false,
    months_since_return: None,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Open {
        local_e: Weather,
        present: Option<Unit>,
    },
    Completed,
    DisputedWeather,
    Automatic(Side),
    DisputedVictory,
    Final {
        axis_half: i128,
        cw_half: i128,
        verdict: Verdict,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct View {
    pub date: CampaignDate,
    pub stage: u8,
    pub status: Status,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision {
    Wait,
    Withdraw(&'static str),
    Stop,
}

pub fn decide(view: View) -> Decision {
    match view.status {
        // Practice preference: don't start a new absence in the final stage.
        Status::Open {
            present: Some(u), ..
        } if (view.date.turn(), view.stage) < (LAST_TURN, 3)
            && !u.mandatory
            && matches!(
                u.formation,
                Formation::CombatBattalion | Formation::BattalionEquivalent
            )
            && matches!(
                u.arm,
                Arm::Infantry | Arm::Armour | Arm::Artillery | Arm::AntiTank
            )
            && matches!(u.stage_start, Origin::Cairo | Origin::Alexandria)
            && u.maximum > 0
            && u.toe <= u.maximum
            && 4 * u64::from(u.toe) >= 3 * u64::from(u.maximum)
            && matches!(u.months_since_return, None | Some(6..)) =>
        {
            Decision::Withdraw(u.id)
        }
        Status::Open { .. } | Status::Completed => Decision::Wait,
        _ => Decision::Stop,
    }
}

// Everything below belongs to the trusted host, including the entire trace.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Snapshot {
    pub turn: u8,
    pub stage: u8,
    pub completed: bool,
    pub held_both: bool,
    pub axis: &'static [AxisUnit],
    pub own: Unit,
    /// Certified completed weeks for the current absence at this checkpoint.
    pub weeks: Option<u32>,
    pub returning: bool,
}

pub const COMBAT: AxisUnit = AxisUnit {
    kind: UnitKind::Combat,
    capital_occupant: false,
    truck_mp: Some(60),
};

pub fn opening(turn: u8, stage: u8) -> Snapshot {
    Snapshot {
        turn,
        stage,
        completed: false,
        held_both: false,
        axis: &[COMBAT],
        own: CAIRO,
        weeks: None,
        returning: false,
    }
}

pub fn closing(turn: u8, stage: u8) -> Snapshot {
    Snapshot {
        completed: true,
        ..opening(turn, stage)
    }
}

#[derive(Debug, PartialEq)]
pub struct Step {
    pub snapshot: Snapshot,
    pub draws: Vec<u8>,
    pub season: SeasonBasis,
    pub view: View,
    pub decision: Decision,
    pub response: Option<Result<(), WithdrawalError>>,
}

#[derive(Debug, PartialEq)]
pub struct Trace {
    pub start: Start,
    pub reading: Option<Reading>,
    pub steps: Vec<Step>,
    pub ledger: WithdrawalLedger<'static>,
}

const SEAT: &str = "CW";

fn submit(
    ledger: &mut WithdrawalLedger<'static>,
    unit: Option<Unit>,
    id: &str,
) -> Result<(), WithdrawalError> {
    let u = unit
        .filter(|u| u.id == id)
        .ok_or(WithdrawalError::InvalidDeparture)?;
    ledger
        .submit(
            Commonwealth,
            SEAT,
            Commonwealth,
            Withdrawal {
                unit: u.id,
                mandatory: u.mandatory,
                formation: u.formation,
                arm: u.arm,
                stage_start: u.stage_start,
                toe: u.toe,
                maximum_toe: u.maximum,
                weeks_gone: 0,
                returned: false,
                months_since_return: u.months_since_return,
            },
        )
        .map(|_| ())
}

// §64.73–74 independent final facts: qualifying Axis Tobruk and CW Crusader I.
// These are fixed fixture inputs, never inferred from the automatic predicates.
fn final_facts<'a>(ledger: &'a WithdrawalLedger<'static>) -> Ledgers<'a> {
    Ledgers {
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
        withdrawals: ledger.records(),
    }
}

pub fn run(
    start: Start,
    reading: Option<Reading>,
    marks: &[Snapshot],
    dice: &[u8],
    mut policy: impl FnMut(View) -> Decision,
) -> Trace {
    let mut ledger = WithdrawalLedger::new(SEAT);
    let mut dice = dice.iter().copied();
    let mut steps = Vec::new();
    let mut previous = None;
    for &s in marks {
        let key = (s.turn, s.stage, s.completed);
        assert!(previous < Some(key), "out of order fixture");
        previous = Some(key);
        let date = CampaignDate::from_turn(s.turn).unwrap();
        assert_eq!(s.own.id, CAIRO.id, "one controlled battalion");
        assert!(!s.returning || s.weeks.is_some(), "undated return");
        if let Some(weeks) = s.weeks {
            let index = ledger
                .records()
                .len()
                .checked_sub(1)
                .expect("active absence");
            if s.returning {
                ledger
                    .return_unit(Commonwealth, SEAT, index, weeks)
                    .unwrap();
            } else {
                ledger.record_weeks(index, weeks).unwrap();
            }
        }
        let at = Checkpoint {
            start,
            turn: date.turn(),
            stage: s.stage,
            stage_completed: s.completed,
        };
        let position = Position {
            held_both_for_full_turn: s.held_both,
            axis: s.axis,
        };
        let final_stage = key == (LAST_TURN, 3, true);
        // Do not supply final points at all until an automatic win is ruled out.
        let result = match evaluate(at, position, None) {
            Err(Error::MissingLedgers) if final_stage => {
                assert!(
                    s.weeks.is_some() || ledger.records().iter().all(|w| w.returned),
                    "missing certified absence length at scoring"
                );
                evaluate(at, position, Some(final_facts(&ledger))).unwrap()
            }
            other => other.unwrap(),
        };
        let mut draws = Vec::new();
        let status = match result {
            Outcome::Automatic(side) => Status::Automatic(side),
            Outcome::SimultaneousClaims => Status::DisputedVictory,
            Outcome::Scored {
                axis,
                commonwealth,
                verdict,
            } => Status::Final {
                axis_half: axis.half_vp(),
                cw_half: commonwealth.half_vp(),
                verdict,
            },
            Outcome::Continuing if s.completed => Status::Completed,
            Outcome::Continuing => {
                draws.extend(dice.by_ref().take(2));
                let mut weather = date.weather(reading, &draws);
                if weather == Err(weather::Error::MissingLocationDie) {
                    draws.push(dice.next().expect("location die"));
                    weather = date.weather(reading, &draws);
                }
                match weather {
                    Err(weather::Error::AmbiguousSeason) => Status::DisputedWeather,
                    Ok(w) => Status::Open {
                        local_e: w.at(Area::Ordinary(Section::E)).unwrap(),
                        present: (!ledger.records().iter().any(|w| !w.returned)).then_some(s.own),
                    },
                    Err(e) => panic!("invalid fixture dice {e:?}"),
                }
            }
        };
        let view = View {
            date,
            stage: s.stage,
            status,
        };
        let decision = policy(view);
        let response = match decision {
            Decision::Withdraw(id) => Some(match status {
                Status::Open { present, .. } => submit(&mut ledger, present, id),
                _ => Err(WithdrawalError::InvalidDeparture),
            }),
            _ => None,
        };
        steps.push(Step {
            snapshot: s,
            draws,
            season: date.season(reading),
            view,
            decision,
            response,
        });
        if !matches!(status, Status::Open { .. } | Status::Completed) {
            break;
        }
    }
    Trace {
        start,
        reading,
        steps,
        ledger,
    }
}

pub fn replay(trace: &Trace) -> Trace {
    let marks: Vec<_> = trace.steps.iter().map(|s| s.snapshot).collect();
    let dice: Vec<_> = trace
        .steps
        .iter()
        .flat_map(|s| s.draws.iter().copied())
        .collect();
    let mut inputs = trace.steps.iter();
    let result = run(trace.start, trace.reading, &marks, &dice, |view| {
        let step = inputs.next().unwrap();
        assert_eq!(step.view, view);
        step.decision
    });
    assert_eq!(&result, trace);
    result
}

#[cfg(not(test))]
fn main() {
    println!("Independent campaign milestones, private host trace. No intervening play.");
    for (start, first) in [
        (Start::ItalianOffensive, opening(1, 1)),
        (Start::DesertFox, opening(26, 3)),
    ] {
        let weak = Snapshot {
            own: Unit { toe: 74, ..CAIRO },
            ..first
        };
        let end = Snapshot {
            weeks: Some(6),
            ..closing(111, 3)
        };
        let trace = run(
            start,
            None,
            &[weak, opening(106, 1), closing(111, 2), end],
            &[5, 6, 3, 1, 1],
            decide,
        );
        replay(&trace);
        for step in trace.steps {
            println!(
                "{start:?} {:?} stage {} {:?} {:?}",
                step.view.date.date(),
                step.view.stage,
                step.view.status,
                step.decision
            );
        }
    }
}
