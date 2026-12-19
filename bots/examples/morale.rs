//! One compulsory target, two host-certified Commonwealth assault assignments.
//! Each motorized battalion supplies 4 of 8 available TOE, enough for a full
//! assault (§§10.31, 15.16, 15.21–25). No pass, Probe or second target.
//! Assume clear access, no other obligations, ample fuel/ammo, no pinning,
//! Rommel or automatic surrender (September §§15.88, 17.28, 49.4, 50.12).
//! The single defending formation's cohesion is already established at assault.
//! This fixture stops at §17, before CRT, refunds, losses or prisoner handling.
//! It does not generate legal assignments or adjudicate the whole combat.

use cna_engine::{
    allowance::{Action, Allowance},
    morale::{self, Check, Effect, Strengths},
    Side::{self, Commonwealth},
};

/// No referee, opponent information or random input crosses this boundary.
pub mod policy {
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Goal {
        PressAttack,
        ProtectCohesion,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Battalion {
        First,
        Second,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct OwnUnit {
        pub raw_attack: u16,
        pub cohesion: i64,
        pub unused_cp: u32,
    }

    pub type View = [OwnUnit; 2];

    pub fn choose(view: View, goal: Goal) -> Battalion {
        // Whole CP only. Estimate the immediate §6.22 cost from own balances.
        let score = |unit: OwnUnit| {
            let after = unit.cohesion - i64::from(5_u32.saturating_sub(unit.unused_cp));
            let attack = i64::from(unit.raw_attack);
            match goal {
                Goal::PressAttack => (attack, after),
                Goal::ProtectCohesion => (after, attack),
            }
        };
        if score(view[1]) > score(view[0]) {
            Battalion::Second
        } else {
            Battalion::First
        }
    }
}

use policy::{Battalion, Goal, View};

/// Trusted replay record only. Ordered attacker and defender pairs stay here.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Record {
    pub before: View,
    pub order: Battalion,
    pub dice: [[u8; 2]; 2],
    pub effect: Result<Effect, morale::Error>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Host {
    pub units: [Allowance; 2],
    defender_cohesion: i32,
    pub record: Option<Record>,
}

impl Host {
    /// Prior movement is fixture input, in whole CP (land-costs.md).
    pub fn new(moved: [u8; 2], cohesion: [i32; 2], defender_cohesion: i32) -> Self {
        let units = std::array::from_fn(|i| {
            let mut unit = Allowance::new(1, 15, cohesion[i]).unwrap();
            for _ in 0..moved[i] {
                unit = unit.spend(Action::OwnVoluntaryMove, 2).unwrap();
            }
            unit
        });
        Self {
            units,
            defender_cohesion,
            record: None,
        }
    }

    pub fn view(&self, actor: Side) -> Option<View> {
        (actor == Commonwealth && self.record.is_none()).then(|| {
            std::array::from_fn(|i| policy::OwnUnit {
                raw_attack: [20, 12][i],
                cohesion: self.units[i].cohesion(),
                unused_cp: self.units[i].remaining_half_cp() / 2,
            })
        })
    }

    pub fn play(&mut self, goal: Goal, dice: [[u8; 2]; 2]) -> Option<Record> {
        let order = policy::choose(self.view(Commonwealth)?, goal);
        self.submit(Commonwealth, order, dice)
    }

    /// Host attaches private draws after receiving the authenticated order.
    pub fn submit(&mut self, actor: Side, order: Battalion, dice: [[u8; 2]; 2]) -> Option<Record> {
        let before = self.view(actor)?;
        // An attacker chart gap stops resolve before it reads the defender.
        // Validate the complete host input before accepting a paid gap.
        if !dice.iter().flatten().all(|die| (1..=6).contains(die)) {
            return None;
        }
        let i = usize::from(order == Battalion::Second);
        let paid = self.units[i].spend(Action::Assault, 10).ok()?;
        let attacker = Check {
            basic: 1,
            cohesion: paid.cohesion().try_into().ok()?,
            dice: dice[0],
            // Fixture strengths for the §17.26 comparison only.
            strengths: Some(Strengths {
                enemy_raw_offensive_assault: 12,
                friendly_raw_defense: 10,
            }),
        };
        let defender = Check {
            basic: 0,
            cohesion: self.defender_cohesion,
            dice: dice[1],
            strengths: None,
        };
        let effect = morale::resolve(attacker, defender, None);
        if !matches!(effect, Ok(_) | Err(morale::Error::MissingRoll56AtMinusFour)) {
            return None;
        }
        // The unprinted cell freezes this already-paid check for adjudication.
        // Neither surrender nor mutual engagement offers a further choice.
        let record = Record {
            before,
            order,
            dice,
            effect,
        };
        self.units[i] = paid;
        self.record = Some(record);
        Some(record)
    }

    pub fn replay(mut self, recorded: Record) -> Option<Self> {
        let actual = self.submit(Commonwealth, recorded.order, recorded.dice)?;
        (actual == recorded).then_some(self)
    }
}

#[cfg(not(test))]
fn main() {
    use Goal::*;
    println!("One required assault, through the morale check only.");
    for (moved, goal, pair) in [
        ([14, 10], PressAttack, [4, 2]),
        ([14, 10], ProtectCohesion, [4, 2]),
        ([10, 14], ProtectCohesion, [4, 2]),
        ([14, 10], PressAttack, [5, 6]),
    ] {
        let start = Host::new(moved, [0, 0], 0);
        let mut host = start;
        let record = host.play(goal, [pair, [2, 2]]).unwrap();
        assert_eq!(start.replay(record), Some(host));
        let result = match record.effect {
            Ok(Effect::Shift { columns, .. }) => format!("morale shift {columns:+}"),
            Ok(Effect::Surrender(side)) => format!("{side:?} surrenders"),
            Ok(Effect::BothEngagedWithoutAssault) => "both engaged without assault".into(),
            Err(_) => "chart gap, awaiting ruling".into(),
        };
        println!(
            "{goal:?}, prior CP {moved:?}, {:?} battalion, {result}. Replay matched.",
            record.order
        );
    }
}
