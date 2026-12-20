//! §64.3–4, §§60.31, 60.41, 60.6 and §48 V.H.3.a–c. See opening-response,
//! aresca-occupancy and opening-foot-supply in fixtures. The host owns
//! Start, Reply, the clock and all replay evidence. Give policies only
//! their authenticated View and the Axis Seat. Bind one game externally.
//!
//! Private position choices remain with the two referees. Seals certify
//! their completion, never a default Forward/Back assignment. No local
//! target in range, shots, CP charges for combat or fabricated dice.
//! This ends at Force Assignment. No conclusion about later attacks,
//! patrol eligibility, a repeated H.1 or remaining §48 work.

pub mod continuation;

use super::{Error, Journal, OpeningMove, Parent, Reject};
use crate::{
    board::CampaignBoard,
    foot_supply::{self, Handoff},
    full_clock::{self, FullClock, Input, Required, Rulings, Work},
    geography::{Features, Fill, Geography},
    occupancy::{self, Member, Occupancy},
    retreat::{Combat, Decision},
    setup::{
        first_line::FirstLineLedger, libyan_deployment as deployment, strength::OpeningStrength,
        FirstLine, Placement, Record, Setup,
    },
    stacking::{AirSite, Occupant, Position, Route, Terrain, Unit},
    Side::{self, Axis, Commonwealth},
};

const FROM: &str = "C3920";
const TO: &str = "C3919";
const ARESCA: &str = "s02-r05-c10";
type Step = (u64, Input);

/// Bind the completed §59.2 choice to the host's actual initial clock.
/// Keep this and the setup journals from before the first clock input.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Start<'s> {
    rules: Rulings,
    deployment: deployment::Finalized<'s>,
    order: (Side, deployment::Order),
}

impl<'s> Start<'s> {
    pub fn bind(
        rules: Rulings,
        clock: &FullClock,
        ledger: &'s deployment::Ledger,
    ) -> Result<Self, Error> {
        if *clock != FullClock::new(rules) {
            return Err(Error::WrongWindow);
        }
        let deployment = ledger.completed().ok_or(Error::InvalidSetup)?;
        Ok(Self {
            rules,
            deployment,
            order: ledger.journal()[0],
        })
    }
}

