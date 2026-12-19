//! One full-campaign Land boundary (§§5.2, 6.14–16, 6.24.1, 7, 32.15,
//! 64.2–4, 64.71–72). The host dates the existing Axis-initiative
//! encounter. For later starts this is a fixture assumption, not a replay
//! of the preceding campaign or §61 setup.
//!
//! Keep Rollover, its record and the new clock with the trusted host.
//! Authenticate the side before handing out a Seat (§§3.61–62 addenda).
//! The host certifies the campaign result from the whole position, which
//! cannot be inferred from these two stacks. No §32 plans or receipts,
//! weather, or declaration are implied by reaching ConvoySchedule.

use super::{index, Event, Force, LandClock, Order, Reject, Required, Side, Turn};
use crate::{
    allowance::Allowance,
    calendar::CampaignDate,
    initiative::{self, Decision, Initiative, MapFacts, Scenario},
    victory::Outcome,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Turn(Reject),
    WrongWindow,
    WrongDate,
    InvalidOutcome,
    Initiative(initiative::Error),
    Incomplete,
}

/// Original host inputs only. Dates distinguish the two local clocks.
/// Pair numbers start at zero and advance even on a tie.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Input {
    Certify {
        closing: CampaignDate,
        outcome: Outcome,
    },
    Begin {
        week: CampaignDate,
        facts: MapFacts,
    },
    Pair {
        week: CampaignDate,
        attempt: usize,
        dice: [u8; 2],
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Record {
    pub closing: CampaignDate,
    pub events: Vec<Event>,
    pub orders: Vec<Order>,
    pub inputs: Vec<Input>,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Rollover {
    record: Record,
    // Sole authoritative closing ledgers, even on a terminal result.
    settled: [super::View; 2],
    // Preserve the original stacks intact until authorized. Their archived
    // V allowances are never read or released and are replaced on handoff.
    forces: [Force; 2],
    outcome: Option<Outcome>,
    next: Option<Week>,
}

#[derive(Debug, Eq, PartialEq)]
struct Week {
    date: CampaignDate,
    clock: LandClock,
    initiative: Option<Initiative>,
    attempts: usize,
}

pub struct Seat<'a> {
    host: &'a Rollover,
    side: Side,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View {
    pub closing: CampaignDate,
    /// Frozen proof, including each battalion's stage V expenditure.
    pub settled: super::View,
    /// Only available after certification. No opportunity to move here.
    pub next: Option<Next>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Next {
    pub date: CampaignDate,
    pub own: Force,
    pub holder: Option<Side>,
}

impl Seat<'_> {
    pub fn view(&self) -> View {
        let i = index(self.side);
        View {
            closing: self.host.record.closing,
            settled: self.host.settled[i].clone(),
            next: self.host.next.as_ref().map(|week| Next {
                date: week.date,
                own: self.host.forces[i].clone(),
                holder: week.clock.initiative(),
            }),
        }
    }
}

impl Rollover {
    pub fn close(closing: CampaignDate, mut turn: Turn) -> Result<Self, Error> {
        if turn.clock().required() != Required::TurnEnd {
            return Err(Error::WrongWindow);
        }
        // Consume the turn. Materialize its existing §6.24.1 computation
        // exactly once per owner. Only these stored closing values supply
        // cohesion to the next week, never the pre-recovery V allowances.
        let settled = [Side::Axis, Side::Commonwealth].map(|side| turn.seat(side).view());
        Ok(Self {
            record: Record {
                closing,
                events: turn.game.events,
                orders: turn.orders,
                inputs: vec![],
            },
            settled,
            forces: turn.game.forces,
            outcome: None,
            next: None,
        })
    }

    pub fn record(&self) -> &Record {
        &self.record
    }

    pub fn seat(&self, side: Side) -> Seat<'_> {
        Seat { host: self, side }
    }

    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    /// Host handoff. Does not certify work in any new clock slot.
    pub fn next(&self) -> Option<(CampaignDate, LandClock, &[Force; 2])> {
        self.next.as_ref().map(|w| (w.date, w.clock, &self.forces))
    }

    pub fn apply(&mut self, input: Input) -> Result<(), Error> {
        match input {
            Input::Certify { closing, outcome } => {
                if self.outcome.is_some() {
                    return Err(Error::WrongWindow);
                }
                if closing != self.record.closing {
                    return Err(Error::WrongDate);
                }
                match (outcome, closing.next_turn()) {
                    (Outcome::Continuing, None) | (Outcome::Scored { .. }, Some(_)) => {
                        return Err(Error::InvalidOutcome)
                    }
                    (Outcome::Automatic(Side::Commonwealth) | Outcome::SimultaneousClaims, _)
                        if closing.turn() < 35 =>
                    {
                        return Err(Error::InvalidOutcome);
                    }
                    (Outcome::Continuing, Some(date)) => {
                        // Initialize fresh ledgers only now. The fixture's
                        // consecutive stage ordinals are 1,2,3 then 4,
                        // independently of the campaign date (§6.16).
                        for (force, proof) in self.forces.iter_mut().zip(&self.settled) {
                            for (unit, closed) in
                                [(&mut force.foot, &proof.foot), (&mut force.gun, &proof.gun)]
                            {
                                unit.allowance = Allowance::new(
                                    4,
                                    closed.basic_cp,
                                    closed
                                        .cohesion
                                        .try_into()
                                        .expect("bounded encounter cohesion"),
                                )
                                .expect("ordinary positive CPA and settled cohesion");
                            }
                        }
                        self.next = Some(Week {
                            date,
                            clock: LandClock::default(),
                            initiative: None,
                            attempts: 0,
                        });
                    }
                    _ => {}
                }
                self.outcome = Some(outcome);
            }
            Input::Begin { week, facts } => {
                let w = self.week(week)?;
                if w.initiative.is_some() {
                    return Err(Error::WrongWindow);
                }
                // GT 1 was already played. Leave unresolved §31 timing
                // pending with no guessed map facts and no dice consumed.
                w.initiative = Some(
                    Initiative::begin(Scenario::FullCampaign, week.turn(), facts)
                        .map_err(Error::Initiative)?,
                );
            }
            Input::Pair {
                week,
                attempt,
                dice: [axis, cw],
            } => {
                let w = self.week(week)?;
                if attempt != w.attempts {
                    return Err(Error::WrongWindow);
                }
                let contest = w.initiative.as_mut().ok_or(Error::WrongWindow)?;
                if let Decision::Holder(side) = contest.roll(axis, cw).map_err(Error::Initiative)? {
                    w.clock
                        .resolve_initiative(0, side)
                        .expect("unresolved fresh clock");
                }
                w.attempts += 1;
            }
        }
        self.record.inputs.push(input);
        Ok(())
    }

    fn week(&mut self, date: CampaignDate) -> Result<&mut Week, Error> {
        let w = self.next.as_mut().ok_or(Error::WrongWindow)?;
        if w.date != date {
            return Err(Error::WrongDate);
        }
        Ok(w)
    }

    /// Resume a prefix, including a pending certification or tied roll.
    pub fn resume(record: &Record) -> Result<Self, Error> {
        let turn = Turn::replay_complete(&record.events, &record.orders).map_err(Error::Turn)?;
        let mut host = Self::close(record.closing, turn)?;
        for &input in &record.inputs {
            host.apply(input)?;
        }
        Ok(host)
    }

    /// A completed record proves a terminal stop or resolved initiative.
    pub fn replay_complete(record: &Record) -> Result<Self, Error> {
        let host = Self::resume(record)?;
        if host.outcome.is_none()
            || host
                .next
                .as_ref()
                .is_some_and(|w| w.clock.initiative().is_none())
        {
            return Err(Error::Incomplete);
        }
        Ok(host)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        calendar::{Month, Week as CalendarWeek},
        clock::Work,
        engagement::{turn::Action, Action as Opening, Class, Engagement},
        initiative::{GermanCombat, Rommel},
        victory::{self, AxisUnit, Checkpoint, Ledgers, Position, Start, UnitKind},
        Side::{Axis, Commonwealth},
    };

    const FACTS: MapFacts = MapFacts {
        rommel: Rommel::Absent,
        on_map: GermanCombat::None,
        tripoli_tunisia_boxes: GermanCombat::None,
    };

    fn date(gt: u8) -> CampaignDate {
        CampaignDate::from_turn(gt).unwrap()
    }

    // fixtures/engagement-turn.md, both windows. Take the outward step in
    // IV and either rest or return in V. Use only authenticated actions.
    fn encounter(rest: bool) -> Turn {
        fn act(g: &mut Engagement, side: Side, a: Opening) {
            let revision = g.clock().revision();
            g.seat(side).submit(revision, a).unwrap();
        }
        let mut g = Engagement::practice();
        act(&mut g, Axis, Opening::Move("B1220"));
        for (window, dice) in [[[6, 5], [2, 3]], [[2, 6], [3, 6]]].into_iter().enumerate() {
            if window == 1 {
                act(&mut g, Axis, Opening::Repeat);
            }
            for side in [Axis, Commonwealth] {
                act(&mut g, side, Opening::Forward);
            }
            for side in [Commonwealth, Axis] {
                let target = g
                    .seat(side)
                    .view()
                    .targets
                    .into_iter()
                    .find(|t| t.class == Class::Gun)
                    .unwrap();
                act(&mut g, side, Opening::Plot(target));
            }
            g.draw(g.clock().revision(), dice).unwrap();
        }
        act(&mut g, Axis, Opening::Finish);
        act(&mut g, Commonwealth, Opening::Move("B1222"));
        act(&mut g, Commonwealth, Opening::Finish);
        let mut turn = Turn::from_stage(g).unwrap();
        use Action::*;
        for (side, a) in [
            (Axis, Second),
            (Commonwealth, Move("B1223")),
            (Axis, Move("B1219")),
            (Axis, First),
            (Axis, if rest { Hold } else { Move("B1220") }),
            (Commonwealth, Move("B1222")),
        ] {
            assert_eq!(
                Rollover::close(date(1), turn.clone()),
                Err(Error::WrongWindow)
            );
            let revision = turn.clock().revision();
            turn.seat(side).submit(revision, a).unwrap();
        }
        turn
    }

    fn certify(gt: u8, outcome: Outcome) -> Input {
        Input::Certify {
            closing: date(gt),
            outcome,
        }
    }

    fn begin(gt: u8) -> Input {
        Input::Begin {
            week: date(gt),
            facts: FACTS,
        }
    }

    fn pair(gt: u8, attempt: usize, dice: [u8; 2]) -> Input {
        Input::Pair {
            week: date(gt),
            attempt,
            dice,
        }
    }

    fn deny(host: &mut Rollover, input: Input, error: Error) {
        let before = Rollover::resume(host.record()).unwrap();
        assert_eq!(host.apply(input), Err(error));
        assert_eq!(*host, before);
    }

    #[test]
    fn stored_recovery_and_v_proof_survive_authorization() {
        for rest in [false, true] {
            let mut turn = encounter(rest);
            assert_eq!(turn.game.forces[0].foot.allowance.cohesion(), -2);
            let proof = turn.seat(Axis).view();
            let mut host = Rollover::close(date(1), turn).unwrap();
            assert!(host.next().is_none());
            assert_eq!(host.seat(Axis).view().next, None);
            assert_eq!(host.seat(Axis).view().settled, proof);
            let debt = if rest { 0 } else { -2 };
            let spend = if rest { 0 } else { 4 };
            assert_eq!(
                (
                    proof.foot.cohesion,
                    proof.foot.spent_half_cp,
                    proof.gun.spent_half_cp
                ),
                (debt, spend, spend)
            );
            deny(&mut host, begin(2), Error::WrongWindow);
            deny(&mut host, certify(2, Outcome::Continuing), Error::WrongDate);
            host.apply(certify(1, Outcome::Continuing)).unwrap();
            deny(
                &mut host,
                certify(1, Outcome::Continuing),
                Error::WrongWindow,
            );
            assert_eq!(host.seat(Axis).view().settled, proof);
            let (week, clock, carried) = host.next().unwrap();
            assert_eq!(week.date(), (1940, Month::September, CalendarWeek::IV));
            assert_eq!(clock, LandClock::default());
            for (side, hex, toe, cohesion, ammo, fuel) in [
                (
                    Axis,
                    if rest { "B1219" } else { "B1220" },
                    5,
                    debt,
                    0,
                    if rest { 2 } else { 1 },
                ),
                (Commonwealth, "B1222", 4, 0, 4, 1),
            ] {
                let view = host.seat(side).view();
                let own = view.next.unwrap().own;
                assert_eq!(own, carried[index(side)]);
                assert_eq!((own.hex, own.gun.toe, own.foot.toe), (hex, toe, 6));
                assert_eq!(own.foot.allowance.cohesion(), cohesion);
                assert_eq!(own.supply, view.settled.supply);
                let store = own.supply.unwrap().unit;
                assert_eq!((store.ammo, store.fuel), (ammo, fuel));
                for b in [own.gun, own.foot] {
                    assert_eq!((b.allowance.stage(), b.allowance.spent_half_cp()), (4, 0));
                }
            }
            assert_eq!(Rollover::resume(host.record()).unwrap(), host);
        }
    }

    #[test]
    fn dated_contest_waits_for_facts_and_fresh_pairs() {
        for (gt, tie, winner) in [
            (1, 3, Axis),
            (42, 4, Commonwealth),
            (90, 5, Commonwealth),
            (110, 5, Axis),
        ] {
            let mut host = Rollover::close(date(gt), encounter(true)).unwrap();
            let new = gt + 1;
            host.apply(certify(gt, Outcome::Continuing)).unwrap();
            deny(&mut host, begin(gt), Error::WrongDate);
            deny(&mut host, pair(new, 0, [6, 1]), Error::WrongWindow);
            deny(
                &mut host,
                Input::Begin {
                    week: date(new),
                    facts: MapFacts {
                        rommel: Rommel::Germany,
                        ..FACTS
                    },
                },
                Error::Initiative(initiative::Error::RommelTiming),
            );
            host.apply(begin(new)).unwrap();
            deny(&mut host, begin(new), Error::WrongWindow);
            deny(
                &mut host,
                pair(new, 0, [7, 1]),
                Error::Initiative(initiative::Error::InvalidDie),
            );
            let tied = pair(new, 0, [tie, 1]);
            host.apply(tied).unwrap();
            deny(&mut host, tied, Error::WrongWindow);
            assert_eq!(
                host.next().unwrap().1.required(),
                Required::DetermineInitiative
            );
            assert_eq!(
                Rollover::replay_complete(host.record()),
                Err(Error::Incomplete)
            );
            let mut resumed = Rollover::resume(host.record()).unwrap();
            let decisive = pair(new, 1, if winner == Axis { [6, 1] } else { [1, 6] });
            host.apply(decisive).unwrap();
            resumed.apply(decisive).unwrap();
            assert_eq!(host, resumed);
            let (date, clock, _) = host.next().unwrap();
            assert_eq!(date.turn(), new);
            assert_eq!(clock.initiative(), Some(winner));
            assert_eq!(clock.required(), Required::Host(Work::ConvoySchedule));
            assert_eq!(clock.stage(), None);
            deny(
                &mut host,
                pair(new, 2, [6, 6]),
                Error::Initiative(initiative::Error::NoRollDue),
            );
            assert_eq!(Rollover::replay_complete(host.record()).unwrap(), host);
        }
    }

    #[test]
    fn no_new_clock_after_automatic_disputed_or_final_stop() {
        let final_result = victory::evaluate(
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
                    truck_mp: Some(60),
                }],
            },
            Some(Ledgers {
                occupants: &[],
                production: &[],
                withdrawals: &[],
            }),
        )
        .unwrap();
        for (gt, outcome) in [
            (1, Outcome::Automatic(Axis)),
            (35, Outcome::Automatic(Commonwealth)),
            (35, Outcome::SimultaneousClaims),
            (111, final_result),
            (111, Outcome::Automatic(Axis)),
        ] {
            let mut host = Rollover::close(date(gt), encounter(true)).unwrap();
            if gt == 111 {
                deny(
                    &mut host,
                    certify(gt, Outcome::Continuing),
                    Error::InvalidOutcome,
                );
            } else {
                deny(&mut host, certify(gt, final_result), Error::InvalidOutcome);
            }
            if gt < 35 {
                deny(
                    &mut host,
                    certify(gt, Outcome::Automatic(Commonwealth)),
                    Error::InvalidOutcome,
                );
            }
            host.apply(certify(gt, outcome)).unwrap();
            assert_eq!(host.outcome(), Some(outcome));
            assert!(host.next().is_none());
            let view = host.seat(Axis).view();
            assert_eq!(view.next, None);
            assert_eq!(view.settled.foot.cohesion, 0);
            assert_eq!(view.settled.gun.spent_half_cp, 0);
            assert_eq!(host.seat(Commonwealth).view().settled.gun.spent_half_cp, 4);
            deny(
                &mut host,
                certify(gt, Outcome::Continuing),
                Error::WrongWindow,
            );
            deny(&mut host, begin(2), Error::WrongWindow);
            assert_eq!(Rollover::replay_complete(host.record()).unwrap(), host);
        }
    }

    #[test]
    fn replay_uses_original_private_draws_orders_and_host_inputs() {
        let mut host = Rollover::close(date(1), encounter(false)).unwrap();
        for input in [
            certify(1, Outcome::Continuing),
            begin(2),
            pair(2, 0, [6, 1]),
        ] {
            assert_eq!(
                Rollover::replay_complete(host.record()),
                Err(Error::Incomplete)
            );
            host.apply(input).unwrap();
        }
        let mut record = host.record().clone();
        record.events.pop();
        assert!(Rollover::resume(&record).is_err());
        let mut record = host.record().clone();
        record.orders.pop();
        assert!(Rollover::resume(&record).is_err());
        let mut record = host.record().clone();
        record.inputs.push(pair(2, 1, [1, 1]));
        assert!(Rollover::replay_complete(&record).is_err());
        let mut record = host.record().clone();
        // Change only the last Axis shot. Changing the first could
        // alter the strength of the return fire in the second window.
        for event in record.events.iter_mut().rev() {
            if let Event::Draw { dice, .. } = event {
                dice[0] = [6, 5];
                break;
            }
        }
        let other = Rollover::replay_complete(&record).unwrap();
        assert_ne!(
            host.seat(Commonwealth).view(),
            other.seat(Commonwealth).view()
        );
        assert_eq!(host.seat(Axis).view(), other.seat(Axis).view());
        record.inputs[2] = pair(2, 0, [1, 6]);
        let alternate = Rollover::replay_complete(&record).unwrap();
        assert_eq!(
            alternate.seat(Axis).view().next.unwrap().holder,
            Some(Commonwealth)
        );
    }
}
