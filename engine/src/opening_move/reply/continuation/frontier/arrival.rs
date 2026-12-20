//! First solo entry, §64 GT1 Stage 1, repeated §48 V.H.1. Keep one
//! authenticated branch. Bind to the retained attempt and original streams
//! before settlement. Only the projected View goes to a policy. An earlier
//! checkpoint is historical evidence, never another spendable account.
//!
//! No follower, Reaction choice, §10.31 decision, announcement, H.2 seal
//! or September 099–100 combat effect. See fixtures/opening-repeat.md and
//! frontier-ammo.md for the provisional fuel, breakdown and control readings.

pub mod response;

use super::*;
use crate::contact::{disclosure, Trigger};

/// Referee evidence for this exact order. No entry or control ruling here.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Clearance {
    pub order: Order,
    /// Actual occupancy agrees with both ledgers. No other users at C3820
    /// except the certified dump, no enemy occupancy or intervening move.
    pub occupancy: bool,
    /// All §9.33 traffic accounted for, no new track benefit or bypass.
    pub traffic: bool,
    /// Independent, unrestricted mover with its entire original assignment
    /// and duties. Opening eligibility alone cannot establish this.
    pub eligible: bool,
    /// Current source available for this draw, including the provisional
    /// §§49.16/53.11 same-hex reading if the other parent carries it.
    pub first_line_access: bool,
    /// Whole local record current, including unchanged external effects,
    /// no earlier response outstanding, projection evidence covering each
    /// present front at C3920 and no other adjacent respondents.
    pub complete: bool,
}

/// Private referee outcome. A denied or unresolved attempt leaves both
/// owners' original views unchanged and creates no entry event.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Refused,
    Unresolved,
    ReactionPending,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Answer {
    pub front: &'static str,
    pub projects: bool,
}

/// Live owner accounts and inspectable counters. No opposing balances,
/// traffic IDs, eligibility witnesses, assignment records or dice.
#[derive(Debug, Eq, PartialEq)]
pub struct View<'a> {
    pub board: crate::opening_move::reply::View<'a>,
    pub ammunition: Option<&'a ammo::View>,
    pub own_dump: Option<Dump>,
    pub italian: Option<italy::View>,
    /// §10.16, C3920 into C3820 only. No reverse or speculative report.
    pub answers: &'a [Answer],
}

/// Host only. Keep the same FullClock and all prior command and supply
/// records. The §10.23 lock applies through this segment even though
/// the §8.51 inquiry suspends both controlled and uncontrolled arrivals.
#[derive(Debug, Eq, PartialEq)]
pub struct Receipt {
    pub clearance: Clearance,
    pub stop: Stop,
    pub mandatory_stop: bool,
    pub ammunition: ammo::View,
    pub answers: Vec<Answer>,
}

/// Actual adjacency, not a finding that any unit may or must move.
/// Check §§8.53–56 before another order. The division cannot motorize
/// all 25 foot TOE. IX(L) remains attached despite its other assignment.
/// Resolve detachment (§19.44), shell, payer, markers, prior control,
/// route and any announcement separately. Stacked foot VI is disputed.
#[derive(Debug)]
pub struct Reaction<'a> {
    /// Private clock inputs through Repeat. The arrival itself is a local
    /// transaction, identified by its receipt and new occupancy revision.
    pub history: &'a [Step],
    pub commands: &'a [Command],
    pub responding: Side,
    pub at: &'static str,
    pub entered: &'static str,
    pub leader: &'a opening::Unit,
    pub division: &'a Record,
    pub attached_ix: &'a Record,
    pub adjacent_vi: Option<foot_supply::View>,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Arrival<'s> {
    original: Frontier<'s>,
    paid: Option<Receipt>,
}

impl<'s> Arrival<'s> {
    /// Reconstruct from the independent originals, including the actual
    /// choice of Repeat, both physical accounts and the submitted order.
    pub fn bind(retained: &Frontier<'_>, replay: &Replay<'_, 's>) -> Result<Self, Error> {
        let original = replay.recover(retained)?;
        if original.attempt.is_none() {
            return Err(Error::WrongWindow);
        }
        Ok(Self {
            original,
            paid: None,
        })
    }

