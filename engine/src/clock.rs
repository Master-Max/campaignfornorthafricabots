//! One Land-only Game-Turn, §5.2 (PDF pp. 11–12). This is a schedule,
//! not a simulation of the work in each slot. Only a trusted host may supply
//! initiative and certify completed work (including adjudicated no-ops).
//! A player interface must authenticate the side and expose only `decide`.
//! Revisions are local to this turn. The host must bind inputs to its game/turn.
//!
//! Following the printed Land outline preserves the slots without adjudicating
//! replacement lead times, convoy limits, G.2's "2.10" citation or eligible
//! units. September §8.71 points to Logistics §54.4 for Axis rail, outside
//! this schedule. A host unable to adjudicate a slot must leave it pending.

use crate::Side;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stage {
    First,
    Second,
    Third,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Required {
    DetermineInitiative,
    Host(Work),
    ChooseOrder(Side),
    ChooseCycle(Side),
    TurnEnd,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Work {
    ConvoySchedule,
    TacticalShipping,
    /// Rolled by the initiative holder even when going second.
    Weather,
    /// III.C is one batch. Host allows reorganization, construction and
    /// training in any order, completion before start/continuation within each.
    Organization,
    ConvoyArrival,
    FleetAssignment,
    FleetRepair,
    ReserveDesignation,
    /// Includes any permitted Reaction by the non-phasing side (§8.5).
    Movement,
    /// Both sides. No ruling here on individual checks or exemptions.
    Breakdown,
    Position,
    Barrage,
    /// Non-phasing side, including Player A during B's sequence.
    RetreatBeforeAssault,
    ForceAssignment,
    AntiArmor,
    CloseAssault,
    ReserveRelease,
    TruckConvoy,
    CommonwealthRail,
    Towing,
    Maintenance,
    /// Host checks III.L and §16.21 before permitting any patrol.
    /// Reaching this slot alone confers no eligibility.
    PatrolEligibilityAndPatrol,
    /// Host boundary after both sides' F–L, not another player phase.
    StageEnd,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision {
    First,
    Second,
    Repeat,
    Finish,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClockError {
    StaleRevision,
    UnexpectedAction,
    WrongSide,
    RevisionExhausted,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LandClock {
    revision: u64,
    required: Required,
    initiative: Option<Side>,
    stage: Option<Stage>,
    first: Option<Side>,
    phasing: Option<Side>,
    cycle: Option<u64>,
}

impl Default for LandClock {
    fn default() -> Self {
        Self {
            revision: 0,
            required: Required::DetermineInitiative,
            initiative: None,
            stage: None,
            first: None,
            phasing: None,
            cycle: None,
        }
    }
}

impl LandClock {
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
    /// Present only during F–L. Its opposite is the reacting/retreating side.
    pub fn phasing(&self) -> Option<Side> {
        self.phasing
    }
    /// One-based within G, including the decision after G.4.
    pub fn cycle(&self) -> Option<u64> {
        self.cycle
    }

    // Validate on a copy so a rejected transition publishes no changes.
    fn transition(
        &mut self,
        revision: u64,
        change: impl FnOnce(&mut Self) -> Result<Required, ClockError>,
    ) -> Result<(), ClockError> {
        if revision != self.revision {
            return Err(ClockError::StaleRevision);
        }
        let mut next = *self;
        next.required = change(&mut next)?;
        next.revision = revision
            .checked_add(1)
            .ok_or(ClockError::RevisionExhausted)?;
        *self = next;
        Ok(())
    }

    /// Trusted result after §7.14 rolls and tie rerolls or §7.15 scenario setup.
    pub fn resolve_initiative(&mut self, revision: u64, holder: Side) -> Result<(), ClockError> {
        self.transition(revision, |s| {
            if s.required != Required::DetermineInitiative {
                return Err(ClockError::UnexpectedAction);
            }
            s.initiative = Some(holder);
            Ok(Required::Host(Work::ConvoySchedule))
        })
    }

    /// The only player inputs. Repeat opens a whole G.1–4 cycle. The host
    /// still enforces §§8.21–25, including restrictions on moving again.
    pub fn decide(
        &mut self,
        revision: u64,
        actor: Side,
        decision: Decision,
    ) -> Result<(), ClockError> {
        self.transition(revision, |s| {
            use Decision::*;
            use Required::*;
            match (s.required, decision) {
                (ChooseOrder(owner) | ChooseCycle(owner), _) if owner != actor => {
                    Err(ClockError::WrongSide)
                }
                (ChooseOrder(_), First | Second) => {
                    s.first = Some(if decision == First {
                        actor
                    } else {
                        actor.other()
                    });
                    Ok(Host(Work::Weather))
                }
                (ChooseCycle(_), Repeat) => {
                    // Each cycle takes multiple revisions, so this cannot
                    // overflow before the revision counter.
                    s.cycle = Some(s.cycle.unwrap() + 1);
                    Ok(Host(Work::Movement))
                }
                (ChooseCycle(_), Finish) => {
                    s.cycle = None;
                    Ok(Host(Work::TruckConvoy))
                }
                _ => Err(ClockError::UnexpectedAction),
            }
        })
    }

    fn begin_stage(&mut self, stage: Stage) -> Required {
        self.stage = Some(stage);
        self.first = None;
        Required::ChooseOrder(self.initiative.unwrap())
    }

    /// Trusted host acknowledgement for exactly the pending slot.
    pub fn complete(&mut self, revision: u64, work: Work) -> Result<(), ClockError> {
        self.transition(revision, |s| {
            use Required::*;
            use Work::*;
            if s.required != Host(work) {
                return Err(ClockError::UnexpectedAction);
            }
            Ok(match work {
                ConvoySchedule => Host(TacticalShipping),
                TacticalShipping => s.begin_stage(Stage::First),
                Weather => Host(Organization),
                Organization => Host(ConvoyArrival),
                ConvoyArrival => Host(FleetAssignment),
                FleetAssignment => Host(FleetRepair),
                FleetRepair => {
                    s.phasing = s.first;
                    Host(ReserveDesignation)
                }
                ReserveDesignation => {
                    s.cycle = Some(1);
                    Host(Movement)
                }
                Movement => Host(Breakdown),
                Breakdown => Host(Position),
                Position => Host(Barrage),
                Barrage => Host(RetreatBeforeAssault),
                RetreatBeforeAssault => Host(ForceAssignment),
                ForceAssignment => Host(AntiArmor),
                AntiArmor => Host(CloseAssault),
                CloseAssault => Host(ReserveRelease),
                ReserveRelease => ChooseCycle(s.phasing.unwrap()),
                TruckConvoy if s.phasing == Some(Side::Commonwealth) => Host(CommonwealthRail),
                TruckConvoy | CommonwealthRail => Host(Towing),
                Towing => Host(Maintenance),
                Maintenance => Host(PatrolEligibilityAndPatrol),
                PatrolEligibilityAndPatrol if s.phasing == s.first => {
                    s.phasing = Some(s.first.unwrap().other());
                    Host(ReserveDesignation)
                }
                PatrolEligibilityAndPatrol => {
                    s.phasing = None;
                    Host(StageEnd)
                }
                StageEnd => match s.stage.unwrap() {
                    Stage::First => s.begin_stage(Stage::Second),
                    Stage::Second => s.begin_stage(Stage::Third),
                    Stage::Third => {
                        s.stage = None;
                        s.first = None;
                        TurnEnd
                    }
                },
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Decision::*, Required::*, Side::*, Work::*, *};

    fn host(clock: &mut LandClock, work: Work) {
        assert_eq!(clock.required(), Host(work));
        let revision = clock.revision();
        clock.complete(revision, work).unwrap();
        assert_eq!(clock.revision(), revision + 1);
    }

    fn choose(clock: &mut LandClock, side: Side, decision: Decision) {
        let before = *clock;
        let rev = clock.revision();
        assert_eq!(
            clock.decide(rev, side.other(), decision),
            Err(ClockError::WrongSide)
        );
        assert_eq!(*clock, before);
        assert_eq!(
            clock.complete(rev, Movement),
            Err(ClockError::UnexpectedAction)
        );
        assert_eq!(*clock, before);
        let invalid = if matches!(decision, First | Second) {
            Repeat
        } else {
            Second
        };
        assert_eq!(
            clock.decide(rev, side, invalid),
            Err(ClockError::UnexpectedAction)
        );
        assert_eq!(*clock, before);
        clock.decide(rev, side, decision).unwrap();
        assert_eq!(clock.revision(), rev + 1);
    }

    #[test]
    fn land_outline_and_section_7_12_first_last_first_example() {
        for holder in [Axis, Commonwealth] {
            let mut clock = LandClock::default();
            assert_eq!(clock.required(), DetermineInitiative);
            clock.resolve_initiative(0, holder).unwrap();
            host(&mut clock, ConvoySchedule);
            host(&mut clock, TacticalShipping);
            for (stage, order, a) in [
                (Stage::First, First, holder),
                (Stage::Second, Second, holder.other()),
                (Stage::Third, First, holder),
            ] {
                assert_eq!(clock.stage(), Some(stage));
                assert_eq!(clock.initiative(), Some(holder));
                assert_eq!(clock.first(), None);
                assert_eq!(clock.required(), ChooseOrder(holder));
                choose(&mut clock, holder, order);
                assert_eq!(clock.first(), Some(a));
                for work in [
                    Weather,
                    Organization,
                    ConvoyArrival,
                    FleetAssignment,
                    FleetRepair,
                ] {
                    assert_eq!(clock.phasing(), None);
                    host(&mut clock, work);
                }
                for active in [a, a.other()] {
                    assert_eq!(clock.phasing(), Some(active));
                    assert_eq!(clock.cycle(), None);
                    host(&mut clock, ReserveDesignation);
                    // Fixture choices only. §8.22 does not impose a two-cycle limit.
                    for (cycle, decision) in [(1, Repeat), (2, Finish)] {
                        for work in [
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
                            assert_eq!(clock.phasing(), Some(active));
                            host(&mut clock, work);
                        }
                        assert_eq!(clock.required(), ChooseCycle(active));
                        choose(&mut clock, active, decision);
                    }
                    assert_eq!(clock.cycle(), None);
                    host(&mut clock, TruckConvoy);
                    if active == Commonwealth {
                        host(&mut clock, CommonwealthRail);
                    }
                    for work in [Towing, Maintenance, PatrolEligibilityAndPatrol] {
                        assert_eq!(clock.phasing(), Some(active));
                        host(&mut clock, work);
                    }
                }
                assert_eq!(clock.phasing(), None);
                host(&mut clock, StageEnd);
            }
            assert_eq!(clock.required(), TurnEnd);
            assert_eq!(clock.stage(), None);
            let end = clock;
            assert!(clock.resolve_initiative(clock.revision(), holder).is_err());
            assert!(clock.complete(clock.revision(), StageEnd).is_err());
            assert!(clock.decide(clock.revision(), holder, First).is_err());
            assert_eq!(clock, end);
        }
    }

    #[test]
    fn host_work_cannot_be_skipped_reordered_or_replayed() {
        let mut clock = LandClock::default();
        clock.resolve_initiative(0, Axis).unwrap();
        let before = clock;
        assert_eq!(
            clock.resolve_initiative(1, Commonwealth),
            Err(ClockError::UnexpectedAction)
        );
        assert_eq!(
            clock.complete(1, TacticalShipping),
            Err(ClockError::UnexpectedAction)
        );
        assert_eq!(
            clock.decide(1, Axis, Finish),
            Err(ClockError::UnexpectedAction)
        );
        assert_eq!(
            clock.complete(0, ConvoySchedule),
            Err(ClockError::StaleRevision)
        );
        assert_eq!(clock, before);
        host(&mut clock, ConvoySchedule);
        let after = clock;
        assert_eq!(
            clock.complete(1, ConvoySchedule),
            Err(ClockError::StaleRevision)
        );
        assert_eq!(clock, after);
        let mut replay = before;
        host(&mut replay, ConvoySchedule);
        assert_eq!(clock, replay);
    }
}
