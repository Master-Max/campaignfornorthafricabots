//! §48 V.H.2, both sides. Only this first stop (opening-response.md).
//! A host seal certifies *all other* H.2 work for its authenticated side.
//! Validate the recorded local stop independently of that certification.
//! No chart roll, allocation, placement or marker is reachable here.

use super::*;
use crate::full_clock;

/// §21.27 tests the threshold before BAR. At 4–5 BP the 2L truck
/// adjustment moves the 4–10 band below the table (§§21.14, 21.33).
/// Provisionally consume no dice there (breakdown/below-table-roll).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NoDraw {
    AtMostThree,
    BelowTable,
}

/// One movement history per parent and size, not separate dice per
/// history. Any payable column requires grouping under §§21.28–29.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TruckFinding {
    pub parent: Parent,
    pub size: Truck,
    pub points: u32,
    pub half_bp: u32,
    pub reason: NoDraw,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Settlement {
    pub trucks: Vec<TruckFinding>,
    pub after: View,
}

/// Private replay stream, including a pending first seal. Keep this and
/// the exact terminal FullClock (not just its public revision) on the host.
/// Authenticate the input stream separately. Once both sides seal, the
/// terminal clock alone cannot distinguish two valid confirmation orders.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Journal {
    pub movement: Record,
    pub seals: Vec<(u64, Input)>,
    pub settlement: Option<Settlement>,
}

/// No seat sees a pending seal. Only the owner receives unit records.
/// An empty settled slice is distinct from an outstanding assessment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BreakdownView<'a> {
    pub clock: full_clock::View,
    pub own: Option<&'a View>,
    pub trucks: Option<&'a [TruckFinding]>,
}

// Pure assessment from the pre-departure stage, never from the projected
// H.1 totals. §54.2 ‡ adds one BP to Lights on either non-road approach.
pub(super) fn truck_stop(
    before: breakdown::Stage,
    size: Truck,
    cost: EntryCost,
) -> Result<(breakdown::Stage, NoDraw), Error> {
    let extra = if size == Truck::Light { 2 } else { 0 };
    let increment = cost.half_bp.checked_add(extra).ok_or(Error::InvalidSetup)?;
    let stop = before.stop(increment).map_err(|_| Error::InvalidSetup)?;
    if stop.roll_column().is_some() {
        return Err(Error::DrawRequired);
    }
    let next = stop.resolve(None).map_err(|_| Error::InvalidSetup)?.next;
    let reason = if next.half_bp() <= 6 {
        NoDraw::AtMostThree
    } else {
        NoDraw::BelowTable
    };
    Ok((next, reason))
}

impl Journal {
    pub(super) fn new(movement: Record) -> Self {
        Self {
            movement,
            seals: vec![],
            settlement: None,
        }
    }

    pub(super) fn live(&self) -> &View {
        self.settlement
            .as_ref()
            .map_or(&self.movement.receipt.after, |s| &s.after)
    }

    fn settle(&self, revision: u64) -> Result<Settlement, Error> {
        let record = &self.movement;
        let mut after = record.receipt.after.clone();
        let mut trucks = Vec::new();
        for parent in [Parent::Rnf, Parent::Rha] {
            let start = record.before.unit(parent);
            let end = after.unit(parent);
            let movement = record
                .departures
                .iter()
                .find(|d| d.order.front == start.front);
            let Some(departure) = movement else {
                if start != end || after.hex(parent) != Some("C3721") {
                    return Err(Error::InvalidSetup);
                }
                continue;
            };
            if after.hex(parent) != Some("C3821") {
                return Err(Error::InvalidSetup);
            }
            // §§21.11, 21.23. Neither foot TOE nor towed guns enter a
            // vehicle check. Include all assigned trucks, even empty ones.
            for (size, prior, arrival) in [
                (Truck::Light, start.lights, end.lights),
                (Truck::Medium, start.mediums, end.mediums),
            ] {
                let Some(prior) = prior else { continue };
                let (stage, reason) = truck_stop(prior.stage, size, departure.receipt.base)?;
                if arrival.map(|g| g.stage) != Some(stage) {
                    return Err(Error::InvalidSetup);
                }
                trucks.push(TruckFinding {
                    parent,
                    size,
                    points: stage.mobile(),
                    half_bp: stage.half_bp(),
                    reason,
                });
            }
        }
        // No losses. Preserve BP for later stops in both portions (§21.25).
        after.revision = revision;
        Ok(Settlement { trucks, after })
    }
}

impl<'s> OpeningMove<'s> {
    pub fn journal(&self) -> Option<&Journal> {
        self.journal.as_ref()
    }

    pub fn breakdown_view(
        &self,
        clock: &FullClock,
        authenticated: Side,
    ) -> Option<BreakdownView<'_>> {
        let journal = self.journal()?;
        if *clock != self.clock {
            return None;
        }
        let owner = authenticated == Commonwealth;
        Some(BreakdownView {
            clock: clock.view(),
            own: owner.then(|| journal.live()),
            trucks: journal
                .settlement
                .as_ref()
                .filter(|_| owner)
                .map(|s| s.trucks.as_slice()),
        })
    }

    /// Host only. Authenticate externally and certify all other H.2 work
    /// for this side against the frozen position. Never accept seat-supplied
    /// results or expose whether the other side has sealed.
    pub fn confirm_breakdown(
        &mut self,
        clock: &mut FullClock,
        authenticated: Side,
        revision: u64,
        other_work_complete: bool,
    ) -> Result<(), Error> {
        if *clock != self.clock || clock.view().required != Required::Joint(Work::Breakdown) {
            return Err(Error::WrongWindow);
        }
        if !other_work_complete {
            return Err(Error::Unconfirmed);
        }
        let journal = self.journal.as_mut().ok_or(Error::WrongWindow)?;
        let step = Input::Seal(authenticated, Work::Breakdown);
        let mut draft = *clock;
        draft
            .apply(revision, step)
            .map_err(|_| Error::WrongWindow)?;
        let result = match (journal.seals.len(), draft.view().required) {
            (0, Required::Joint(Work::Breakdown)) => None,
            (1, Required::Joint(Work::Position)) => Some(journal.settle(draft.view().revision)?),
            _ => return Err(Error::WrongWindow),
        };
        journal.seals.push((revision, step));
        journal.settlement = result;
        *clock = draft;
        self.clock = draft;
        Ok(())
    }

    /// Rebuild H.1 and zero, one or both H.2 seals. The independently
    /// retained terminal clock catches even a dropped or swapped first
    /// seal with identical public revision. Commit only a complete match.
    pub fn replay_through_breakdown(
        setup: &'s Setup,
        clock: &mut FullClock,
        ledger: &FirstLineLedger,
        strength: &OpeningStrength,
        facts: Facts,
        journal: &Journal,
        terminal: &FullClock,
    ) -> Result<Self, Error> {
        let mut draft = *clock;
        let mut host = Self::replay(
            setup,
            &mut draft,
            ledger,
            strength,
            facts,
            &journal.movement,
        )?;
        for &(revision, input) in &journal.seals {
            let Input::Seal(side, Work::Breakdown) = input else {
                return Err(Error::ReplayMismatch);
            };
            host.confirm_breakdown(&mut draft, side, revision, true)
                .map_err(|_| Error::ReplayMismatch)?;
        }
        if host.journal() != Some(journal) || draft != *terminal {
            return Err(Error::ReplayMismatch);
        }
        *clock = draft;
        Ok(host)
    }
}
