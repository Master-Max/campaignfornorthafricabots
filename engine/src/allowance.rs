//! One ordinary land unit, fixed positive basic CPA, both portions of an
//! Operations Stage (PDF pp. 12–14, §§6.11–29, 8.11–17, 8.21, 8.31).
//!
//! Host owns identity, OA lookup, order eligibility, action boundaries, fuel,
//! breakdown and timing. Supply one hex entry at a time (p. 96 §6.3, TEC),
//! staging a copy for an atomic path. Never combine actions across a stop.
//! This ledger does not resolve parent formations, gun CPA 0/0+, changed
//! motorization, extended truck allowances, special transport, combat refunds
//! (p. 96 *), losses or morale. Keep those orders outside this interface.
//! No evidence here specifies DP rounding for a fractional excess.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Allowance {
    stage: u32,
    basic_cp: u16,
    spent_half_cp: u32,
    cohesion: i64,
    exempt_half_cp: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    OwnVoluntaryMove,
    /// Reaction, Retreat Before Assault in the opponent's portion, or
    /// involuntary retreat. Host establishes the §8.17 exception.
    ExemptMove,
    /// Phasing assault other than a probe, without a separate barrage charge.
    Assault,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StageActivity {
    Ordinary,
    ConductedOrReceivedTraining,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    UnsupportedZeroCpa,
    InvalidCohesion,
    InvalidCost,
    Disorganized,
    VoluntaryLimit,
    MixedLimitUnresolved,
    FractionalExcess,
    WrongStage,
    Overflow,
}

impl Allowance {
    /// Initial state only. The host supplies a consecutive Operations Stage
    /// ordinal spanning game turns and the unit's initial whole cohesion.
    pub fn new(stage: u32, basic_cp: u16, cohesion: i32) -> Result<Self, Error> {
        if basic_cp == 0 {
            return Err(Error::UnsupportedZeroCpa);
        }
        if cohesion > 10 {
            return Err(Error::InvalidCohesion);
        }
        Ok(Self {
            stage,
            basic_cp,
            spent_half_cp: 0,
            cohesion: cohesion.into(),
            exempt_half_cp: 0,
        })
    }

    pub fn stage(&self) -> u32 {
        self.stage
    }
    pub fn basic_cp(&self) -> u16 {
        self.basic_cp
    }
    pub fn spent_half_cp(&self) -> u32 {
        self.spent_half_cp
    }
    pub fn cohesion(&self) -> i64 {
        self.cohesion
    }

    /// Unspent basic CP only. Availability to act also depends on §6.26,
    /// §8.17 and host checks (including §8.23 and breakdown).
    pub fn remaining_half_cp(&self) -> u32 {
        (2 * u32::from(self.basic_cp)).saturating_sub(self.spent_half_cp)
    }

    pub fn excess_half_cp(&self) -> u32 {
        self.spent_half_cp
            .saturating_sub(2 * u32::from(self.basic_cp))
    }

    /// §6.26 bars movement, attack and defense from this point onward.
    /// Refueling remains possible. Water and stores are still consumed.
    /// On enemy combat unit entry adjacent, this also triggers surrender.
    /// Do not use this alone for assault surrender (§15.88, September 041).
    pub fn disorganized(&self) -> bool {
        self.cohesion <= -26
    }

    /// §§11.21–26. A firing hex pays once per Combat Segment, including
    /// silent occupants. The opposite portion is outside §8.17's own limit.
    /// Host excludes Probes, prior combat charges and adjustments (§11.27).
    pub fn spend_barrage(&self, phasing: bool) -> Result<Self, Error> {
        if self.disorganized() {
            return Err(Error::Disorganized);
        }
        self.charge(if phasing { 10 } else { 6 }, !phasing)
    }

    /// §6.22 applies the new DP before resolving combat. A single action
    /// may pass −26. A later action must check the updated value.
    pub fn spend(&self, action: Action, half_cp: u32) -> Result<Self, Error> {
        if self.disorganized() {
            return Err(Error::Disorganized);
        }
        if half_cp == 0 || (action == Action::Assault && half_cp != 10) {
            return Err(Error::InvalidCost);
        }
        self.charge(half_cp, action == Action::ExemptMove)
    }

