//! Host-only join for the two local deployments. Pass policies Observation
//! or an authenticated engine Seat, never the prefix, journal or host.
use super::{
    fc, libya, Axis, Commonwealth, Facts, FullClock, Input, Journal, Opening, OpeningMove, Parent,
    Prefix, Side,
};
use cna_engine::opening_move::{BreakdownView, Error, Receipt, Record, Seat, TruckFinding, View};

/// Findings supplied by the host for this bounded §48 rehearsal. The clock
/// certifies completion, not effects. Require the same Italian hierarchy,
/// trucks, strengths and locations after IV, V.C and air work. Include
/// other forces (especially C3919 and C4020) without deciding the §60.31
/// XX vs p.149 XXI conflict. H.1 independently requires no Reaction and
/// each H.2 seal certifies no other local change through that stop.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Continuity {
    pub organization_preserved: bool,
    pub locations_and_trucks_preserved: bool,
    pub no_attrition_or_air_losses: bool,
    pub other_forces_unchanged: bool,
}

impl Continuity {
    pub const UNCHANGED: Self = Self {
        organization_preserved: true,
        locations_and_trucks_preserved: true,
        no_attrition_or_air_losses: true,
        other_forces_unchanged: true,
    };

    pub(super) fn verify(self) -> Option<()> {
        (self == Self::UNCHANGED).then_some(())
    }
}

/// §§3.61–62 addenda. Only the two rehearsed forces' physical counters.
/// Synthetic traffic used for capacity probes has no verified map fronts.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Observation<'a> {
    pub clock: fc::View,
    pub map: Vec<libya::MapStack>,
    pub axis: Option<&'a libya::View>,
    pub separate_foot: Option<&'a cna_engine::setup::Record>,
    pub commonwealth: Option<View>,
    pub receipt: Option<&'a Receipt>,
    pub trucks: Option<&'a [TruckFinding]>,
}

pub struct Run<'a> {
    opening: &'a Opening,
    movement: OpeningMove<'a>,
}

/// Keep the prefix and terminal clock independently on the host. The
/// ordered stream distinguishes joint seals even at equal revisions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Saved {
    pub prefix: Prefix,
    pub journal: Journal,
    pub steps: Vec<(u64, Input)>,
}

impl<'a> Run<'a> {
    pub(super) fn new(opening: &'a Opening, movement: OpeningMove<'a>) -> Self {
        Self { opening, movement }
    }

    pub fn seat<'b>(
        &'b mut self,
        clock: &'b mut FullClock,
        authenticated: Side,
    ) -> Option<Seat<'b, 'a>> {
        self.movement.seat(clock, authenticated)
    }

    pub fn journal(&self) -> Option<&Journal> {
        self.movement.journal()
    }

    pub fn record(&self) -> Option<&Record> {
        self.movement.record()
    }

    pub fn breakdown_view(
        &self,
        clock: &FullClock,
        authenticated: Side,
    ) -> Option<BreakdownView<'_>> {
        self.movement.breakdown_view(clock, authenticated)
    }

    /// In this rehearsal a seal also confirms that other H.2 work left
    /// the frozen deployments unchanged. Otherwise stay at Breakdown.
    pub fn confirm_breakdown(
        &mut self,
        clock: &mut FullClock,
        authenticated: Side,
        revision: u64,
        other_work_complete_and_unchanged: bool,
    ) -> Result<(), Error> {
        self.movement.confirm_breakdown(
            clock,
            authenticated,
            revision,
            other_work_complete_and_unchanged,
        )
    }

    /// Sealed setup for downstream host checks. Keep this capability
    /// private even when the Axis player inspects its own records.
    pub fn deployment(&self) -> Option<libya::Finalized<'a>> {
        self.opening.division.completed()
    }

    pub fn observe(
        &mut self,
        clock: &mut FullClock,
        authenticated: Side,
    ) -> Option<Observation<'_>> {
        let frozen = self.deployment()?;
        // Host projects only front and location from the current owner view.
        // No private traffic IDs, truck counts or planned moves cross sides.
        let units = self.movement.seat(clock, Commonwealth)?.view().clone();
        let mut map = vec![frozen.map_stack()];
        for hex in ["C3721", "C3821"] {
            let fronts = [Parent::Rnf, Parent::Rha]
                .into_iter()
                .filter(|&parent| units.hex(parent) == Some(hex))
                .map(|parent| units.unit(parent).front)
                .collect();
            map.push(libya::MapStack { hex, fronts });
        }
        let owner = authenticated == Commonwealth;
        let receipt = self.movement.record().filter(|_| owner).map(|r| &r.receipt);
        let trucks = self
            .movement
            .breakdown_view(clock, authenticated)
            .and_then(|v| v.trucks);
        Some(Observation {
            clock: clock.view(),
            map,
            axis: (authenticated == Axis).then_some(frozen.axis()),
            separate_foot: frozen.separate_foot().filter(|_| authenticated == Axis),
            commonwealth: owner.then_some(units),
            receipt,
            trucks,
        })
    }

    pub fn save(&self, clock: &FullClock) -> Option<Saved> {
        self.movement.breakdown_view(clock, Axis)?;
        let journal = self.movement.journal()?.clone();
        let prefix = self.opening.prefix.clone();
        let mut steps = prefix.steps.clone();
        steps.push(journal.movement.step);
        steps.extend_from_slice(&journal.seals);
        (FullClock::replay(prefix.rules, &steps).ok()? == *clock).then_some(Saved {
            prefix,
            journal,
            steps,
        })
    }
}

impl Opening {
    /// The caller retains the original prefix and authenticates the input
    /// stream. A different legal history may converge to the same clock.
    pub fn restore(
        &self,
        facts: Facts,
        saved: &Saved,
        terminal: &FullClock,
    ) -> Option<(Run<'_>, FullClock)> {
        if self.prefix != saved.prefix {
            return None;
        }
        let (run, clock) = self.recover(facts, &saved.journal, terminal)?;
        (run.save(&clock)?.steps == saved.steps).then_some((run, clock))
    }
}
