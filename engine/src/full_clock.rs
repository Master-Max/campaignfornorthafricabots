//! §64.2–5 full campaign, §48 I–IX (pp. 66–67). This is a clock, not
//! adjudication. Start after §60 setup. The trusted host must finish all
//! applicable work (including dated exceptions and victory checks) before
//! certification. Certify an empty slot only after establishing it is empty.
//! Retain rulings and the private (revision, Input) stream for replay. Keep
//! orders, adjudication, dice and the clock itself on the host. Expose only
//! View and the authenticated decide path to players (§2.3 seat mapping is
//! external). A public revision denotes a whole window, including both seals.
//!
//! See docs/logistics-sequence-review.md. §§5.2 and 33 supply comparison
//! evidence, never a replacement schedule. Only the segment names and the
//! post-Patrol reading are shared with logistics_clock.

use crate::{
    calendar::{CampaignDate, Week},
    Side,
};
pub use crate::{
    clock::{ClockError, Decision, Stage},
    logistics_clock::{AfterPatrol, Segment},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Planning {
    Schedule,
    Arrival,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Horizon {
    OneMonth,
    TwoMonths,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TableDate {
    PlanningMonth,
    ArrivalMonth,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Landing {
    ConvoyCompletion,
    ScheduledStage,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AxisRail {
    NavalConvoy,
    AxisTruckConvoy,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reaction {
    PrintedA,
    NonPhasing,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OpeningMonth {
    /// GT1 is September III. Treat this as the first in-play monthly window.
    Due,
    /// The September monthly work was already covered before the opening.
    AlreadyCovered,
}

/// Explicit host readings. No default resolves disputed precedence.
/// Any eligible stage allocation, table lookup or dated commitment is
/// adjudicated separately. Never release the same shipment twice.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rulings {
    /// September §§41.65G and 56.25 vs V.D.
    pub landing: Landing,
    /// §20.63 addendum Schedule example vs printed Arrival. At least two
    /// weeks' notice either way, independent of next week's tonnage.
    pub axis_planning: Planning,
    /// §20.72 Schedule example vs §48 V.D first monthly Arrival.
    pub production: Planning,
    /// September §20.72 vs V.D. Table date is an independent dispute
    /// (September's "plants" vs the printed arrival-month instruction).
    pub horizon: Horizon,
    pub table: TableDate,
    pub opening_production: OpeningMonth,
    pub opening_pilots: OpeningMonth,
    /// §54.43 "Convoy Stage", September §8.71. Never use K for Axis.
    pub axis_rail: AxisRail,
    /// V.H.1 contradicts itself. With an exchange, A means the current
    /// phasing role, as both letters swap per §5.2.
    pub reaction: Reaction,
    /// V.M goes directly to VI. §33 repeats G–M, §5.2 swaps both letters.
    pub after_patrol: AfterPatrol,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Work {
    // II. §§39, 41, 44.23–26, 64.52. Use campaign availability before
    // assigning map-based squadrons. Valetta ships require land support.
    Designation,
    MaltaAvailability,
    StrategicAssignment,
    MaltaSuppression,
    MaltaAntiAircraft,
    MaltaBombing,
    // III. §56 tonnage, immutable cargo/lanes/ports, §41.65 B–G.
    ConvoySchedule,
    AxisReplacements,
    CommonwealthProduction(Horizon, TableDate),
    AxisRail,
    ConvoyRecon,
    LaneAssignment,
    ConvoyAirCombat,
    ConvoySuppression,
    ConvoyAntiAircraft,
    ConvoyBombing(Landing),
    // IV. Both sides, including shortages, spillage and evaporation.
    Stores,
    // V.B–E. Include hot-weather adjustments, stage-long movement
    // restrictions, §34.83 pilots, §34.84 planes and September §8.86.
    Weather,
    Water,
    Reorganization,
    Attrition,
    ConstructionCompletion,
    ConstructionStartOrContinue,
    TrainingCompletion,
    TrainingStartOrContinue,
    Supply,
    TacticalShipping,
    ConvoyArrival(Landing),
    MonthlyPilots,
    FleetAssignment,
    FleetRepair,
    // V.F. Fueled land support only. §39 transfer exceptions apply.
    MissionAssignment,
    Deployment,
    ScrambleAndInterception,
    AbortBeforeCombat,
    AirCombat,
    Flak,
    AbortBeforeCompletion,
    MissionCompletion,
    TacticalReturn,
    /// V.F.7 still occurs, but §59.36 bars all plane maintenance at GT1/1.
    OpeningMaintenanceProhibited,
    OptionalTacticalMaintenance,
    // V.G–M. Host interleaves Reaction within movement (not after it),
    // adjudicating trucks, reserves, §§8.5/8.6 and breakdown exemptions.
    ReserveDesignation,
    Movement {
        reacting: Side,
    },
    Breakdown,
    Position,
    BarragePlot,
    BarrageResolution,
    RetreatBeforeAssault,
    ForceAssignment,
    AntiArmorFire,
    AntiArmorLosses,
    /// Include probe disclosure after EACH assault, in phasing side's order.
    CloseAssault,
    ReserveRelease,
    TruckConvoy,
    /// K cites §8.9, compare §8.7. Host rules on actual eligibility.
    CommonwealthRail,
    Towing,
    /// Partial towing per §21.63 addendum. Exclude vehicles towed this L.
    Maintenance,
    /// Check M's stage-wide no-combat condition vs §16.21 before use.
    PatrolEligibilityAndPatrol,
    /// Host settles stage effects and checks §64.7 before leaving the stage.
    StageEnd,
    // VIII–IX. Conditional return of survivors, required readying attempt.
    StrategicReturn,
    StrategicMaintenance,
    TurnEnd,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Required {
    DetermineInitiative,
    ChooseOrder(Side),
    ArrangeOrganization,
    Host(Work),
    /// One private certification per side against the same window.
    Joint(Work),
    ChooseCycle(Side),
    AutomaticVictory(Side),
    CampaignEnd,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct View {
    pub revision: u64,
    pub date: CampaignDate,
    pub required: Required,
    pub initiative: Option<Side>,
    pub stage: Option<Stage>,
    pub first: Option<Side>,
    pub phasing: Option<Side>,
    pub cycle: Option<u64>,
}

impl View {
    /// Principal side, never authority to certify a slot.
    pub fn actor(&self) -> Option<Side> {
        use Required::*;
        use Work::*;
        match self.required {
            ChooseOrder(side) | ChooseCycle(side) => Some(side),
            Host(
                MaltaAvailability | MaltaSuppression | MaltaAntiAircraft | MaltaBombing
                | ConvoySchedule | ConvoyAntiAircraft | AxisReplacements | AxisRail,
            ) => Some(Side::Axis),
            Host(
                ConvoyRecon
                | ConvoySuppression
                | ConvoyBombing(_)
                | CommonwealthProduction(..)
                | FleetAssignment
                | FleetRepair
                | CommonwealthRail,
            ) => Some(Side::Commonwealth),
            Host(Weather) => self.initiative,
            Host(RetreatBeforeAssault) => self.phasing.map(Side::other),
            Host(
                ReserveDesignation
                | Movement { .. }
                | CloseAssault
                | ReserveRelease
                | TruckConvoy
                | Towing
                | Maintenance
                | PatrolEligibilityAndPatrol,
            ) => self.phasing,
            _ => None,
        }
    }
}

/// Trusted replay records. Decide records the authenticated principal.
/// Joint seals certify contributions against a frozen position. Resolve
/// simultaneous effects only when both are in, never on the first seal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Input {
    Initiative(Side),
    Decide(Side, Decision),
    Arrange([Segment; 7]),
    Complete(Work),
    Seal(Side, Work),
    /// Host-certified §64.71 or §64.72, including the opening of GT35/1.
    AutomaticVictory(Side),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FullClock {
    rulings: Rulings,
    view: View,
    organization: Option<([Segment; 7], usize)>,
    sealed: Option<Side>,
}

impl FullClock {
    pub fn new(rulings: Rulings) -> Self {
        Self {
            rulings,
            view: View {
                revision: 0,
                date: CampaignDate::from_turn(1).unwrap(),
                required: Required::DetermineInitiative,
                initiative: None,
                stage: None,
                first: None,
                phasing: None,
                cycle: None,
            },
            organization: None,
            sealed: None,
        }
    }

    pub fn view(&self) -> View {
        self.view
    }

    pub fn decide(
        &mut self,
        side: Side,
        revision: u64,
        choice: Decision,
    ) -> Result<(), ClockError> {
        self.apply(revision, Input::Decide(side, choice))
    }

    pub fn replay(rulings: Rulings, history: &[(u64, Input)]) -> Result<Self, ClockError> {
        let mut clock = Self::new(rulings);
        for &(revision, input) in history {
            clock.apply(revision, input)?;
        }
        Ok(clock)
    }

    /// Host only. Publish a new window atomically after validation.
    pub fn apply(&mut self, revision: u64, input: Input) -> Result<(), ClockError> {
        use Decision::*;
        use Required::*;
        use Work::*;
        let old = self.view;
        if revision != old.revision {
            return Err(ClockError::StaleRevision);
        }
        let mut next = *self;
        next.view.required = match (old.required, input) {
            (DetermineInitiative, Input::Initiative(side)) => {
                // §§64.4, 60.6. From GT2 certify a normal §7 determination.
                if old.date.turn() == 1 && side != Side::Axis {
                    return Err(ClockError::WrongSide);
                }
                next.view.initiative = Some(side);
                Joint(Designation)
            }
            (ChooseOrder(owner) | ChooseCycle(owner), Input::Decide(side, _)) if side != owner => {
                return Err(ClockError::WrongSide)
            }
            (ChooseOrder(_), Input::Decide(side, choice @ (First | Second))) => {
                next.view.first = Some(if choice == First { side } else { side.other() });
                Host(Weather)
            }
            (ArrangeOrganization, Input::Arrange(order))
                if Segment::PRINTED.iter().all(|s| order.contains(s)) =>
            {
                next.organize(order, 0)
            }
            (ChooseCycle(_), Input::Decide(_, Repeat)) => {
                // Every cycle consumes several revisions, so this cannot wrap first.
                next.view.cycle = Some(old.cycle.unwrap() + 1);
                next.movement()
            }
            (ChooseCycle(_), Input::Decide(_, Finish)) => {
                next.view.cycle = None;
                Host(TruckConvoy)
            }
            (Host(work), Input::Complete(done)) if work == done => next.after(work),
            (Joint(work), Input::Seal(side, done)) if work == done => {
                match self.sealed {
                    None if revision != u64::MAX => {
                        self.sealed = Some(side);
                        return Ok(());
                    }
                    None => return Err(ClockError::RevisionExhausted),
                    Some(previous) if previous == side => return Err(ClockError::UnexpectedAction),
                    Some(_) => next.sealed = None,
                }
                next.after(work)
            }
            (_, Input::AutomaticVictory(side)) if self.can_end(side) => {
                next.organization = None;
                AutomaticVictory(side)
            }
            _ => return Err(ClockError::UnexpectedAction),
        };
        next.view.revision = revision
            .checked_add(1)
            .ok_or(ClockError::RevisionExhausted)?;
        *self = next;
        Ok(())
    }

    fn can_end(&self, side: Side) -> bool {
        let v = self.view;
        if self.sealed.is_some()
            || v.stage.is_none()
            || matches!(
                v.required,
                Required::AutomaticVictory(_) | Required::CampaignEnd
            )
        {
            return false;
        }
        match side {
            Side::Axis => {
                v.date.turn() > 1
                    || (v.stage == Some(Stage::Third)
                        && v.required == Required::Host(Work::StageEnd))
            }
            Side::Commonwealth => v.date.turn() >= 35,
        }
    }

    fn monthly(&self, opening: OpeningMonth) -> bool {
        self.view.date.date().2 == Week::I
            || (self.view.date.turn() == 1 && opening == OpeningMonth::Due)
    }

    // Within either planning window use a fixed bookkeeping order (Axis,
    // Commonwealth). These checks confer no right to see opposing plans.
    fn planning(&self, done: Work) -> Required {
        let r = self.rulings;
        let phase = if self.view.stage.is_none() {
            Planning::Schedule
        } else {
            Planning::Arrival
        };
        let monthly = self.monthly(r.opening_production)
            && matches!(self.view.stage, None | Some(Stage::First));
        let next = match done {
            Work::CommonwealthProduction(..) => None,
            Work::ConvoySchedule | Work::ConvoyArrival(_) | Work::MonthlyPilots
                if r.axis_planning == phase =>
            {
                Some(Work::AxisReplacements)
            }
            _ if monthly && r.production == phase => {
                Some(Work::CommonwealthProduction(r.horizon, r.table))
            }
            _ => None,
        };
        Required::Host(next.unwrap_or(match phase {
            Planning::Schedule if r.axis_rail == AxisRail::NavalConvoy => Work::AxisRail,
            Planning::Schedule => Work::ConvoyRecon,
            Planning::Arrival => Work::FleetAssignment,
        }))
    }

    fn begin(&mut self, stage: Stage) -> Required {
        self.view.stage = Some(stage);
        self.view.first = None;
        Required::ChooseOrder(self.view.initiative.unwrap())
    }

    fn organize(&mut self, order: [Segment; 7], index: usize) -> Required {
        use Work::*;
        self.organization = Some((order, index));
        Required::Joint(match order[index] {
            Segment::Water => Water,
            Segment::Reorganization => Reorganization,
            Segment::Attrition => Attrition,
            Segment::Construction => ConstructionCompletion,
            Segment::Training => TrainingCompletion,
            Segment::Supply => Supply,
            Segment::TacticalShipping => TacticalShipping,
        })
    }

    fn movement(&self) -> Required {
        let phasing = self.view.phasing.unwrap();
        Required::Host(Work::Movement {
            reacting: match self.rulings.reaction {
                Reaction::PrintedA => phasing,
                Reaction::NonPhasing => phasing.other(),
            },
        })
    }

    fn after(&mut self, work: Work) -> Required {
        use Required::*;
        use Work::*;
        let r = self.rulings;
        let v = self.view;
        match work {
            Designation => Host(MaltaAvailability),
            MaltaAvailability => Joint(StrategicAssignment),
            StrategicAssignment => Host(MaltaSuppression),
            MaltaSuppression => Host(MaltaAntiAircraft),
            MaltaAntiAircraft => Host(MaltaBombing),
            MaltaBombing => Host(ConvoySchedule),
            ConvoySchedule | AxisReplacements | CommonwealthProduction(..) => self.planning(work),
            AxisRail if v.stage.is_none() => Host(ConvoyRecon),
            ConvoyRecon => Joint(LaneAssignment),
            LaneAssignment => Host(ConvoyAirCombat),
            ConvoyAirCombat => Host(ConvoySuppression),
            ConvoySuppression => Host(ConvoyAntiAircraft),
            ConvoyAntiAircraft => Host(ConvoyBombing(r.landing)),
            ConvoyBombing(_) => Joint(Stores),
            Stores => self.begin(Stage::First),
            Weather => ArrangeOrganization,
            ConstructionCompletion => Joint(ConstructionStartOrContinue),
            TrainingCompletion => Joint(TrainingStartOrContinue),
            Water
            | Reorganization
            | Attrition
            | ConstructionStartOrContinue
            | TrainingStartOrContinue
            | Supply
            | TacticalShipping => {
                let (order, index) = self.organization.unwrap();
                if index + 1 < order.len() {
                    self.organize(order, index + 1)
                } else {
                    self.organization = None;
                    Host(ConvoyArrival(r.landing))
                }
            }
            ConvoyArrival(_) if self.monthly(r.opening_pilots) && v.stage == Some(Stage::First) => {
                Joint(MonthlyPilots)
            }
            ConvoyArrival(_) | MonthlyPilots => self.planning(work),
            FleetAssignment => Host(FleetRepair),
            FleetRepair => Joint(MissionAssignment),
            MissionAssignment => Joint(Deployment),
            Deployment => Joint(ScrambleAndInterception),
            ScrambleAndInterception => Joint(AbortBeforeCombat),
            AbortBeforeCombat => Host(AirCombat),
            AirCombat => Host(Flak),
            Flak => Joint(AbortBeforeCompletion),
            AbortBeforeCompletion => Host(MissionCompletion),
            MissionCompletion => Joint(TacticalReturn),
            TacticalReturn if v.date.turn() == 1 && v.stage == Some(Stage::First) => {
                Host(OpeningMaintenanceProhibited)
            }
            TacticalReturn => Joint(OptionalTacticalMaintenance),
            OpeningMaintenanceProhibited | OptionalTacticalMaintenance => {
                self.view.phasing = v.first;
                Host(ReserveDesignation)
            }
            ReserveDesignation => {
                self.view.cycle = Some(1);
                self.movement()
            }
            Movement { .. } => Joint(Breakdown),
            Breakdown => Joint(Position),
            Position => Joint(BarragePlot),
            BarragePlot => Host(BarrageResolution),
            BarrageResolution => Host(RetreatBeforeAssault),
            RetreatBeforeAssault => Joint(ForceAssignment),
            ForceAssignment => Joint(AntiArmorFire),
            AntiArmorFire => Host(AntiArmorLosses),
            AntiArmorLosses => Host(CloseAssault),
            CloseAssault => Host(ReserveRelease),
            ReserveRelease => ChooseCycle(v.phasing.unwrap()),
            TruckConvoy if v.phasing == Some(Side::Commonwealth) => Host(CommonwealthRail),
            TruckConvoy if r.axis_rail == self::AxisRail::AxisTruckConvoy => Host(AxisRail),
            TruckConvoy | AxisRail | CommonwealthRail => Host(Towing),
            Towing => Host(Maintenance),
            Maintenance => Host(PatrolEligibilityAndPatrol),
            PatrolEligibilityAndPatrol
                if r.after_patrol == AfterPatrol::ExchangeRoles && v.first == v.phasing =>
            {
                self.view.phasing = v.first.map(Side::other);
                Host(ReserveDesignation)
            }
            PatrolEligibilityAndPatrol => {
                self.view.phasing = None;
                Host(StageEnd)
            }
            StageEnd => match v.stage.unwrap() {
                Stage::First => self.begin(Stage::Second),
                Stage::Second => self.begin(Stage::Third),
                // §64.2 ends play on completion of 111/3. Score that position,
                // without post-campaign recovery or another week's initiative.
                Stage::Third if v.date.next_turn().is_none() => CampaignEnd,
                Stage::Third => {
                    self.view.stage = None;
                    self.view.first = None;
                    Joint(StrategicReturn)
                }
            },
            StrategicReturn => Joint(StrategicMaintenance),
            StrategicMaintenance => Host(TurnEnd),
            TurnEnd => {
                self.view.date = v.date.next_turn().unwrap();
                self.view.initiative = None;
                DetermineInitiative
            }
        }
    }
}

#[cfg(test)]
mod tests;