    fn charge(&self, half_cp: u32, exempt: bool) -> Result<Self, Error> {
        let mut next = *self;
        next.spent_half_cp = self
            .spent_half_cp
            .checked_add(half_cp)
            .ok_or(Error::Overflow)?;
        if exempt {
            // Subset of total expenditure, so this cannot overflow.
            next.exempt_half_cp += half_cp;
        } else if self.basic_cp <= 10 {
            // §8.17 September 1979 p. 1 col. 2 (019): 150%, not 50%.
            // §6.14 counts all costs against basic CPA. Where the cap
            // outcome depends on including prior exempt costs, defer.
            let limit = 3 * u32::from(self.basic_cp);
            if next.spent_half_cp - next.exempt_half_cp > limit {
                return Err(Error::VoluntaryLimit);
            }
            if next.spent_half_cp > limit {
                return Err(Error::MixedLimitUnresolved);
            }
        }
        let incurred = next.excess_half_cp() - self.excess_half_cp();
        if !incurred.is_multiple_of(2) {
            return Err(Error::FractionalExcess);
        }
        next.cohesion -= i64::from(incurred / 2);
        Ok(next)
    }

    /// Host calls once per qualifying victory (§6.24.2): the defending
    /// hex was vacated entirely as a direct result of Close Assault.
    /// Reaction and Retreat Before Assault do not qualify.
    pub fn record_assault_victory(&self) -> Self {
        Self {
            cohesion: (self.cohesion + 3).min(10),
            ..*self
        }
    }

    /// Only at host-confirmed StageEnd after both portions (§§6.14–16,
    /// 6.24.1). Reject stale, repeated or skipped destination ordinals.
    pub fn next_stage(&self, stage: u32, activity: StageActivity) -> Result<Self, Error> {
        if self.stage.checked_add(1) != Some(stage) {
            return Err(Error::WrongStage);
        }
        let mut next = Self {
            stage,
            spent_half_cp: 0,
            exempt_half_cp: 0,
            ..*self
        };
        if self.spent_half_cp == 0 && activity == StageActivity::Ordinary && self.cohesion < 0 {
            next.cohesion = (self.cohesion + 5).min(0);
        }
        Ok(next)
    }
}

#[cfg(test)]
mod tests {
    use super::{Action::*, Error::*, StageActivity::*, *};

    fn unit(cp: u16, cohesion: i32) -> Allowance {
        Allowance::new(1, cp, cohesion).unwrap()
    }

    #[test]
    fn barrage_charges_apply_immediate_dp_and_only_the_own_portion_cap() {
        let first = unit(10, 0).spend(OwnVoluntaryMove, 20).unwrap();
        let own = first.spend_barrage(true).unwrap();
        assert_eq!((own.spent_half_cp(), own.cohesion()), (30, -5));
        assert_eq!(own.spend_barrage(true), Err(VoluntaryLimit));
        let other = own.spend_barrage(false).unwrap();
        assert_eq!((other.spent_half_cp(), other.cohesion()), (36, -8));
        assert_eq!(unit(10, -26).spend_barrage(false), Err(Disorganized));
    }

    #[test]
    fn tank_host_regression_six_clear_entries() {
        // Fixture inputs, not a general tank allowance or terrain ruling.
        let mut tank = unit(15, 0);
        for _ in 0..6 {
            tank = tank.spend(OwnVoluntaryMove, 4).unwrap();
        }
        assert_eq!(
            (
                tank.spent_half_cp(),
                tank.remaining_half_cp(),
                tank.cohesion()
            ),
            (24, 6, 0)
        );
        let next = tank.next_stage(2, Ordinary).unwrap();
        assert_eq!(next.remaining_half_cp(), 30);
    }

    #[test]
    fn printed_rnf_examples_share_the_stage_and_charge_before_assault() {
        // Separate examples §§6.14 and 6.22, p. 96 phasing assault.
        let retreat = unit(8, 0).spend(ExemptMove, 12).unwrap();
        assert_eq!(retreat.remaining_half_cp(), 4);
        assert_eq!(
            retreat
                .spend(OwnVoluntaryMove, 4)
                .unwrap()
                .remaining_half_cp(),
            0
        );
        let moved = unit(8, -2).spend(OwnVoluntaryMove, 10).unwrap();
        assert_eq!(moved.spend(Assault, 10).unwrap().cohesion(), -4);
        assert_eq!(moved.spend(Assault, 5), Err(InvalidCost));
    }

