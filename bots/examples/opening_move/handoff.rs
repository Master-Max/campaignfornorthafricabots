//! Host-only join for the two local deployments. Pass policies Observation
//! or an authenticated engine Seat, never the prefix, journal or host.
use super::{
    ammo, fc, libya, libyan, Axis, Commonwealth, Input, Opening, Parent, Prefix, Side, Weather,
};
use cna_engine::opening_move::reply::continuation::{
    self, frontier,
    frontier::arrival::{self, Arrival, Clearance, Outcome},
    handover,
    handover::stage::{self, water},
};
use cna_engine::{
    foot_supply::{self, Evidence, Issue, Ration, Source, Stock, WithoutStores},
    full_clock::{FullClock, Required, Segment, Work},
    libyan_supply,
    occupancy::Member,
    opening_move::{
        ammunition::{self, Ammunition, Event},
        reply, BreakdownView, Error, Facts, Journal, OpeningMove, Order, Receipt, Record, Reject,
        TruckFinding, View,
    },
    setup::{
        first_line::FirstLineLedger,
        strength::OpeningStrength,
        tank_command::{self, TankCommand},
    },
    stacking::{Occupant, Position, Unit},
};
use std::rc::Rc;

#[path = "response_host.rs"]
pub mod response_host;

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
    pub tanks: Option<&'a tank_command::View<'a>>,
    pub axis: Option<&'a libya::View>,
    pub division_supply: Option<libyan_supply::View>,
    pub separate_foot: Option<&'a cna_engine::setup::Record>,
    pub commonwealth: Option<View>,
    /// Private H.1 snapshot, never projected onto a later movement cycle.
    pub first_stop_ammo: Option<&'a ammunition::View>,
    pub receipt: Option<&'a Receipt>,
    pub trucks: Option<&'a [TruckFinding]>,
}

pub struct Run<'a> {
    opening: &'a Opening,
    start: reply::Start<'a>,
    closed: Option<Rc<libyan_supply::Closed<'a>>>,
    command: TankCommand<'a>,
    prefix: Prefix,
    initial: FullClock,
    movement: OpeningMove<'a>,
    ammunition: Option<Supply<'a>>,
}

struct Supply<'a> {
    start: ammunition::Start<'a>,
    live: Ammunition<'a>,
    first_stop: Option<ammunition::View>,
}

/// The movement policy receives only the authenticated Commonwealth view.
/// Follow the actual committed movement before either Breakdown seal.
pub struct MovementSeat<'b, 'a> {
    run: &'b mut Run<'a>,
    clock: &'b mut FullClock,
    view: View,
}

impl MovementSeat<'_, '_> {
    pub fn view(&self) -> &View {
        &self.view
    }

    pub fn submit(&mut self, order: Order) -> Result<Receipt, Reject> {
        let receipt = self
            .run
            .movement
            .seat(self.clock, Commonwealth)
            .ok_or(Reject)?
            .submit(order)?;
        self.view = receipt.after.clone();
        if let Some(supply) = &mut self.run.ammunition {
            // Both ledgers were opened on the same immutable evidence and
            // clock. A mismatch here is a host invariant failure, never
            // a rejected player order after movement has already committed.
            supply
                .live
                .follow(self.clock, &self.run.movement)
                .expect("bound H.1 receipt");
            supply.first_stop = Some(
                supply
                    .live
                    .seat(self.clock, Commonwealth)
                    .unwrap()
                    .view()
                    .clone(),
            );
        }
        Ok(receipt)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AmmoRecord {
    pub events: Vec<Event>,
    pub first_stop: ammunition::View,
}

/// Keep the prefix and terminal clock independently on the host. The
/// ordered stream distinguishes joint seals even at equal revisions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Saved {
    pub prefix: Prefix,
    pub journal: Journal,
    pub ammunition: Option<AmmoRecord>,
    pub steps: Vec<(u64, Input)>,
}

impl<'a> Run<'a> {
    /// Initial movement clock. The engine retains its own current clock,
    /// including pending private confirmations, throughout live play.
    pub fn initial_clock(&self) -> FullClock {
        self.initial
    }

    #[cfg(test)]
    pub fn prefix(&self) -> &Prefix {
        &self.prefix
    }

