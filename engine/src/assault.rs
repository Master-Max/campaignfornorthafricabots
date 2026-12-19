//! One §48 Force Assignment → Anti-Armor → Close Assault, through §15.79.
//! Axis then Commonwealth throughout. Host certifies a single legal Clear
//! attack, no other combat, prior movement, barrage, pins, retreat, markers,
//! special units, weather, fuel/water penalties or Rommel. One ordinary foot
//! battalion per hex commits all its TOE alongside at most battalion-sized
//! armor. Same basic morale and cohesion within a hex (§§6.27, 15.63).
//! Host supplies OA, availability, stage, unique serial and exclusive local
//! §50 dumps shared by the two units. No §32 supply or prior CP debits.
//!
//! Keep Setup, Audit, stops and dice on the host. Authenticate armor seats
//! and owner views separately. A reading is provisional. Do not advance the
//! clock or apply losses, ENG, retreat, victory, capture or advance here.
//! Preserve all inputs on stops. Never retry a stopped roll with new dice.

use crate::{
    allowance::{self, Action, Allowance},
    ammo::{Assault, Fire},
    armor::{self, Exchange},
    assault_chart::{self as chart, Column, Edition, Loss},
    calendar::CampaignDate,
    equipment::{Ratings, Tank},
    morale,
    protocol::MAX_ID_BYTES,
    Side,
};

pub mod losses;

