//! Land practice from engine/fixtures/{close-assault,armor}.md. One adjacent
//! clear target. Both full 8/8 foot battalions participate, D stayed in §13.
//! P may add its entire co-located tank battalion (§§15.16, 15.21–25). No
//! anti-armor fire, other obligations, terrain shifts, pinning or prior costs.
//! Host certifies in-range dedicated §32 supplies and a clear escape line.
//! Synthetic forces. Historical availability and general assignment are out of scope.
//! Stop at the §15.82 choice, before movement, casualty allocation, DP or RP.

use cna_engine::{
    assault_chart::{Attacker, Column, Defender, Edition, Loss},
    calendar::CampaignDate,
    equipment::Tank,
    morale::{self, Check, Effect},
    Side,
};

/// Only these owner observations and intents cross into the two policies.
pub mod policy {
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct OwnForce {
        pub infantry_raw: u32,
        pub tank_toe: u32,
        pub tank_offense: u8,
        pub ammo: u32,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Goal {
        Press,
        SaveAmmo,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Commitment {
        Foot,
        Combined,
    }

    pub fn commit(own: OwnForce, goal: Goal) -> Commitment {
        // Spend two more Ammo only for an improvement in own Actual strength.
        let raw = own.infantry_raw + own.tank_toe * u32::from(own.tank_offense);
        if goal == Goal::Press && own.ammo >= 4 && (raw + 5) / 10 > (own.infantry_raw + 5) / 10 {
            Commitment::Combined
        } else {
            Commitment::Foot
        }
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Retreat {
        pub minimum: u8,
        pub loss_percent: u8,
        pub own_rating: u32,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Response {
        Withdraw,
        Stand,
    }

    /// Try to keep the hex within the owner's total infantry casualty budget.
    /// Only the two extremes are practiced here. §15.82 also permits part way.
    pub fn respond(view: Retreat, max_toe_to_hold: u32) -> Response {
        let percent = u32::from(view.loss_percent) + 10 * u32::from(view.minimum);
        let lost_raw = 8 * view.own_rating * percent / 100;
        if lost_raw.div_ceil(view.own_rating) <= max_toe_to_hold {
            Response::Stand
        } else {
            Response::Withdraw
        }
    }
}
use policy::{Commitment, Goal, OwnForce, Response, Retreat};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Halt {
    Missing,
    Overlap,
    PrisonerCheck,
    EngagementDispute,
}

/// Private referee audit. Dice in order P/D morale, P/D assault.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Record {
    pub phasing: Side,
    own: OwnForce,
    basic: i8,
    edition: Edition,
    /// P foot, P tank (including withheld), D foot. No retreat movement yet.
    pub combat_cp: [u8; 3],
    pub commitment: Commitment,
    pub dice: [[u8; 2]; 4],
    pub response: Option<Response>,
    pub column: Column,
    pub attacker: Attacker,
    pub defender: Defender,
    pub halt: Option<Halt>,
    pub ammo_left: [u32; 2],
    pub extra_loss_percent: u8,
    pub retreat_order_hexes: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Host {
    phasing: Side,
    own: OwnForce,
    basic: i8,
    edition: Edition,
    record: Option<Record>,
}

impl Host {
    /// Axis P has one Pz III E TOE, Commonwealth P two A10 or Churchill
    /// TOE. Ratings use September 018 even when comparing original p.99.
    pub fn new(phasing: Side, tank: Tank, ammo: u32, basic: i8, edition: Edition) -> Option<Self> {
        if !(2..=40).contains(&ammo) || !(0..=3).contains(&basic) {
            return None;
        }
        let (infantry_raw, tank_toe) = match (phasing, tank) {
            (Side::Axis, Tank::PzIIIE) => (24, 1),
            (Side::Commonwealth, Tank::A10Cruiser | Tank::ChurchillII) => (16, 2),
            _ => return None,
        };
        let tank_offense = tank
            .ratings(CampaignDate::from_turn(31).ok()?)
            .close_offense;
        Some(Self {
            phasing,
            own: OwnForce {
                infantry_raw,
                tank_toe,
                tank_offense,
                ammo,
            },
            basic,
            edition,
            record: None,
        })
    }

    pub fn view(&self, actor: Side) -> Option<OwnForce> {
        (actor == self.phasing && self.record.is_none()).then_some(self.own)
    }

    pub fn submit(
        &mut self,
        actor: Side,
        commitment: Commitment,
        dice: [[u8; 2]; 4],
    ) -> Option<()> {
        let own = self.view(actor)?;
        let (ammo, extra) = match commitment {
            Commitment::Foot => (2, 0),
            Commitment::Combined => (4, own.tank_toe * u32::from(own.tank_offense)),
        };
        // §32.21–22. D starts at 8. No tank movement. Every P occupant
        // pays 5 CP, even withheld, D pays 3. All fresh CPA >=10, so no
        // cohesion change. Even the worst adjusted band here is above −4.
        let ammo_left = [own.ammo.checked_sub(ammo)?, 8 - 1];
        let check = |basic, dice| Check {
            basic,
            cohesion: 0,
            dice,
            strengths: None,
        };
        let Effect::Shift { columns, .. } =
            morale::resolve(check(self.basic, dice[0]), check(0, dice[1]), None).ok()?
        else {
            return None;
        };
        // Both foot totals match (Axis 3/2, Commonwealth 2/3). Equal
        // largest units, full infantry support and neither reaches 2:1.
        // §11.3 worked division, rule-11-32/operator, September 034.
        let actual = |raw: u32| ((raw + 5) / 10) as i32;
        let differential = actual(own.infantry_raw + extra) - actual(own.infantry_raw);
        let column = Column::new(differential, columns.into()).ok()?;
        let attacker = column.attacker(dice[2]).ok()?;
        let defender = column.defender(dice[3], self.edition).ok()?;
        let halt = match defender.loss {
            Loss::Missing => Some(Halt::Missing),
            Loss::Overlap(..) => Some(Halt::Overlap),
            _ if attacker.capture_check || defender.capture_check => Some(Halt::PrisonerCheck),
            _ => None,
        };
        self.record = Some(Record {
            phasing: actor,
            own,
            basic: self.basic,
            edition: self.edition,
            combat_cp: [5, 5, 3],
            commitment,
            dice,
            response: None,
            column,
            attacker,
            defender,
            halt,
            ammo_left,
            extra_loss_percent: 0,
            retreat_order_hexes: 0,
        });
        Some(())
    }

    pub fn retreat(&self, actor: Side) -> Option<Retreat> {
        let r = self.record?;
        if actor != self.phasing.other() || r.halt.is_some() || r.response.is_some() {
            return None;
        }
        let Loss::Percent(loss_percent) = r.defender.loss else {
            return None;
        };
        Some(Retreat {
            minimum: r.defender.minimum_retreat?,
            loss_percent,
            own_rating: match actor {
                Side::Axis => 2,
                Side::Commonwealth => 3,
            },
        })
    }

    pub fn answer(&mut self, actor: Side, response: Response) -> Option<()> {
        let view = self.retreat(actor)?;
        let r = self.record.as_mut()?;
        r.response = Some(response);
        match response {
            Response::Withdraw => r.retreat_order_hexes = view.minimum,
            Response::Stand => {
                r.extra_loss_percent = 10 * view.minimum;
                if r.attacker.engaged_if_no_retreat {
                    // §15.74's result and the p.99 actual movement test differ.
                    r.halt = Some(Halt::EngagementDispute);
                }
            }
        }
        Some(())
    }

    pub fn play(&mut self, goal: Goal, budget: u32, dice: [[u8; 2]; 4]) -> Option<Record> {
        let order = policy::commit(self.view(self.phasing)?, goal);
        self.submit(self.phasing, order, dice)?;
        let d = self.phasing.other();
        if let Some(view) = self.retreat(d) {
            self.answer(d, policy::respond(view, budget))?;
        }
        self.record
    }

    /// Replay only completed decisions (or host halts), never call a policy.
    pub fn replay(mut self, recorded: Record) -> Option<Self> {
        self.submit(recorded.phasing, recorded.commitment, recorded.dice)?;
        let d = self.phasing.other();
        if let Some(response) = recorded.response {
            self.answer(d, response)?;
        }
        (self.retreat(d).is_none() && self.record == Some(recorded)).then_some(self)
    }
}

#[cfg(not(test))]
fn main() {
    use Goal::*;
    use Side::*;
    use Tank::*;
    println!("Host audit of independent full-assault decisions through the retreat order.");
    for (side, tank, ammo, goal, budget) in [
        (Axis, PzIIIE, 8, Press, 1),
        (Axis, PzIIIE, 8, SaveAmmo, 1),
        (Axis, PzIIIE, 3, Press, 2),
        (Commonwealth, A10Cruiser, 8, Press, 1),
        (Commonwealth, ChurchillII, 8, Press, 1),
    ] {
        let start = Host::new(side, tank, ammo, 0, Edition::September1979).unwrap();
        let mut host = start;
        let r = host
            .play(goal, budget, [[3, 3], [3, 3], [3, 4], [2, 4]])
            .unwrap();
        assert_eq!(start.replay(r), Some(host));
        println!("{side:?} {tank:?} {goal:?} ({ammo} Ammo) → {:?}, P loss {}%, D {:?} (budget {budget}), replay matched",
            r.commitment, r.attacker.loss_percent, r.response);
    }
}
