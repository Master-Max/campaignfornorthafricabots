//! Land-only real Supply Units (§§32.41–47, pp. 43–44). The trusted host
//! supplies the first ordinary planning turn, one die per eligible side at
//! the beginning of each turn, and advances once per Game-Turn. §5.2 II.A's
//! replacement timing and §56.21's detailed shipping example do not set
//! these horizons. The host determines the actual arrival phase within
//! the due turn. No clock completion, cargo movement or merging into dumps.
//!
//! Start with an empty pipeline. §32.41 initial stocks and §32.43 extra
//! planning to prime a scenario are separate inputs outside this exercise,
//! including the §64.2 mid-turn start. Missing plans never create receipts.
//! Use the calendar's four-week reading (calendar/november). GT 111 is a
//! valid campaign turn despite its extrapolated date (calendar/final-week).
//! §32.47 runs through game end. No January 1943 Axis letter is inferred.
//! September 070 flags the abstractions as untested. Use the printed §56.4
//! sequence, excluding September 107's optional monthly rearrangement.
//!
//! Keep the schedule, dice, plans and convoy data with the referee. Bind
//! orders to this game and authenticate the Commonwealth owner externally.
//! Record host inputs, decisions and receipts for replay before advancing.

pub mod arrivals;

use crate::{
    calendar::{CampaignDate, Month},
    Side,
};

// data/chart-readings/p177/{a,b}.json §32.46, die rows 1–6, columns A–G.
const AXIS: [[u8; 7]; 6] = [
    [0, 0, 1, 1, 1, 1, 2],
    [0, 1, 1, 1, 2, 2, 3],
    [1, 1, 1, 2, 2, 3, 3],
    [1, 2, 2, 3, 3, 4, 4],
    [2, 2, 3, 3, 3, 4, 5],
    [2, 3, 3, 3, 4, 4, 6],
];

