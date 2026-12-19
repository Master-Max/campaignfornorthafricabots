//! One Land-only §5.2 Close Assault, the sole attack remaining in this slot.
//! The trusted host certifies two independent, ordinary, unpinned foot
//! battalions committing all surviving TOE (§§9.26–28, 15.1–2, p.96).
//! No armor, guns, parenthesized ratings, prior markers, special units,
//! weather, reserves, fortifications or other combatants on the Clear patch.
//! Each battalion alone projects no ZOC (§10.11). No external control,
//! stacking, capture of supplies or other interventions along the paths.
//! Host checks OA, prior steps, commitments, nearest dump/city direction
//! and least resistance. September 070 cautions that §32 was untested.
//!
//! Arrays are Axis then Commonwealth. Authenticate sides and bind clock
//! revisions to a game and turn. Only the defender gets Seat, View and
//! Order. After settlement send each owner only their own SettledView
//! (§§3.61–62 addenda). Keep host input, stops and audit private.
//! Record the dice once, including on an unresolved result. Never reroll
//! a stop. Dropping a window without successful settlement commits nothing.

use crate::{
    allowance::{self, Action, Allowance},
    assault_chart::{self as chart, Column, Edition, Loss},
    clock::{LandClock, Required, Stage, Work},
    land_cycle::SupplyUnit,
    morale,
    protocol::MAX_ID_BYTES,
    retreat::Marker,
    route::Board,
    Side,
};

/// Allowance tracks CP and excess DP. Its public API has no loss debit.
/// Keep §15.87 DP alongside it, including on subsequent assaults. Always
/// use this ledger's cohesion, including for disorganization and RP caps.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ledger {
    cp: Allowance,
    loss_dp: i64,
}

impl From<Allowance> for Ledger {
    fn from(cp: Allowance) -> Self {
        Self { cp, loss_dp: 0 }
    }
}

impl Ledger {
    /// §§6.21–22, 15.87. Record the side's loss penalty once per
    /// participating unit, preserving any CP charges and excess DP.
    pub(crate) fn record_assault_dp(&mut self, dp: u8) {
        self.loss_dp += i64::from(dp);
    }

    pub fn spent_half_cp(self) -> u32 {
        self.cp.spent_half_cp()
    }
    pub fn basic_cp(self) -> u16 {
        self.cp.basic_cp()
    }
    pub fn stage(self) -> u32 {
        self.cp.stage()
    }
    pub fn cohesion(self) -> i64 {
        self.cp.cohesion() - self.loss_dp
    }

    pub fn spend(self, action: Action, half_cp: u32) -> Result<Self, allowance::Error> {
        if self.cohesion() <= -26 {
            return Err(allowance::Error::Disorganized);
        }
        Ok(Self {
            cp: self.cp.spend(action, half_cp)?,
            ..self
        })
    }

