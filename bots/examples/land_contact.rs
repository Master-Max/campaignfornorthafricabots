//! One friendly Movement Segment per setup (engine/fixtures/land-costs.md).
//! Three mutually adjacent empty sites, 1 CP per entry. One enemy stack
//! borders front and flank only. Assume an eligible, unpinned motorized
//! combat unit, sufficient fuel, legal terrain and stacking, no breakdown,
//! screening, Reaction or vacancy. An initial Engaged result is supplied
//! only in enemy control. End at the obligation, without resolving combat.
//! The host receives authenticated identities separately from proposals.

pub mod policy {
    pub const REAR: &str = "rear";
    pub const FRONT: &str = "front";
    pub const FLANK: &str = "flank";

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct View {
        pub revision: u64,
        pub hex: &'static str,
        pub spent_cp: u32,
        pub remaining_cp: u32,
        pub cohesion: i64,
        pub engaged: bool,
        pub stopped: bool,
        pub attack_due: bool,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Goal {
        Approach,
        Withdraw,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Proposal {
        pub revision: u64,
        pub destination: &'static str,
    }

    // Avoid excess spending on approach. Withdrawal takes priority over
    // preserving cohesion. Never probe for hidden control by trying orders.
    pub fn choose(view: View, goal: Goal) -> Option<Proposal> {
        if view.stopped || view.cohesion <= -26 {
            return None;
        }
        let destination = match goal {
            Goal::Approach if view.hex == REAR && view.remaining_cp > 0 => FRONT,
            Goal::Withdraw if view.attack_due || view.engaged => REAR,
            _ => return None,
        };
        Some(Proposal {
            revision: view.revision,
            destination,
        })
    }
}

use cna_engine::{
    allowance::{Action::OwnVoluntaryMove, Allowance},
    contact::{
        self, Access, Control, Edge, Exposed, Mode, Mover, Occupancy, Progress, Site, Source,
        Vacancy,
    },
    Side,
};
use policy::{Goal, Proposal, View, FLANK, FRONT, REAR};

pub const OWNER: Side = Side::Commonwealth;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    Rear,
    Contact,
    Engaged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Setup {
    pub start: Start,
    pub prior_cp: u32,
    pub cohesion: i32,
    pub enemy_defense: u32,
}

impl Setup {
    pub fn fixture(start: Start) -> Self {
        Self {
            start,
            prior_cp: 14,
            cohesion: 0,
            enemy_defense: 10,
        }
    }

    fn site(self, hex: &str) -> Result<Site, Denied> {
        let enemy = match hex {
            REAR => Control::Clear,
            FRONT | FLANK => {
                // §§10.11–16, 10.21. Two fit infantry battalions in one hex.
                let battalion = |raw_defense| Source::Combat {
                    stacking: 1,
                    raw_defense,
                    cohesion: 0,
                    access: Access::Enterable,
                };
                let half = self.enemy_defense / 2;
                contact::project(
                    Edge::Ordinary,
                    &[battalion(half), battalion(self.enemy_defense - half)],
                )
                .map_err(|_| Denied::Invalid)?
            }
            _ => return Err(Denied::Invalid),
        };
        Ok(Site {
            enemy,
            occupancy: Occupancy::Empty,
        })
    }
}

// §10.31–32 and September 1979 §10.3. Only this phasing unit is exposed.
// No source composition or strength reaches the seat (§3.61–62 addenda).
fn obligation(site: Site) -> bool {
    site.enemy == Control::Controlled
        && contact::attack_required(contact::Side::Phasing, &[Exposed::UnpinnedCombat]).unwrap()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Denied {
    WrongSeat,
    Stale,
    Invalid,
    Stopped,
    CannotSpend,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Host {
    setup: Setup,
    revision: u64,
    hex: &'static str,
    allowance: Allowance,
    progress: Progress,
    attack_due: bool,
}

impl Host {
    pub fn new(setup: Setup) -> Self {
        let hex = if setup.start == Start::Rear {
            REAR
        } else {
            FRONT
        };
        let origin = setup.site(hex).unwrap();
        assert!(hex == REAR || origin.enemy == Control::Controlled);
        // Reconstruct prior whole-point stage expenditure (§§6.13–16).
        let mut allowance = Allowance::new(1, 15, setup.cohesion).unwrap();
        for _ in 0..setup.prior_cp {
            allowance = allowance.spend(OwnVoluntaryMove, 2).unwrap();
        }
        Self {
            setup,
            revision: 0,
            hex,
            allowance,
            progress: Progress::Start {
                origin,
                engaged: setup.start == Start::Engaged,
            },
            attack_due: obligation(origin),
        }
    }

    pub fn view(&self, actor: Side) -> Result<View, Denied> {
        if actor != OWNER {
            return Err(Denied::WrongSeat);
        }
        Ok(View {
            revision: self.revision,
            hex: self.hex,
            spent_cp: self.allowance.spent_half_cp() / 2,
            remaining_cp: self.allowance.remaining_half_cp() / 2,
            cohesion: self.allowance.cohesion(),
            engaged: matches!(self.progress, Progress::Start { engaged: true, .. }),
            stopped: self.progress == Progress::Stopped,
            attack_due: self.attack_due,
        })
    }

    pub fn submit(&mut self, actor: Side, proposal: Proposal) -> Result<(), Denied> {
        let view = self.view(actor)?;
        if proposal.revision != view.revision {
            return Err(Denied::Stale);
        }
        if proposal.destination == view.hex {
            return Err(Denied::Invalid);
        }
        let destination = self.setup.site(proposal.destination)?;
        let step = contact::step(
            Mode::Movement(Vacancy::None),
            Mover::Combat,
            self.progress,
            destination,
        )
        .map_err(|err| match err {
            contact::Error::Stopped => Denied::Stopped,
            _ => Denied::Invalid,
        })?;

        // §§8.64–66, chart §6.3 p.96. Pay before moving. Apply §6.22
        // immediately to the candidate, then commit both ledgers together.
        let mut allowance = self.allowance;
        if step.break_off_cp > 0 {
            allowance = allowance
                .spend(OwnVoluntaryMove, 2 * u32::from(step.break_off_cp))
                .map_err(|_| Denied::CannotSpend)?;
        }
        allowance = allowance
            .spend(OwnVoluntaryMove, 2)
            .map_err(|_| Denied::CannotSpend)?;
        *self = Self {
            revision: self.revision + 1,
            hex: proposal.destination,
            allowance,
            progress: step.next,
            attack_due: obligation(destination),
            ..*self
        };
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decision {
    pub goal: Goal,
    pub proposal: Option<Proposal>,
    pub result: Option<Result<(), Denied>>,
    pub after: View,
}

pub fn run(setup: Setup, goals: &[Goal]) -> (Host, Vec<Decision>) {
    let mut host = Host::new(setup);
    let mut tape = Vec::new();
    for &goal in goals {
        let proposal = policy::choose(host.view(OWNER).unwrap(), goal);
        tape.push(Decision {
            goal,
            proposal,
            result: proposal.map(|order| host.submit(OWNER, order)),
            after: host.view(OWNER).unwrap(),
        });
    }
    (host, tape)
}

// Private replay: reconstruct every outcome from setup and recorded inputs.
// Goals are audit context. Neither they nor snapshots drive the replay.
pub fn replay(setup: Setup, tape: &[Decision]) -> Result<Host, Denied> {
    let mut host = Host::new(setup);
    for decision in tape {
        let result = decision.proposal.map(|order| host.submit(OWNER, order));
        if result != decision.result || host.view(OWNER)? != decision.after {
            return Err(Denied::Invalid);
        }
    }
    Ok(host)
}

#[cfg(not(test))]
pub fn main() {
    for start in [Start::Rear, Start::Contact, Start::Engaged] {
        let setup = Setup::fixture(start);
        let (host, tape) = run(setup, &[Goal::Approach, Goal::Withdraw]);
        assert_eq!(replay(setup, &tape), Ok(host));
        for decision in tape {
            println!("{start:?} {decision:?}");
        }
    }
}
