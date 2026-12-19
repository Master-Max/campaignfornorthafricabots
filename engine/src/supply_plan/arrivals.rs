//! §5.2 Land clock joined to §§32.41–47, full §64 campaign only.
//! §32.43 permits extra planning but supplies no playable pre-start dates.
//! The host provides the opening Axis column explicitly. September 070's
//! warning and the printed §56.4 order used by Schedule still apply.
//!
//! The host records Opening, actions and accepted orders in revision order.
//! Authenticate and bind each seat to this game externally. Keep Arrivals,
//! planning dice, Axis handoffs and all other clock work with the referee.
//! §5.2 III.D–V does not specify a stage for Commonwealth Supply Units.
//! Name one during II.A, then certify free places at that particular III.D.
//! This ledger counts receipts only. The host adjudicates §32.14 per-hex
//! stacking, transport, consumption, dummy units and all other scenario
//! stocks. No §32.6 shipping, loss, port credit or §64.2 mid-turn start.

use super::{due_date, period, Receipt, Schedule, AXIS, COMMONWEALTH};
use crate::{
    calendar::CampaignDate,
    clock::{ClockError, Decision, LandClock, Required, Stage, Work},
    Side::{self, Axis, Commonwealth},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Opening {
    /// Host-adjudicated §32.46 letter and die for the pre-start plan.
    pub axis_gt2: Option<(&'static str, u8)>,
    /// §32.47 dice in arrival order.
    pub commonwealth_gt2_4: [Option<u8>; 3],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pending {
    AdvanceGt2 { letter: &'static str, units: u8 },
    Ordinary(super::Plan),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HostAction {
    Initiative(Side),
    /// Exactly one die per in-campaign due date. The window is for
    /// this week's Commonwealth receipt, absent only on the first turn.
    Plan {
        axis: Option<u8>,
        commonwealth: Option<u8>,
        window: Option<Stage>,
    },
    /// Available places *across* eligible hexes after Organization.
    /// Each major-city hex holds at most five (§32.14).
    Open {
        cairo_free: u8,
        alexandria_free: u8,
    },
    Complete(Work),
    Decide(Side, Decision),
    /// Certifies all other work including any pending Axis handoff.
    Advance,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Stale,
    WrongWindow,
    MissingAdvance,
    InvalidColumn,
    MissingDie,
    ExtraDie,
    NoRoom,
    Allocation,
    Clock(ClockError),
    Schedule(super::Error),
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Totals {
    pub cairo: u16,
    pub alexandria: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct View {
    pub revision: u64,
    pub turn: CampaignDate,
    pub stage: Option<Stage>,
    /// §60.92C initial real units, excluded from §32.42 receipts.
    pub opening: Receipt,
    /// All table receipts through now, independent of current occupancy.
    pub receipts: Totals,
    /// Hidden until the designated window opens. Remains readable to TurnEnd.
    pub arrival: Option<super::View>,
    pub min_alexandria: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Order {
    pub revision: u64,
    pub turn: CampaignDate,
    pub alexandria: u8,
}

pub struct Seat<'a>(&'a mut Arrivals);

impl Seat<'_> {
    pub fn view(&self) -> View {
        let state = &self.0;
        View {
            revision: state.revision,
            turn: state.turn(),
            stage: state.clock.stage(),
            opening: Receipt {
                cairo: 3,
                alexandria: 3,
            },
            receipts: state.receipts,
            arrival: state.minimum.and(state.schedule.arrival),
            min_alexandria: state.minimum.unwrap_or(0),
        }
    }

    pub fn submit(&mut self, order: Order) -> Result<(), Error> {
        let state = &mut self.0;
        let next = state.next_revision(order.revision)?;
        if order.turn != state.turn() {
            return Err(Error::Stale);
        }
        let min = state.minimum.ok_or(Error::WrongWindow)?;
        if !state.at_window() {
            return Err(Error::WrongWindow);
        }
        let mut seat = state
            .schedule
            .seat(Commonwealth)
            .ok_or(Error::WrongWindow)?;
        if order.alexandria < min
            || !seat.submit(super::Order {
                turn: order.turn,
                alexandria: order.alexandria,
            })
        {
            return Err(Error::Allocation);
        }
        let receipt = seat.view().received.unwrap();
        state.credit(receipt);
        state.revision = next;
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Arrivals {
    clock: LandClock,
    schedule: Schedule,
    revision: u64,
    advance_axis: Pending,
    advance_commonwealth: [u8; 3],
    window: Option<Stage>,
    /// Some from Open until rollover, including after a forced placement.
    minimum: Option<u8>,
    receipts: Totals,
}

fn die_row(die: u8) -> Result<usize, Error> {
    match die {
        1..=6 => Ok(usize::from(die - 1)),
        _ => Err(Error::Schedule(super::Error::InvalidDie)),
    }
}

impl Arrivals {
    pub fn full_campaign(opening: Opening) -> Result<Self, Error> {
        let (letter, die) = opening.axis_gt2.ok_or(Error::MissingAdvance)?;
        let column = ["A", "B", "C", "D", "E", "F", "G"]
            .iter()
            .position(|&level| level == letter)
            .ok_or(Error::InvalidColumn)?;
        let units = AXIS[die_row(die)?][column];
        let mut advance_commonwealth = [0; 3];
        for (i, die) in opening.commonwealth_gt2_4.into_iter().enumerate() {
            let due = CampaignDate::from_turn(2 + i as u8).unwrap();
            let row = die_row(die.ok_or(Error::MissingAdvance)?)?;
            advance_commonwealth[i] = COMMONWEALTH[row][period(due)];
        }
        Ok(Self {
            clock: LandClock::default(),
            schedule: Schedule::new(CampaignDate::from_turn(1).unwrap()),
            revision: 0,
            advance_axis: Pending::AdvanceGt2 { letter, units },
            advance_commonwealth,
            window: None,
            minimum: None,
            receipts: Totals::default(),
        })
    }

    pub fn turn(&self) -> CampaignDate {
        self.schedule.turn()
    }

    pub fn clock(&self) -> LandClock {
        self.clock
    }

    /// Monotonic even across weekly clock resets and within an arrival.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn seat(&mut self, authenticated: Side) -> Option<Seat<'_>> {
        (authenticated == Commonwealth).then_some(Seat(self))
    }

    pub fn axis_pending(&self) -> Option<Pending> {
        if self.turn().turn() == 2 {
            Some(self.advance_axis)
        } else {
            self.schedule.axis_pending().map(Pending::Ordinary)
        }
    }

    fn at_window(&self) -> bool {
        self.clock.required() == Required::Host(Work::ConvoyArrival)
            && self.clock.stage() == self.window
    }

    pub fn needs_space(&self) -> bool {
        self.at_window() && self.minimum.is_none()
    }

    fn next_revision(&self, revision: u64) -> Result<u64, Error> {
        if self.revision != revision {
            return Err(Error::Stale);
        }
        revision
            .checked_add(1)
            .ok_or(Error::Clock(ClockError::RevisionExhausted))
    }

    /// Validate on a copy so both planning dice, schedule and clock commit together.
    pub fn apply(&mut self, revision: u64, action: HostAction) -> Result<(), Error> {
        let next = self.next_revision(revision)?;
        let mut candidate = self.clone();
        candidate.perform(action)?;
        candidate.revision = next;
        *self = candidate;
        Ok(())
    }

    fn perform(&mut self, action: HostAction) -> Result<(), Error> {
        let rev = self.clock.revision();
        match action {
            HostAction::Initiative(holder) => self.clock.resolve_initiative(rev, holder),
            HostAction::Decide(actor, decision) => self.clock.decide(rev, actor, decision),
            HostAction::Plan {
                axis,
                commonwealth,
                window,
            } => {
                if self.clock.required() != Required::Host(Work::ConvoySchedule)
                    || window.is_some() != (self.turn().turn() > 1)
                {
                    return Err(Error::WrongWindow);
                }
                for (side, die) in [(Axis, axis), (Commonwealth, commonwealth)] {
                    match (due_date(self.turn(), side), die) {
                        (Some(_), Some(die)) => {
                            self.schedule.plan(side, die).map_err(Error::Schedule)?;
                        }
                        (Some(_), None) => return Err(Error::MissingDie),
                        (None, Some(_)) => return Err(Error::ExtraDie),
                        (None, None) => {}
                    }
                }
                self.window = window;
                self.clock.complete(rev, Work::ConvoySchedule)
            }
            HostAction::Open {
                cairo_free,
                alexandria_free,
            } => {
                return self.open(cairo_free, alexandria_free);
            }
            HostAction::Complete(Work::ConvoySchedule) => return Err(Error::WrongWindow),
            HostAction::Complete(work) => {
                if self.at_window()
                    && (self.minimum.is_none()
                        || self.schedule.arrival.and_then(|v| v.received).is_none())
                {
                    return Err(Error::Schedule(super::Error::AllocationPending));
                }
                self.clock.complete(rev, work)
            }
            HostAction::Advance => {
                if self.clock.required() != Required::TurnEnd {
                    return Err(Error::WrongWindow);
                }
                self.schedule.advance().map_err(Error::Schedule)?;
                self.clock = LandClock::default();
                self.window = None;
                self.minimum = None;
                Ok(())
            }
        }
        .map_err(Error::Clock)
    }

    fn open(&mut self, cairo_free: u8, alexandria_free: u8) -> Result<(), Error> {
        if !self.needs_space() {
            return Err(Error::WrongWindow);
        }
        let turn = self.turn();
        let mut arrival = match turn.turn() {
            // All three advance rolls use §32.47 I (1–3), forced Cairo.
            t @ 2..=4 => {
                let units = self.advance_commonwealth[usize::from(t - 2)];
                super::View {
                    turn,
                    units,
                    max_alexandria: 0,
                    received: Some(Receipt {
                        cairo: units,
                        alexandria: 0,
                    }),
                }
            }
            _ => self.schedule.arrival.ok_or(Error::MissingAdvance)?,
        };
        let min = arrival.units.saturating_sub(cairo_free);
        arrival.max_alexandria = arrival.max_alexandria.min(alexandria_free);
        if min > arrival.max_alexandria {
            return Err(Error::NoRoom);
        }
        self.minimum = Some(min);
        self.schedule.arrival = Some(arrival);
        if let Some(receipt) = arrival.received {
            self.credit(receipt);
        }
        Ok(())
    }

    fn credit(&mut self, receipt: Receipt) {
        // At most 110 weekly receipts of at most seven real units each.
        self.receipts.cairo += u16::from(receipt.cairo);
        self.receipts.alexandria += u16::from(receipt.alexandria);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use HostAction::*;

    const OPENING: Opening = Opening {
        axis_gt2: Some(("B", 1)),
        commonwealth_gt2_4: [Some(6), Some(1), Some(3)],
    };
    const SPACE: HostAction = Open {
        cairo_free: 7,
        alexandria_free: 2,
    };

    fn start() -> Arrivals {
        Arrivals::full_campaign(OPENING).unwrap()
    }

    fn owner(game: &mut Arrivals) -> View {
        assert!(game.seat(Axis).is_none());
        game.seat(Commonwealth).unwrap().view()
    }

    fn reject(game: &mut Arrivals, action: HostAction) {
        let before = game.clone();
        assert!(game.apply(game.revision(), action).is_err());
        assert_eq!(*game, before);
    }

    fn reject_order(game: &mut Arrivals, order: Order) {
        let before = game.clone();
        assert!(game.seat(Commonwealth).unwrap().submit(order).is_err());
        assert_eq!(*game, before);
    }

    fn plan(t: u8) -> HostAction {
        Plan {
            axis: (t <= 109).then_some(6),
            commonwealth: (t <= 107).then_some(if t == 79 { 5 } else { 6 }),
            window: (t > 1).then_some(match t % 3 {
                0 => Stage::First,
                1 => Stage::Second,
                _ => Stage::Third,
            }),
        }
    }

    // Trusted fixture acknowledgments only. Each side finishes one cycle.
    fn next(game: &Arrivals) -> HostAction {
        match game.clock().required() {
            Required::DetermineInitiative => Initiative(Axis),
            Required::Host(Work::ConvoySchedule) => plan(game.turn().turn()),
            Required::Host(_) if game.needs_space() => SPACE,
            Required::Host(work) => Complete(work),
            Required::ChooseOrder(side) => Decide(side, Decision::First),
            Required::ChooseCycle(side) => Decide(side, Decision::Finish),
            Required::TurnEnd => Advance,
        }
    }

    #[test]
    fn opening_facts_are_required_and_planning_cannot_be_bypassed_or_retried() {
        for i in 0..4 {
            let mut input = OPENING;
            if i == 0 {
                input.axis_gt2 = None;
            } else {
                input.commonwealth_gt2_4[i - 1] = None;
            }
            assert_eq!(Arrivals::full_campaign(input), Err(Error::MissingAdvance));
        }
        for (letter, die) in [("A", 0), ("B", 7), ("H", 1), ("@", 1)] {
            assert!(Arrivals::full_campaign(Opening {
                axis_gt2: Some((letter, die)),
                ..OPENING
            })
            .is_err());
        }
        assert!(Arrivals::full_campaign(Opening {
            commonwealth_gt2_4: [Some(1), Some(7), Some(6)],
            ..OPENING
        })
        .is_err());
        let mut game = start();
        let view = owner(&mut game);
        assert_eq!(
            view.opening,
            Receipt {
                cairo: 3,
                alexandria: 3
            }
        );
        assert_eq!(view.receipts, Totals::default());
        assert_eq!(view.arrival, None);
        assert_eq!(game.axis_pending(), None);
        reject(&mut game, plan(1));
        reject(&mut game, Advance);
        game.apply(0, Initiative(Axis)).unwrap();
        reject(&mut game, Complete(Work::ConvoySchedule));
        reject(
            &mut game,
            Plan {
                axis: Some(1),
                commonwealth: Some(1),
                window: Some(Stage::First),
            },
        );
        for die in [None, Some(0), Some(7)] {
            reject(
                &mut game,
                Plan {
                    axis: Some(1),
                    commonwealth: die,
                    window: None,
                },
            );
            reject(
                &mut game,
                Plan {
                    axis: die,
                    commonwealth: Some(1),
                    window: None,
                },
            );
        }
        let before = game.clone();
        assert_eq!(game.apply(0, plan(1)), Err(Error::Stale));
        assert_eq!(game, before);
        game.apply(1, plan(1)).unwrap();
        reject(&mut game, plan(1));
        reject(&mut game, SPACE);
        reject(&mut game, Advance);
        game.apply(2, Complete(Work::TacticalShipping)).unwrap();
        reject(&mut game, Decide(Commonwealth, Decision::First));
    }

    #[test]
    fn axis_advance_and_ordinary_dice_are_invisible_to_the_owner() {
        let mut a = start();
        let mut b = Arrivals::full_campaign(Opening {
            axis_gt2: Some(("B", 6)),
            ..OPENING
        })
        .unwrap();
        loop {
            assert_eq!(owner(&mut a), owner(&mut b));
            if a.turn().turn() > 1 {
                assert_ne!(a.axis_pending(), b.axis_pending());
            }
            if a.turn().turn() == 3 && a.clock().required() == Required::TurnEnd {
                break;
            }
            let action = next(&a);
            let other = match action {
                Plan {
                    commonwealth,
                    window,
                    ..
                } => Plan {
                    axis: Some(1),
                    commonwealth,
                    window,
                },
                _ => action,
            };
            a.apply(a.revision(), action).unwrap();
            b.apply(b.revision(), other).unwrap();
        }
    }

    #[derive(Clone, Copy)]
    enum Input {
        Host(u64, HostAction),
        Owner(Order),
    }

    impl Input {
        fn apply(self, game: &mut Arrivals) {
            match self {
                Input::Host(rev, action) => game.apply(rev, action).unwrap(),
                Input::Owner(order) => game.seat(Commonwealth).unwrap().submit(order).unwrap(),
            }
        }
    }

    #[test]
    fn full_campaign_replays_one_receipt_per_due_week_across_all_three_windows() {
        // engine/fixtures/supply-plan.md, including GT 27 -> 31, 79 -> 83,
        // 107 -> 111 and 109 -> 111. No out-of-campaign rolls.
        let mut game = start();
        let mut log = Vec::new();
        let mut totals = Totals::default();
        let mut opened = false;
        let mut arrivals = 0;
        let mut roll_count = [0, 0];
        loop {
            let view = owner(&mut game);
            let t = view.turn.turn();
            assert_eq!(view.receipts, totals);
            assert_eq!(view.arrival.is_some(), opened);
            let mut action = next(&game);
            if let Plan {
                axis,
                commonwealth,
                window,
            } = action
            {
                roll_count[0] += usize::from(axis.is_some());
                roll_count[1] += usize::from(commonwealth.is_some());
                if t >= 108 {
                    reject(
                        &mut game,
                        Plan {
                            axis,
                            commonwealth: Some(1),
                            window,
                        },
                    );
                }
                if t >= 110 {
                    reject(
                        &mut game,
                        Plan {
                            axis: Some(1),
                            commonwealth,
                            window,
                        },
                    );
                }
                if t > 1 {
                    reject(
                        &mut game,
                        Plan {
                            axis,
                            commonwealth,
                            window: None,
                        },
                    );
                }
            }
            if game.clock().required() == Required::Host(Work::ConvoyArrival) {
                arrivals += usize::from(matches!(action, Complete(Work::ConvoyArrival)));
                reject(&mut game, Advance);
                if !game.needs_space() {
                    reject(&mut game, SPACE);
                } else {
                    let Plan { window, .. } = plan(t) else {
                        unreachable!()
                    };
                    assert_eq!(game.clock().stage(), window);
                    assert!(!opened);
                    reject(&mut game, Complete(Work::ConvoyArrival));
                    reject(
                        &mut game,
                        Open {
                            cairo_free: 0,
                            alexandria_free: 2,
                        },
                    );
                    reject_order(
                        &mut game,
                        Order {
                            revision: view.revision,
                            turn: view.turn,
                            alexandria: 0,
                        },
                    );
                    if t == 83 {
                        action = Open {
                            cairo_free: 5,
                            alexandria_free: 1,
                        };
                    }
                }
            }
            if action == Advance {
                assert_eq!(arrivals, 3);
                assert_eq!(opened, t != 1);
                match (t, game.axis_pending()) {
                    (1, None) => {}
                    (
                        2,
                        Some(Pending::AdvanceGt2 {
                            letter: "B",
                            units: 0,
                        }),
                    ) => {}
                    (3..=111, Some(Pending::Ordinary(p))) => {
                        assert_eq!(p.planned.turn(), t - 2);
                        assert_eq!(p.due.turn(), t);
                        if t == 3 || t == 111 {
                            assert_eq!(p.units, 3);
                        }
                    }
                    _ => panic!("unexpected Axis handoff on GT {t}"),
                }
                if t == 111 {
                    reject(&mut game, Advance);
                    break;
                }
                opened = false;
                arrivals = 0;
            }
            let input = Input::Host(view.revision, action);
            input.apply(&mut game);
            log.push(input);
            if !matches!(action, Open { .. }) {
                continue;
            }
            opened = true;
            reject(&mut game, SPACE);
            let current = owner(&mut game);
            let arrival = current.arrival.unwrap();
            assert_eq!(arrival.turn, view.turn);
            let units = match t {
                2 | 5..=30 => 3,
                3 => 1,
                4 => 2,
                31..=82 => 4,
                83 => 6,
                84..=111 => 7,
                _ => unreachable!(),
            };
            assert_eq!(arrival.units, units);
            let split = if t == 83 {
                1
            } else {
                units / 3 * u8::from(units > 3)
            };
            let order = Order {
                revision: current.revision,
                turn: view.turn,
                alexandria: split,
            };
            if units <= 3 {
                reject_order(&mut game, order);
            } else {
                assert_eq!(arrival.received, None);
                assert_eq!(current.receipts, totals);
                reject(&mut game, Complete(Work::ConvoyArrival));
                reject_order(
                    &mut game,
                    Order {
                        revision: view.revision,
                        ..order
                    },
                );
                reject_order(
                    &mut game,
                    Order {
                        turn: CampaignDate::from_turn(1).unwrap(),
                        ..order
                    },
                );
                reject_order(
                    &mut game,
                    Order {
                        alexandria: split + 1,
                        ..order
                    },
                );
                if t == 83 {
                    assert_eq!((current.min_alexandria, arrival.max_alexandria), (1, 1));
                    reject_order(
                        &mut game,
                        Order {
                            alexandria: 0,
                            ..order
                        },
                    );
                }
                let input = Input::Owner(order);
                input.apply(&mut game);
                log.push(input);
                reject_order(&mut game, order);
                let revision = game.revision();
                reject_order(&mut game, Order { revision, ..order });
            }
            assert_eq!(
                owner(&mut game).arrival.unwrap().received,
                Some(Receipt {
                    cairo: units - split,
                    alexandria: split,
                })
            );
            totals.cairo += u16::from(units - split);
            totals.alexandria += u16::from(split);
        }
        assert_eq!(roll_count, [109, 107]);
        let mut replay = start();
        for input in log {
            input.apply(&mut replay);
        }
        assert_eq!(replay, game);
    }
}