// data/chart-readings/p142/{a,b}.json §32.47, die rows 1–6, periods I–III.
const COMMONWEALTH: [[u8; 3]; 6] = [
    [1, 2, 3],
    [1, 3, 4],
    [2, 3, 5],
    [2, 3, 5],
    [3, 4, 6],
    [3, 4, 7],
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Column {
    Axis(&'static str),
    Commonwealth(&'static str),
}

/// Availability for a future turn. For Axis this is only a convoy ceiling
/// (§§32.42, 32.61–65), even when the two turns have elapsed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Plan {
    pub planned: CampaignDate,
    pub due: CampaignDate,
    pub column: Column,
    pub units: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    OutsideCampaign,
    AlreadyPlanned,
    InvalidDie,
    MissingLevel,
    AllocationPending,
}

/// Check before requesting the side's host die.
pub fn due_date(planned: CampaignDate, side: Side) -> Option<CampaignDate> {
    let lead = match side {
        Side::Axis => 2,
        Side::Commonwealth => 4,
    };
    CampaignDate::from_turn(planned.turn() + lead).ok()
}

// §32.44's "(00.00)" reference follows the Tonnage Availability Letter
// headings on pp. 179 and 177. data/chart-readings/p179/{a,b}.json §56.4.
fn level(planned: CampaignDate) -> Result<u8, Error> {
    let (year, month, _) = planned.date();
    let row = match year {
        1940 => b"--------BBBB",
        1941 => b"BEFEDGCECDEA",
        1942 => b"CBBGFAFBDAGC",
        _ => return Err(Error::MissingLevel),
    };
    match row[month as usize] {
        letter @ b'A'..=b'G' => Ok(letter - b'A'),
        _ => Err(Error::MissingLevel),
    }
}

fn period(due: CampaignDate) -> usize {
    let (year, month, _) = due.date();
    match year {
        1940 => 0,
        1941 if month as u8 <= Month::April as u8 => 0,
        1941 => 1,
        1942 if month as u8 <= Month::May as u8 => 1,
        _ => 2,
    }
}

fn lookup(planned: CampaignDate, side: Side, die: u8) -> Result<Plan, Error> {
    let due = due_date(planned, side).ok_or(Error::OutsideCampaign)?;
    if !(1..=6).contains(&die) {
        return Err(Error::InvalidDie);
    }
    let row = usize::from(die - 1);
    let (column, units) = match side {
        Side::Axis => {
            let i = usize::from(level(planned)?);
            let letter = ["A", "B", "C", "D", "E", "F", "G"][i];
            (Column::Axis(letter), AXIS[row][i])
        }
        Side::Commonwealth => {
            let i = period(due);
            let label = ["I", "II", "III"][i];
            (Column::Commonwealth(label), COMMONWEALTH[row][i])
        }
    };
    Ok(Plan {
        planned,
        due,
        column,
        units,
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub cairo: u8,
    pub alexandria: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct View {
    pub turn: CampaignDate,
    pub units: u8,
    pub max_alexandria: u8,
    pub received: Option<Receipt>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Order {
    pub turn: CampaignDate,
    pub alexandria: u8,
}

pub struct Seat<'a>(&'a mut View);

impl Seat<'_> {
    pub fn view(&self) -> View {
        *self.0
    }

    pub fn submit(&mut self, order: Order) -> bool {
        let view = &mut *self.0;
        if order.turn != view.turn
            || view.received.is_some()
            || order.alexandria > view.max_alexandria
        {
            return false;
        }
        view.received = Some(Receipt {
            cairo: view.units - order.alexandria,
            alexandria: order.alexandria,
        });
        true
    }
}

impl View {
    fn on_arrival(plan: Plan) -> Self {
        // §32.42 counts this turn only. Exactly three all go to Cairo.
        let units = plan.units;
        Self {
            turn: plan.due,
            units,
            max_alexandria: if units > 3 { units / 3 } else { 0 },
            received: (units <= 3).then_some(Receipt {
                cairo: units,
                alexandria: 0,
            }),
        }
    }
}

/// Rolling host ledger. Index zero is due this turn. Index two or four
/// holds the new plan. Advancing expires the previous turn's observations.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Schedule {
    turn: CampaignDate,
    axis: [Option<Plan>; 3],
    commonwealth: [Option<Plan>; 5],
    arrival: Option<View>,
}

impl Schedule {
    pub fn new(turn: CampaignDate) -> Self {
        Self {
            turn,
            axis: [None; 3],
            commonwealth: [None; 5],
            arrival: None,
        }
    }

    pub fn turn(&self) -> CampaignDate {
        self.turn
    }

    /// Each side plans independently, including near the campaign end.
    /// A zero Axis result occupies its slot and cannot be rerolled.
    pub fn plan(&mut self, side: Side, die: u8) -> Result<Plan, Error> {
        let slot = match side {
            Side::Axis => &mut self.axis[2],
            Side::Commonwealth => &mut self.commonwealth[4],
        };
        if slot.is_some() {
            return Err(Error::AlreadyPlanned);
        }
        let plan = lookup(self.turn, side, die)?;
        *slot = Some(plan);
        Ok(plan)
    }

    /// Host handoff to future convoy work. No Axis receipt is generated.
    pub fn axis_pending(&self) -> Option<Plan> {
        self.axis[0]
    }

    /// Commonwealth can observe a forced Cairo placement, choose a split,
    /// or inspect a completed receipt. No seat is opened for a missing plan.
    pub fn seat(&mut self, authenticated: Side) -> Option<Seat<'_>> {
        if authenticated != Side::Commonwealth {
            return None;
        }
        self.arrival.as_mut().map(Seat)
    }

    /// Host certifies the previous turn's work and any Axis handoff.
    /// Unplanned slots stay empty. No automated catch-up or extra rolls.
    pub fn advance(&mut self) -> Result<(), Error> {
        if self.arrival.is_some_and(|view| view.received.is_none()) {
            return Err(Error::AllocationPending);
        }
        let next = self.turn.next_turn().ok_or(Error::OutsideCampaign)?;
        self.axis.rotate_left(1);
        self.axis[2] = None;
        self.commonwealth.rotate_left(1);
        self.commonwealth[4] = None;
        self.arrival = self.commonwealth[0].map(View::on_arrival);
        self.turn = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::DateBasis;
    use Side::*;

    fn date(turn: u8) -> CampaignDate {
        CampaignDate::from_turn(turn).unwrap()
    }

    #[test]
    fn planning_month_selects_each_axis_level_and_die_column() {
        // p.179 each campaign month, starting at September III 1940.
        for (turn, letter) in [
            (1, "B"),
            (3, "B"),
            (7, "B"),
            (11, "B"),
            (15, "B"),
            (19, "E"),
            (23, "F"),
            (27, "E"),
            (31, "D"),
            (35, "G"),
            (39, "C"),
            (43, "E"),
            (47, "C"),
            (51, "D"),
            (55, "E"),
            (59, "A"),
            (63, "C"),
            (67, "B"),
            (71, "B"),
            (75, "G"),
            (79, "F"),
            (83, "A"),
            (87, "F"),
            (91, "B"),
            (95, "D"),
            (99, "A"),
            (103, "G"),
            (107, "C"),
        ] {
            // p.177 transposed by letter. Include planning near month end
            // where the convoy would use a different level if dated by arrival.
            let column = match letter {
                "A" => [0, 0, 1, 1, 2, 2],
                "B" => [0, 1, 1, 2, 2, 3],
                "C" => [1, 1, 1, 2, 3, 3],
                "D" => [1, 1, 2, 3, 3, 3],
                "E" => [1, 2, 2, 3, 3, 4],
                "F" => [1, 2, 3, 4, 4, 4],
                "G" => [2, 3, 3, 4, 5, 6],
                _ => unreachable!(),
            };
            let last = match turn {
                1 => 2,
                107 => 109,
                _ => turn + 3,
            };
            for t in turn..=last {
                for die in 1..=6 {
                    let plan = Schedule::new(date(t)).plan(Axis, die).unwrap();
                    assert_eq!((plan.planned, plan.due), (date(t), date(t + 2)));
                    assert_eq!(plan.column, Column::Axis(letter));
                    assert_eq!(plan.units, column[usize::from(die - 1)]);
                }
            }
        }
    }

    #[test]
    fn commonwealth_period_changes_on_arrival_in_may_1941_and_june_1942() {
        // p.142, including arrivals on the final week of each period.
        for t in 1..=107 {
            let (label, units) = match t + 4 {
                5..=30 => ("I", [1, 1, 2, 2, 3, 3]),
                31..=82 => ("II", [2, 3, 3, 3, 4, 4]),
                83..=111 => ("III", [3, 4, 5, 5, 6, 7]),
                _ => unreachable!(),
            };
            for die in 1..=6 {
                let plan = Schedule::new(date(t)).plan(Commonwealth, die).unwrap();
                assert_eq!((plan.planned, plan.due), (date(t), date(t + 4)));
                assert_eq!(plan.column, Column::Commonwealth(label));
                assert_eq!(plan.units, units[usize::from(die - 1)]);
            }
        }
    }

    #[test]
    fn no_implicit_priming_no_duplicate_rolls_or_early_receipts() {
        let mut schedule = Schedule::new(date(1));
        for side in [Axis, Commonwealth] {
            for die in [0, 7, u8::MAX] {
                let before = schedule.clone();
                assert_eq!(schedule.plan(side, die), Err(Error::InvalidDie));
                assert_eq!(schedule, before);
            }
        }
        let zero = schedule.plan(Axis, 1).unwrap();
        assert_eq!(zero.units, 0);
        schedule.plan(Commonwealth, 6).unwrap();
        for side in [Axis, Commonwealth] {
            let before = schedule.clone();
            assert_eq!(schedule.plan(side, 5), Err(Error::AlreadyPlanned));
            assert_eq!(schedule, before);
        }
        for t in 1..=4 {
            assert_eq!(schedule.turn(), date(t));
            assert!(schedule.seat(Commonwealth).is_none());
            assert_eq!(schedule.axis_pending(), (t == 3).then_some(zero));
            schedule.advance().unwrap();
        }
        let mut seat = schedule.seat(Commonwealth).unwrap();
        let only_cairo = seat.view();
        assert_eq!(only_cairo.max_alexandria, 0);
        assert_eq!(
            only_cairo.received,
            Some(Receipt {
                cairo: 3,
                alexandria: 0
            })
        );
        for alexandria in [0, 1] {
            assert!(!seat.submit(Order {
                turn: date(5),
                alexandria
            }));
            assert_eq!(seat.view(), only_cairo);
        }
        schedule.advance().unwrap();
        assert!(schedule.seat(Commonwealth).is_none());
    }

    fn arrivals(cw_die: u8, axis_die: u8) -> Schedule {
        let mut s = Schedule::new(date(79));
        s.plan(Commonwealth, cw_die).unwrap();
        s.advance().unwrap();
        s.advance().unwrap();
        s.plan(Axis, axis_die).unwrap();
        for _ in 0..2 {
            assert!(s.axis_pending().is_none());
            assert!(s.seat(Commonwealth).is_none());
            s.advance().unwrap();
        }
        s
    }

    #[test]
    fn optional_allocation_is_conserved_owner_only_and_atomic() {
        for (die, units, limit) in [(2, 4, 1), (3, 5, 1), (5, 6, 2), (6, 7, 2)] {
            for alexandria in 0..=limit {
                let mut s = arrivals(die, 6);
                let before = s.clone();
                assert_eq!(s.advance(), Err(Error::AllocationPending));
                assert!(s.seat(Axis).is_none());
                let mut seat = s.seat(Commonwealth).unwrap();
                let view = seat.view();
                assert_eq!(
                    view,
                    View {
                        turn: date(83),
                        units,
                        max_alexandria: limit,
                        received: None,
                    }
                );
                let order = Order {
                    turn: view.turn,
                    alexandria,
                };
                assert!(!seat.submit(Order {
                    turn: date(82),
                    ..order
                }));
                assert!(!seat.submit(Order {
                    alexandria: limit + 1,
                    ..order
                }));
                assert_eq!(s, before);
                let mut seat = s.seat(Commonwealth).unwrap();
                assert!(seat.submit(order));
                let paid = seat.view();
                assert_eq!(
                    paid.received,
                    Some(Receipt {
                        cairo: units - alexandria,
                        alexandria
                    })
                );
                assert!(!seat.submit(order));
                assert_eq!(seat.view(), paid);
                assert_eq!(s.axis_pending(), before.axis_pending());
                s.advance().unwrap();
                assert!(s.seat(Commonwealth).is_none());
            }
        }
    }

    #[test]
    fn hidden_axis_convoy_does_not_change_owner_view() {
        let mut a = arrivals(6, 1);
        let mut b = arrivals(6, 6);
        assert_eq!(a.axis_pending().unwrap().units, 1);
        assert_eq!(b.axis_pending().unwrap().units, 4);
        assert_eq!(
            a.seat(Commonwealth).unwrap().view(),
            b.seat(Commonwealth).unwrap().view()
        );
    }

    #[test]
    fn consecutive_turns_keep_each_roll_and_allocation_separate() {
        // Plan across April/May 1941. Two three-unit receipts cannot
        // create an Alexandria option by pooling them across Game-Turns.
        let play = || {
            let mut s = Schedule::new(date(26));
            for (t, axis, cw) in [(26, 1, 6), (27, 2, 2), (28, 3, 6)] {
                assert_eq!(s.turn(), date(t));
                s.plan(Commonwealth, cw).unwrap();
                s.plan(Axis, axis).unwrap();
                s.advance().unwrap();
            }
            assert_eq!(s.axis_pending().unwrap().planned, date(27));
            for turn in [30, 31] {
                s.advance().unwrap();
                let view = s.seat(Commonwealth).unwrap().view();
                assert_eq!(view.turn, date(turn));
                assert_eq!(
                    view.received,
                    Some(Receipt {
                        cairo: 3,
                        alexandria: 0
                    })
                );
            }
            s.advance().unwrap();
            let mut seat = s.seat(Commonwealth).unwrap();
            assert_eq!(seat.view().units, 4);
            assert!(seat.submit(Order {
                turn: date(32),
                alexandria: 1
            }));
            assert_eq!(
                seat.view().received,
                Some(Receipt {
                    cairo: 3,
                    alexandria: 1
                })
            );
            s
        };
        assert_eq!(play(), play());
    }

    #[test]
    fn separate_final_plans_stop_at_the_campaign_boundary() {
        let mut s = Schedule::new(date(107));
        let last_cw = s.plan(Commonwealth, 1).unwrap();
        assert_eq!(last_cw.due.basis(), DateBasis::Extrapolated);
        s.advance().unwrap();
        assert_eq!(due_date(s.turn(), Commonwealth), None);
        let before = s.clone();
        assert_eq!(s.plan(Commonwealth, 6), Err(Error::OutsideCampaign));
        assert_eq!(s, before);
        s.advance().unwrap();
        let last_axis = s.plan(Axis, 1).unwrap();
        assert_eq!(last_axis.column, Column::Axis("C"));
        assert_eq!(last_axis.due, last_cw.due);
        s.advance().unwrap();
        assert_eq!(due_date(s.turn(), Axis), None);
        assert_eq!(s.plan(Axis, 1), Err(Error::OutsideCampaign));
        s.advance().unwrap();
        assert_eq!(s.turn(), date(111));
        assert_eq!(s.axis_pending(), Some(last_axis));
        assert_eq!(
            s.seat(Commonwealth).unwrap().view().received.unwrap().cairo,
            3
        );
        let final_state = s.clone();
        assert_eq!(s.advance(), Err(Error::OutsideCampaign));
        assert_eq!(s, final_state);
    }
}
