//! §§8.51–56, 21.24–25. The phasing order ends voluntarily on the
//! approach. Timing assumption for this rehearsal: precompute its cessation
//! check privately in Transit, freeze both positions for the G.1 offer and
//! release the result only once the reply commits, before advancing to G.2.
//! Nothing determining the offer, obstruction or supply trace depends on the
//! pending loss. Only the independent tank may move. The infantry stays by
//! choice, without ruling on the §8.53(a) stacking exception.
use super::*;
use crate::{
    contact::Control,
    protocol::MAX_PATH_HEXES,
    response::{Assault, Choice, Entry, Marker, Reaction, Size},
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReactionView {
    /// Monotone per defender, separate from the phasing clock and Transit.
    pub revision: u64,
    pub stage: Stage,
    pub tank: StopView,
    pub supply: Option<SupplyUnit>,
    pub paid: bool,
    pub friendly_foot: String,
    pub enemy_hexes: [String; 2],
}

/// Final map observation during suspension. No authorization to act.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SettledView {
    pub tank: StopView,
    pub friendly_foot: String,
    pub enemy_hexes: [String; 2],
}

pub(super) struct Pending {
    guard: Reaction,
    entry: Entry,
}

impl LandCycle {
    pub(super) fn prepare_reaction(&mut self, phasing: Side, path: &[String]) {
        let actor = phasing.other();
        let mover = &self.columns[index(phasing)];
        let defender = &self.columns[index(actor)];
        let origin = defender.tank().movement.hex;
        let previous = mover.control_from(&path[path.len() - 2], &origin);
        // Leave the original boundary suspended if "already" in §8.53(c)
        // could turn on the newly formed stack (opposed-land.md).
        if mover.control(&origin) != previous {
            return;
        }
        let revision = self.clock.revision();
        let entry = Entry {
            // At most one qualifying entry per Movement window. Transit
            // has rejected any path crossing an intervening opportunity.
            sequence: revision,
            clock_revision: revision,
            side: phasing,
            hex: mover.tank().movement.hex,
            combat: true,
            cpa: mover.allowance.basic_cp(),
            size: Size::Battalion,
            assault: Assault::Unannounced,
            prior: defender.site(previous, &origin),
            disputed_prior_pin: false,
            marker: Marker::None,
            in_combat: false,
        };
        // One-shot guard over the current, shared stage ledger. The outer
        // clock consumes the entry once, including on decline. Never reuse
        // an old guard after the position or allowance changes.
        let mut guard = Reaction::new(
            actor,
            self.clock.stage().unwrap(),
            Size::Battalion,
            &origin,
            defender.allowance,
        )
        .expect("independent tank on patch");
        if guard.open(&self.clock, &entry).is_err() {
            return;
        }
        let blocked = mover.positions();
        // The guard checks every ZOC and only phasing entries trigger
        // Reaction. There is no recursive offer on a reacting entry.
        self.columns[index(actor)].open_window(revision, blocked, vec![]);
        self.offer_ids[index(actor)] += 1;
        self.pending = Some(Pending { guard, entry });
    }

    /// Host dispatch only. Ordinary actor() stays suspended at the approach.
    pub fn reaction_actor(&self) -> Option<Side> {
        self.pending.as_ref().map(|p| p.entry.side.other())
    }

    pub fn reaction_view(&self, actor: Side) -> Option<ReactionView> {
        let p = self.pending.as_ref()?;
        p.guard.view(&self.clock, &p.entry, actor)?;
        let own = &self.columns[index(actor)];
        Some(ReactionView {
            revision: self.offer_ids[index(actor)],
            stage: self.clock.stage()?,
            tank: own.tank(),
            supply: own.supply.clone(),
            paid: own.paid(),
            friendly_foot: own.foot.clone(),
            enemy_hexes: self.enemy_hexes(actor),
        })
    }

    /// Send only to the authenticated defender. Pass declines. Move submits
    /// one complete path, within basic CPA and on the same Clear patch.
    pub fn respond(
        &mut self,
        actor: Side,
        revision: u64,
        action: Action,
    ) -> Result<Feedback, Reject> {
        self.record(actor, revision, action, true)
    }

    pub(super) fn execute_response(
        &mut self,
        actor: Side,
        revision: u64,
        action: &Action,
    ) -> Result<Option<Stop>, Reject> {
        let p = self.pending.as_ref().ok_or(Reject::WrongSeat)?;
        let offer = p
            .guard
            .view(&self.clock, &p.entry, actor)
            .ok_or(Reject::WrongSeat)?;
        if revision != self.offer_ids[index(actor)] {
            return Err(Reject::Stale);
        }
        let refs: Vec<_>;
        let choice = match action {
            Action::Pass => Choice::Decline,
            Action::Move(path) if path.len() <= MAX_PATH_HEXES => {
                refs = path.iter().map(String::as_str).collect();
                Choice::React(&refs)
            }
            Action::Move(_) => return Err(Reject::Path),
            _ => return Err(Reject::OutsideWindow),
        };
        let own = &self.columns[index(actor)];
        let mover = &self.columns[index(actor.other())];
        let blocked = mover.positions();
        // A rejected path, missing draw or failed payment must leave the
        // exact same live offer, balances and checks available for retry.
        let mut guard = p.guard.clone();
        guard
            .submit(
                &self.clock,
                &p.entry,
                actor,
                offer.revision,
                choice,
                |prefix| {
                    let dest = *prefix.last()?;
                    if blocked.iter().any(|hex| hex == dest) {
                        return None;
                    }
                    Some(own.site(mover.control(dest), dest))
                },
            )
            .map_err(|_| Reject::Path)?;
        let ordinal = self.clock.revision();
        let (own, mover) = self.forces(actor);
        let stop = if let Action::Move(path) = action {
            Some(own.commit_stop(path, mover, guard.state().1, false)?)
        } else {
            own.pass(ordinal);
            None
        };
        // A reaction can create or dissolve a stack. Re-evaluate §10.31
        // for the phasing force only (September §10.3). A breakdown always
        // suspends before marker placement, combat or recovery. Control at
        // that boundary describes the stacks before removing any losses.
        let enemy_control = mover
            .positions()
            .iter()
            .any(|hex| own.control(hex) == Control::Controlled);
        let breakdown = own.tank().tank.broken != 0 || mover.tank().tank.broken != 0;
        let may_repeat = mover.may_repeat(own);
        self.pending = None;
        if enemy_control || breakdown {
            self.boundary = Some(Boundary::AfterStop {
                reaction_check: false,
                enemy_control,
                breakdown,
            });
        } else {
            self.boundary = None;
            self.may_repeat = may_repeat;
            self.complete(Work::Movement);
            self.advance();
        }
        Ok(stop)
    }

    /// Bind actor to the authenticated seat. Even if the mover broke,
    /// both owners see the resulting counter positions after the reply.
    pub fn settled_view(&self, actor: Side) -> Option<SettledView> {
        Some(SettledView {
            tank: self.settled_stop(actor)?,
            friendly_foot: self.columns[index(actor)].foot.clone(),
            enemy_hexes: self.enemy_hexes(actor),
        })
    }

    /// Owner's final stop if play suspended for combat or recovery.
    /// No early disclosure during a live or unresolved Reaction.
    pub fn settled_stop(&self, actor: Side) -> Option<StopView> {
        matches!(
            self.boundary,
            Some(Boundary::AfterStop {
                reaction_check: false,
                ..
            })
        )
        .then(|| self.columns[index(actor)].tank())
    }
}