pub use crate::foot_assault::Rolls;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Support {
    pub infantry_id: String,
    pub hex: String,
    pub toe: u8,
    pub maximum: u8,
    pub offense: u8,
    pub defense: u8,
    pub basic_morale: i8,
    pub infantry_cp: Allowance,
    pub tank_cp: Allowance,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Setup {
    pub serial: u64,
    pub phasing: Side,
    pub actors: [String; 2],
    pub date: CampaignDate,
    /// §15.79 only. Always use the corrected §4.49 row and §50.2 rates.
    pub edition: Edition,
    pub tanks: [armor::Tanks; 2],
    pub support: [Support; 2],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stop {
    Armor(armor::Error),
    Pending,
    WrongExchange,
    InvalidReplay,
    UnsupportedForce,
    WrongEquipment,
    PriorCharge,
    Probe,
    UnsupportedTanks,
    InsufficientAmmo,
    Cost(allowance::Error),
    Morale(morale::Error),
    Surrender,
    BothEngagedWithoutAssault,
    SmallStrengthConflict,
    Chart(chart::Error),
    DefenderLoss(Loss),
    Capture,
    Overrun,
}

/// Owner's provisional accounting. Keep the three surviving roles separate.
/// §§15.16 and 15.83(b,d) leave the treatment of withheld defenders open.
/// Do not settle a casualty pool by summing these counts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Contribution {
    pub assault_tanks: u8,
    pub firing_survivors: u8,
    pub withheld: u8,
    pub raw: u32,
    pub infantry_cp: Allowance,
    pub tank_cp: Allowance,
    pub assault_ammo: u32,
    pub dump_remaining: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct View {
    pub serial: u64,
    pub side: Side,
    pub own: Contribution,
    pub loss: Loss,
    pub minimum_retreat: Option<u8>,
}

/// Private replay receipt, including the independently reproducible §14 step.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Audit {
    pub setup: Setup,
    pub armor: armor::Audit,
    pub rolls: [Rolls; 2],
    pub contributions: [Contribution; 2],
    /// The §15.28 conversion depends on both strengths. Even the owner's
    /// Actual value could reveal the opposing side is below ten Raw.
    pub actual: [u32; 2],
    pub basic: i32,
    pub ratio_shift: i32,
    pub morale_shift: i8,
    pub column: Column,
    pub attack: chart::Attacker,
    pub defense: chart::Defender,
}

impl Audit {
    /// Host routes only the authenticated owner's projection (§3.62 addendum).
    pub fn view(&self, side: Side) -> View {
        let attacking = side == self.setup.phasing;
        View {
            serial: self.setup.serial,
            side,
            own: self.contributions[usize::from(side == Side::Commonwealth)],
            loss: if attacking {
                Loss::Percent(self.attack.loss_percent)
            } else {
                self.defense.loss
            },
            minimum_retreat: if attacking {
                None
            } else {
                self.defense.minimum_retreat
            },
        }
    }
}

impl Setup {
    // §4.49 row 3 with September 018, §4.47 row 2. Bind the public
    // equipment label AND both §14 inputs to the dated combat profile.
    fn ratings(&self, i: usize) -> Result<Ratings, Stop> {
        let t = &self.tanks[i];
        let model = match (i, t.equipment.as_str()) {
            (0, "Pz III E") => Tank::PzIIIE,
            (1, "A10 Cruiser") => Tank::A10Cruiser,
            _ => return Err(Stop::WrongEquipment),
        };
        let r = model.ratings(self.date);
        if t.anti_armor != r.anti_armor
            || t.protection != r.armor_protection
            || u32::from(self.support[i].tank_cp.basic_cp()) != r.cpa
        {
            return Err(Stop::WrongEquipment);
        }
        Ok(r)
    }

    /// Start from the host's frozen inputs. Use ordinary armor seats for
    /// assignment and loss allocation. Exchange checks adjacency and actors.
    pub fn exchange(&self) -> Result<Exchange, Stop> {
        self.validate()?;
        Exchange::new(
            self.serial,
            self.phasing,
            self.actors.each_ref().map(String::as_str),
            self.tanks.clone(),
        )
        .map_err(Stop::Armor)
    }

    fn validate(&self) -> Result<[Ratings; 2], Stop> {
        let stage = self.support[0].infantry_cp.stage();
        for (i, f) in self.support.iter().enumerate() {
            if f.infantry_id.trim().is_empty()
                || f.infantry_id.len() > MAX_ID_BYTES
                || f.infantry_id == self.support[1 - i].infantry_id
                || self.tanks.iter().any(|t| t.unit == f.infantry_id)
                || f.hex != self.tanks[i].hex
                || self.tanks[i].status != armor::Status::Ready
                || f.toe == 0
                || f.toe > f.maximum
                || 2 * u16::from(f.toe) < u16::from(f.maximum)
                || f.offense == 0
                || f.defense == 0
                || !(-3..=3).contains(&f.basic_morale)
                || stage == 0
                || f.infantry_cp.stage() != stage
                || f.tank_cp.stage() != stage
                || !(5..=10).contains(&f.infantry_cp.basic_cp())
                || f.infantry_cp.cohesion() != f.tank_cp.cohesion()
            {
                return Err(Stop::UnsupportedForce);
            }
            if f.infantry_cp.spent_half_cp() != 0 || f.tank_cp.spent_half_cp() != 0 {
                return Err(Stop::PriorCharge);
            }
            if f.infantry_cp.cohesion() <= -17 {
                return Err(Stop::Surrender);
            }
        }
        Ok([self.ratings(0)?, self.ratings(1)?])
    }

    /// Consume the live exchange once. No caller-supplied report is accepted.
    pub fn resolve(&self, exchange: Exchange, rolls: [Rolls; 2]) -> Result<Audit, Stop> {
        let armor = exchange.audit().ok_or(Stop::Pending)?;
        if armor.serial != self.serial
            || armor.phasing != self.phasing
            || armor.actors != self.actors
            || armor.tanks != self.tanks
        {
            return Err(Stop::WrongExchange);
        }
        self.read(armor, rolls)
    }

    /// Replay against a fresh trusted setup. Recompute both shots, allocations,
    /// surviving roles, dumps, CP, morale and both chart readings.
    pub fn replay(&self, record: &Audit) -> Result<Audit, Stop> {
        if self != &record.setup {
            return Err(Stop::InvalidReplay);
        }
        let live = self
            .exchange()?
            .replay(&record.armor)
            .map_err(Stop::Armor)?;
        let rebuilt = self.read(live.audit().ok_or(Stop::Pending)?, record.rolls)?;
        if &rebuilt != record {
            return Err(Stop::InvalidReplay);
        }
        Ok(rebuilt)
    }

    fn contribution(
        &self,
        i: usize,
        attacking: bool,
        armor: &armor::Audit,
        ratings: Ratings,
    ) -> Result<Contribution, Stop> {
        let f = &self.support[i];
        let report = armor.outcome.reports[i];
        let order = armor.orders[i];
        let toe = self.tanks[i].toe;
        // §§15.25, 15.91–94, §48 Force Assignment. Test the original
        // allocation before §14 losses. No other targets in this segment.
        if attacking
            && 2 * (u16::from(f.toe) + u16::from(order.assault)) < u16::from(f.toe) + u16::from(toe)
        {
            return Err(Stop::Probe);
        }
        let assault_tanks = report.surviving_assault;
        if assault_tanks > f.toe {
            return Err(Stop::UnsupportedTanks); // §15.4
        }
        let withheld = toe - order.fire - order.assault;
        let firing_survivors = report.surviving - withheld - assault_tanks;
        let raw = f.raw(assault_tanks, ratings, attacking);
        // §§50.13–15, p.108 and September §50.2. Already fired TOE paid
        // three each in Exchange. Only surviving assault TOE pay now.
        let assault_ammo = u32::from(f.toe) * Fire::CloseAssault(Assault::Infantry).rate()
            + u32::from(assault_tanks) * Fire::CloseAssault(Assault::Armor).rate();
        let dump_remaining = report
            .dump_remaining
            .checked_sub(assault_ammo)
            .ok_or(Stop::InsufficientAmmo)?;
        let [infantry_cp, tank_cp] = f.charge(attacking, false)?;
        Ok(Contribution {
            assault_tanks,
            firing_survivors,
            withheld,
            raw,
            infantry_cp,
            tank_cp,
            assault_ammo,
            dump_remaining,
        })
    }

    fn read(&self, armor: armor::Audit, rolls: [Rolls; 2]) -> Result<Audit, Stop> {
        let ratings = self.validate()?;
        let a = usize::from(self.phasing == Side::Commonwealth);
        let d = 1 - a;
        let mut contributions = [
            self.contribution(0, a == 0, &armor, ratings[0])?,
            self.contribution(1, a == 1, &armor, ratings[1])?,
        ];
        let ar = contributions[a].raw;
        let dr = contributions[d].raw;
        // §§11.3, 15.26–28, September 034 and p.97. Pool before
        // rounding. Defer the overlapping below-five and below-ten cases.
        let actual = if ar.max(dr) < 10 {
            if ar.min(dr) < 5 {
                return Err(Stop::SmallStrengthConflict);
            }
            contributions.map(|c| c.raw)
        } else {
            contributions.map(|c| (c.raw + 5) / 10)
        };
        let basic = actual[a] as i32 - actual[d] as i32;
        // §15.51 shifts columns. Each side has a full battalion equivalent
        // (§9.26, p.96), so §§15.52–53 give no additional shift.
        let ratio_shift = if ar >= 2 * dr {
            2
        } else if dr >= 2 * ar {
            -2
        } else {
            0
        };
        let raw = |i: usize, offense| {
            self.support[i].raw(contributions[i].assault_tanks, ratings[i], offense)
        };
        let check = |i: usize| morale::Check {
            basic: self.support[i].basic_morale,
            cohesion: contributions[i].infantry_cp.cohesion() as i32,
            dice: rolls[i].morale,
            strengths: Some(morale::Strengths {
                enemy_raw_offensive_assault: raw(1 - i, true),
                friendly_raw_defense: raw(i, false),
            }),
        };
        let morale_shift = match morale::resolve(check(a), check(d), None).map_err(Stop::Morale)? {
            morale::Effect::Shift { columns, .. } => columns,
            morale::Effect::Surrender(_) => return Err(Stop::Surrender),
            morale::Effect::BothEngagedWithoutAssault => {
                return Err(Stop::BothEngagedWithoutAssault)
            }
        };
        let column =
            Column::new(basic, ratio_shift + i32::from(morale_shift)).map_err(Stop::Chart)?;
        if column.overrun() {
            return Err(Stop::Overrun);
        }
        // §11.27, p.96 *. No barrage, prior spending or gross-cost DP.
        if column.chart_column() <= 5 {
            [contributions[d].infantry_cp, contributions[d].tank_cp] =
                self.support[d].charge(false, true)?;
        }
        let attack = column.attacker(rolls[a].assault).map_err(Stop::Chart)?;
        let defense = column
            .defender(rolls[d].assault, self.edition)
            .map_err(Stop::Chart)?;
        if !matches!(defense.loss, Loss::Percent(_)) {
            return Err(Stop::DefenderLoss(defense.loss));
        }
        if attack.capture_check || defense.capture_check {
            return Err(Stop::Capture);
        }
        Ok(Audit {
            setup: self.clone(),
            armor,
            rolls,
            contributions,
            actual,
            basic,
            ratio_shift,
            morale_shift,
            column,
            attack,
            defense,
        })
    }
}

impl Support {
    fn raw(&self, tanks: u8, r: Ratings, attacking: bool) -> u32 {
        let (foot, tank) = if attacking {
            (self.offense, r.close_offense)
        } else {
            (self.defense, r.close_defense)
        };
        u32::from(self.toe) * u32::from(foot) + u32::from(tanks) * u32::from(tank)
    }

    // §§11.21–27. Charge each occupant once for the entire segment,
    // including armor withheld or already used in Anti-Armor combat.
    fn charge(&self, attacking: bool, refund: bool) -> Result<[Allowance; 2], Stop> {
        let (action, cost) = if attacking {
            (Action::Assault, 10)
        } else {
            (Action::ExemptMove, if refund { 2 } else { 6 })
        };
        let pay = |cp: Allowance| cp.spend(action, cost).map_err(Stop::Cost);
        Ok([pay(self.infantry_cp)?, pay(self.tank_cp)?])
    }
}

#[cfg(test)]
mod tests;