/// Trusted evidence through the end of this local decision. Do not let
/// a policy supply these findings or infer zero receipts from silence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Facts {
    /// Aside from the recorded Commonwealth order and distributions,
    /// unchanged deployments, duties, strength and equipment. No later
    /// detachment, reorganization, earlier VI CP use or overlapping cargo.
    pub unchanged: bool,
    /// At C3919 Aresca retains one qualifying subordinate. No decision
    /// between XX and XXI. Its 5 Mediums and 5 Heavies remain first line.
    pub one_retained: bool,
    /// Complete additional Axis battalion equivalents at the stop.
    /// Only verified §60.31 fronts may appear in the public projection.
    pub extras: Vec<Member>,
    /// Normal, unchanged track. No works, mines, enemy occupation, other
    /// adjacent enemies, ZOC, Contact or Engaged at either endpoint.
    pub clear: bool,
    /// §§12.0 addendum, 12.31–35. No eligible local fire by either
    /// side, including other forces. No outside effects on these stacks.
    pub no_local_barrage: bool,
    /// All other H.3.c decisions accounted for with no local changes.
    pub other_retreats_complete: bool,
    pub pinned: bool,
    /// Construction, training or any other voluntary movement lock.
    pub locked: bool,
    /// Otherwise eligible under §§8, 13 and 18, including foot status.
    pub permitted: bool,
    /// Required only for a separately deployed VI. See foot_supply for
    /// the provisional first-line access and missing-pasta rulings.
    pub supply: Option<foot_supply::Evidence>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Order {
    pub revision: u64,
    pub decision: Decision,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Counter {
    pub front: String,
    pub hex: String,
}

#[derive(Debug, Eq, PartialEq)]
pub struct AxisState {
    pub roster: Vec<Record>,
    pub truck_recipient: &'static str,
    pub division_trucks: FirstLine,
    pub aresca_trucks: FirstLine,
    pub occupancy: occupancy::View,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AxisView<'a> {
    pub state: &'a AxisState,
    pub foot: Option<foot_supply::View>,
    pub can_retreat: bool,
    pub decision: Option<Decision>,
    /// §13.28 only for VI at C3919 if attacked in this combat segment.
    pub restriction: Option<Combat>,
}

#[derive(Debug, Eq, PartialEq)]
pub struct View<'a> {
    pub clock: full_clock::View,
    /// Verified local fronts and current locations (§§3.61–62 addenda).
    /// Omit the host's synthetic traffic identifiers from both sides.
    pub counters: Vec<Counter>,
    pub axis: Option<AxisView<'a>>,
    pub commonwealth: Option<&'a super::View>,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Reply<'s> {
    start: Start<'s>,
    movement: Journal,
    facts: Facts,
    hidden_traffic: Vec<String>,
    clock: FullClock,
    history: Vec<Step>,
    axis: AxisState,
    pending: Option<Handoff>,
    settled: Option<foot_supply::Settled>,
    effect: Option<Effect>,
}

pub struct Seat<'a, 's> {
    host: &'a mut Reply<'s>,
    clock: &'a mut FullClock,
}

fn approach(own: &super::View) -> Result<(), Error> {
    let atlas = Geography::atlas();
    // §8.37 note 8, September 021. Only the assessed Clear track costs
    // one CP here. Do not apply a vehicle BP or traffic charge to foot.
    if ![FROM, TO]
        .iter()
        .all(|id| matches!(atlas.hex(id), Ok(h) if h.fill == Fill::CheckedClear))
        || !matches!(atlas.side(FROM, TO), Ok(Features::Assessed(s))
            if !s.uncertain && s.high_side.is_none() && s.marks == ["track"])
    {
        return Err(Error::InvalidSetup);
    }
    // §§8.23, 10, 12, 13.24. Both actual H.2 battalions and the fixed
    // C3922 combat stack are two from the remaining division and three
    // from Aresca. Geography alone grants no repeat permission.
    let board = CampaignBoard::atlas();
    let two = |a: &str, b: &str| {
        board
            .neighbors(a)
            .is_ok_and(|mut cells| cells.any(|(_, via)| board.adjacent(via.id, b) == Ok(true)))
    };
    for target in [own.hex(Parent::Rnf), own.hex(Parent::Rha), Some("C3922")] {
        let b = target.ok_or(Error::InvalidSetup)?;
        if [FROM, TO].contains(&b)
            || board.adjacent(FROM, b) != Ok(false)
            || board.adjacent(TO, b) != Ok(false)
            || !two(FROM, b)
            || two(TO, b)
        {
            return Err(Error::InvalidSetup);
        }
    }
    Ok(())
}

impl AxisState {
    fn new(
        setup: &Setup,
        start: Start<'_>,
        facts: &Facts,
        cw: &super::View,
    ) -> Result<Self, Error> {
        let origin = start.deployment.axis();
        let owner = setup.seat(Axis);
        let aresca = owner.find(ARESCA).map_err(|_| Error::InvalidSetup)?;
        let trucks = owner
            .first_line()
            .find(|t| t.location == Placement::Hex(TO))
            .ok_or(Error::InvalidSetup)?;
        if aresca.placement != Placement::Hex(TO)
            || aresca.attached_to.is_some()
            || (trucks.light, trucks.medium, trucks.heavy) != (0, 5, 5)
            || facts.extras.iter().any(|m| {
                m.hex != TO
                    || m.occupant.unit != Unit::Battalion
                    || m.occupant.position == Position::UnderConstruction
                    || origin.roster.iter().any(|r| r.front() == Some(&m.id))
            })
        {
            return Err(Error::InvalidSetup);
        }
        let member = |id: &str, hex: &str, unit| Member {
            id: id.into(),
            hex: hex.into(),
            occupant: Occupant {
                unit,
                position: Position::OffRoute,
            },
        };
        // §§9.12–14, 9.21–29, 19.32. Neither first-line grant adds a
        // separate counter. The remaining division always counts five.
        let mut members = vec![
            member(origin.truck_recipient, FROM, Unit::Division),
            member(ARESCA, TO, Unit::BrigadeShell),
        ];
        if let Some(vi) = start.deployment.separate_foot() {
            members.push(member(
                vi.front().ok_or(Error::InvalidSetup)?,
                FROM,
                Unit::Battalion,
            ));
        }
        members.extend(facts.extras.iter().cloned());
        if members
            .iter()
            .any(|m| cw.occupancy.members.iter().any(|c| c.id == m.id))
        {
            return Err(Error::InvalidSetup);
        }
        let hexes = [FROM, TO].map(|id| occupancy::Hex {
            id: id.into(),
            terrain: Terrain::Clear,
            site: AirSite::None,
        });
        let board =
            Occupancy::new("Axis", hexes.into(), members).map_err(|_| Error::InvalidSetup)?;
        Ok(Self {
            roster: origin.roster.clone(),
            truck_recipient: origin.truck_recipient,
            division_trucks: origin.first_line,
            aresca_trucks: *trucks,
            occupancy: board.view("Axis").map_err(|_| Error::InvalidSetup)?.clone(),
        })
    }

    fn moved(&self, front: &str) -> Option<occupancy::View> {
        let mut board = Occupancy::new(
            "Axis",
            self.occupancy.hexes.clone(),
            self.occupancy.members.clone(),
        )
        .ok()?;
        board
            .apply(
                "Axis",
                &occupancy::Order {
                    expected_revision: self.occupancy.revision,
                    members: vec![front.into()],
                    origin: FROM.into(),
                    // §9.33 only tests motorized passage. Mark the stopped
                    // battalion on this track for subsequent motorized users.
                    entries: vec![occupancy::Entry {
                        hex: TO.into(),
                        route: Route::NoClaim,
                    }],
                },
                occupancy::Clearance {
                    geography: true,
                    pricing: true,
                    contact: true,
                },
            )
            .ok()?;
        let mut after = board.view("Axis").ok()?.clone();
        after
            .members
            .iter_mut()
            .find(|m| m.id == front)?
            .occupant
            .position = Position::OnRoute;
        Some(after)
    }
}

/// Private host receipt. Save independently alongside both setup streams,
/// the movement journal, facts, history and terminal clock. Identical clocks
/// can record different decisions, routes or prior supply allocations.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Effect {
    pub actor: Side,
    pub order: Order,
    pub route: Option<[&'static str; 2]>,
    pub half_cp: u32,
    pub after: Option<foot_supply::View>,
    pub restriction: Option<Combat>,
}

impl<'s> Reply<'s> {
    /// History includes the actual H.1 input and both H.2 confirmations.
    /// The old OpeningMove is frozen evidence from this point on.
    pub fn open(
        start: Start<'s>,
        movement: &OpeningMove<'_>,
        clock: &FullClock,
        history: &[Step],
        facts: Facts,
    ) -> Result<Self, Error> {
        let journal = movement.journal().ok_or(Error::WrongWindow)?;
        let settled = journal.settlement.as_ref().ok_or(Error::WrongWindow)?;
        if movement.clock != *clock
            || clock.view().required != Required::Joint(Work::Position)
            || !history.ends_with(&journal.seals)
            || history.iter().rev().nth(journal.seals.len()) != Some(&journal.movement.step)
            || FullClock::replay(start.rules, history).as_ref() != Ok(clock)
        {
            return Err(Error::WrongWindow);
        }
        let verified = deployment::Ledger::replay(movement.setup, &[start.order], 1)
            .map_err(|_| Error::InvalidSetup)?;
        if verified.completed() != Some(start.deployment)
            || !facts.unchanged
            || !facts.one_retained
            || !facts.clear
            || !facts.no_local_barrage
            || !facts.other_retreats_complete
            || start.deployment.separate_foot().is_some() != facts.supply.is_some()
        {
            return Err(Error::Unconfirmed);
        }
        approach(&settled.after)?;
        let axis = AxisState::new(movement.setup, start, &facts, &settled.after)?;
        // §§3.61–62, 60.31. Real optional placements are already on the
        // map at Position. Capacity probes have no public counter front.
        let owner = movement.setup.seat(Axis);
        let hidden_traffic = facts
            .extras
            .iter()
            .filter(|m| {
                !matches!(owner.find(&m.id), Ok(r) if r.arrives == "D"
                    && r.placement == Placement::Area("Libya") && r.attached_to.is_none())
            })
            .map(|m| m.id.clone())
            .collect();
        Ok(Self {
            start,
            movement: journal.clone(),
            facts,
            hidden_traffic,
            clock: *clock,
            history: history.to_vec(),
            axis,
            pending: None,
            settled: None,
            effect: None,
        })
    }

    pub fn history(&self) -> &[Step] {
        &self.history
    }
    pub fn effect(&self) -> Option<Effect> {
        self.effect
    }
    pub fn audit(&self) -> Option<&foot_supply::Audit> {
        self.pending
            .as_ref()
            .map(Handoff::audit)
            .or_else(|| self.settled.as_ref().map(foot_supply::Settled::audit))
    }

    /// Host only. Authenticate each side's private positions and empty
    /// local plot separately. Certify other work at that same step.
    pub fn seal(
        &mut self,
        clock: &mut FullClock,
        actor: Side,
        revision: u64,
        work: Work,
        complete: bool,
    ) -> Result<(), Error> {
        if !complete {
            return Err(Error::Unconfirmed);
        }
        if *clock != self.clock
            || !matches!(work, Work::Position | Work::BarragePlot)
            || clock.view().required != Required::Joint(work)
        {
            return Err(Error::WrongWindow);
        }
        let input = Input::Seal(actor, work);
        let mut draft = *clock;
        draft
            .apply(revision, input)
            .map_err(|_| Error::WrongWindow)?;
        self.history.push((revision, input));
        self.clock = draft;
        *clock = draft;
        Ok(())
    }

    /// All outside barrage effects must be resolved before H.3.c. Bind
    /// the one-use supply record to that exact history, including seals.
    pub fn resolve(
        &mut self,
        clock: &mut FullClock,
        revision: u64,
        complete: bool,
    ) -> Result<(), Error> {
        if !complete {
            return Err(Error::Unconfirmed);
        }
        if *clock != self.clock || clock.view().required != Required::Host(Work::BarrageResolution)
        {
            return Err(Error::WrongWindow);
        }
        let mut draft = *clock;
        let input = Input::Complete(Work::BarrageResolution);
        draft
            .apply(revision, input)
            .map_err(|_| Error::WrongWindow)?;
        let mut history = self.history.clone();
        history.push((revision, input));
        let pending = self
            .facts
            .supply
            .as_ref()
            .map(|evidence| {
                Handoff::prepare(
                    self.start.deployment,
                    self.start.rules,
                    &history,
                    &draft,
                    evidence,
                )
            })
            .transpose()
            .map_err(|_| Error::InvalidSetup)?;
        self.pending = pending;
        self.history = history;
        self.clock = draft;
        *clock = draft;
        Ok(())
    }

    fn retreat(&self) -> Option<occupancy::View> {
        let foot = self.pending.as_ref()?.view(Axis)?;
        if self.facts.pinned || self.facts.locked || !self.facts.permitted || !foot.mobile() {
            return None;
        }
        self.axis.moved(foot.front)
    }

    fn axis_view(&self) -> AxisView<'_> {
        AxisView {
            state: &self.axis,
            foot: self
                .pending
                .as_ref()
                .and_then(|p| p.view(Axis))
                .or_else(|| self.settled.as_ref().map(|s| s.after)),
            can_retreat: self.retreat().is_some(),
            decision: self.effect.map(|e| e.order.decision),
            restriction: self.effect.and_then(|e| e.restriction),
        }
    }

    pub fn view(&self, clock: &FullClock, authenticated: Side) -> Option<View<'_>> {
        if *clock != self.clock {
            return None;
        }
        let cw = self.movement.live();
        let counters = self
            .axis
            .occupancy
            .members
            .iter()
            .filter(|m| !self.hidden_traffic.contains(&m.id))
            .chain(
                cw.occupancy
                    .members
                    .iter()
                    .filter(|m| m.id == cw.rnf.front || m.id == cw.rha.front),
            )
            .map(|m| Counter {
                front: m.id.clone(),
                hex: m.hex.clone(),
            })
            .collect();
        Some(View {
            clock: clock.view(),
            counters,
            axis: (authenticated == Axis).then(|| self.axis_view()),
            commonwealth: (authenticated == Commonwealth).then_some(cw),
        })
    }

    pub fn seat<'a>(&'a mut self, clock: &'a mut FullClock, actor: Side) -> Option<Seat<'a, 's>> {
        if *clock != self.clock
            || actor != Axis
            || clock.view().actor() != Some(actor)
            || clock.view().required != Required::Host(Work::RetreatBeforeAssault)
        {
            return None;
        }
        Some(Seat { host: self, clock })
    }
}