    pub fn seat<'b>(
        &'b mut self,
        clock: &'b mut FullClock,
        authenticated: Side,
    ) -> Option<MovementSeat<'b, 'a>> {
        let view = self.movement.seat(clock, authenticated)?.view().clone();
        Some(MovementSeat {
            run: self,
            clock,
            view,
        })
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
    fn deployment(&self) -> Option<libya::Finalized<'a>> {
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
            tanks: self.command.view(authenticated).ok(),
            axis: (authenticated == Axis).then_some(frozen.axis()),
            division_supply: self.closed.as_ref().and_then(|p| p.view(authenticated)),
            separate_foot: frozen.separate_foot().filter(|_| authenticated == Axis),
            commonwealth: owner.then_some(units),
            first_stop_ammo: self
                .ammunition
                .as_ref()
                .filter(|_| owner)
                .and_then(|a| a.first_stop.as_ref()),
            receipt,
            trucks,
        })
    }

    pub fn save(&self, clock: &FullClock) -> Option<Saved> {
        self.movement.breakdown_view(clock, Axis)?;
        let journal = self.movement.journal()?.clone();
        let ammunition = match &self.ammunition {
            Some(supply) => Some(AmmoRecord {
                events: supply.live.history().to_vec(),
                first_stop: supply.first_stop.clone()?,
            }),
            None => None,
        };
        let prefix = self.prefix.clone();
        let mut steps = prefix.steps.clone();
        steps.push(journal.movement.step);
        steps.extend_from_slice(&journal.seals);
        (FullClock::replay(prefix.rules, &steps).ok()? == *clock).then_some(Saved {
            prefix,
            ammunition,
            journal,
            steps,
        })
    }

    /// Rebuild only against this live game. Even a complete, internally
    /// consistent replacement archive must match the retained host.
    pub fn restore(&self, saved: &Saved, terminal: &FullClock) -> Option<(Self, FullClock)> {
        if self.save(terminal)? != *saved {
            return None;
        }
        let (ledger, strength, command) = self
            .opening
            .check_setup(&saved.prefix, self.closed.as_deref())?;
        if command != self.command {
            return None;
        }
        let mut clock = FullClock::replay(saved.prefix.rules, &saved.prefix.steps).ok()?;
        if clock != self.initial {
            return None;
        }
        let ammunition = match &self.ammunition {
            Some(supply) => Some(saved.replay_ammo(supply.start)?),
            None => None,
        };
        let movement = OpeningMove::replay_through_breakdown(
            &self.opening.setup,
            &mut clock,
            &ledger,
            &strength,
            self.record()?.facts.clone(),
            &saved.journal,
            terminal,
        )
        .ok()?;
        Some((
            Self {
                opening: self.opening,
                start: self.start,
                closed: self.closed.clone(),
                command,
                prefix: self.prefix.clone(),
                initial: self.initial,
                movement,
                ammunition,
            },
            clock,
        ))
    }

    /// Consume the live movement host. No deployment, assignment, supply
    /// record, previous order or sequence of seals is accepted here.
    pub fn into_reply(self, clock: FullClock, findings: Eligibility) -> Result<Combat<'a>, Error> {
        let position = self.save(&clock).ok_or(Error::WrongWindow)?;
        let facts = findings.certify(self.prefix.supply, &self.command);
        let live = reply::Reply::open(
            self.start,
            &self.movement,
            &clock,
            &position.steps,
            facts.clone(),
        )?;
        Ok(Combat {
            opening: self.opening,
            start: self.start,
            closed: self.closed,
            position,
            findings,
            facts,
            live,
            clock,
        })
    }
}

impl Saved {
    // Stop is before either H.2 seal, even for a later checkpoint.
    fn replay_ammo<'a>(&self, start: ammunition::Start<'a>) -> Option<Supply<'a>> {
        let log = self.ammunition.as_ref()?;
        let movement = &self.journal.movement;
        let clock_steps = log.events.iter().filter_map(|event| match event {
            Event::Clock(rev, input) => Some((*rev, *input)),
            _ => None,
        });
        if !clock_steps.eq(self.prefix.steps.iter().copied())
            || !matches!(log.events.last(), Some(Event::Stop(record)) if **record == *movement)
        {
            return None;
        }
        let mut stop = movement.opening;
        stop.apply(movement.step.0, movement.step.1).ok()?;
        let mut live = Ammunition::replay(
            start,
            &FullClock::new(self.prefix.rules),
            &log.events,
            &stop,
        )
        .ok()?;
        let first_stop = live.seat(&stop, Commonwealth)?.view().clone();
        (first_stop == log.first_stop).then_some(Supply {
            start,
            live,
            first_stop: Some(first_stop),
        })
    }
}

// A physical opening cannot also reserve the synthetic foot stock.
enum Funding {
    Fixture(Provision),
    Physical(libyan_supply::Facts, libyan::Goal),
}

