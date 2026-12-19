//! One Land + Logistics turn, §48 pp.66–67, §58 (no detailed Air).
//! Omit II, III.B.1–2, V.F and VIII. This is a host schedule. Acknowledging
//! a slot certifies all adjudicated work, even if empty, without granting
//! eligibility or sharing private orders. Expose only authenticated decisions
//! to players. Bind revisions to a turn and replay from the same rulings.
//!
//! See docs/logistics-sequence-review.md. Date, replacement commitments
//! (§20.63 addendum, September §20.72), monthly §58.42 losses, actual cargo,
//! §58.2 fleet attacks and §58.3–4 deductions belong to the host. Don't infer
//! a planning horizon or table date from the presence of a phase.

pub use crate::clock::{Decision, Stage};
use crate::{clock::ClockError, Side};

/// Host readings of III.B.3, §§58.1, 32.63 and September §§41.65G, 56.25.
/// Never run both attacks on the same cargo. No tactical shipping targets.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Convoy {
    /// Resolve survival at III.B.3, release scheduled cargo at each D.
    AttackThenStageArrivals,
    /// Both survival and landing at III.B.3. D still handles other arrivals.
    AttackAndLand,
    /// Defer the abstract attack to each D, before releasing arriving cargo.
    AttackAtArrival,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AfterPatrol {
    /// Printed §48 M goes directly to the next stage.
    NextStage,
    /// Infer the exchange from §§5.2, 33, swapping both roles for G–M.
    ExchangeRoles,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Segment {
    Water,
    Reorganization,
    Attrition,
    Construction,
    Training,
    Supply,
    TacticalShipping,
}

impl Segment {
    pub const PRINTED: [Self; 7] = [
        Self::Water,
        Self::Reorganization,
        Self::Attrition,
        Self::Construction,
        Self::Training,
        Self::Supply,
        Self::TacticalShipping,
    ];

    fn opening(self) -> Work {
        match self {
            Self::Water => Work::Water,
            Self::Reorganization => Work::Reorganization,
            Self::Attrition => Work::Attrition,
            Self::Construction => Work::ConstructionCompletion,
            Self::Training => Work::TrainingCompletion,
            Self::Supply => Work::Supply,
            Self::TacticalShipping => Work::TacticalShipping,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Work {
    /// III.A Axis next-turn tonnage, cargo, routes. Distinct from the
    /// at-least-two-week Axis replacement commitment (§20.63 addendum).
    ConvoySchedule,
    /// III.B.3 remains unmarked. In the deferred reading explicitly
    /// acknowledge deferral here, without running aircraft procedures.
    ConvoyResolution(Convoy),
    /// IV includes shortages, spillage and evaporation, once per turn.
    Stores,
    /// Initiative holder even when second. Include hot-weather evaporation.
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
    /// D includes eligible reinforcements (September §8.86), planning as
    /// adjudicated, and only cargo still due under the selected reading.
    ConvoyArrival(Convoy),
    FleetAssignment,
    FleetRepair,
    ReserveDesignation,
    /// H.1 includes host-adjudicated reaction. No ruling on "non-phasing A",
    /// the §8.6 reference or the scope of the truck exclusion.
    Movement,
    /// Both sides, subject to exemptions including HQ (§21.11 addendum).
    Breakdown,
    Position,
    /// Both plot secretly before execution. Keep §3.62 disclosures limited.
    Barrage,
    RetreatBeforeAssault,
    /// Both assign secretly. The phasing side also selects probes and holds.
    ForceAssignment,
    /// Resolve simultaneously, removing losses before close assaults.
    AntiArmor,
    /// Phasing side orders assaults and discloses probes after each resolution.
    CloseAssault,
    ReserveRelease,
    TruckConvoy,
    /// K only. Axis rail (§54.43, September §8.71) timing stays with host.
    CommonwealthRail,
    /// Partial towing allowed (§21.63 addendum).
    Towing,
    /// Exclude vehicles towed during this L.
    Maintenance,
    /// Host must adjudicate M's stage-wide no-combat test vs §16.21
    /// (allows barrage, excludes bombarded targets) before any patrol.
    PatrolEligibilityAndPatrol,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Required {
    DetermineInitiative,
    ChooseOrder(Side),
    /// Host records the agreed free order for this C, not an extra phase.
    ArrangeOrganization,
    Host(Work),
    ChooseCycle(Side),
    TurnEnd,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Input {
    Initiative(Side),
    Decide(Side, Decision),
    Arrange([Segment; 7]),
    Complete(Work),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LogisticsClock {
    convoy: Convoy,
    after_patrol: AfterPatrol,
    revision: u64,
    required: Required,
    initiative: Option<Side>,
    stage: Option<Stage>,
    first: Option<Side>,
    organization: Option<([Segment; 7], usize)>,
    phasing: Option<Side>,
    cycle: Option<u64>,
}

impl LogisticsClock {
    pub fn new(convoy: Convoy, after_patrol: AfterPatrol) -> Self {
        Self {
            convoy,
            after_patrol,
            revision: 0,
            required: Required::DetermineInitiative,
            initiative: None,
            stage: None,
            first: None,
            organization: None,
            phasing: None,
            cycle: None,
        }
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn required(&self) -> Required {
        self.required
    }
    pub fn initiative(&self) -> Option<Side> {
        self.initiative
    }
    pub fn stage(&self) -> Option<Stage> {
        self.stage
    }
    pub fn first(&self) -> Option<Side> {
        self.first
    }
    /// Only during G–M. H.3.c belongs to the other side.
    pub fn phasing(&self) -> Option<Side> {
        self.phasing
    }
    /// One-based, only during H including its repeat decision.
    pub fn cycle(&self) -> Option<u64> {
        self.cycle
    }

    /// Principal side where the outline specifies one. None for joint work,
    /// host adjudication or end. This does not authorize unilateral completion.
    pub fn actor(&self) -> Option<Side> {
        use Required::*;
        use Work::*;
        match self.required {
            ChooseOrder(side) | ChooseCycle(side) => Some(side),
            Host(ConvoySchedule) => Some(Side::Axis),
            Host(Weather) => self.initiative,
            Host(FleetAssignment | FleetRepair | CommonwealthRail) => Some(Side::Commonwealth),
            Host(RetreatBeforeAssault) => self.phasing.map(Side::other),
            Host(
                ReserveDesignation
                | Movement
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

    /// Trusted dispatch. Validate against the old state before publishing.
    pub fn apply(&mut self, revision: u64, input: Input) -> Result<(), ClockError> {
        use Decision::*;
        use Required::*;
        use Work::*;
        if revision != self.revision {
            return Err(ClockError::StaleRevision);
        }
        let mut next = *self;
        next.required = match (self.required, input) {
            (DetermineInitiative, Input::Initiative(side)) => {
                next.initiative = Some(side);
                Host(ConvoySchedule)
            }
            (ChooseOrder(owner) | ChooseCycle(owner), Input::Decide(side, _)) if owner != side => {
                return Err(ClockError::WrongSide)
            }
            (ChooseOrder(_), Input::Decide(side, choice @ (First | Second))) => {
                next.first = Some(if choice == First { side } else { side.other() });
                Host(Weather)
            }
            (ArrangeOrganization, Input::Arrange(order))
                if Segment::PRINTED.iter().all(|s| order.contains(s)) =>
            {
                next.organization = Some((order, 0));
                Host(order[0].opening())
            }
            (Host(work), Input::Complete(done)) if work == done => next.after(work),
            (ChooseCycle(_), Input::Decide(_, Repeat)) => {
                // Each H consumes multiple revisions, so cycle cannot wrap first.
                next.cycle = Some(self.cycle.unwrap() + 1);
                Host(Movement)
            }
            (ChooseCycle(_), Input::Decide(_, Finish)) => {
                next.cycle = None;
                Host(TruckConvoy)
            }
            _ => return Err(ClockError::UnexpectedAction),
        };
        next.revision = revision
            .checked_add(1)
            .ok_or(ClockError::RevisionExhausted)?;
        *self = next;
        Ok(())
    }

    fn begin_stage(&mut self, stage: Stage) -> Required {
        self.stage = Some(stage);
        self.first = None;
        self.phasing = None;
        Required::ChooseOrder(self.initiative.unwrap())
    }

    fn after(&mut self, work: Work) -> Required {
        use Required::*;
        use Work::*;
        Host(match work {
            ConvoySchedule => ConvoyResolution(self.convoy),
            ConvoyResolution(_) => Stores,
            Stores => return self.begin_stage(Stage::First),
            Weather => return ArrangeOrganization,
            ConstructionCompletion => ConstructionStartOrContinue,
            TrainingCompletion => TrainingStartOrContinue,
            Water
            | Reorganization
            | Attrition
            | ConstructionStartOrContinue
            | TrainingStartOrContinue
            | Supply
            | TacticalShipping => {
                let (order, index) = self.organization.unwrap();
                if let Some(segment) = order.get(index + 1) {
                    self.organization = Some((order, index + 1));
                    segment.opening()
                } else {
                    self.organization = None;
                    ConvoyArrival(self.convoy)
                }
            }
            ConvoyArrival(_) => FleetAssignment,
            FleetAssignment => FleetRepair,
            FleetRepair => {
                self.phasing = self.first;
                ReserveDesignation
            }
            ReserveDesignation => {
                self.cycle = Some(1);
                Movement
            }
            Movement => Breakdown,
            Breakdown => Position,
            Position => Barrage,
            Barrage => RetreatBeforeAssault,
            RetreatBeforeAssault => ForceAssignment,
            ForceAssignment => AntiArmor,
            AntiArmor => CloseAssault,
            CloseAssault => ReserveRelease,
            ReserveRelease => return ChooseCycle(self.phasing.unwrap()),
            TruckConvoy if self.phasing == Some(Side::Commonwealth) => CommonwealthRail,
            TruckConvoy | CommonwealthRail => Towing,
            Towing => Maintenance,
            Maintenance => PatrolEligibilityAndPatrol,
            PatrolEligibilityAndPatrol
                if self.after_patrol == AfterPatrol::ExchangeRoles
                    && self.phasing == self.first =>
            {
                self.phasing = self.first.map(Side::other);
                ReserveDesignation
            }
            PatrolEligibilityAndPatrol => {
                return match self.stage.unwrap() {
                    Stage::First => self.begin_stage(Stage::Second),
                    Stage::Second => self.begin_stage(Stage::Third),
                    Stage::Third => {
                        self.stage = None;
                        self.first = None;
                        self.phasing = None;
                        TurnEnd
                    }
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Decision::*, Input::*, Required::*, Work::*, *};
    use Side::{Axis, Commonwealth};

    fn reject(clock: &mut LogisticsClock, input: Input, error: ClockError) {
        let before = *clock;
        assert_eq!(clock.apply(clock.revision(), input), Err(error));
        assert_eq!(*clock, before);
    }

    #[test]
    fn complete_turn_and_replay() {
        for convoy in [
            Convoy::AttackThenStageArrivals,
            Convoy::AttackAndLand,
            Convoy::AttackAtArrival,
        ] {
            for timing in [AfterPatrol::NextStage, AfterPatrol::ExchangeRoles] {
                let opening = LogisticsClock::new(convoy, timing);
                let mut clock = opening;
                let mut tape = Vec::new();
                let mut step = |c: &mut LogisticsClock, input| {
                    let rev = tape.len() as u64;
                    c.apply(rev, input).unwrap();
                    tape.push((rev, input, *c));
                };
                step(&mut clock, Initiative(Commonwealth));
                assert_eq!(clock.actor(), Some(Axis));
                for slot in [ConvoySchedule, ConvoyResolution(convoy), Stores] {
                    step(&mut clock, Complete(slot));
                }
                for (stage, a) in [
                    (Stage::First, Axis),
                    (Stage::Second, Commonwealth),
                    (Stage::Third, Axis),
                ] {
                    assert_eq!(clock.stage(), Some(stage));
                    assert_eq!(clock.first(), None);
                    assert_eq!(clock.phasing(), None);
                    assert_eq!(clock.required(), ChooseOrder(Commonwealth));
                    step(
                        &mut clock,
                        Decide(Commonwealth, if a == Axis { Second } else { First }),
                    );
                    assert_eq!(clock.actor(), Some(Commonwealth));
                    assert_eq!(clock.first(), Some(a));
                    step(&mut clock, Complete(Weather));
                    let mut order = Segment::PRINTED;
                    order.reverse();
                    step(&mut clock, Arrange(order));
                    for slot in [
                        TacticalShipping,
                        Supply,
                        TrainingCompletion,
                        TrainingStartOrContinue,
                        ConstructionCompletion,
                        ConstructionStartOrContinue,
                        Attrition,
                        Reorganization,
                        Water,
                        ConvoyArrival(convoy),
                        FleetAssignment,
                        FleetRepair,
                    ] {
                        step(&mut clock, Complete(slot));
                    }
                    for side in [a, a.other()] {
                        assert_eq!(clock.phasing(), Some(side));
                        assert_eq!(clock.cycle(), None);
                        step(&mut clock, Complete(ReserveDesignation));
                        for cycle in 1..=2 {
                            for slot in [
                                Movement,
                                Breakdown,
                                Position,
                                Barrage,
                                RetreatBeforeAssault,
                                ForceAssignment,
                                AntiArmor,
                                CloseAssault,
                                ReserveRelease,
                            ] {
                                assert_eq!(clock.cycle(), Some(cycle));
                                if slot == RetreatBeforeAssault {
                                    assert_eq!(clock.actor(), Some(side.other()));
                                }
                                step(&mut clock, Complete(slot));
                            }
                            assert_eq!(clock.required(), ChooseCycle(side));
                            step(
                                &mut clock,
                                Decide(side, if cycle == 1 { Repeat } else { Finish }),
                            );
                        }
                        assert_eq!(clock.cycle(), None);
                        step(&mut clock, Complete(TruckConvoy));
                        if side == Commonwealth {
                            step(&mut clock, Complete(CommonwealthRail));
                        }
                        for slot in [Towing, Maintenance, PatrolEligibilityAndPatrol] {
                            step(&mut clock, Complete(slot));
                        }
                        if timing == AfterPatrol::NextStage {
                            break;
                        }
                    }
                }
                assert_eq!(clock.required(), TurnEnd);
                assert_eq!(
                    (clock.stage(), clock.first(), clock.phasing(), clock.cycle()),
                    (None, None, None, None)
                );
                // Four opening inputs, 15 shared inputs per stage, 25 per
                // phasing side with one repeat, and one K per CW sequence.
                assert_eq!(
                    clock.revision(),
                    if timing == AfterPatrol::NextStage {
                        125
                    } else {
                        202
                    }
                );
                reject(&mut clock, Initiative(Axis), ClockError::UnexpectedAction);
                let mut replay = opening;
                for (revision, input, expected) in tape {
                    replay.apply(revision, input).unwrap();
                    assert_eq!(replay, expected);
                }
            }
        }
    }

    #[test]
    fn rejects_wrong_ruling_side_step_duplicate_segment_and_stale_input_atomically() {
        use ClockError::*;
        let mut c = LogisticsClock::new(Convoy::AttackAndLand, AfterPatrol::NextStage);
        let step = |c: &mut LogisticsClock, input| c.apply(c.revision(), input).unwrap();
        step(&mut c, Initiative(Axis));
        step(&mut c, Complete(ConvoySchedule));
        reject(
            &mut c,
            Complete(ConvoyResolution(Convoy::AttackAtArrival)),
            UnexpectedAction,
        );
        step(&mut c, Complete(ConvoyResolution(Convoy::AttackAndLand)));
        step(&mut c, Complete(Stores));
        reject(&mut c, Decide(Commonwealth, First), WrongSide);
        reject(&mut c, Decide(Axis, Repeat), UnexpectedAction);
        step(&mut c, Decide(Axis, First));
        step(&mut c, Complete(Weather));
        reject(&mut c, Arrange([Segment::Water; 7]), UnexpectedAction);
        step(&mut c, Arrange(Segment::PRINTED));
        for slot in [Water, Reorganization, Attrition] {
            step(&mut c, Complete(slot));
        }
        reject(
            &mut c,
            Complete(ConstructionStartOrContinue),
            UnexpectedAction,
        );
        step(&mut c, Complete(ConstructionCompletion));
        reject(&mut c, Complete(TrainingCompletion), UnexpectedAction);
        let before = c;
        assert_eq!(
            c.apply(c.revision() - 1, Complete(ConstructionStartOrContinue)),
            Err(StaleRevision)
        );
        assert_eq!(c, before);
        while let Host(slot) = c.required() {
            step(&mut c, Complete(slot));
        }
        reject(&mut c, Decide(Commonwealth, Finish), WrongSide);
        reject(&mut c, Decide(Axis, Second), UnexpectedAction);
        c.revision = u64::MAX;
        reject(&mut c, Decide(Axis, Repeat), RevisionExhausted);
    }
}