impl Seat<'_, '_> {
    pub fn view(&self) -> View<'_> {
        self.host
            .view(self.clock, Axis)
            .expect("exclusive Axis seat")
    }

    pub fn submit(&mut self, order: Order) -> Result<(), Reject> {
        let host = &mut *self.host;
        let mut draft = *self.clock;
        let input = Input::Complete(Work::RetreatBeforeAssault);
        draft.apply(order.revision, input).map_err(|_| Reject)?;
        if draft.view().required != Required::Joint(Work::ForceAssignment) {
            return Err(Reject);
        }
        // Stage the complete stop before consuming the live balance. No
        // detachment, motorized claim, resupply or second action (§13.25).
        let moved = if order.decision == Decision::Retreated {
            let after = host.retreat().ok_or(Reject)?;
            let front = host
                .pending
                .as_ref()
                .and_then(|p| p.view(Axis))
                .ok_or(Reject)?
                .front;
            let index = host
                .axis
                .roster
                .iter()
                .position(|r| {
                    r.front() == Some(front)
                        && r.placement == Placement::Hex(FROM)
                        && r.attached_to.is_none()
                })
                .ok_or(Reject)?;
            Some((after, index))
        } else {
            None
        };
        if host.pending.is_some() {
            host.settled = Some(
                Handoff::settle(&mut host.pending, self.clock, &host.history, order.decision)
                    .map_err(|_| Reject)?,
            );
        }
        let retreat = moved.is_some();
        if let Some((after, index)) = moved {
            host.axis.occupancy = after;
            host.axis.roster[index].placement = Placement::Hex(TO);
        }
        // The certified VI ledger began this stage with no CP expenditure.
        // Record its actual debit, keeping the initial load only as evidence.
        let after = host.settled.as_ref().map(|s| s.after);
        host.effect = Some(Effect {
            actor: Axis,
            order,
            route: retreat.then_some([FROM, TO]),
            half_cp: after.map_or(0, |v| v.allowance.spent_half_cp()),
            after,
            restriction: retreat.then_some(Combat {
                may_fire_anti_armor: false,
                may_withhold_from_anti_armor_effects: false,
                offensive_rating: 0,
                defensive_rating: 0,
                include_in_loss_base: true,
            }),
        });
        host.history.push((order.revision, input));
        host.clock = draft;
        *self.clock = draft;
        Ok(())
    }
}