impl Opening {
    /// Start a new rehearsal. Bind the immutable deployment, both assignment
    /// journals, Commonwealth loads and VI's source before any §48 input.
    pub fn open(&self, facts: Facts, provision: Provision) -> Result<Run<'_>, Error> {
        // Some movement-only probes book the spare Lights for passengers.
        // No ammunition evidence is distinct from an explicit zero load.
        self.begin(facts, Funding::Fixture(provision), None, Axis)
    }

    pub fn open_with_ammo<'a>(
        &'a self,
        facts: &'a Facts,
        provision: Provision,
        goal: ammo::Goal,
        first_seal: Side,
    ) -> Result<Run<'a>, Error> {
        self.begin(
            facts.clone(),
            Funding::Fixture(provision),
            Some((self.ammo_start(facts), goal)),
            first_seal,
        )
    }

    /// Both owners fund the same historical opening before initiative.
    pub fn open_funded<'a>(
        &'a self,
        facts: &'a Facts,
        manifest: libyan_supply::Facts,
        axis: libyan::Goal,
        commonwealth: ammo::Goal,
        first_seal: Side,
    ) -> Result<Run<'a>, Error> {
        self.begin(
            facts.clone(),
            Funding::Physical(manifest, axis),
            Some((self.ammo_start(facts), commonwealth)),
            first_seal,
        )
    }

    fn ammo_start<'a>(&'a self, facts: &'a Facts) -> ammunition::Start<'a> {
        ammunition::Start {
            setup: &self.setup,
            ledger: &self.ledger,
            strength: &self.strength,
            facts,
        }
    }

    fn begin<'a>(
        &'a self,
        facts: Facts,
        funding: Funding,
        plan: Option<(ammunition::Start<'a>, ammo::Goal)>,
        first_seal: Side,
    ) -> Result<Run<'a>, Error> {
        let rules = fc::Rulings {
            landing: fc::Landing::ScheduledStage,
            axis_planning: fc::Planning::Arrival,
            production: fc::Planning::Arrival,
            horizon: fc::Horizon::OneMonth,
            table: fc::TableDate::PlanningMonth,
            opening_production: fc::OpeningMonth::Due,
            opening_pilots: fc::OpeningMonth::Due,
            axis_rail: fc::AxisRail::AxisTruckConvoy,
            reaction: fc::Reaction::NonPhasing,
            after_patrol: fc::AfterPatrol::ExchangeRoles,
        };
        let mut clock = FullClock::new(rules);
        let start = reply::Start::bind(rules, &clock, &self.division)?;
        let deployment = self.division.completed().ok_or(Error::InvalidSetup)?;
        let command = TankCommand::opening(&self.setup, deployment, self.reading)
            .map_err(|_| Error::InvalidSetup)?;
        let (fixture, mut physical) = match funding {
            Funding::Fixture(provision) => {
                if deployment.separate_foot().is_none() && provision != Provision::EMPTY {
                    return Err(Error::InvalidSetup);
                }
                (deployment.separate_foot().map(|_| provision), None)
            }
            Funding::Physical(manifest, goal) => {
                let ledger = libyan_supply::Ledger::open(deployment, rules, manifest)
                    .map_err(|_| Error::InvalidSetup)?;
                (None, Some((ledger, goal)))
            }
        };
        let mut ammunition = if let Some((start, goal)) = plan {
            let mut live = Ammunition::open(start, &clock)?;
            ammo::act(
                live.seat(&clock, Commonwealth).ok_or(Error::WrongWindow)?,
                goal,
            )
            .map_err(|_| Error::InvalidSetup)?;
            Some(Supply {
                start,
                live,
                first_stop: None,
            })
        } else {
            None
        };
        let mut prefix = Prefix {
            reading: self.reading,
            deployment: self.division.journal().to_vec(),
            frozen: deployment.axis().clone(),
            continuity: self.continuity,
            grants: self.ledger.journal().to_vec(),
            duties: self.strength.journal().to_vec(),
            supply: fixture.map(Provision::reserve),
            physical: None,
            rules,
            steps: Vec::new(),
        };
        loop {
            let v = clock.view();
            let mut certify = |input| -> Result<(), Error> {
                if let (Some((ledger, goal)), Input::Seal(Axis, Work::Supply)) =
                    (&mut physical, input)
                {
                    let seat = ledger
                        .seat(&clock, &prefix.steps, Axis)
                        .map_err(|_| Error::InvalidSetup)?;
                    libyan::act(seat, *goal).map_err(|_| Error::InvalidSetup)?;
                }
                if let (Some(supply), Some((_, goal))) = (&mut ammunition, plan) {
                    if input == Input::Seal(Commonwealth, Work::Supply) {
                        ammo::act(
                            supply
                                .live
                                .seat(&clock, Commonwealth)
                                .ok_or(Error::WrongWindow)?,
                            goal,
                        )
                        .map_err(|_| Error::InvalidSetup)?;
                    }
                    supply.live.advance(&mut clock, v.revision, input)?;
                } else {
                    clock
                        .apply(v.revision, input)
                        .map_err(|_| Error::WrongWindow)?;
                }
                prefix.steps.push((v.revision, input));
                if let (Some(provision), Some(evidence), Input::Seal(Axis, work)) =
                    (fixture, &mut prefix.supply, input)
                {
                    provision.issue(evidence, v.revision, work);
                }
                Ok(())
            };
            match v.required {
                Required::DetermineInitiative => certify(Input::Initiative(Axis))?,
                Required::ChooseOrder(Axis) => certify(Input::Decide(Axis, fc::Decision::Second))?,
                Required::ArrangeOrganization => {
                    let mut order = Segment::PRINTED;
                    order[..6].rotate_right(1); // C.6 before water and attrition
                    certify(Input::Arrange(order))?;
                }
                Required::Host(Work::Movement { .. }) => break,
                Required::Host(work) => certify(Input::Complete(work))?,
                Required::Joint(work) => {
                    certify(Input::Seal(first_seal, work))?;
                    certify(Input::Seal(first_seal.other(), work))?;
                }
                unexpected => panic!("{unexpected:?}"),
            }
        }
        let closed = if let Some((mut ledger, _)) = physical {
            let closed = ledger
                .finish(&clock, &prefix.steps)
                .map_err(|_| Error::InvalidSetup)?;
            prefix.supply = Some(closed.evidence().map_err(|_| Error::InvalidSetup)?);
            prefix.physical = Some(Box::new(libyan::Record {
                journal: ledger.journal().ok_or(Error::InvalidSetup)?.clone(),
                audit: *closed.audit(),
            }));
            Some(Rc::new(closed))
        } else {
            None
        };
        let movement = OpeningMove::open(&self.setup, &clock, &self.ledger, &self.strength, facts)?;
        Ok(Run {
            opening: self,
            start,
            closed,
            command,
            prefix,
            initial: clock,
            movement,
            ammunition,
        })
    }

    // Re-execute authenticated setup orders, never the policies. Identical
    // final totals are insufficient to authenticate the individual grants.
    fn check_setup(
        &self,
        p: &Prefix,
        closed: Option<&libyan_supply::Closed<'_>>,
    ) -> Option<(FirstLineLedger, OpeningStrength, TankCommand<'_>)> {
        if self.reading != p.reading
            || self.division.journal() != p.deployment
            || self.ledger.journal() != p.grants
            || self.strength.journal() != p.duties
            || self.continuity != p.continuity
        {
            return None;
        }
        let division = libya::Ledger::replay(&self.setup, &p.deployment, 1).ok()?;
        if division.completed()? != self.division.completed()?
            || division.completed()?.axis() != &p.frozen
        {
            return None;
        }
        // Compare the reconstruction, then retain references to the original
        // sealed roster (especially IX), never to a cloned deployment.
        let command =
            TankCommand::opening(&self.setup, self.division.completed()?, self.reading).ok()?;
        if command != TankCommand::opening(&self.setup, division.completed()?, p.reading).ok()? {
            return None;
        }
        match (&p.physical, closed) {
            (Some(record), Some(original)) => {
                record.verify(self.division.completed()?, p, original)?
            }
            (None, None) => (),
            _ => return None,
        }
        let ledger = FirstLineLedger::replay(&self.setup, &p.grants).ok()?;
        let strength = OpeningStrength::replay(&self.setup, &ledger, &p.duties).ok()?;
        strength.completed()?;
        Some((ledger, strength, command))
    }
}

