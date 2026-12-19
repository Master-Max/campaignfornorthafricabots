//! Independent E, L and H branches from engine/fixtures/occupancy-reserve.md.
//! Commonwealth moves second. Other friendly units move in cycle 1. The host
//! schedules three cycles and certifies ordinary Clear paths, sufficient supply,
//! no enemy within two, no losses and no combat. The bot chooses only §18 orders.
//! The host checks the cost of the planned move immediately after release.
use cna_engine::{
    allowance::{Action, Allowance},
    clock::{Decision, LandClock, Required, Work},
    contact::Control,
    reserve::{Activity, Choice, Error, HeldMove, Nearby, Reserve, Rulings, View},
    Side::{Axis, Commonwealth},
};

pub mod policy {
    use cna_engine::reserve::{Choice, Marker, Status, View, Window};

    #[derive(Clone, Copy, Debug)]
    pub enum Goal {
        FirstOpening(u16),
        WaitIfAffordable(u16),
        Hold,
    }

    impl Goal {
        pub fn entries(self) -> u32 {
            match self {
                Self::FirstOpening(n) | Self::WaitIfAffordable(n) => u32::from(n),
                Self::Hold => 0,
            }
        }
    }

    // §8.37 Clear costs two CP per hex. Preserve the option of waiting
    // only when the entire objective still fits the §18.24 ceiling.
    pub fn choose(view: View, goal: Goal) -> Option<Choice> {
        let cost = goal.entries() * 4;
        let fits = |cp: u16| (2 * u32::from(cp)).saturating_sub(view.spent_half_cp) >= cost;
        match view.window {
            Window::Closed => None,
            Window::Designation => fits(view.basic_cp).then_some(Choice::Designate),
            Window::ReleaseOrRetain => {
                let late = fits(view.basic_cp / 2);
                let release = match view.status {
                    Status::Held(Marker::I) => {
                        fits(view.basic_cp) && !(matches!(goal, Goal::WaitIfAffordable(_)) && late)
                    }
                    Status::Held(Marker::II) => late,
                    _ => return None,
                };
                Some(if release && cost > 0 {
                    Choice::Release
                } else {
                    Choice::Retain
                })
            }
        }
    }
}
use policy::Goal;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Host {
    pub clock: LandClock,
    pub unit: Reserve,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Input {
    Work(Work, Option<Choice>),
    Movement(Activity),
    Cycle(Decision),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Record {
    pub before: View,
    pub input: Input,
    pub after: View,
}

impl Host {
    pub fn new(cp: u16, earlier_cp: u16) -> Self {
        let mut clock = LandClock::default();
        clock.resolve_initiative(clock.revision(), Axis).unwrap();
        loop {
            let rev = clock.revision();
            match clock.required() {
                Required::Host(Work::ReserveDesignation)
                    if clock.phasing() == Some(Commonwealth) =>
                {
                    break
                }
                Required::Host(w) => clock.complete(rev, w).unwrap(),
                Required::ChooseOrder(Axis) => clock.decide(rev, Axis, Decision::First).unwrap(),
                Required::ChooseCycle(Axis) => clock.decide(rev, Axis, Decision::Finish).unwrap(),
                _ => unreachable!(),
            }
        }
        let mut ledger = Allowance::new(1, cp, 0).unwrap();
        if earlier_cp > 0 {
            ledger = ledger
                .spend(Action::ExemptMove, 2 * u32::from(earlier_cp))
                .unwrap();
        }
        let unit = Reserve::open(
            Commonwealth,
            &clock,
            ledger,
            Rulings {
                held_move: HeldMove::ScheduleExcludes,
                probe_counts_for_i: true,
                probe_earns_ii_dp: false,
                dp_each_engagement: false,
                noncombat_counts: false,
            },
        )
        .unwrap();
        Self { clock, unit }
    }

    pub fn view(&self) -> View {
        self.unit.view(Commonwealth, &self.clock).unwrap()
    }

    // One trusted frame per clock revision. Stage both changes together.
    pub fn apply(&mut self, revision: u64, input: Input) -> Result<Record, Error> {
        let before = self.view();
        if revision != before.revision {
            return Err(Error::Stale);
        }
        let mut next = *self;
        let c = &mut next.clock;
        match input {
            Input::Cycle(d @ (Decision::Repeat | Decision::Finish)) => {
                c.decide(revision, Commonwealth, d)
                    .map_err(|_| Error::WrongWindow)?;
            }
            Input::Movement(event @ (Activity::Movement { .. } | Activity::Idle { .. })) => {
                next.unit.record(c, event)?;
                c.complete(revision, Work::Movement)
                    .map_err(|_| Error::WrongWindow)?;
            }
            Input::Work(w, order) if w != Work::Movement && w != Work::StageEnd => {
                if let Some(choice) = order {
                    next.unit.decide(Commonwealth, c, revision, choice)?;
                }
                if w == Work::ReserveRelease {
                    next.unit.ready_to_close(c)?;
                }
                c.complete(revision, w).map_err(|_| Error::WrongWindow)?;
            }
            _ => return Err(Error::WrongWindow),
        }
        *self = next;
        Ok(Record {
            before,
            input,
            after: self.view(),
        })
    }

    pub fn play(&mut self, goal: Goal) -> Vec<Record> {
        let mut tape = Vec::new();
        loop {
            let v = self.view();
            let input = match self.clock.required() {
                Required::Host(Work::StageEnd) => return tape,
                Required::Host(Work::Movement) => {
                    let prior = Nearby::NoneWithinTwo;
                    Input::Movement(if v.distance_waived {
                        Activity::Movement {
                            entries: goal.entries(),
                            normal_half_cp: 4 * goal.entries(),
                            destination: Control::Clear,
                            prior,
                        }
                    } else {
                        Activity::Idle { prior }
                    })
                }
                Required::Host(w) => Input::Work(w, policy::choose(v, goal)),
                Required::ChooseCycle(Commonwealth) => {
                    Input::Cycle(if self.clock.cycle() == Some(3) {
                        Decision::Finish
                    } else {
                        Decision::Repeat
                    })
                }
                _ => unreachable!(),
            };
            tape.push(self.apply(v.revision, input).unwrap());
        }
    }

    // From the private designation checkpoint, without a goal or policy.
    pub fn replay(mut self, tape: &[Record]) -> Option<Self> {
        for record in tape {
            if self.apply(record.before.revision, record.input).ok()? != *record {
                return None;
            }
        }
        (self.clock.required() == Required::Host(Work::StageEnd)).then_some(self)
    }
}

#[cfg(not(test))]
fn main() {
    for (name, cp, goal) in [
        ("E", 10, Goal::FirstOpening(1)),
        ("L", 25, Goal::WaitIfAffordable(6)),
        ("H", 10, Goal::Hold),
    ] {
        let initial = Host::new(cp, 0);
        let mut host = initial;
        let tape = host.play(goal);
        assert_eq!(initial.replay(&tape), Some(host));
        println!(
            "{name} at stage end: {:?}, {} half-CP spent",
            host.view().status,
            host.view().spent_half_cp
        );
    }
}
