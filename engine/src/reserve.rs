//! §18 (p.28), ordinary fixed-CPA land unit, one Operations Stage. Bind the
//! unit, authenticated owner and live LandClock to the same game and turn.
//! Open at friendly §5.2 F, after any earlier §6.14 expenditure. Only expose
//! view and decide to the owning seat. The host must check ready_to_close
//! before completing G.4 and discard this object after StageEnd.
//!
//! This is a §18 guard on other mechanics. Stage a copy with the host's
//! proposed path/combat, commit both together and apply the returned debits
//! once. The host establishes legality outside §18 (including §6.26, §8.17,
//! terrain, fuel, compulsory combat and §11.2 segment/stack accounting).
//! Record Movement or Idle at each friendly G.1 after the first ordinary
//! or immediately post-release segment, even if no order was submitted.
//! No special transport, formation changes, refunds, mixed combat while held
//! or air effects. Reaction and retreats after opening are unsupported.
//! September 002 / §41.9 supersedes §3.1: bombing never
//! automatically designates Reserve I.

use crate::allowance::Allowance;
use crate::clock::{LandClock, Required, Stage, Work};
use crate::contact::Control;
use crate::Side;

/// Host must choose readings explicitly. See data/evidence/annotations/reserves.json.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rulings {
    pub held_move: HeldMove,
    /// §§15.25, 15.91 differ in their treatment of a Probe as Close Assault.
    pub probe_counts_for_i: bool,
    pub probe_earns_ii_dp: bool,
    /// §18.24(3) "any": once for the stage or once per engagement.
    pub dp_each_engagement: bool,
    /// §8.23's two sentences disagree about nearby noncombat units.
    pub noncombat_counts: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeldMove {
    ScheduleExcludes,
    OneHexNormalCost,
    OneHexFree,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marker {
    I,
    II,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Ordinary,
    Held(Marker),
    Released(Marker),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Designate,
    Release,
    Retain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Window {
    Designation,
    ReleaseOrRetain,
    Closed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct View {
    pub revision: u64,
    pub status: Status,
    pub window: Window,
    pub basic_cp: u16,
    pub spent_half_cp: u32,
    /// None means §18 imposes no release ceiling. Other limits still apply.
    pub ceiling_half_cp: Option<u32>,
    pub offensive_limit_used: bool,
    pub distance_waived: bool,
    pub extra_dp: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    WrongOwner,
    WrongStage,
    Stale,
    WrongWindow,
    MissingFirstDecision,
    Held,
    OneHexOnly,
    EnemyControl,
    TooFar,
    VoluntaryLimit,
    OffensiveLimit,
    InvalidCost,
    Unsupported,
    Overflow,
}

/// §8.23 position at the prior Movement Segment's finish, not current range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nearby {
    CombatWithinTwo,
    OnlyNoncombatWithinTwo,
    NoneWithinTwo,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Combat {
    Barrage,
    AntiArmor,
    CloseAssault,
    Probe,
}

/// Private, pre-adjudicated host facts, never a seat command. One complete
/// route per Movement Segment and at most one participation per combat step.
/// Supply incremental half-CP after §11.21–27 (p.96 §6.3), including zero
/// for combat already paid for in the same segment. No split attacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activity {
    Movement {
        entries: u32,
        normal_half_cp: u32,
        destination: Control,
        prior: Nearby,
    },
    /// Host closes a friendly Movement Segment without moving this unit.
    /// As for Movement, report the previous segment's finish, before combat.
    Idle {
        prior: Nearby,
    },
    Combat {
        kind: Combat,
        voluntary: bool,
        half_cp: u32,
    },
    /// Compulsory expenditure without participation, e.g. §11.25.
    IncidentalCombatCost(u32),
    Unsupported,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Debit {
    pub half_cp: u32,
    pub extra_dp: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reserve {
    owner: Side,
    stage: Stage,
    rulings: Rulings,
    basic_cp: u16,
    spent: u32,
    status: Status,
    released_cycle: Option<u64>,
    next_proximity_check: u64,
    continuation: Result<(), Error>,
    offensive_used: bool,
    extra_dp: u32,
    last_action: Option<u64>,
    opened: u64,
}

impl Reserve {
    /// Supply the same unit's current stage ledger. Its campaign-wide ordinal
    /// cannot be inferred from the turn-local clock alone.
    pub fn open(
        owner: Side,
        clock: &LandClock,
        ledger: Allowance,
        rulings: Rulings,
    ) -> Result<Self, Error> {
        if clock.phasing() != Some(owner)
            || clock.required() != Required::Host(Work::ReserveDesignation)
        {
            return Err(Error::WrongWindow);
        }
        Ok(Self {
            owner,
            stage: clock.stage().ok_or(Error::WrongStage)?,
            rulings,
            basic_cp: ledger.basic_cp(),
            spent: ledger.spent_half_cp(),
            status: Status::Ordinary,
            released_cycle: None,
            next_proximity_check: 2,
            continuation: Ok(()),
            offensive_used: false,
            extra_dp: 0,
            last_action: None,
            opened: clock.revision(),
        })
    }

    fn check(&self, clock: &LandClock) -> Result<(), Error> {
        if clock.stage() != Some(self.stage) {
            return Err(Error::WrongStage);
        }
        if clock.revision() < self.last_action.unwrap_or(self.opened) {
            return Err(Error::Stale);
        }
        if self.status == Status::Held(Marker::I)
            && (clock.phasing() != Some(self.owner)
                || clock.cycle().is_some_and(|n| n > 1)
                || (clock.cycle().is_none() && clock.revision() != self.opened)
                || matches!(clock.required(), Required::ChooseCycle(_)))
        {
            return Err(Error::MissingFirstDecision);
        }
        Ok(())
    }

    fn window(&self, clock: &LandClock) -> Window {
        if clock.phasing() != Some(self.owner) || self.last_action == Some(clock.revision()) {
            return Window::Closed;
        }
        match (clock.required(), self.status, clock.cycle()) {
            (Required::Host(Work::ReserveDesignation), Status::Ordinary, None) => {
                Window::Designation
            }
            (Required::Host(Work::ReserveRelease), Status::Held(Marker::I), Some(1))
            | (Required::Host(Work::ReserveRelease), Status::Held(Marker::II), Some(2..)) => {
                Window::ReleaseOrRetain
            }
            _ => Window::Closed,
        }
    }

    /// §§18.13–14: first release requires a choice. Later inaction retains II.
    pub fn ready_to_close(&self, clock: &LandClock) -> Result<(), Error> {
        self.check(clock)?;
        if clock.required() != Required::Host(Work::ReserveRelease) {
            return Err(Error::WrongWindow);
        }
        if self.status == Status::Held(Marker::I) {
            return Err(Error::MissingFirstDecision);
        }
        Ok(())
    }

    fn ceiling(&self) -> Option<u32> {
        match self.status {
            Status::Released(Marker::I) => Some(u32::from(self.basic_cp) * 2),
            Status::Released(Marker::II) => Some(u32::from(self.basic_cp / 2) * 2),
            _ => None,
        }
    }

    // September 020 corrects the §8.22 reference to §8.23. Expire by
    // segment, even if no move was ordered. Never carry into Player B's G.
    fn waived(&self, clock: &LandClock) -> bool {
        clock.phasing() == Some(self.owner)
            && clock.required() == Required::Host(Work::Movement)
            && self
                .released_cycle
                .is_some_and(|n| n.checked_add(1) == clock.cycle())
            && self.last_action != Some(clock.revision())
    }

    pub fn view(&self, actor: Side, clock: &LandClock) -> Result<View, Error> {
        if actor != self.owner {
            return Err(Error::WrongOwner);
        }
        self.check(clock)?;
        Ok(View {
            revision: clock.revision(),
            status: self.status,
            window: self.window(clock),
            basic_cp: self.basic_cp,
            spent_half_cp: self.spent,
            ceiling_half_cp: self.ceiling(),
            offensive_limit_used: self.offensive_used,
            distance_waived: self.waived(clock),
            extra_dp: self.extra_dp,
        })
    }

    /// §§18.11–15, 18.26. Skip designation by leaving the unit ordinary.
    /// The first G.4 is determined by the schedule, even after a no-op G.1.
    pub fn decide(
        &mut self,
        actor: Side,
        clock: &LandClock,
        revision: u64,
        choice: Choice,
    ) -> Result<(), Error> {
        let view = self.view(actor, clock)?;
        if revision != view.revision {
            return Err(Error::Stale);
        }
        self.status = match (view.window, choice, self.status) {
            (Window::Designation, Choice::Designate, _) => Status::Held(Marker::I),
            (Window::ReleaseOrRetain, Choice::Retain, _) => Status::Held(Marker::II),
            (Window::ReleaseOrRetain, Choice::Release, Status::Held(face)) => {
                self.released_cycle = clock.cycle();
                // §18.25 exempts only G.1 of cycle n+1. Check its finish at n+2.
                self.next_proximity_check = clock.cycle().unwrap() + 2;
                Status::Released(face)
            }
            _ => return Err(Error::WrongWindow),
        };
        self.last_action = Some(revision);
        Ok(())
    }

    /// Host only. An error leaves every balance and permission intact.
    pub fn record(&mut self, clock: &LandClock, event: Activity) -> Result<Debit, Error> {
        self.check(clock)?;
        if self.last_action == Some(clock.revision()) {
            return Err(Error::WrongWindow);
        }
        let mut next = *self;
        let (debit, voluntary) = next.evaluate(clock, event)?;
        next.spent = next
            .spent
            .checked_add(debit.half_cp)
            .ok_or(Error::Overflow)?;
        if voluntary && next.ceiling().is_some_and(|limit| next.spent > limit) {
            return Err(Error::VoluntaryLimit);
        }
        next.extra_dp = next
            .extra_dp
            .checked_add(debit.extra_dp)
            .ok_or(Error::Overflow)?;
        next.last_action = Some(clock.revision());
        *self = next;
        Ok(debit)
    }

    // §8.23 sentence 2 bars the rest of this phase. A later close finish
    // while idle cannot undo a distant one. Missing history is inconclusive.
    fn check_continuation(&mut self, clock: &LandClock, prior: Nearby) -> Result<(), Error> {
        self.continuation?;
        if clock.cycle() == Some(1) || self.waived(clock) {
            return Ok(());
        }
        if clock.cycle() != Some(self.next_proximity_check) {
            return Err(Error::Unsupported);
        }
        self.next_proximity_check += 1;
        match prior {
            Nearby::Unknown => Err(Error::Unsupported),
            Nearby::CombatWithinTwo => Ok(()),
            Nearby::OnlyNoncombatWithinTwo if self.rulings.noncombat_counts => Ok(()),
            _ => Err(Error::TooFar),
        }
    }

    fn evaluate(&mut self, clock: &LandClock, event: Activity) -> Result<(Debit, bool), Error> {
        use Combat::*;
        use Required::Host;
        let own = clock.phasing() == Some(self.owner);
        let mut bill = Debit::default();
        let voluntary = match event {
            Activity::Unsupported => return Err(Error::Unsupported),
            Activity::Movement {
                entries,
                normal_half_cp,
                destination,
                prior,
            } => {
                if clock.required() != Host(Work::Movement) || !own {
                    return Err(Error::WrongWindow);
                }
                if entries == 0 || normal_half_cp == 0 {
                    return Err(Error::InvalidCost);
                }
                bill.half_cp = normal_half_cp;
                match self.status {
                    Status::Held(Marker::II) => return Err(Error::Held),
                    Status::Held(Marker::I) => {
                        if entries != 1 {
                            return Err(Error::OneHexOnly);
                        }
                        if destination == Control::Controlled {
                            return Err(Error::EnemyControl);
                        }
                        match self.rulings.held_move {
                            HeldMove::ScheduleExcludes => return Err(Error::Held),
                            HeldMove::OneHexNormalCost => (),
                            HeldMove::OneHexFree => bill.half_cp = 0,
                        }
                    }
                    _ => self.check_continuation(clock, prior)?,
                }
                true
            }
            Activity::Idle { prior } => {
                if clock.required() != Host(Work::Movement) || !own {
                    return Err(Error::WrongWindow);
                }
                if !matches!(self.status, Status::Held(_)) {
                    // Ineligibility prevents another move, never standing still.
                    self.continuation = self.check_continuation(clock, prior);
                }
                false
            }
            Activity::IncidentalCombatCost(cost) => {
                if !matches!(
                    clock.required(),
                    Host(Work::Barrage | Work::AntiArmor | Work::CloseAssault)
                ) {
                    return Err(Error::WrongWindow);
                }
                bill.half_cp = cost;
                false
            }
            Activity::Combat {
                kind,
                voluntary,
                half_cp,
            } => {
                let step = match kind {
                    Barrage => Work::Barrage,
                    AntiArmor => Work::AntiArmor,
                    CloseAssault | Probe => Work::CloseAssault,
                };
                if clock.required() != Host(step) {
                    return Err(Error::WrongWindow);
                }
                if matches!(self.status, Status::Held(_)) {
                    return Err(Error::Unsupported);
                }
                bill.half_cp = half_cp;
                if let Status::Released(face) = self.status {
                    let counts = kind == CloseAssault
                        || (kind == Probe
                            && (face == Marker::II || self.rulings.probe_counts_for_i));
                    if own && counts {
                        if self.offensive_used {
                            return Err(Error::OffensiveLimit);
                        }
                        self.offensive_used = true;
                    }
                    if face == Marker::II
                        && voluntary
                        && (kind != Probe || self.rulings.probe_earns_ii_dp)
                        && (self.extra_dp == 0 || self.rulings.dp_each_engagement)
                    {
                        bill.extra_dp = 1;
                    }
                }
                voluntary
            }
        };
        Ok((bill, voluntary))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::allowance::Action;
    use crate::clock::{Decision, Required::Host, Work::*};
    use crate::Side::{Axis, Commonwealth};

    const RULES: Rulings = Rulings {
        held_move: HeldMove::OneHexNormalCost,
        probe_counts_for_i: true,
        probe_earns_ii_dp: true,
        dp_each_engagement: false,
        noncombat_counts: false,
    };

    fn advance(c: &mut LandClock, target: Work) {
        while c.required() != Host(target) {
            match c.required() {
                Required::DetermineInitiative => c.resolve_initiative(c.revision(), Axis).unwrap(),
                Required::ChooseOrder(s) => c.decide(c.revision(), s, Decision::First).unwrap(),
                Required::ChooseCycle(s) => c.decide(c.revision(), s, Decision::Finish).unwrap(),
                Host(w) => c.complete(c.revision(), w).unwrap(),
                Required::TurnEnd => panic!("unexpected end"),
            }
        }
    }

    fn repeat(c: &mut LandClock) {
        advance(c, ReserveRelease);
        c.complete(c.revision(), ReserveRelease).unwrap();
        c.decide(c.revision(), c.phasing().unwrap(), Decision::Repeat)
            .unwrap();
    }

    fn choose(r: &mut Reserve, c: &LandClock, choice: Choice) {
        r.decide(r.owner, c, c.revision(), choice).unwrap();
    }

    fn setup(cp: u16, rules: Rulings) -> (Reserve, LandClock) {
        let mut c = LandClock::default();
        advance(&mut c, ReserveDesignation);
        let mut r = Reserve::open(Axis, &c, Allowance::new(1, cp, 0).unwrap(), rules).unwrap();
        choose(&mut r, &c, Choice::Designate);
        (r, c)
    }

    fn released(face: Marker, rules: Rulings) -> (Reserve, LandClock) {
        let (mut r, mut c) = setup(20, rules);
        advance(&mut c, ReserveRelease);
        if face == Marker::II {
            choose(&mut r, &c, Choice::Retain);
            repeat(&mut c);
            advance(&mut c, ReserveRelease);
        }
        choose(&mut r, &c, Choice::Release);
        repeat(&mut c);
        (r, c)
    }

    fn movement(cost: u32, prior: Nearby) -> Activity {
        Activity::Movement {
            entries: 1,
            destination: Control::Clear,
            normal_half_cp: cost,
            prior,
        }
    }

    fn fight(kind: Combat, half_cp: u32) -> Activity {
        Activity::Combat {
            kind,
            voluntary: true,
            half_cp,
        }
    }

    fn reject(r: &mut Reserve, c: &LandClock, event: Activity, error: Error) {
        let before = *r;
        assert_eq!(r.record(c, event), Err(error));
        assert_eq!(*r, before);
    }

    #[test]
    fn owner_only_and_first_release_mandatory_even_after_idle_movement() {
        let mut c = LandClock::default();
        advance(&mut c, ReserveDesignation);
        let ledger = Allowance::new(1, 10, 0).unwrap();
        assert_eq!(
            Reserve::open(Commonwealth, &c, ledger, RULES),
            Err(Error::WrongWindow)
        );
        let mut r = Reserve::open(Axis, &c, ledger, RULES).unwrap();
        let view = r.view(Axis, &c).unwrap();
        assert_eq!(view.window, Window::Designation);
        let before = r;
        assert_eq!(r.view(Commonwealth, &c), Err(Error::WrongOwner));
        assert_eq!(
            r.decide(Commonwealth, &c, view.revision, Choice::Designate),
            Err(Error::WrongOwner)
        );
        assert_eq!(r, before);
        choose(&mut r, &c, Choice::Designate);
        let mut ordinary = before;
        advance(&mut c, Movement);
        assert_eq!(
            ordinary.decide(Axis, &c, c.revision(), Choice::Designate),
            Err(Error::WrongWindow)
        );
        assert_eq!(ordinary, before);
        let held = r;
        assert_eq!(
            r.decide(Axis, &c, c.revision(), Choice::Release),
            Err(Error::WrongWindow)
        );
        advance(&mut c, ReserveRelease);
        assert_eq!(r.ready_to_close(&c), Err(Error::MissingFirstDecision));
        assert_eq!(r.view(Axis, &c).unwrap().window, Window::ReleaseOrRetain);
        assert_eq!(
            r.decide(Axis, &c, view.revision, Choice::Release),
            Err(Error::Stale)
        );
        assert_eq!(r, held);
        choose(&mut r, &c, Choice::Retain);
        assert_eq!(r.view(Axis, &c).unwrap().window, Window::Closed);
        assert_eq!(
            r.decide(Axis, &c, c.revision(), Choice::Release),
            Err(Error::WrongWindow)
        );
        r.ready_to_close(&c).unwrap();
        repeat(&mut c);
        assert_eq!(held.view(Axis, &c), Err(Error::MissingFirstDecision));
        reject(
            &mut r,
            &c,
            movement(2, Nearby::CombatWithinTwo),
            Error::Held,
        );
        advance(&mut c, ReserveRelease);
        r.ready_to_close(&c).unwrap();
        repeat(&mut c);
        advance(&mut c, ReserveRelease);
        assert_eq!(r.view(Axis, &c).unwrap().window, Window::ReleaseOrRetain);
        choose(&mut r, &c, Choice::Release);
        assert_eq!(
            r.view(Axis, &c).unwrap().status,
            Status::Released(Marker::II)
        );
    }

    #[test]
    fn held_i_one_hex_and_all_three_cost_readings() {
        for (policy, expected) in [
            (HeldMove::ScheduleExcludes, None),
            (HeldMove::OneHexNormalCost, Some(7)),
            (HeldMove::OneHexFree, Some(0)),
        ] {
            let (mut r, mut c) = setup(
                10,
                Rulings {
                    held_move: policy,
                    ..RULES
                },
            );
            advance(&mut c, Movement);
            for (entries, destination, reason) in [
                (2, Control::Clear, Error::OneHexOnly),
                (1, Control::Controlled, Error::EnemyControl),
            ] {
                reject(
                    &mut r,
                    &c,
                    Activity::Movement {
                        entries,
                        destination,
                        normal_half_cp: 7,
                        prior: Nearby::Unknown,
                    },
                    reason,
                );
            }
            let step = movement(7, Nearby::Unknown);
            let Some(cost) = expected else {
                reject(&mut r, &c, step, Error::Held);
                continue;
            };
            assert_eq!(r.record(&c, step).unwrap().half_cp, cost);
            reject(&mut r, &c, step, Error::WrongWindow);
            advance(&mut c, ReserveRelease);
            choose(&mut r, &c, Choice::Release);
            let v = r.view(Axis, &c).unwrap();
            assert_eq!((v.spent_half_cp, v.ceiling_half_cp), (cost, Some(20)));
            repeat(&mut c);
            reject(
                &mut r,
                &c,
                movement(21 - cost, Nearby::NoneWithinTwo),
                Error::VoluntaryLimit,
            );
            r.record(&c, movement(20 - cost, Nearby::NoneWithinTwo))
                .unwrap();
        }
    }

    #[test]
    fn second_player_spent_cp_survives_both_faces_and_odd_cpa_rounds_down() {
        let mut c = LandClock::default();
        advance(&mut c, PatrolEligibilityAndPatrol);
        advance(&mut c, ReserveDesignation);
        let ledger = Allowance::new(1, 11, 0)
            .unwrap()
            .spend(Action::ExemptMove, 5)
            .unwrap();
        let mut r = Reserve::open(Commonwealth, &c, ledger, RULES).unwrap();
        choose(&mut r, &c, Choice::Designate);
        advance(&mut c, Movement);
        r.record(&c, movement(4, Nearby::Unknown)).unwrap();
        advance(&mut c, ReserveRelease);
        choose(&mut r, &c, Choice::Retain);
        repeat(&mut c);
        advance(&mut c, ReserveRelease);
        choose(&mut r, &c, Choice::Release);
        repeat(&mut c);
        let v = r.view(Commonwealth, &c).unwrap();
        assert_eq!(
            (v.spent_half_cp, v.ceiling_half_cp, v.distance_waived),
            (9, Some(10), true)
        );
        reject(
            &mut r,
            &c,
            movement(2, Nearby::NoneWithinTwo),
            Error::VoluntaryLimit,
        );
        r.record(&c, movement(1, Nearby::NoneWithinTwo)).unwrap();
        advance(&mut c, Barrage);
        r.record(&c, Activity::IncidentalCombatCost(6)).unwrap();
        assert_eq!(r.view(Commonwealth, &c).unwrap().spent_half_cp, 16);
        assert_eq!(r.extra_dp, 0);
    }

    #[test]
    fn waiver_expires_unused_and_never_crosses_portions_or_stages() {
        for noncombat_counts in [false, true] {
            let (mut r, mut c) = released(
                Marker::I,
                Rulings {
                    noncombat_counts,
                    ..RULES
                },
            );
            assert!(r.view(Axis, &c).unwrap().distance_waived);
            repeat(&mut c);
            assert!(!r.view(Axis, &c).unwrap().distance_waived);
            reject(
                &mut r,
                &c,
                movement(2, Nearby::NoneWithinTwo),
                Error::TooFar,
            );
            reject(&mut r, &c, movement(2, Nearby::Unknown), Error::Unsupported);
            let step = movement(2, Nearby::OnlyNoncombatWithinTwo);
            if noncombat_counts {
                r.record(&c, step).unwrap();
            } else {
                reject(&mut r, &c, step, Error::TooFar);
                r.record(&c, movement(2, Nearby::CombatWithinTwo)).unwrap();
            }
            advance(&mut c, PatrolEligibilityAndPatrol);
            advance(&mut c, Movement);
            repeat(&mut c);
            assert!(!r.view(Axis, &c).unwrap().distance_waived);
            reject(&mut r, &c, step, Error::WrongWindow);
            advance(&mut c, StageEnd);
            c.complete(c.revision(), StageEnd).unwrap();
            assert_eq!(r.view(Axis, &c), Err(Error::WrongStage));
        }
    }

    #[test]
    fn skipped_segment_cannot_restore_a_distant_finish_on_either_face() {
        for face in [Marker::I, Marker::II] {
            let (mut r, mut c) = released(face, RULES);
            // §18.25 permits this move despite the pre-release distance.
            r.record(&c, movement(4, Nearby::NoneWithinTwo)).unwrap();
            assert!(!r.view(Axis, &c).unwrap().distance_waived);
            repeat(&mut c);
            reject(
                &mut r,
                &c,
                movement(4, Nearby::NoneWithinTwo),
                Error::TooFar,
            );
            let mut near = r;
            let mut missing = r;
            r.record(
                &c,
                Activity::Idle {
                    prior: Nearby::NoneWithinTwo,
                },
            )
            .unwrap();
            near.record(
                &c,
                Activity::Idle {
                    prior: Nearby::CombatWithinTwo,
                },
            )
            .unwrap();
            repeat(&mut c);
            let renewed = movement(4, Nearby::CombatWithinTwo);
            reject(&mut r, &c, renewed, Error::TooFar);
            reject(&mut missing, &c, renewed, Error::Unsupported);
            near.record(&c, renewed).unwrap();
            assert_eq!((r.spent, near.spent), (4, 8));

            let (mut idle, mut c) = released(face, RULES);
            idle.record(
                &c,
                Activity::Idle {
                    prior: Nearby::Unknown,
                },
            )
            .unwrap();
            repeat(&mut c);
            assert!(!idle.view(Axis, &c).unwrap().distance_waived);
            reject(
                &mut idle,
                &c,
                movement(4, Nearby::NoneWithinTwo),
                Error::TooFar,
            );
        }
    }

    #[test]
    fn held_ii_survives_opposing_release_only_until_end_of_stage() {
        let (mut r, mut c) = setup(10, RULES);
        advance(&mut c, ReserveRelease);
        choose(&mut r, &c, Choice::Retain);
        advance(&mut c, PatrolEligibilityAndPatrol);
        advance(&mut c, ReserveRelease);
        repeat(&mut c);
        advance(&mut c, ReserveRelease);
        assert_eq!(r.view(Axis, &c).unwrap().window, Window::Closed);
        assert_eq!(
            r.decide(Axis, &c, c.revision(), Choice::Release),
            Err(Error::WrongWindow)
        );
        advance(&mut c, StageEnd);
        assert_eq!(r.view(Axis, &c).unwrap().status, Status::Held(Marker::II));
        advance(&mut c, ReserveDesignation);
        assert_eq!(r.view(Axis, &c), Err(Error::WrongStage));
        let fresh = Reserve::open(Axis, &c, Allowance::new(2, 10, 0).unwrap(), RULES).unwrap();
        assert_eq!(fresh.view(Axis, &c).unwrap().status, Status::Ordinary);
    }

    #[test]
    fn probes_share_ii_limit_but_dp_and_i_limit_are_independent_rulings() {
        for face in [Marker::I, Marker::II] {
            for count in [false, true] {
                for dp in [false, true] {
                    let (mut r, mut c) = released(
                        face,
                        Rulings {
                            probe_counts_for_i: count,
                            probe_earns_ii_dp: dp,
                            ..RULES
                        },
                    );
                    advance(&mut c, CloseAssault);
                    let debit = r.record(&c, fight(Combat::Probe, 4)).unwrap();
                    assert_eq!(debit.extra_dp, u32::from(face == Marker::II && dp));
                    repeat(&mut c);
                    advance(&mut c, CloseAssault);
                    let assault = fight(Combat::CloseAssault, 10);
                    if count || face == Marker::II {
                        reject(&mut r, &c, assault, Error::OffensiveLimit);
                    } else {
                        r.record(&c, assault).unwrap();
                        repeat(&mut c);
                        advance(&mut c, CloseAssault);
                        reject(&mut r, &c, assault, Error::OffensiveLimit);
                    }
                }
            }
        }
    }

    #[test]
    fn extra_dp_frequency_combined_combat_and_defensive_participation() {
        for each in [true, false] {
            let (mut r, mut c) = released(
                Marker::II,
                Rulings {
                    dp_each_engagement: each,
                    ..RULES
                },
            );
            reject(&mut r, &c, fight(Combat::Barrage, 10), Error::WrongWindow);
            advance(&mut c, Barrage);
            assert_eq!(
                r.record(&c, fight(Combat::Barrage, 10)).unwrap().extra_dp,
                1
            );
            advance(&mut c, AntiArmor);
            let second = r.record(&c, fight(Combat::AntiArmor, 0)).unwrap();
            assert_eq!(second.extra_dp, u32::from(each));
            repeat(&mut c);
            r.record(&c, movement(1, Nearby::CombatWithinTwo)).unwrap();
            advance(&mut c, CloseAssault);
            reject(
                &mut r,
                &c,
                fight(Combat::CloseAssault, 10),
                Error::VoluntaryLimit,
            );
            assert!(!r.offensive_used);
            r.record(&c, fight(Combat::Probe, 4)).unwrap();
            advance(&mut c, PatrolEligibilityAndPatrol);
            advance(&mut c, CloseAssault);
            let defense = Activity::Combat {
                kind: Combat::CloseAssault,
                voluntary: false,
                half_cp: 6,
            };
            assert_eq!(r.record(&c, defense).unwrap().extra_dp, 0);
            let v = r.view(Axis, &c).unwrap();
            assert_eq!(
                (v.extra_dp, v.spent_half_cp),
                (if each { 3 } else { 1 }, 21)
            );
        }
    }

    #[test]
    fn already_over_half_does_not_prevent_free_release_or_compulsory_costs() {
        let (mut r, mut c) = setup(10, RULES);
        advance(&mut c, Movement);
        r.record(&c, movement(6, Nearby::Unknown)).unwrap();
        advance(&mut c, Barrage);
        reject(&mut r, &c, fight(Combat::Barrage, 10), Error::Unsupported);
        r.record(&c, Activity::IncidentalCombatCost(6)).unwrap();
        advance(&mut c, ReserveRelease);
        choose(&mut r, &c, Choice::Retain);
        repeat(&mut c);
        advance(&mut c, ReserveRelease);
        choose(&mut r, &c, Choice::Release);
        repeat(&mut c);
        let view = r.view(Axis, &c).unwrap();
        assert_eq!((view.spent_half_cp, view.ceiling_half_cp), (12, Some(10)));
        reject(
            &mut r,
            &c,
            movement(1, Nearby::NoneWithinTwo),
            Error::VoluntaryLimit,
        );
        reject(&mut r, &c, Activity::Unsupported, Error::Unsupported);
        advance(&mut c, Barrage);
        reject(
            &mut r,
            &c,
            fight(Combat::Barrage, 10),
            Error::VoluntaryLimit,
        );
        r.record(&c, Activity::IncidentalCombatCost(6)).unwrap();
        assert_eq!((r.spent, r.extra_dp), (18, 0));
    }
}