/// Independent host inputs. Authenticate the stream separately, including
/// the order of seals even where opposite orders reach identical clocks.
pub struct Replay<'a, 's> {
    pub start: Start<'s>,
    pub setup: &'a Setup,
    pub ledger: &'a FirstLineLedger,
    pub strength: &'a OpeningStrength,
    pub movement: &'a Journal,
    pub facts: &'a Facts,
    pub history: &'a [Step],
    pub effect: Option<Effect>,
    pub terminal: &'a FullClock,
}

impl<'s> Replay<'_, 's> {
    /// Recover any H.3.a–c prefix, including pending private seals.
    /// Compare with the retained Reply to verify the entire state.
    pub fn rebuild(&self) -> Result<Reply<'s>, Error> {
        let mismatch = Error::ReplayMismatch;
        let index = self
            .history
            .iter()
            .position(|s| s == &self.movement.movement.step)
            .ok_or(mismatch)?;
        let mut clock =
            FullClock::replay(self.start.rules, &self.history[..index]).map_err(|_| mismatch)?;
        let end = index + 3; // Movement and both Breakdown seals
        let prefix = self.history.get(..end).ok_or(mismatch)?;
        let position = FullClock::replay(self.start.rules, prefix).map_err(|_| mismatch)?;
        let opening = OpeningMove::replay_through_breakdown(
            self.setup,
            &mut clock,
            self.ledger,
            self.strength,
            self.movement.movement.facts.clone(),
            self.movement,
            &position,
        )?;
        let mut host = Reply::open(self.start, &opening, &clock, prefix, self.facts.clone())?;
        for &(rev, input) in &self.history[end..] {
            match input {
                Input::Seal(side, work) => host.seal(&mut clock, side, rev, work, true)?,
                Input::Complete(Work::BarrageResolution) => host.resolve(&mut clock, rev, true)?,
                Input::Complete(Work::RetreatBeforeAssault) => {
                    let effect = self.effect.ok_or(mismatch)?;
                    host.seat(&mut clock, effect.actor)
                        .ok_or(mismatch)?
                        .submit(effect.order)
                        .map_err(|_| mismatch)?;
                }
                _ => return Err(mismatch),
            }
        }
        if host.effect != self.effect || host.history != self.history || clock != *self.terminal {
            return Err(mismatch);
        }
        Ok(host)
    }

    pub fn verify(&self, retained: &Reply<'_>) -> Result<(), Error> {
        if self.rebuild()? != *retained {
            return Err(Error::ReplayMismatch);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