/// Explicit host scenarios from opening-foot-supply.md. Reserve the stock
/// at setup and record actual issues (including zero) at each Axis seal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Provision {
    NoAccess {
        initial_cohesion: i32,
        without_stores: WithoutStores,
    },
    DivisionFirstLine,
}

impl Provision {
    pub const EMPTY: Self = Self::NoAccess {
        initial_cohesion: 0,
        without_stores: WithoutStores::MissPasta,
    };

    fn reserve(self) -> Evidence {
        let (initial_cohesion, without_stores, source) = match self {
            Self::NoAccess {
                initial_cohesion,
                without_stores,
            } => (initial_cohesion, without_stores, Source::NoAccess),
            Self::DivisionFirstLine => (
                0,
                WithoutStores::MissPasta,
                Source::DivisionFirstLine(Stock {
                    stores: 20,
                    water: 40,
                    ammo: 5,
                }),
            ),
        };
        Evidence {
            initial_cohesion,
            source,
            without_stores,
            weather: Weather::Normal,
            receipts: vec![],
        }
    }

    fn issue(self, evidence: &mut Evidence, revision: u64, work: Work) {
        let n = u32::from(self == Self::DivisionFirstLine);
        let issue = match work {
            Work::Stores => Issue::Stores {
                ration: Ration::Full,
                points: 20 * n,
                pasta: n,
            },
            Work::Water => Issue::Water(n),
            Work::Supply => Issue::CarryAmmo(5 * n),
            _ => return,
        };
        evidence
            .receipts
            .push(foot_supply::Receipt { revision, issue });
    }
}

/// Host findings for this local H.3 window. Only unchanged, clear terrain
/// with one retained Aresca subordinate and known friendly traffic is rehearsed.
/// Each seal and resolution still requires actual outside completion.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Eligibility {
    pub pinned: bool,
    pub locked: bool,
    pub permitted: bool,
    /// Synthetic capacity probes only, rejected by the handover.
    pub extra_battalions: u8,
    /// Independently certified §60.31 "Anywhere in Libya" fronts at C3919.
    pub placements: &'static [&'static str],
}

impl Eligibility {
    pub const CLEAR: Self = Self {
        pinned: false,
        locked: false,
        permitted: true,
        extra_battalions: 0,
        placements: &[],
    };

    fn certify(self, supply: Option<Evidence>, command: &TankCommand<'_>) -> reply::Facts {
        // Reply publishes verified fronts and omits capacity probes.
        // Handover requires real fronts for every extra battalion.
        let extras: Vec<_> = (0..self.extra_battalions)
            .map(|i| format!("aresca-extra-{i}"))
            .chain(self.placements.iter().map(|id| id.to_string()))
            .map(|id| Member {
                id,
                hex: "C3919".into(),
                occupant: Occupant {
                    unit: Unit::Battalion,
                    position: Position::OffRoute,
                },
            })
            .collect();
        reply::Facts {
            unchanged: true,
            one_retained: command.one_retained(&extras),
            extras,
            clear: true,
            no_local_barrage: true,
            other_retreats_complete: true,
            pinned: self.pinned,
            locked: self.locked,
            permitted: self.permitted,
            supply,
        }
    }
}

/// Private checkpoint through any H.3.a–c input. The live Combat, never
/// this portable copy, is the authority for resuming the same game.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Recorded {
    pub position: Saved,
    pub facts: reply::Facts,
    pub steps: Vec<(u64, Input)>,
    pub effect: Option<reply::Effect>,
    pub terminal: FullClock,
}

pub struct Combat<'a> {
    opening: &'a Opening,
    start: reply::Start<'a>,
    closed: Option<Rc<libyan_supply::Closed<'a>>>,
    position: Saved,
    findings: Eligibility,
    facts: reply::Facts,
    live: reply::Reply<'a>,
    clock: FullClock,
}

impl<'a> Combat<'a> {
    pub fn clock(&self) -> fc::View {
        self.clock.view()
    }