    fn victory(&mut self) {
        if self.loss_dp >= 3 {
            self.loss_dp -= 3;
        } else {
            self.cp = self.cp.record_assault_victory();
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Force {
    pub id: String,
    pub hex: String,
    pub toe: u8,
    pub maximum: u8,
    pub offense: u8,
    pub defense: u8,
    pub basic_morale: i8,
    pub ledger: Ledger,
    pub marker: Marker,
    /// Sole real friendly §32 source, already debited for any prior fire.
    pub supply: Option<SupplyUnit>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rolls {
    pub morale: [u8; 2],
    pub assault: [u8; 2],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Prior {
    None,
    /// Both hexes have already paid 5 and 3 CP respectively for barrage.
    BothFired,
    /// Phasing hex received barrage, both already paid 3 CP.
    DefenderFired,
}

pub struct Input<'a> {
    pub eligible: bool,
    pub prior: Prior,
    pub edition: Edition,
    pub rolls: [Rolls; 2],
    /// §32.16 paths including origin and source.
    pub traces: [&'a [&'a str]; 2],
    /// Host-certified §15.82 corridor, destinations only. Supply enough
    /// steps for full withdrawal. Only the required prefix is offered.
    pub withdrawal: &'a [&'a str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stop {
    WrongWindow,
    UnsupportedForce,
    PriorCost,
    Supply,
    Trace,
    InsufficientAmmo,
    Cost(allowance::Error),
    Surrender,
    /// §17.25 cancels the assault and leaves both sides Engaged. The
    /// pre-morale CP/DP (§6.22) and instant-of-combat ammo (§32.21–22)
    /// treatment on cancellation remains unresolved. Commit nothing yet.
    BothEngagedWithoutAssault,
    Morale(morale::Error),
    SmallStrengthConflict,
    Chart(chart::Error),
    Overrun,
    DefenderLoss(Loss),
    Capture,
    RefundConflict,
    RetreatPath,
    Pending,
    EngagementConflict,
    Elimination,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View {
    pub revision: u64,
    pub own: Force,
    pub base_percent: u8,
    pub minimum: u8,
    pub corridor: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Order {
    pub revision: u64,
    /// Zero stays, otherwise take this many steps along the offered corridor.
    pub steps: u8,
}

pub struct Seat<'a> {
    view: View,
    choice: &'a mut Option<u8>,
}

impl Seat<'_> {
    pub fn view(&self) -> &View {
        &self.view
    }
    pub fn submit(&mut self, order: Order) -> bool {
        if self.choice.is_some()
            || self.view.revision != order.revision
            || order.steps > self.view.minimum
        {
            return false;
        }
        *self.choice = Some(order.steps);
        true
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Casualties {
    pub percent: u8,
    pub raw: u32,
    pub toe: u8,
    pub dp: u8,
}

/// Host audit. Never pass this or its side selector to a player.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Settlement {
    pub column: Column,
    pub losses: [Casualties; 2],
    pub withdrawn: u8,
    pub victory_rp: u8,
    owners: [Force; 2],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SettledView {
    pub own: Force,
}

impl SettledView {
    /// Includes excess CP, casualty DP and any victory recovery.
    pub fn cohesion(&self) -> i64 {
        self.own.ledger.cohesion()
    }
}

impl Settlement {
    pub fn settled_view(&self, authenticated: Side) -> SettledView {
        SettledView {
            own: self.owners[usize::from(authenticated == Side::Commonwealth)].clone(),
        }
    }
}

pub struct Assault<'a> {
    clock: &'a mut LandClock,
    live: &'a mut [Force; 2],
    staged: [Force; 2],
    attacker: usize,
    column: Column,
    attack: chart::Attacker,
    defense_percent: u8,
    corridor: Vec<String>,
    choice: Option<u8>,
}

impl Force {
    fn raw(&self, attacking: bool) -> u32 {
        u32::from(self.toe)
            * u32::from(if attacking {
                self.offense
            } else {
                self.defense
            })
    }

    fn reserve(
        &mut self,
        enemy: &Self,
        attacking: bool,
        trace: &[&str],
        prior: Prior,
    ) -> Result<(), Stop> {
        if self.id.trim().is_empty()
            || self.id.len() > MAX_ID_BYTES
            || self.toe == 0
            || self.toe > self.maximum
            || u16::from(self.toe) * 2 < u16::from(self.maximum)
            || self.offense == 0
            || self.defense == 0
            || self.marker != Marker::None
            || self.ledger.basic_cp() > 10
        {
            return Err(Stop::UnsupportedForce);
        }
        // §§32.13–16, 32.21–22. Clear costs two CP for foot as well as
        // motorized (§8.37 p.70). Half-CP trace budget = whole basic CPA.
        let source = self.supply.as_mut().ok_or(Stop::InsufficientAmmo)?;
        if source.ammo > 40 || source.fuel > 60 || source.hex == enemy.hex {
            return Err(Stop::Supply);
        }
        if trace.first().copied() != Some(&self.hex)
            || trace.last().copied() != Some(&source.hex)
            || trace.contains(&enemy.hex.as_str())
        {
            return Err(Stop::Trace);
        }
        let mut budget = self.ledger.basic_cp();
        for step in trace.windows(2) {
            let cost = Board::route_patch()
                .edge_cost(step[0], step[1])
                .ok_or(Stop::Trace)?;
            budget = budget.checked_sub(cost).ok_or(Stop::Trace)?;
        }
        source.ammo = source
            .ammo
            .checked_sub(if attacking { 2 } else { 1 })
            .ok_or(Stop::InsufficientAmmo)?;
        if source.ammo == 0 && source.fuel == 0 {
            self.supply = None;
        }

        // §§6.22, 11.21–26. Charge only the remaining segment cost.
        let paid = match prior {
            Prior::None => 0,
            Prior::BothFired if attacking => 10,
            _ => 6,
        };
        if self.ledger.spent_half_cp() < paid {
            return Err(Stop::PriorCost);
        }
        let due = if attacking { 10 } else { 6 } - paid;
        if due != 0 {
            let action = match (attacking, paid) {
                (false, _) => Action::ExemptMove,
                (true, 0) => Action::Assault,
                // Same own-portion cap on a top-up as on a full assault.
                (true, _) => Action::OwnVoluntaryMove,
            };
            self.ledger = self.ledger.spend(action, due).map_err(Stop::Cost)?;
        }
        if self.ledger.cohesion() <= -17 {
            return Err(Stop::Surrender);
        }
        Ok(())
    }

    fn check(&self, enemy: &Self, dice: [u8; 2]) -> morale::Check {
        morale::Check {
            basic: self.basic_morale,
            cohesion: self.ledger.cohesion() as i32,
            dice,
            strengths: Some(morale::Strengths {
                enemy_raw_offensive_assault: enemy.raw(true),
                friendly_raw_defense: self.raw(false),
            }),
        }
    }

    fn casualties(&mut self, attacking: bool, percent: u8) -> Result<Casualties, Stop> {
        // §15.83c–d rounds raw loss first, then removes enough whole TOE.
        let product = self.raw(attacking) * u32::from(percent);
        let raw = if attacking {
            product.div_ceil(100)
        } else {
            product / 100
        };
        let rating = if attacking {
            self.offense
        } else {
            self.defense
        };
        let toe = raw.div_ceil(u32::from(rating)) as u8;
        if toe >= self.toe {
            return Err(Stop::Elimination);
        }
        // §§6.21, 15.87. One unit per side, all TOE committed.
        let dp = if u32::from(toe) * 10 >= u32::from(self.toe) * 3 {
            3
        } else {
            0
        };
        self.ledger.record_assault_dp(dp);
        self.toe -= toe;
        Ok(Casualties {
            percent,
            raw,
            toe,
            dp,
        })
    }
}

// §§11.31–35, 15.26–28, 15.51–53. Equal organizational size.
// September 034 refers to the worked §11.35 division by ten.
fn differential(a: u32, d: u32, morale_shift: i8) -> Result<Column, Stop> {
    let basic = if a.max(d) < 10 {
        if a.min(d) < 5 {
            return Err(Stop::SmallStrengthConflict);
        }
        a as i32 - d as i32
    } else {
        ((a + 5) / 10) as i32 - ((d + 5) / 10) as i32
    };
    let ratio = if a >= 2 * d {
        2
    } else if d >= 2 * a {
        -2
    } else {
        0
    };
    Column::new(basic, ratio + i32::from(morale_shift)).map_err(Stop::Chart)
}

impl<'a> Assault<'a> {
    pub fn open(
        clock: &'a mut LandClock,
        live: &'a mut [Force; 2],
        input: Input<'_>,
    ) -> Result<Self, Stop> {
        if clock.required() != Required::Host(Work::CloseAssault) {
            return Err(Stop::WrongWindow);
        }
        let a = usize::from(clock.phasing().ok_or(Stop::WrongWindow)? == Side::Commonwealth);
        let d = 1 - a;
        let stage = match clock.stage() {
            Some(Stage::First) => 1,
            Some(Stage::Second) => 2,
            Some(Stage::Third) => 0,
            None => return Err(Stop::WrongWindow),
        };
        let ordinal = live[a].ledger.stage();
        let board = Board::route_patch();
        if !input.eligible
            || ordinal == 0
            || ordinal % 3 != stage
            || ordinal != live[d].ledger.stage()
            || live[a].id == live[d].id
            || board.edge_cost(&live[a].hex, &live[d].hex).is_none()
        {
            return Err(Stop::UnsupportedForce);
        }
        if let (Some(x), Some(y)) = (&live[a].supply, &live[d].supply) {
            if x.hex == y.hex {
                return Err(Stop::Supply);
            }
        }
        let mut staged = live.clone();
        for i in [a, d] {
            staged[i].reserve(&live[1 - i], i == a, input.traces[i], input.prior)?;
        }
        let shift = match morale::resolve(
            staged[a].check(&staged[d], input.rolls[a].morale),
            staged[d].check(&staged[a], input.rolls[d].morale),
            None,
        )
        .map_err(Stop::Morale)?
        {
            morale::Effect::Shift { columns, .. } => columns,
            morale::Effect::Surrender(_) => return Err(Stop::Surrender),
            morale::Effect::BothEngagedWithoutAssault => {
                return Err(Stop::BothEngagedWithoutAssault)
            }
        };
        let column = differential(staged[a].raw(true), staged[d].raw(false), shift)?;
        if column.overrun() {
            return Err(Stop::Overrun);
        }
        // §6.3 p.96 * qualifies §11.27. Both supported barrage cases
        // retain the original 3 CP. With no barrage the 2 CP refund's
        // timing remains disputed if gross defense already caused DP.
        if column.chart_column() <= 5 && input.prior == Prior::None {
            if staged[d].ledger.cohesion() != live[d].ledger.cohesion() {
                return Err(Stop::RefundConflict);
            }
            staged[d].ledger = live[d]
                .ledger
                .spend(Action::ExemptMove, 2)
                .map_err(Stop::Cost)?;
        }
        let attack = column
            .attacker(input.rolls[a].assault)
            .map_err(Stop::Chart)?;
        let defense = column
            .defender(input.rolls[d].assault, input.edition)
            .map_err(Stop::Chart)?;
        let Loss::Percent(defense_percent) = defense.loss else {
            return Err(Stop::DefenderLoss(defense.loss));
        };
        if attack.capture_check || defense.capture_check {
            return Err(Stop::Capture);
        }
        let minimum = usize::from(defense.minimum_retreat.unwrap_or(0));
        let route = input.withdrawal.get(..minimum).ok_or(Stop::RetreatPath)?;
        let mut from = live[d].hex.as_str();
        for (i, &to) in route.iter().enumerate() {
            // Non-overrun CRT has only 1–2 hex results. Reject any step
            // back to the origin, onto the enemy, or still adjacent to it.
            // This bounds the corridor to unequivocal withdrawals (§15.82).
            if board.edge_cost(from, to).is_none()
                || to == live[d].hex
                || to == live[a].hex
                || board.edge_cost(&live[a].hex, to).is_some()
                || route[..i].contains(&to)
                || live[a].supply.as_ref().is_some_and(|s| s.hex == to)
            {
                return Err(Stop::RetreatPath);
            }
            from = to;
        }
        let corridor = route.iter().map(|s| s.to_string()).collect();
        Ok(Self {
            clock,
            live,
            staged,
            attacker: a,
            column,
            attack,
            defense_percent,
            corridor,
            choice: (minimum == 0).then_some(0),
        })
    }

    /// Only the pending defender receives a capability to order withdrawal.
    pub fn seat(&mut self, side: Side) -> Option<Seat<'_>> {
        if self.choice.is_some() || self.clock.phasing() != Some(side.other()) {
            return None;
        }
        Some(Seat {
            view: View {
                revision: self.clock.revision(),
                own: self.staged[1 - self.attacker].clone(),
                base_percent: self.defense_percent,
                minimum: self.corridor.len() as u8,
                corridor: self.corridor.clone(),
            },
            choice: &mut self.choice,
        })
    }

    pub fn settle(mut self) -> Result<Settlement, Stop> {
        let steps = self.choice.ok_or(Stop::Pending)?;
        let a = self.attacker;
        let d = 1 - a;
        let missed = self.corridor.len() as u8 - steps;
        // §15.74 suppresses ENG on a Retreat result. The p.99 note
        // instead asks whether the defender actually moved.
        if missed > 0 && steps == 0 && self.attack.engaged_if_no_retreat {
            return Err(Stop::EngagementConflict);
        }
        let attacker_loss = self.staged[a].casualties(true, self.attack.loss_percent)?;
        let defender_loss = self.staged[d].casualties(false, self.defense_percent + 10 * missed)?;
        let mut losses = [attacker_loss; 2];
        losses[d] = defender_loss;
        if steps == 0 {
            let marker = if self.attack.engaged_if_no_retreat {
                Marker::Engaged
            } else {
                Marker::Contact
            };
            for f in &mut self.staged {
                f.marker = marker;
            }
        } else {
            // §§8.12, 8.64, 15.82. Involuntary movement, not §13 or a
            // Movement Segment. No Break Off surcharge. No automatic advance
            // (§10.24). Clear costs 2 CP per entry (§8.37).
            for hex in self.corridor.into_iter().take(usize::from(steps)) {
                let defender = &mut self.staged[d];
                defender.ledger = defender
                    .ledger
                    .spend(Action::ExemptMove, 4)
                    .map_err(Stop::Cost)?;
                defender.hex = hex;
            }
            self.staged[a].ledger.victory();
        }
        self.clock
            .complete(self.clock.revision(), Work::CloseAssault)
            .map_err(|_| Stop::WrongWindow)?;
        *self.live = self.staged;
        Ok(Settlement {
            column: self.column,
            losses,
            withdrawn: steps,
            victory_rp: if steps == 0 { 0 } else { 3 },
            owners: self.live.clone(),
        })
    }
}

#[cfg(test)]
mod tests;