    pub fn settle(&mut self, clock: &FullClock, clearance: Clearance) -> Result<Outcome, Error> {
        let host = &self.original;
        let finding = host.attempt.ok_or(Error::WrongWindow)?;
        if self.paid.is_some() || clock != &host.repeat.clock || clearance.order != finding.order {
            return Err(Error::WrongWindow);
        }
        let mandatory_stop = match finding.entry {
            Entry::DryLeaderBarred | Entry::DepartureUnavailable => return Ok(Outcome::Refused),
            Entry::UnresolvedControl | Entry::UnresolvedDump | Entry::ResidualPoint => {
                return Ok(Outcome::Unresolved)
            }
            Entry::RequiresReactionCheck { mandatory_stop } => mandatory_stop,
        };
        if !clearance.occupancy
            || !clearance.traffic
            || !clearance.eligible
            || !clearance.first_line_access
            || !clearance.complete
            || host.facts.division_cohesion.is_some_and(|level| level > 10)
        {
            return Err(Error::Unconfirmed);
        }
        // §6.26 surrender depends on adjacency even when projection is
        // blocked. VI's own §52.6 status includes missed pasta.
        let vi = host.repeat.reply.settled.as_ref();
        if matches!(host.facts.division_cohesion, None | Some(..=-26))
            || (finding.vi_adjacent && !vi.is_some_and(|record| record.after.mobile()))
        {
            return Ok(Outcome::Unresolved);
        }
        let parent = finding.order.parent;
        let (quote, stop) = host.prepare(parent).ok_or(Error::ReplayMismatch)?;
        if Some(quote) != finding.quote
            || mandatory_stop != (finding.control == Control::Projects)
            || CampaignBoard::atlas().adjacent(FROM, TARGET) != Ok(true)
            || CampaignBoard::atlas().adjacent(ROUTE[0], FROM) != Ok(false)
        {
            return Err(Error::ReplayMismatch);
        }
        // §§50.12–17. No second distribution and no entry expenditure.
        // L4/L5 stay with their own parent even if the other led.
        let mut ammunition = host.first_stop.clone();
        ammunition.clock = clock.view();
        for (p, hex) in [
            (Parent::Rnf, &mut ammunition.rnf_hex),
            (Parent::Rha, &mut ammunition.rha_hex),
        ] {
            *hex = stop.after.hex(p).ok_or(Error::ReplayMismatch)?.into();
        }
        let answers = self.answers(finding)?;
        self.paid = Some(Receipt {
            clearance,
            stop,
            mandatory_stop,
            ammunition,
            answers,
        });
        Ok(Outcome::ReactionPending)
    }

    fn answers(&self, finding: Finding) -> Result<Vec<Answer>, Error> {
        let host = &self.original;
        let reply = &host.repeat.reply;
        let foot = reply.settled.as_ref().ok_or(Error::ReplayMismatch)?.after;
        // Potential reach is independent of hidden strength. Even if
        // strength alone rules out control, unknown reach cannot settle
        // which §10.16 reports are due. No use of the reverse edge.
        let reach = match host.facts.projection {
            Projection::Unknown => return Err(Error::Unconfirmed),
            Projection::Escarpment | Projection::CannotEnter => false,
            Projection::BorderAndMayEnter => true,
        };
        let projects = finding.control == Control::Projects;
        let mut answers = vec![];
        let mut report = |front, potential, exerts| {
            if let Some(projects) = disclosure(Trigger::PhasingEntry, potential, exerts) {
                answers.push(Answer { front, projects });
            }
        };
        report(reply.axis.truck_recipient, reach, projects);
        // VI can contribute only from the stack it actually occupies.
        // No inference that unallocated truck cargo covers a dry VI.
        if reach
            && finding.vi_adjacent
            && projects
            && foot.mobile()
            && foot.ammo == 0
            && finding.unallocated > 0
        {
            return Err(Error::Unconfirmed);
        }
        report(
            foot.front,
            reach && finding.vi_adjacent,
            projects && foot.eligible_for_zoc(),
        );
        Ok(answers)
    }

    /// Host audit. The immutable original retains the clock and orders,
    /// both inventories at the first stop and the §8.23 witnesses.
    pub fn original(&self) -> &Frontier<'s> {
        &self.original
    }

    pub fn receipt(&self) -> Option<&Receipt> {
        self.paid.as_ref()
    }

    /// Re-run from external records and compare against the retained
    /// transaction, including its original order, charges and reports.
    pub fn recover(&self, replay: &Replay<'_, 's>, clearance: Clearance) -> Result<Self, Error> {
        let mut rebuilt = Self::bind(&self.original, replay)?;
        if rebuilt.settle(replay.repeat.terminal, clearance)? != Outcome::ReactionPending
            || rebuilt != *self
        {
            return Err(Error::ReplayMismatch);
        }
        Ok(rebuilt)
    }

    pub fn view(&self, clock: &FullClock, actor: Side) -> Option<View<'_>> {
        let paid = self.paid.as_ref()?;
        let mut board = self.original.repeat.view(clock, actor)?;
        let own = &paid.stop.after;
        let leader = own.unit(paid.stop.parent);
        let counter = board
            .counters
            .iter_mut()
            .find(|c| c.front == leader.front)?;
        counter.hex = own.hex(paid.stop.parent)?.into();
        let phasing = actor == Commonwealth;
        board.commonwealth = phasing.then_some(own);
        Some(View {
            board,
            ammunition: phasing.then_some(&paid.ammunition),
            own_dump: phasing.then_some(self.original.facts.dump),
            italian: self.original.closed.view(actor),
            answers: if phasing { &paid.answers } else { &[] },
        })
    }

    /// Host-only handoff. No automatic pass, independent IX counter or
    /// phasing continuation. The single battalion creates no reverse ZOC.
    pub fn reaction(&self, clock: &FullClock) -> Option<Reaction<'_>> {
        let paid = self.paid.as_ref()?;
        let host = &self.original;
        if *clock != host.repeat.clock {
            return None;
        }
        let reply = &host.repeat.reply;
        let axis = &reply.axis;
        let division = axis
            .roster
            .iter()
            .find(|r| r.front() == Some(axis.truck_recipient))?;
        let attached_ix = axis
            .roster
            .iter()
            .find(|r| r.code == Some("k") && r.attached_to == Some(division.name))?;
        Some(Reaction {
            history: host.repeat.history(),
            commands: host.repeat.commands(),
            responding: Axis,
            at: FROM,
            entered: TARGET,
            leader: paid.stop.after.unit(paid.stop.parent),
            division,
            attached_ix,
            adjacent_vi: host
                .attempt?
                .vi_adjacent
                .then_some(reply.settled.as_ref()?.after),
        })
    }
}