    pub fn view(&self, authenticated: Side) -> reply::View<'_> {
        self.live
            .view(&self.clock, authenticated)
            .expect("host clock")
    }

    /// H.1 balances persist through this quiet reply. VI's location and
    /// remaining CP come from the live reply view.
    pub fn division_supply(&self, authenticated: Side) -> Option<libyan_supply::View> {
        self.closed.as_ref()?.view(authenticated)
    }

    fn inventory<'b>(&self, parent: Parent, hex: &'b str) -> Option<ammo::Inventory<'b>> {
        let archive = &self.position.ammunition.as_ref()?.first_stop;
        ammo::inventory(archive, parent, hex)
    }

    pub fn seat(&mut self, authenticated: Side) -> Option<reply::Seat<'_, 'a>> {
        self.live.seat(&mut self.clock, authenticated)
    }

    pub fn seal(
        &mut self,
        side: Side,
        revision: u64,
        work: Work,
        complete: bool,
    ) -> Result<(), Error> {
        self.live
            .seal(&mut self.clock, side, revision, work, complete)
    }

    pub fn resolve(&mut self, revision: u64, complete: bool) -> Result<(), Error> {
        self.live.resolve(&mut self.clock, revision, complete)
    }

    #[cfg(test)]
    pub fn audit(&self) -> Option<&foot_supply::Audit> {
        self.live.audit()
    }

    pub fn save(&self) -> Recorded {
        Recorded {
            position: self.position.clone(),
            facts: self.facts.clone(),
            steps: self.live.history().to_vec(),
            effect: self.live.effect(),
            terminal: self.clock,
        }
    }

    /// Authenticate the H.3.d checkpoint before opening the next decision.
    /// Equal truck totals cannot replace the setup journal of this game.
    pub fn follow_up(
        &self,
        saved: &Recorded,
        facts: reply::continuation::Facts,
    ) -> Result<FollowUp<'_, 'a>, Error> {
        let checked = self.restore(saved).ok_or(Error::ReplayMismatch)?;
        let live = continuation::Continuation::open(
            checked.live,
            &checked.clock,
            &self.opening.ledger,
            &self.opening.strength,
            facts,
        )?;
        Ok(FollowUp {
            combat: self,
            facts,
            clock: checked.clock,
            live,
        })
    }

    // The same original evidence is required for both recovery paths.
    fn replay<T>(
        &self,
        saved: &Recorded,
        rebuild: impl FnOnce(reply::Replay<'_, 'a>) -> Result<T, Error>,
    ) -> Option<T> {
        if saved.position != self.position
            || saved.facts != self.facts
            || saved.steps != self.live.history()
            || saved.effect != self.live.effect()
            || saved.terminal != self.clock
        {
            return None;
        }
        let (ledger, strength, command) = self
            .opening
            .check_setup(&saved.position.prefix, self.closed.as_deref())?;
        if self
            .findings
            .certify(saved.position.prefix.supply.clone(), &command)
            != saved.facts
        {
            return None;
        }
        if saved.position.ammunition.is_some() {
            saved.position.replay_ammo(
                self.opening
                    .ammo_start(&saved.position.journal.movement.facts),
            )?;
        }
        rebuild(reply::Replay {
            start: self.start,
            setup: &self.opening.setup,
            ledger: &ledger,
            strength: &strength,
            movement: &saved.position.journal,
            facts: &saved.facts,
            history: &saved.steps,
            effect: saved.effect,
            terminal: &self.clock,
        })
        .ok()
    }

    /// Bind the full state, including private pending seals, decisions,
    /// occupancy, supply audit and spending. Resume only a matching replay.
    pub fn restore(&self, saved: &Recorded) -> Option<Self> {
        let live = self.replay(saved, |reply| reply.rebuild())?;
        (live == self.live).then(|| Self {
            opening: self.opening,
            start: self.start,
            closed: self.closed.clone(),
            position: self.position.clone(),
            findings: self.findings,
            facts: self.facts.clone(),
            live,
            clock: self.clock,
        })
    }
}

/// Host-only inputs through any seal or order, including a partial H.1.
/// The retained continuation independently authenticates every outcome.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Checkpoint {
    pub combat: Recorded,
    pub facts: continuation::Facts,
    pub commands: Vec<continuation::Command>,
    pub terminal: FullClock,
}

pub struct FollowUp<'h, 'a> {
    combat: &'h Combat<'a>,
    facts: continuation::Facts,
    clock: FullClock,
    live: continuation::Continuation<'a>,
}

impl<'h, 'a> FollowUp<'h, 'a> {
    pub fn clock(&self) -> fc::View {
        self.clock.view()
    }