    #[test]
    fn exact_road_cost_and_incremental_excess_6_21() {
        let road = unit(15, 0).spend(OwnVoluntaryMove, 1).unwrap();
        assert_eq!(road.remaining_half_cp(), 29);
        let full = road.spend(OwnVoluntaryMove, 29).unwrap();
        assert_eq!(full.cohesion(), 0);
        assert_eq!(full.spend(OwnVoluntaryMove, 1), Err(FractionalExcess));
        let over = full.spend(OwnVoluntaryMove, 6).unwrap();
        assert_eq!(
            (
                over.remaining_half_cp(),
                over.excess_half_cp(),
                over.cohesion()
            ),
            (0, 6, -3)
        );
        assert_eq!(over.spend(OwnVoluntaryMove, 2).unwrap().cohesion(), -4);
        assert_eq!(
            over.next_stage(2, Ordinary).unwrap(),
            Allowance::new(2, 15, -3).unwrap()
        );
    }

    #[test]
    fn corrected_8_17_examples_and_exceptions() {
        for cp in [8, 10] {
            let max = unit(cp, 0)
                .spend(OwnVoluntaryMove, 3 * u32::from(cp))
                .unwrap();
            assert_eq!(max.spend(OwnVoluntaryMove, 1), Err(VoluntaryLimit));
            assert!(max.spend(ExemptMove, 2).is_ok());
        }
        let prior = unit(8, 0).spend(ExemptMove, 12).unwrap();
        assert_eq!(prior.spend(OwnVoluntaryMove, 14), Err(MixedLimitUnresolved));
        assert_eq!(prior.spend(OwnVoluntaryMove, 26), Err(VoluntaryLimit));
        assert!(unit(15, 0).spend(OwnVoluntaryMove, 46).is_ok());
    }

    #[test]
    fn single_action_can_reach_or_pass_the_6_26_stop() {
        for cost in [32, 34] {
            let stopped = unit(15, -25).spend(OwnVoluntaryMove, cost).unwrap();
            assert_eq!(stopped.cohesion(), -25 - i64::from((cost - 30) / 2));
            for action in [OwnVoluntaryMove, ExemptMove, Assault] {
                assert_eq!(stopped.spend(action, 10), Err(Disorganized));
            }
        }
        assert!(!unit(15, -17).disorganized());
    }

    #[test]
    fn rest_training_and_victory_have_different_caps() {
        for (before, after) in [(-26, -21), (-1, 0), (0, 0), (3, 3)] {
            let start = unit(15, before);
            assert_eq!(
                start.next_stage(2, Ordinary).unwrap().cohesion(),
                i64::from(after)
            );
            assert_eq!(
                start
                    .next_stage(2, ConductedOrReceivedTraining)
                    .unwrap()
                    .cohesion(),
                i64::from(before)
            );
        }
        let used = unit(15, -1).spend(OwnVoluntaryMove, 1).unwrap();
        assert_eq!(used.next_stage(2, Ordinary).unwrap().cohesion(), -1);
        assert_eq!(used.record_assault_victory().cohesion(), 2);
        assert_eq!(unit(15, 9).record_assault_victory().cohesion(), 10);
    }

    #[test]
    fn host_input_guards_and_replay() {
        assert_eq!(Allowance::new(1, 0, 0), Err(UnsupportedZeroCpa));
        assert_eq!(Allowance::new(1, 8, 11), Err(InvalidCohesion));
        let start = unit(15, -8);
        assert_eq!(start.spend(OwnVoluntaryMove, 0), Err(InvalidCost));
        assert_eq!(start.next_stage(3, Ordinary), Err(WrongStage));
        let next = start.next_stage(2, Ordinary).unwrap();
        assert_eq!(next.next_stage(2, Ordinary), Err(WrongStage));
        assert_eq!(start.next_stage(2, Ordinary), Ok(next));
        let used = start.spend(OwnVoluntaryMove, 2).unwrap();
        assert_eq!(used.spend(OwnVoluntaryMove, u32::MAX), Err(Overflow));
        assert_eq!(used.spent_half_cp(), 2);
    }
}
