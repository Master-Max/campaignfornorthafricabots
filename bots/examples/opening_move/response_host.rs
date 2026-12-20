//! Host-only continuation of the paid §48 H.1 transaction.
//! See engine/fixtures/frontier-reaction.md. No independent clock or
//! externally supplied orders. Retain the original game for recovery.
use super::super::{libyan, response};
use super::{Approach, ApproachRecord, Branch, Combat, Error, Reject, Side};
use cna_engine::{
    libyan_supply::{Facts, Users},
    opening_move::reply::continuation::frontier::arrival::response::{
        Crossing, Detachment, Event, Evidence, Foot, Handoff, Order, Rulings, View, Window,
    },
};
use std::rc::Rc;

/// §52.42 conditional upper bound for both-pay, issued before movement.
pub const FUNDED: Facts = Facts {
    users: Users {
        tanks: 9,
        artillery: 12,
        hq_guns: 2,
        light: 15,
        medium: 15,
    },
    ..libyan::STATIONARY
};

#[derive(Clone, Copy)]
pub struct Findings {
    pub assault: Crossing,
    pub detachment: Detachment,
    pub foot: Foot,
    pub no_others: bool,
    /// Includes clear connected track and occupancy at both ends.
    /// No fallback to the unresolved Clear bypass.
    pub clear: bool,
}

#[derive(Clone, Debug)]
pub struct Record {
    branch: Rc<()>,
    pub paid: ApproachRecord,
    pub rulings: Rulings,
    pub evidence: Evidence,
    pub events: Vec<Event>,
}

pub struct Response<'h, 'a> {
    combat: &'h Combat<'a>,
    origin: Record,
    live: Window<'a>,
}

impl<'h, 'a> Approach<'h, 'a> {
    pub fn into_response(mut self, facts: Findings) -> Result<Response<'h, 'a>, Error> {
        let paid = self.save();
        self.restore(&paid).ok_or(Error::ReplayMismatch)?;
        let trigger = self.reaction().ok_or(Error::WrongWindow)?;
        let axis = self
            .view(trigger.responding)
            .board
            .axis
            .ok_or(Error::WrongWindow)?;
        let evidence = Evidence {
            entry: paid.clearance.ok_or(Error::WrongWindow)?.order,
            axis_revision: axis.state.occupancy.revision,
            detachment: facts.detachment,
            foot: facts.foot,
            no_others: facts.no_others,
            clear: facts.clear,
        };
        let opening = self.combat.opening;
        let rulings = Rulings {
            aresca: opening.reading,
            assault: facts.assault,
        };
        let Branch::Settled(arrival, _) = self.live else {
            return Err(Error::WrongWindow);
        };
        Ok(Response {
            combat: self.combat,
            origin: Record {
                branch: Rc::new(()),
                paid,
                rulings,
                evidence,
                events: vec![],
            },
            live: Window::open(*arrival, &opening.setup, rulings)?,
        })
    }
}

impl Response<'_, '_> {
    pub fn view(&self, actor: Side) -> View<'_> {
        self.live
            .view(&self.origin.paid.prefix.terminal, actor)
            .expect("bound response")
    }

    pub fn act(&mut self, actor: Side, goal: response::Goal) -> Result<Order, Reject> {
        let seat = self
            .live
            .seat(&self.origin.paid.prefix.terminal, actor)
            .ok_or(Reject)?;
        response::act(seat, goal)
    }

    pub fn review(&mut self) -> Result<(), Error> {
        self.live
            .review(&self.origin.paid.prefix.terminal, self.origin.evidence)
    }

    pub fn settle(&mut self) -> Result<(), Error> {
        self.live.settle(&self.origin.paid.prefix.terminal)
    }

    pub fn handoff(&self) -> Option<Handoff<'_>> {
        self.live.handoff(&self.origin.paid.prefix.terminal)
    }

    pub fn save(&self) -> Record {
        Record {
            events: self.live.events().to_vec(),
            ..self.origin.clone()
        }
    }

    /// A matching seat key alone cannot authenticate the game or payer,
    /// including before the first Reviewed event. Only rebuild in place.
    pub fn restore(&mut self, saved: &Record) -> Result<(), Error> {
        if !Rc::ptr_eq(&saved.branch, &self.origin.branch)
            || saved.paid != self.origin.paid
            || saved.rulings != self.origin.rulings
            || saved.evidence != self.origin.evidence
            || saved.events != self.live.events()
        {
            return Err(Error::ReplayMismatch);
        }
        self.live = saved.paid.replay(self.combat, |replay| {
            self.live.recover(
                &replay,
                saved.paid.clearance.ok_or(Error::ReplayMismatch)?,
                saved.rulings,
                &saved.events,
            )
        })?;
        Ok(())
    }
}