    pub fn view(&self, authenticated: Side) -> reply::View<'_> {
        self.live
            .view(&self.clock, authenticated)
            .expect("host clock")
    }

    /// Quiet continuation only. The historical quantities remain unchanged.
    /// Live occupancy includes accepted individual stops even at equal clocks.
    /// No pooled stock, combat access or movement permission follows.
    pub fn current_ammo(&self, authenticated: Side, parent: Parent) -> Option<ammo::Inventory<'_>> {
        let own = self.view(authenticated).commonwealth?;
        self.combat.inventory(parent, own.hex(parent)?)
    }

    pub fn division_supply(&self, authenticated: Side) -> Option<libyan_supply::View> {
        self.combat.division_supply(authenticated)
    }

    pub fn seat(&mut self, authenticated: Side) -> Option<continuation::Seat<'_, 'a>> {
        self.live.seat(&mut self.clock, authenticated)
    }

    pub fn certify(&mut self, step: (u64, Input), complete: bool) -> Result<(), Error> {
        self.live.certify(&mut self.clock, step, complete)
    }

    #[cfg(test)]
    pub fn audit(&self) -> &continuation::Continuation<'a> {
        &self.live
    }

    pub fn save(&self) -> Checkpoint {
        Checkpoint {
            combat: self.combat.save(),
            facts: self.facts,
            commands: self.live.commands().to_vec(),
            terminal: self.clock,
        }
    }

    pub fn restore(&self, saved: &Checkpoint) -> Option<Self> {
        let live = self.combat.replay(&saved.combat, |reply| {
            continuation::Replay {
                reply,
                facts: saved.facts,
                commands: &saved.commands,
                terminal: &saved.terminal,
            }
            .recover(&self.live)
        })?;
        Some(Self {
            combat: self.combat,
            facts: self.facts,
            clock: saved.terminal,
            live,
        })
    }

    /// Consume the live repeat. The new host has no C3720 seat, seal or
    /// handover, including after recovery of a refused attempt.
    pub fn into_frontier(
        self,
        saved: &Checkpoint,
        facts: frontier::Facts,
    ) -> Result<Approach<'h, 'a>, Error> {
        if *saved != self.save() {
            return Err(Error::ReplayMismatch);
        }
        let live = self.combat.with_frontier_inputs(saved, |repeat, archive| {
            frontier::Frontier::open(&self.live, &repeat, archive, facts)
        })?;
        Ok(Approach {
            combat: self.combat,
            prefix: saved.clone(),
            facts,
            live: Branch::Attempt(Box::new(live)),
        })
    }

    /// Only a fully funded game can enter this rehearsal. Preserve the
    /// deployment and C3919 evidence already bound at the first withdrawal.
    pub fn handover(
        &self,
        saved: &Checkpoint,
        quiet_patch: bool,
        air_pinned: bool,
    ) -> Result<Exchange<'h, 'a>, Error> {
        let combat = self.combat;
        let facts = handover::Facts {
            reading: combat.opening.reading,
            extras: combat.facts.extras.clone(),
            quiet_patch,
            air_pinned,
        };
        let live = combat.with_funded_inputs(saved, |repeat, archive| {
            handover::Handover::open_funded(&self.live, &repeat, archive, facts.clone())
        })?;
        Ok(Exchange {
            combat,
            prefix: saved.clone(),
            facts,
            clock: saved.terminal,
            live,
        })
    }
}

/// Private, including partial certifications that leave the clock unchanged.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Archive {
    pub prefix: Checkpoint,
    pub facts: handover::Facts,
    pub commands: Vec<handover::Command>,
    pub terminal: FullClock,
}

pub struct Exchange<'h, 'a> {
    combat: &'h Combat<'a>,
    prefix: Checkpoint,
    facts: handover::Facts,
    clock: FullClock,
    live: handover::Handover<'a>,
}

impl<'h, 'a> Exchange<'h, 'a> {
    pub fn clock(&self) -> fc::View {
        self.clock.view()
    }

    pub fn view(&self, authenticated: Side) -> handover::View<'_> {
        self.live
            .view(&self.clock, authenticated)
            .expect("host clock")
    }

    pub fn seat(&mut self, authenticated: Side) -> Option<handover::Seat<'_, 'a>> {
        self.live.seat(&mut self.clock, authenticated)
    }

    pub fn division_supply(&self, authenticated: Side) -> Option<libyan_supply::View> {
        self.combat.division_supply(authenticated)
    }

    pub fn current_ammo(&self, authenticated: Side, parent: Parent) -> Option<ammo::Inventory<'_>> {
        let own = self.view(authenticated).commonwealth?;
        self.combat.inventory(parent, own.hex(parent)?)
    }

    pub fn certify(&mut self, step: (u64, Input), complete: bool) -> Result<(), Error> {
        self.live.certify(&mut self.clock, step, complete)
    }

    pub fn clear(
        &mut self,
        revision: u64,
        clearance: handover::Clearance,
        complete: bool,
    ) -> Result<(), Error> {
        self.live
            .clear(&mut self.clock, revision, clearance, complete)
    }

    pub fn audit(&self) -> &handover::Handover<'a> {
        &self.live
    }

    pub fn save(&self) -> Archive {
        Archive {
            prefix: self.prefix.clone(),
            facts: self.facts.clone(),
            commands: self.live.commands().to_vec(),
            terminal: self.clock,
        }
    }

    /// Rebuild from both owners' original journals, including the exact
    /// closed C3920 ledger and C3721 Light loads. Never consult a policy.
    pub fn restore(&self, saved: &Archive) -> Option<Self> {
        let live = self
            .combat
            .with_exchange_inputs(saved, |replay, archive| {
                replay.recover_funded(&self.live, archive)
            })
            .ok()?;
        Some(Self {
            combat: self.combat,
            prefix: saved.prefix.clone(),
            facts: saved.facts.clone(),
            clock: saved.terminal,
            live,
        })
    }

    /// Authenticate every exchange command against the live H.2 host.
    /// Keep only the returned branch active after a successful transition.
    pub fn open_stage(&self, saved: &Archive) -> Result<StageClose<'h, 'a>, Error> {
        let live = self.combat.with_exchange_inputs(saved, |replay, archive| {
            stage::Stage::open(&self.live, &replay, archive)
        })?;
        Ok(StageClose {
            combat: self.combat,
            prefix: saved.clone(),
            clock: saved.terminal,
            live,
        })
    }
}

/// Host only, including private seals, outside findings and ordered dice.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StageRecord {
    pub prefix: Archive,
    pub commands: Vec<stage::Command>,
    pub terminal: FullClock,
}

pub struct StageClose<'h, 'a> {
    combat: &'h Combat<'a>,
    prefix: Archive,
    clock: FullClock,
    live: stage::Stage<'a>,
}

