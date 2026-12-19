//! Campaign only, §§64.2, 64.71–76 (PDF pp. 88–89). Host-side snapshot
//! evaluation. Call at each potential ending, including the opening of 35/1,
//! and stop at the first ending. Never expose the underlying ledgers to seats.
//!
//! The host must join the selected §60/61 setup, stage history, map footprints,
//! combat classification, convoy paths, dump supply, actual consumption rates,
//! adjusted production (§§64.53–54), and dated removal/return records. Missing
//! evidence must stay pending. Empty slices mean certified absence.
//! The pp. 45–46 addenda do not change §64.7. §20.63 changes scheduling,
//! which does not by itself establish how many replacements were used.

use crate::Side;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Start {
    ItalianOffensive,
    DesertFox,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Checkpoint {
    pub start: Start,
    pub turn: u8,
    pub stage: u8,
    pub stage_completed: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnitKind {
    Combat,
    Air,
    CoastalShipping,
    Other,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AxisUnit {
    pub kind: UnitKind,
    /// One of the occupying units counted by the host for §64.71.
    pub capital_occupant: bool,
    /// Least truck MP by convoy route to a dump that can itself be supplied
    /// by ANY means from Tobruk or Tripoli. None = no such route. As in
    /// §64.72 we measure the truck leg to the dump, not a second truck leg.
    pub truck_mp: Option<u32>,
}

#[derive(Clone, Copy, Debug)]
pub struct Position<'a> {
    /// Continuous Axis occupation of every hex of BOTH cities for a full
    /// Game-Turn. Requires history, not three end-of-stage observations.
    /// The host adjudicates occupation and elapsed time. §64.73's stock
    /// tests concern final geographical points. Check supply at evaluation.
    pub held_both_for_full_turn: bool,
    /// All on-map Axis units, including every counted capital occupant.
    pub axis: &'a [AxisUnit],
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Place {
    MersaMatruh,
    SidiBarrani,
    Siwa,
    Jalo,
    Giarabub,
    Bardia,
    Sollum,
    Tobruk,
    Derna,
    Benghazi,
}

impl Place {
    // §64.73 p. 88. The faint mark next to Sollum's 10 is scan noise
    // per data/rule-corrections/notes/086-090.md.
    fn points(self, side: Side) -> i128 {
        let (axis, commonwealth) = match self {
            Self::MersaMatruh => (100, 10),
            Self::SidiBarrani => (50, 10),
            Self::Siwa => (20, 10),
            Self::Jalo => (10, 20),
            Self::Giarabub => (15, 10),
            Self::Bardia => (100, 50),
            Self::Sollum => (25, 10),
            Self::Tobruk => (200, 100),
            Self::Derna => (25, 50),
            Self::Benghazi => (75, 100),
        };
        match side {
            Side::Axis => axis,
            Side::Commonwealth => commonwealth,
        }
    }
}

/// One unit in a scoring hex. All endurance figures are whole capabilities
/// jointly achievable with that unit's supplies, including all its weapons.
#[derive(Clone, Copy, Debug)]
pub struct Occupant {
    pub place: Place,
    pub side: Side,
    pub combat: bool,
    pub toe: u32,
    pub stores_weeks: u32,
    pub water_weeks: u32,
    pub firings: u32,
    pub movement_cp: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReplacementKind {
    Plane,
    Truck,
    Infantry,
    Other,
}

/// One disjoint Production Chart allocation after campaign adjustments.
/// Exclude reinforcement-track arrivals and other non-production sources.
#[derive(Clone, Copy, Debug)]
pub struct Production {
    pub side: Side,
    pub kind: ReplacementKind,
    pub allotted: u32,
    pub used: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Arm {
    Infantry,
    Armour,
    Artillery,
    AntiTank,
    AntiAircraft,
    Other,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Formation {
    CombatBattalion,
    BattalionEquivalent,
    Company,
    Other,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Origin {
    Alexandria,
    Cairo,
    Elsewhere,
}

/// Commonwealth absence, chronological per stable unit identifier. §§20.8–9
/// (p. 32), 64.75. The host verifies return placement/stacking (§20.14,
/// p. 31), counts credited weeks through return or game end, and measures
/// completed calendar months from the last voluntary return to this departure.
/// No conversion of partial weeks or months to a fixed number of stages.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Withdrawal<'a> {
    pub unit: &'a str,
    pub mandatory: bool,
    pub formation: Formation,
    pub arm: Arm,
    pub stage_start: Origin,
    pub toe: u32,
    pub maximum_toe: u32,
    pub weeks_gone: u32,
    pub returned: bool,
    pub months_since_return: Option<u32>,
}

#[derive(Clone, Copy, Debug)]
pub struct Ledgers<'a> {
    pub occupants: &'a [Occupant],
    pub production: &'a [Production],
    pub withdrawals: &'a [Withdrawal<'a>],
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Score {
    pub geographical_vp: i128,
    pub replacement_vp: i128,
    pub withdrawal_half_vp: i128,
}

impl Score {
    pub fn half_vp(self) -> i128 {
        2 * (self.geographical_vp + self.replacement_vp) + self.withdrawal_half_vp
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Level {
    Marginal,
    Decisive,
    Smashing,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Verdict {
    Draw,
    Victory(Side, Level),
    /// §64.76 supplies no ratio for a zero or negative denominator, even 0:0.
    UndefinedRatio,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Continuing,
    Automatic(Side),
    /// Both predicates can hold when the capital routes cost 61–90 MP.
    /// The print gives no explicit tie-break.
    SimultaneousClaims,
    Scored {
        axis: Score,
        commonwealth: Score,
        verdict: Verdict,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidCheckpoint,
    ImpossibleDuration,
    MissingOccupants,
    MissingLedgers,
    Contested(Place),
    OverdrawnProduction,
    InvalidWithdrawal,
    InvalidReturnHistory,
}

// Exact half-points. Even a usize::MAX-length slice of u32 awards on a
// 64-bit host fits i128, including the multipliers for ratio comparison.
fn compare(axis: i128, commonwealth: i128) -> Verdict {
    let (high, low, side) = if axis > commonwealth {
        (axis, commonwealth, Side::Axis)
    } else {
        (commonwealth, axis, Side::Commonwealth)
    };
    if low <= 0 {
        return Verdict::UndefinedRatio;
    }
    if high == low {
        return Verdict::Draw;
    }
    let level = if 2 * high <= 3 * low {
        Level::Marginal
    } else if 2 * high <= 5 * low {
        Level::Decisive
    } else {
        Level::Smashing
    };
    Verdict::Victory(side, level)
}

/// Host-only record of accepted §64.75 voluntary absences. The host assigns
/// one Commonwealth seat for this fixture. The rule names the player, not
/// a specific staff role. Never send the ledger or its indices to policy.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WithdrawalLedger<'a> {
    seat: &'a str,
    records: Vec<Withdrawal<'a>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WithdrawalError {
    Unauthorized,
    InvalidDeparture,
    InvalidHistory,
}

impl<'a> WithdrawalLedger<'a> {
    pub fn new(commonwealth_seat: &'a str) -> Self {
        Self {
            seat: commonwealth_seat,
            records: Vec::new(),
        }
    }

    /// Host supplies authenticated identity and authoritative unit facts,
    /// including ownership and elapsed calendar months. A seat proposes
    /// only a unit ID. Success returns the host's stable absence index.
    ///
    /// §64.75A explicitly requires a stage-start city. We also decline to
    /// open a points record for non-awarding classes or strength. This
    /// does not decide whether another rule permits their removal.
    /// Mandatory track events belong outside this voluntary ledger.
    pub fn submit(
        &mut self,
        side: Side,
        actor: &str,
        owner: Side,
        departure: Withdrawal<'a>,
    ) -> Result<usize, WithdrawalError> {
        self.authorize(side, actor)?;
        if owner != Side::Commonwealth
            || departure.mandatory
            || departure.returned
            || departure.weeks_gone != 0
        {
            return Err(WithdrawalError::InvalidDeparture);
        }
        let previous = self.records.iter().rev().find(|w| w.unit == departure.unit);
        validate_departure(&departure, previous.map(|w| w.returned)).map_err(
            |error| match error {
                Error::InvalidReturnHistory => WithdrawalError::InvalidHistory,
                _ => WithdrawalError::InvalidDeparture,
            },
        )?;
        let index = self.records.len();
        self.records.push(departure);
        Ok(index)
    }

    fn authorize(&self, side: Side, actor: &str) -> Result<(), WithdrawalError> {
        if side != Side::Commonwealth || actor.is_empty() || actor != self.seat {
            return Err(WithdrawalError::Unauthorized);
        }
        Ok(())
    }

    /// Host updates completed weeks since departure through return or game end.
    pub fn record_weeks(&mut self, index: usize, weeks: u32) -> Result<(), WithdrawalError> {
        let w = self
            .records
            .get_mut(index)
            .ok_or(WithdrawalError::InvalidHistory)?;
        if w.returned || weeks < w.weeks_gone {
            return Err(WithdrawalError::InvalidHistory);
        }
        w.weeks_gone = weeks;
        Ok(())
    }

    /// Host resolves the requested unit to the original absence and checks
    /// placement before committing. A stale return cannot close a later absence.
    pub fn return_unit(
        &mut self,
        side: Side,
        actor: &str,
        index: usize,
        weeks: u32,
    ) -> Result<(), WithdrawalError> {
        self.authorize(side, actor)?;
        self.record_weeks(index, weeks)?;
        self.records[index].returned = true;
        Ok(())
    }

    pub fn records(&self) -> &[Withdrawal<'a>] {
        &self.records
    }
}

fn validate_departure(w: &Withdrawal<'_>, previous_returned: Option<bool>) -> Result<(), Error> {
    if w.unit.is_empty()
        || !matches!(
            w.formation,
            Formation::CombatBattalion | Formation::BattalionEquivalent
        )
        || !matches!(
            w.arm,
            Arm::Infantry | Arm::Armour | Arm::Artillery | Arm::AntiTank
        )
        || w.stage_start == Origin::Elsewhere
        || w.maximum_toe == 0
        || w.toe > w.maximum_toe
        || 4 * u64::from(w.toe) < 3 * u64::from(w.maximum_toe)
    {
        return Err(Error::InvalidWithdrawal);
    }
    match (previous_returned, w.months_since_return) {
        (None, None) | (Some(true), Some(6..)) => Ok(()),
        _ => Err(Error::InvalidReturnHistory),
    }
}

fn withdrawal_half_vp(records: &[Withdrawal<'_>]) -> Result<i128, Error> {
    let mut history = BTreeMap::new();
    let mut result = 0;
    for w in records {
        if w.mandatory {
            continue;
        }
        let previous = history.get(w.unit).copied();
        validate_departure(w, previous.map(|(returned, _)| returned))?;
        let credited = previous.map_or(0, |(_, prior)| prior);
        // Three points per unit across absences. Returns never reset the
        // gross cap and each costs two points, even for a short absence.
        let earned = w.weeks_gone.min(6 - credited);
        result += i128::from(earned) - if w.returned { 4 } else { 0 };
        history.insert(w.unit, (w.returned, credited + earned));
    }
    Ok(result)
}

fn score(facts: Ledgers<'_>) -> Result<Outcome, Error> {
    let mut axis = Score::default();
    let mut commonwealth = Score::default();
    let mut occupied = BTreeMap::new();
    for u in facts.occupants {
        let qualifies = u.combat
            && u.toe >= 1
            && u.stores_weeks >= 1
            && u.water_weeks >= 1
            && u.firings >= 3
            && u.movement_cp >= 20;
        if !qualifies {
            continue;
        }
        if occupied
            .insert(u.place, u.side)
            .is_some_and(|prior| prior != u.side)
        {
            return Err(Error::Contested(u.place));
        }
    }
    for (place, side) in occupied {
        let points = place.points(side);
        match side {
            Side::Axis => axis.geographical_vp += points,
            Side::Commonwealth => commonwealth.geographical_vp += points,
        }
    }
    for p in facts.production {
        let unused = p
            .allotted
            .checked_sub(p.used)
            .ok_or(Error::OverdrawnProduction)?;
        match (p.side, p.kind) {
            (_, ReplacementKind::Plane | ReplacementKind::Truck)
            | (Side::Commonwealth, ReplacementKind::Infantry) => (),
            (Side::Axis, _) => axis.replacement_vp += i128::from(unused),
            (Side::Commonwealth, _) => commonwealth.replacement_vp += i128::from(unused),
        }
    }
    commonwealth.withdrawal_half_vp = withdrawal_half_vp(facts.withdrawals)?;
    Ok(Outcome::Scored {
        axis,
        commonwealth,
        verdict: compare(axis.half_vp(), commonwealth.half_vp()),
    })
}

/// Automatic wins take priority even at completion of 111/3. Only then, if
/// neither applies, must the host supply complete final ledgers.
pub fn evaluate(
    at: Checkpoint,
    position: Position<'_>,
    final_ledgers: Option<Ledgers<'_>>,
) -> Result<Outcome, Error> {
    let first = match at.start {
        Start::ItalianOffensive => (1, 1),
        Start::DesertFox => (26, 3),
    };
    if !(1..=3).contains(&at.stage) || (at.turn, at.stage) < first || at.turn > 111 {
        return Err(Error::InvalidCheckpoint);
    }
    // Even a rolling full turn requires three completed stages since setup.
    let elapsed =
        3 * u16::from(at.turn - first.0) + u16::from(at.stage) + u16::from(at.stage_completed)
            - u16::from(first.1);
    if position.held_both_for_full_turn && elapsed < 3 {
        return Err(Error::ImpossibleDuration);
    }
    let mut occupants = position
        .axis
        .iter()
        .filter(|u| u.capital_occupant)
        .peekable();
    if position.held_both_for_full_turn && occupants.peek().is_none() {
        return Err(Error::MissingOccupants);
    }
    let axis =
        position.held_both_for_full_turn && occupants.all(|u| matches!(u.truck_mp, Some(0..=90)));
    let commonwealth = at.turn >= 35
        && !position
            .axis
            .iter()
            .any(|u| u.kind == UnitKind::Combat && matches!(u.truck_mp, Some(0..=60)));
    match (axis, commonwealth) {
        (true, true) => Ok(Outcome::SimultaneousClaims),
        (true, false) => Ok(Outcome::Automatic(Side::Axis)),
        (false, true) => Ok(Outcome::Automatic(Side::Commonwealth)),
        (false, false) if (at.turn, at.stage, at.stage_completed) == (111, 3, true) => {
            score(final_ledgers.ok_or(Error::MissingLedgers)?)
        }
        _ => Ok(Outcome::Continuing),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Side::{Axis, Commonwealth};
    const END: Checkpoint = Checkpoint {
        start: Start::ItalianOffensive,
        turn: 111,
        stage: 3,
        stage_completed: true,
    };
    const UNIT: AxisUnit = AxisUnit {
        kind: UnitKind::Combat,
        capital_occupant: true,
        truck_mp: Some(60),
    };
    const POSITION: Position = Position {
        held_both_for_full_turn: false,
        axis: &[UNIT],
    };
    const EMPTY: Ledgers = Ledgers {
        occupants: &[],
        production: &[],
        withdrawals: &[],
    };
    const GARRISON: Occupant = Occupant {
        place: Place::Tobruk,
        side: Axis,
        combat: true,
        toe: 1,
        stores_weeks: 1,
        water_weeks: 1,
        firings: 3,
        movement_cp: 20,
    };
    const ABSENCE: Withdrawal = Withdrawal {
        unit: "01",
        mandatory: false,
        formation: Formation::CombatBattalion,
        arm: Arm::Infantry,
        stage_start: Origin::Cairo,
        toe: 3,
        maximum_toe: 4,
        weeks_gone: 1,
        returned: false,
        months_since_return: None,
    };

    #[test]
    fn campaign_bounds_and_completion() {
        for (start, turn, stage) in [(Start::ItalianOffensive, 1, 1), (Start::DesertFox, 26, 3)] {
            let first = Checkpoint {
                start,
                turn,
                stage,
                stage_completed: false,
            };
            assert_eq!(evaluate(first, POSITION, None), Ok(Outcome::Continuing));
            assert_eq!(
                evaluate(
                    first,
                    Position {
                        held_both_for_full_turn: true,
                        ..POSITION
                    },
                    None
                ),
                Err(Error::ImpossibleDuration)
            );
            for bad in [
                Checkpoint {
                    turn: turn - 1,
                    ..first
                },
                Checkpoint {
                    stage: stage - 1,
                    ..first
                },
                Checkpoint { stage: 4, ..first },
                Checkpoint { turn: 112, ..first },
            ] {
                assert_eq!(evaluate(bad, POSITION, None), Err(Error::InvalidCheckpoint));
            }
            let last = Checkpoint { start, ..END };
            assert_eq!(
                evaluate(
                    Checkpoint {
                        stage_completed: false,
                        ..last
                    },
                    POSITION,
                    Some(EMPTY)
                ),
                Ok(Outcome::Continuing)
            );
            assert_eq!(evaluate(last, POSITION, None), Err(Error::MissingLedgers));
            assert!(matches!(
                evaluate(last, POSITION, Some(EMPTY)),
                Ok(Outcome::Scored {
                    verdict: Verdict::UndefinedRatio,
                    ..
                })
            ));
        }
    }

    #[test]
    fn every_capital_occupant_needs_a_route_and_full_hold() {
        let at = Checkpoint { turn: 1, ..END };
        let held = Position {
            held_both_for_full_turn: true,
            axis: &[],
        };
        assert_eq!(evaluate(at, held, None), Err(Error::MissingOccupants));
        for (truck_mp, expected) in [
            (Some(90), Outcome::Automatic(Axis)),
            (Some(91), Outcome::Continuing),
            (None, Outcome::Continuing),
        ] {
            let units = [
                UNIT,
                AxisUnit { truck_mp, ..UNIT },
                AxisUnit {
                    capital_occupant: false,
                    truck_mp: None,
                    ..UNIT
                },
            ];
            assert_eq!(
                evaluate(
                    at,
                    Position {
                        axis: &units,
                        ..held
                    },
                    None
                ),
                Ok(expected)
            );
            assert_eq!(
                evaluate(
                    at,
                    Position {
                        axis: &units,
                        ..POSITION
                    },
                    None
                ),
                Ok(Outcome::Continuing)
            );
        }
    }

    #[test]
    fn first_stage_35_and_final_automatic_precedence() {
        let opening = Checkpoint {
            turn: 35,
            stage: 1,
            stage_completed: false,
            ..END
        };
        let isolated = Position {
            axis: &[],
            ..POSITION
        };
        assert_eq!(
            evaluate(Checkpoint { turn: 34, ..END }, isolated, None),
            Ok(Outcome::Continuing)
        );
        assert_eq!(
            evaluate(opening, isolated, None),
            Ok(Outcome::Automatic(Commonwealth))
        );
        assert_eq!(evaluate(opening, POSITION, None), Ok(Outcome::Continuing));
        let units = [
            AxisUnit {
                truck_mp: Some(61),
                ..UNIT
            },
            AxisUnit {
                kind: UnitKind::Air,
                capital_occupant: false,
                ..UNIT
            },
            AxisUnit {
                kind: UnitKind::CoastalShipping,
                capital_occupant: false,
                ..UNIT
            },
            AxisUnit {
                kind: UnitKind::Other,
                capital_occupant: false,
                ..UNIT
            },
        ];
        assert_eq!(
            evaluate(
                END,
                Position {
                    axis: &units,
                    ..POSITION
                },
                None
            ),
            Ok(Outcome::Automatic(Commonwealth))
        );
        assert_eq!(
            evaluate(
                END,
                Position {
                    held_both_for_full_turn: true,
                    axis: &units
                },
                None
            ),
            Ok(Outcome::SimultaneousClaims)
        );
        assert_eq!(
            evaluate(
                END,
                Position {
                    held_both_for_full_turn: true,
                    ..POSITION
                },
                None
            ),
            Ok(Outcome::Automatic(Axis))
        );
    }

    #[test]
    fn printed_geographical_columns() {
        use Place::*;
        let places = [
            MersaMatruh,
            SidiBarrani,
            Siwa,
            Jalo,
            Giarabub,
            Bardia,
            Sollum,
            Tobruk,
            Derna,
            Benghazi,
        ];
        assert_eq!(
            places.map(|p| p.points(Axis)),
            [100, 50, 20, 10, 15, 100, 25, 200, 25, 75]
        );
        assert_eq!(
            places.map(|p| p.points(Commonwealth)),
            [10, 10, 10, 20, 10, 50, 10, 100, 50, 100]
        );
    }

    #[test]
    fn no_pooling_or_duplicate_awards() {
        let u = GARRISON;
        let short = [
            Occupant { combat: false, ..u },
            Occupant { toe: 0, ..u },
            Occupant {
                stores_weeks: 0,
                ..u
            },
            Occupant {
                water_weeks: 0,
                ..u
            },
            Occupant { firings: 2, ..u },
            Occupant {
                movement_cp: 19,
                ..u
            },
        ];
        assert!(matches!(
            score(Ledgers {
                occupants: &short,
                ..EMPTY
            }),
            Ok(Outcome::Scored {
                axis: Score {
                    geographical_vp: 0,
                    ..
                },
                ..
            })
        ));
        assert!(matches!(
            score(Ledgers {
                occupants: &[u, u],
                ..EMPTY
            }),
            Ok(Outcome::Scored {
                axis: Score {
                    geographical_vp: 200,
                    ..
                },
                ..
            })
        ));
        assert_eq!(
            score(Ledgers {
                occupants: &[
                    u,
                    Occupant {
                        side: Commonwealth,
                        ..u
                    }
                ],
                ..EMPTY
            }),
            Err(Error::Contested(Place::Tobruk))
        );
    }

    #[test]
    fn printed_crusader_example_and_derived_exclusions() {
        use ReplacementKind::*;
        let crusader = Production {
            kind: Other,
            side: Commonwealth,
            allotted: 35,
            used: 18,
        };
        let mut production = vec![crusader];
        for side in [Axis, Commonwealth] {
            for kind in [Plane, Truck, Infantry] {
                production.push(Production {
                    kind,
                    side,
                    allotted: 10,
                    used: 0,
                });
            }
        }
        let ledgers = Ledgers {
            production: &production,
            withdrawals: &[ABSENCE],
            occupants: &[Occupant {
                place: Place::Jalo,
                ..GARRISON
            }],
        };
        let Ok(Outcome::Scored {
            axis,
            commonwealth,
            verdict,
        }) = evaluate(END, POSITION, Some(ledgers))
        else {
            panic!()
        };
        assert_eq!((axis.replacement_vp, commonwealth.replacement_vp), (10, 17));
        assert_eq!((axis.half_vp(), commonwealth.half_vp()), (40, 35));
        assert_eq!(verdict, Verdict::Victory(Axis, Level::Marginal));
        assert_eq!(
            score(Ledgers {
                production: &[Production {
                    used: 36,
                    ..crusader
                }],
                ..EMPTY
            }),
            Err(Error::OverdrawnProduction)
        );
    }

    #[test]
    fn voluntary_eligibility_and_track_exclusion() {
        let w = ABSENCE;
        for arm in [Arm::Infantry, Arm::Armour, Arm::Artillery, Arm::AntiTank] {
            assert_eq!(
                withdrawal_half_vp(&[Withdrawal {
                    arm,
                    formation: Formation::BattalionEquivalent,
                    stage_start: Origin::Alexandria,
                    ..w
                }]),
                Ok(1)
            );
        }
        for invalid in [
            Withdrawal { toe: 2, ..w },
            Withdrawal {
                maximum_toe: 0,
                ..w
            },
            Withdrawal { toe: 5, ..w },
            Withdrawal {
                formation: Formation::Company,
                ..w
            },
            Withdrawal {
                arm: Arm::AntiAircraft,
                ..w
            },
            Withdrawal {
                arm: Arm::Other,
                ..w
            },
            Withdrawal {
                stage_start: Origin::Elsewhere,
                ..w
            },
        ] {
            assert_eq!(
                withdrawal_half_vp(&[invalid]),
                Err(Error::InvalidWithdrawal)
            );
            assert_eq!(
                withdrawal_half_vp(&[Withdrawal {
                    mandatory: true,
                    returned: true,
                    ..invalid
                }]),
                Ok(0)
            );
        }
    }

    #[test]
    fn cap_per_unit_penalty_per_return_and_six_month_wait() {
        let first = Withdrawal {
            weeks_gone: 5,
            returned: true,
            ..ABSENCE
        };
        let again = Withdrawal {
            months_since_return: Some(6),
            ..first
        };
        assert_eq!(withdrawal_half_vp(&[first, again]), Ok(-2));
        assert_eq!(
            withdrawal_half_vp(&[
                first,
                again,
                Withdrawal {
                    unit: "1",
                    weeks_gone: 7,
                    ..ABSENCE
                }
            ]),
            Ok(4)
        );
        assert_eq!(
            withdrawal_half_vp(&[
                first,
                Withdrawal {
                    months_since_return: Some(5),
                    ..again
                }
            ]),
            Err(Error::InvalidReturnHistory)
        );
        assert_eq!(
            withdrawal_half_vp(&[ABSENCE, again]),
            Err(Error::InvalidReturnHistory)
        );
        assert_eq!(
            withdrawal_half_vp(&[first, ABSENCE]),
            Err(Error::InvalidReturnHistory)
        );
        assert_eq!(
            withdrawal_half_vp(&[again]),
            Err(Error::InvalidReturnHistory)
        );
    }

    #[test]
    fn exact_ratios_in_half_points() {
        use Level::*;
        assert_eq!(compare(2, 2), Verdict::Draw);
        for (high, level) in [
            (11, Marginal),
            (15, Marginal),
            (16, Decisive),
            (25, Decisive),
            (26, Smashing),
        ] {
            assert_eq!(compare(high, 10), Verdict::Victory(Axis, level));
            assert_eq!(compare(10, high), Verdict::Victory(Commonwealth, level));
        }
        for (a, c) in [(0, 0), (0, 1), (1, 0), (1, -3)] {
            assert_eq!(compare(a, c), Verdict::UndefinedRatio);
        }
    }
}