impl<'h, 'a> StageClose<'h, 'a> {
    pub fn clock(&self) -> fc::View {
        self.clock.view()
    }

    pub fn view(&self, authenticated: Side) -> stage::View<'_> {
        self.live
            .view(&self.clock, authenticated)
            .expect("host clock")
    }

    pub fn seat(&mut self, authenticated: Side) -> Option<stage::Seat<'_, 'a>> {
        self.live.seat(&mut self.clock, authenticated)
    }

    pub fn certify(
        &mut self,
        revision: u64,
        certification: stage::Certification,
        complete: bool,
    ) -> Result<(), Error> {
        self.live
            .certify(&mut self.clock, revision, certification, complete)
    }

    pub fn audit(&self) -> &stage::Stage<'a> {
        &self.live
    }

    pub fn save(&self) -> StageRecord {
        StageRecord {
            prefix: self.prefix.clone(),
            commands: self.live.commands().to_vec(),
            terminal: self.clock,
        }
    }

    pub fn restore(&self, saved: &StageRecord) -> Option<Self> {
        let live = self
            .combat
            .with_stage_inputs(saved, |stage| stage.recover(&self.live))
            .ok()?;
        Some(Self {
            combat: self.combat,
            prefix: saved.prefix.clone(),
            clock: saved.terminal,
            live,
        })
    }

    /// Consume the funded stage. The caller supplies only new local evidence.
    pub fn into_water(self, facts: water::Facts) -> Result<Water<'h, 'a>, Error> {
        let prefix = self.save();
        let live = self.combat.with_stage_inputs(&prefix, |stage| {
            water::Distribution::open(&self.live, &stage, facts)
        })?;
        Ok(Water {
            combat: self.combat,
            prefix,
            clock: self.clock,
            live,
        })
    }
}

/// Host record only. The stage prefix includes both physical load journals,
/// the declaration and weather. Preserve even a single unpaired seal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WaterRecord {
    pub prefix: StageRecord,
    pub facts: water::Facts,
    pub commands: Vec<water::Command>,
    pub terminal: FullClock,
}

pub struct Water<'h, 'a> {
    combat: &'h Combat<'a>,
    prefix: StageRecord,
    clock: FullClock,
    live: water::Distribution<'a>,
}

impl<'a> Water<'_, 'a> {
    pub fn view(&self, side: Side) -> water::View<'_> {
        self.live
            .view(&self.clock, side)
            .expect("bound distribution clock")
    }

    pub fn seat(&mut self, side: Side) -> Option<water::Seat<'_, 'a>> {
        self.live.seat(&mut self.clock, side)
    }

    pub fn certify(
        &mut self,
        revision: u64,
        side: Side,
        work: Work,
        quiet: bool,
    ) -> Result<(), Error> {
        self.live
            .certify(&mut self.clock, revision, side, work, quiet)
    }

    pub fn save(&self) -> WaterRecord {
        WaterRecord {
            prefix: self.prefix.clone(),
            facts: self.live.facts(),
            commands: self.live.commands().to_vec(),
            terminal: self.clock,
        }
    }

    /// Recover in place against this exact game. No policy, replacement
    /// history or second opportunity to give orders during a pending seal.
    pub fn restore(&mut self, saved: &WaterRecord) -> Result<(), Error> {
        if *saved != self.save() {
            return Err(Error::ReplayMismatch);
        }
        self.live = self.combat.with_stage_inputs(&saved.prefix, |stage| {
            water::Replay {
                stage,
                facts: saved.facts,
                commands: &saved.commands,
                terminal: &saved.terminal,
            }
            .recover(&self.live)
        })?;
        Ok(())
    }
}

impl<'a> Combat<'a> {
    fn with_stage_inputs<T>(
        &self,
        saved: &StageRecord,
        build: impl FnOnce(stage::Replay<'_, 'a>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        self.with_exchange_inputs(&saved.prefix, |handover, archive| {
            build(stage::Replay {
                handover,
                archive,
                commands: &saved.commands,
                terminal: &saved.terminal,
            })
        })
    }

    fn with_exchange_inputs<T>(
        &self,
        saved: &Archive,
        build: impl FnOnce(handover::Replay<'_, 'a>, stage::Archive<'_, 'a>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        self.with_funded_inputs(&saved.prefix, |continuation, archive| {
            build(
                handover::Replay {
                    continuation,
                    facts: &saved.facts,
                    commands: &saved.commands,
                    terminal: &saved.terminal,
                },
                archive,
            )
        })
    }

    fn with_frontier_inputs<T>(
        &self,
        p: &Checkpoint,
        build: impl FnOnce(continuation::Replay<'_, 'a>, frontier::Archive<'_, 'a>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        self.with_funded_inputs(p, |repeat, records| {
            build(
                repeat,
                frontier::Archive {
                    events: records.events,
                    first_stop: records.first_stop,
                    italian_order: records.italian_order,
                    closed: records.closed,
                },
            )
        })
    }

    // Both branches use this Combat's original physical journals. Authenticate
    // the saved position before replaying any continuation or later commands.
    fn with_funded_inputs<T>(
        &self,
        p: &Checkpoint,
        build: impl FnOnce(continuation::Replay<'_, 'a>, stage::Archive<'_, 'a>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let position = &self.position;
        let ammo = position.ammunition.as_ref().ok_or(Error::InvalidSetup)?;
        let archive = stage::Archive {
            events: &ammo.events,
            first_stop: &ammo.first_stop,
            italian_order: &position
                .prefix
                .physical
                .as_ref()
                .ok_or(Error::InvalidSetup)?
                .journal,
            closed: self.closed.as_deref().ok_or(Error::InvalidSetup)?,
        };
        self.replay(&p.combat, |reply| {
            Ok(build(
                continuation::Replay {
                    reply,
                    facts: p.facts,
                    commands: &p.commands,
                    terminal: &p.terminal,
                },
                archive,
            ))
        })
        .ok_or(Error::ReplayMismatch)?
    }
}

/// Private replay data. An attempt is recorded even when entry was barred.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ApproachRecord {
    pub prefix: Checkpoint,
    pub facts: frontier::Facts,
    pub attempt: Option<(Side, frontier::Order)>,
    pub clearance: Option<Clearance>,
}

pub struct Approach<'h, 'a> {
    combat: &'h Combat<'a>,
    prefix: Checkpoint,
    facts: frontier::Facts,
    live: Branch<'a>,
}

// Exactly one live transaction, even on refusal. Keep the host's actual
// clearance separately since an unpaid Arrival has no receipt.
enum Branch<'a> {
    Attempt(Box<frontier::Frontier<'a>>),
    Settled(Box<Arrival<'a>>, Clearance),
}

impl<'a> Approach<'_, 'a> {
    pub fn seat(&mut self, actor: Side) -> Option<frontier::Seat<'_, 'a>> {
        match &mut self.live {
            Branch::Attempt(live) => live.seat(&self.prefix.terminal, actor),
            Branch::Settled(..) => None,
        }
    }

    fn original(&self) -> &frontier::Frontier<'a> {
        match &self.live {
            Branch::Attempt(live) => live,
            Branch::Settled(live, _) => live.original(),
        }
    }

    /// The same projection before an attempt and after any unpaid attempt.
    /// Never expose a private ruling or substitute a stale first-stop balance.
    pub fn view(&self, actor: Side) -> arrival::View<'_> {
        let clock = &self.prefix.terminal;
        if let Branch::Settled(live, _) = &self.live {
            if live.receipt().is_some() {
                return live.view(clock, actor).expect("bound arrival clock");
            }
        }
        let before = self
            .original()
            .view(clock, actor)
            .expect("bound repeat clock");
        arrival::View {
            board: before.repeat,
            ammunition: before.first_stop,
            own_dump: before.own_dump,
            italian: before.italian,
            answers: &[],
        }
    }

    pub fn save(&self) -> ApproachRecord {
        ApproachRecord {
            prefix: self.prefix.clone(),
            facts: self.facts,
            // Frontier grants only Commonwealth a submission seat.
            attempt: self.original().finding().map(|f| (Commonwealth, f.order)),
            clearance: match self.live {
                Branch::Attempt(_) => None,
                Branch::Settled(_, clearance) => Some(clearance),
            },
        }
    }

    fn with_replay<T>(
        &self,
        saved: &ApproachRecord,
        build: impl FnOnce(frontier::Replay<'_, 'a>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        if *saved != self.save() {
            return Err(Error::ReplayMismatch);
        }
        saved.replay(self.combat, build)
    }

    /// Host only. A malformed certificate leaves the submitted attempt
    /// intact. A ruling consumes it even when no movement took place.
    pub fn settle(
        &mut self,
        saved: &ApproachRecord,
        clearance: Clearance,
    ) -> Result<Outcome, Error> {
        let Branch::Attempt(original) = &self.live else {
            return Err(Error::WrongWindow);
        };
        let mut live = self.with_replay(saved, |replay| Arrival::bind(original, &replay))?;
        let outcome = live.settle(&self.prefix.terminal, clearance)?;
        self.live = Branch::Settled(Box::new(live), clearance);
        Ok(outcome)
    }

    /// Replay in place. A verified checkpoint never grants a sibling seat.
    pub fn restore(&mut self, saved: &ApproachRecord) -> Option<()> {
        self.live = self
            .with_replay(saved, |replay| {
                Ok(match &self.live {
                    Branch::Attempt(original) => {
                        Branch::Attempt(Box::new(replay.recover(original)?))
                    }
                    Branch::Settled(retained, clearance) => {
                        let rebuilt = if retained.receipt().is_some() {
                            retained.recover(&replay, *clearance)?
                        } else {
                            let mut rebuilt = Arrival::bind(retained.original(), &replay)?;
                            rebuilt.settle(replay.repeat.terminal, *clearance)?;
                            if &rebuilt != retained.as_ref() {
                                return Err(Error::ReplayMismatch);
                            }
                            rebuilt
                        };
                        Branch::Settled(Box::new(rebuilt), *clearance)
                    }
                })
            })
            .ok()?;
        Some(())
    }

    /// Referee handoff only. No §8.53 eligibility decision, pass or H.2 seal.
    pub fn reaction(&self) -> Option<arrival::Reaction<'_>> {
        let Branch::Settled(live, _) = &self.live else {
            return None;
        };
        live.reaction(&self.prefix.terminal)
    }

    #[cfg(test)]
    pub fn finding(&self) -> Option<frontier::Finding> {
        self.original().finding()
    }
}

impl ApproachRecord {
    fn replay<'a, T>(
        &self,
        combat: &Combat<'a>,
        build: impl FnOnce(frontier::Replay<'_, 'a>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        combat.with_frontier_inputs(&self.prefix, |repeat, archive| {
            build(frontier::Replay {
                repeat,
                archive,
                facts: self.facts,
                attempt: self.attempt,
            })
        })
    }
}
