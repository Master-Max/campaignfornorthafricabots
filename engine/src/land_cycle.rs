//! Opposed movement rehearsal in Land-only §5.2, turn 3 (October I).
//! Use the full-campaign initiative procedure, no Rommel or German units.
//! Each side has one independent tank battalion counter (one mobile TOE)
//! and one stationary, nonmotorized infantry battalion. These are synthetic
//! positions and strengths, not a scenario deployment. Both have ammunition,
//! no markers and cohesion zero. Ordinary Clear on B, basic
//! CPA, no reserves, detachments, voluntary attacks, training or other assets.
//! §32.11 replaces detailed logistics. Each tank battalion pays two FP once
//! per stage from its side's nearby real Supply Unit (§§32.15–16, 32.23–24).
//! A single stationary defender guards each store. No capture, redistribution,
//! mobile supply or dummy counters. September 1979 item 070 cautions that
//! the abstract rules were untested.
//!
//! The host binds each call to the authenticated side and game. Only View,
//! ReactionView, Action, Feedback and the owner's settled view belong on
//! the seat interface. Counter locations are visible (§§3.61–62 addenda),
//! enemy contents are private. §10.16 start answers accompany the Movement
//! prompt. A complete accepted route returns its entry answers in order,
//! before any Reaction reply. The enemy is stationary throughout that route.
//! Whether an answer should allow revision of a remaining path mid-order,
//! or require a new report after Reaction changes control, remains open.
//! No generic phase acknowledgments. Halt before crossing unresolved work.
//! Compare engine/fixtures/{land-turn,transit,land-costs,opposed-land}.md.

mod column;
mod reaction;
use crate::{
    clock::{Decision, LandClock, Required, Stage, Work},
    initiative::{self, Choice, GermanCombat, Initiative, MapFacts, Rommel},
    protocol::StopView,
    referee::{
        transit::{self, FuelPolicy},
        TankProfile,
    },
    weather::{self, Area, Month, Section, Weather, Week},
    Side::{self, Axis, Commonwealth},
};
use column::Column;
pub use reaction::{ReactionView, SettledView};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SupplyUnit {
    pub hex: String,
    pub ammo: u32,
    pub fuel: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Deployment {
    pub tank: String,
    pub foot: String,
    pub profile: TankProfile,
    pub supply: Option<SupplyUnit>,
    /// A private ordered stream per unit, across stage boundaries.
    pub dice: Vec<[u8; 2]>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Setup {
    pub axis: Deployment,
    pub commonwealth: Deployment,
    pub initiative: Vec<[u8; 2]>,
    pub weather: [Vec<u8>; 3],
}

impl Setup {
    /// Synthetic profiles set the basic CPA and BAR only. No historical
    /// model or detailed vehicle fuel rate is assigned to either battalion.
    pub fn practice() -> Self {
        let unit = |tank: &str, foot: &str| Deployment {
            tank: tank.into(),
            foot: foot.into(),
            profile: TankProfile::Synthetic,
            supply: Some(SupplyUnit {
                hex: foot.into(),
                ammo: 40,
                fuel: 60,
            }),
            // Seven Clear entries reach up to 28 BP. Each of the three
            // stages can therefore require checks in three different bands.
            dice: vec![[1, 1]; 9],
        };
        Self {
            axis: unit("B1219", "B1221"),
            commonwealth: unit("B1225", "B1325"),
            initiative: vec![[5, 3], [4, 1]],
            weather: [vec![1, 1], vec![2, 1], vec![3, 5]],
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SetupError {
    Placement,
    Tank,
    Supply,
    Initiative,
    Weather,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Prompt {
    Order,
    Movement,
    Continue { may_repeat: bool },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Action {
    Order(Choice),
    /// Origin first. The path ends with the unit voluntarily stopping.
    Move(Vec<String>),
    Pass,
    Repeat,
    Finish,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View {
    /// Use this clock revision for every command. The inner movement
    /// revision belongs to this tank and resets at the next stage.
    pub revision: u64,
    pub stage: Stage,
    pub prompt: Prompt,
    pub tank: StopView,
    pub supply: Option<SupplyUnit>,
    pub paid: bool,
    pub friendly_foot: String,
    pub enemy_hexes: [String; 2],
    /// Only at a phasing Movement prompt. Own tank, then stationary foot.
    pub start_control: Option<[ControlAt; 2]>,
    pub weather: Option<Weather>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reject {
    WrongSeat,
    Stale,
    OutsideWindow,
    RepeatBarred,
    Path,
    SupplyOutOfRange,
    InsufficientSupply,
    Transit(transit::Error),
    Referee,
}

/// §10.16 for one visited hex. Slots match the public, sorted enemy_hexes
/// on the original Movement prompt. None means outside potential reach.
/// No class, private roster order or strength calculation is disclosed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ControlAt {
    pub hex: String,
    pub by_counter: [Option<bool>; 2],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Feedback {
    pub tank: StopView,
    pub supply: Option<SupplyUnit>,
    /// One row per accepted phasing entry, excluding the origin. Repeated
    /// visits retain their own rows. Empty for other actions and Reaction.
    pub entry_control: Vec<ControlAt>,
    /// As before, only the destination answer, if any counter could reach.
    pub controlled: Option<bool>,
    /// The adjacent entry has committed. CP, BP and supply are current,
    /// but mobility is still the pre-check value until Reaction is settled.
    /// This is not a report of the opponent's eligibility or decision.
    pub pending_response: bool,
}

/// A host stopping point, not permission to skip Reaction, combat, marker
/// placement or repair. While reaction_check is true, breakdown has not
/// been declared. A missing reaction_actor then means unresolved eligibility.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Boundary {
    Weather(Weather),
    AfterStop {
        reaction_check: bool,
        enemy_control: bool,
        breakdown: bool,
    },
    TurnEnd,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Stop {
    pub dice: Option<[u8; 2]>,
    pub column: Option<u8>,
    pub raw_percent: u8,
    pub controlled: bool,
    pub reaction: bool,
    pub broken: bool,
}

/// Referee only. Opening dice include initiative rerolls. A weather draw is
/// charged on declaration, a breakdown pair only on an actual checked stop.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Audit {
    pub setup: Setup,
    pub holder: Side,
    pub attempts: Vec<Attempt>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Attempt {
    pub actor: Side,
    pub reaction_reply: bool,
    pub revision: u64,
    pub action: Action,
    pub result: Result<Feedback, Reject>,
    pub weather_draw: Option<Vec<u8>>,
    pub stop: Option<Stop>,
    pub clock: LandClock,
    pub boundary: Option<Boundary>,
    pub tanks: [StopView; 2],
    pub supplies: [Option<SupplyUnit>; 2],
}

pub struct LandCycle {
    clock: LandClock,
    initiative: Initiative,
    columns: [Column; 2],
    weather: Option<Weather>,
    may_repeat: bool,
    boundary: Option<Boundary>,
    pending: Option<reaction::Pending>,
    offer_ids: [u64; 2],
    audit: Audit,
}

fn index(side: Side) -> usize {
    usize::from(side == Commonwealth)
}

impl LandCycle {
    pub fn new(setup: Setup) -> Result<Self, SetupError> {
        let axis = Column::new(&setup.axis)?;
        let cw = Column::new(&setup.commonwealth)?;
        // No unresolved contact, initial Reaction or overlapping armies.
        if axis.positions().iter().any(|x| {
            cw.positions()
                .iter()
                .any(|y| x == y || column::adjacent(x, y))
        }) {
            return Err(SetupError::Placement);
        }
        for dice in &setup.weather {
            weather::determine(Month::October, Week::I, dice).map_err(|_| SetupError::Weather)?;
        }
        let mut initiative = Initiative::begin(
            initiative::Scenario::FullCampaign,
            3,
            MapFacts {
                rommel: Rommel::Absent,
                on_map: GermanCombat::None,
                tripoli_tunisia_boxes: GermanCombat::None,
            },
        )
        .map_err(|_| SetupError::Initiative)?;
        for &[a, c] in &setup.initiative {
            initiative.roll(a, c).map_err(|_| SetupError::Initiative)?;
        }
        let initiative::Decision::Holder(holder) = initiative.decision() else {
            return Err(SetupError::Initiative);
        };
        let mut clock = LandClock::default();
        clock.resolve_initiative(0, holder).unwrap();
        let mut cycle = Self {
            clock,
            initiative,
            columns: [axis, cw],
            weather: None,
            may_repeat: false,
            boundary: None,
            pending: None,
            offer_ids: [0; 2],
            audit: Audit {
                setup,
                holder,
                attempts: vec![],
            },
        };
        cycle.advance();
        Ok(cycle)
    }

    pub fn actor(&self) -> Option<Side> {
        if self.boundary.is_some() {
            return None;
        }
        match self.clock.required() {
            Required::ChooseOrder(side) | Required::ChooseCycle(side) => Some(side),
            Required::Host(Work::Movement) => self.clock.phasing(),
            _ => None,
        }
    }

    pub fn view(&self, actor: Side) -> Option<View> {
        if self.actor() != Some(actor) {
            return None;
        }
        let prompt = match self.clock.required() {
            Required::ChooseOrder(_) => Prompt::Order,
            Required::Host(Work::Movement) => Prompt::Movement,
            Required::ChooseCycle(_) => Prompt::Continue {
                may_repeat: self.may_repeat,
            },
            _ => return None,
        };
        let own = &self.columns[index(actor)];
        Some(View {
            revision: self.clock.revision(),
            stage: self.clock.stage()?,
            prompt,
            tank: own.tank(),
            supply: own.supply.clone(),
            paid: own.paid(),
            friendly_foot: own.foot.clone(),
            enemy_hexes: self.enemy_hexes(actor),
            start_control: (prompt == Prompt::Movement).then(|| {
                own.positions().map(|hex| {
                    self.control_at(actor, &hex, crate::contact::Trigger::PhasingSegmentStart)
                })
            }),
            weather: self.weather,
        })
    }

    // §3.62 addendum. Count both counters when stacked. Sorting hides
    // the internal mobile/foot slot order in every seat observation.
    fn enemy_hexes(&self, actor: Side) -> [String; 2] {
        let mut hexes = self.columns[index(actor.other())].positions();
        hexes.sort();
        hexes
    }

    fn control_at(&self, actor: Side, hex: &str, trigger: crate::contact::Trigger) -> ControlAt {
        use crate::contact::{disclosure, Control};
        // §10.11. In this rehearsal the two organized battalions project
        // together when stacked. A lone counter cannot project by itself.
        let projects = self.columns[index(actor.other())].control(hex) == Control::Controlled;
        ControlAt {
            hex: hex.into(),
            by_counter: self
                .enemy_hexes(actor)
                .map(|source| disclosure(trigger, column::adjacent(&source, hex), projects)),
        }
    }

    /// Host only.
    pub fn boundary(&self) -> Option<Boundary> {
        self.boundary
    }
    pub fn audit(&self) -> &Audit {
        &self.audit
    }

    fn forces(&mut self, actor: Side) -> (&mut Column, &Column) {
        let [axis, cw] = &mut self.columns;
        if actor == Axis {
            (axis, cw)
        } else {
            (cw, axis)
        }
    }

    fn stage(&self) -> usize {
        match self.clock.stage().unwrap() {
            Stage::First => 0,
            Stage::Second => 1,
            Stage::Third => 2,
        }
    }

    fn complete(&mut self, work: Work) {
        self.clock
            .complete(self.clock.revision(), work)
            .expect("current Land slot");
    }

    /// Consume only slots vacuous in this fixture. Nothing else can act in a
    /// window after its one mobile unit stops. No close combat is passed over
    /// on a controlled entry and no reserve or convoy is silently moved.
    fn advance(&mut self) {
        use Work::*;
        loop {
            let work = match self.clock.required() {
                Required::Host(work) => work,
                Required::TurnEnd => {
                    self.boundary = Some(Boundary::TurnEnd);
                    return;
                }
                _ => return,
            };
            match work {
                Weather => {
                    let stage = self.stage();
                    let local = weather::determine(
                        Month::October,
                        Week::I,
                        &self.audit.setup.weather[stage],
                    )
                    .unwrap()
                    .at(Area::Ordinary(Section::B))
                    .unwrap();
                    self.weather = Some(local);
                    if local != weather::Weather::Normal {
                        self.boundary = Some(Boundary::Weather(local));
                        return;
                    }
                }
                Movement => {
                    let revision = self.clock.revision();
                    let (own, enemy) = self.forces(self.clock.phasing().unwrap());
                    own.open(revision, enemy);
                    return;
                }
                StageEnd => {
                    // §§6.14–16 and 21.25. Both portions have finished.
                    // Never grant another stage after the third.
                    if self.stage() < 2 {
                        let s = &self.audit.setup;
                        self.columns[0].next_stage(&s.axis);
                        self.columns[1].next_stage(&s.commonwealth);
                    }
                    self.weather = None;
                }
                // All movement breakdown checks already ran at cessation.
                Breakdown => (),
                // No naval, transport, logistics or maintenance assets.
                ConvoySchedule | TacticalShipping | ConvoyArrival | FleetAssignment
                | FleetRepair | TruckConvoy | CommonwealthRail | Towing | Maintenance => (),
                // No designation, optional projects, patrol or voluntary combat.
                Organization
                | ReserveDesignation
                | Position
                | Barrage
                | RetreatBeforeAssault
                | ForceAssignment
                | AntiArmor
                | CloseAssault
                | ReserveRelease
                | PatrolEligibilityAndPatrol => (),
            }
            self.complete(work);
        }
    }

    pub fn submit(
        &mut self,
        actor: Side,
        revision: u64,
        action: Action,
    ) -> Result<Feedback, Reject> {
        self.record(actor, revision, action, false)
    }

    fn record(
        &mut self,
        actor: Side,
        revision: u64,
        action: Action,
        reaction_reply: bool,
    ) -> Result<Feedback, Reject> {
        let before = self.columns[index(actor)].tank().tank;
        let result = if reaction_reply {
            self.execute_response(actor, revision, &action)
        } else {
            self.execute(actor, revision, &action)
        };
        let stop = result.as_ref().ok().copied().flatten();
        let weather_draw = if result.is_ok() && matches!(action, Action::Order(_)) {
            Some(self.audit.setup.weather[self.stage()].clone())
        } else {
            None
        };
        let result = result.map(|_| {
            let own = &self.columns[index(actor)];
            let mut tank = own.tank();
            let pending_response = stop.is_some_and(|s| s.reaction);
            if pending_response {
                tank.tank.mobile = before.mobile;
                tank.tank.broken = before.broken;
            }
            let entry_control = match &action {
                Action::Move(path) if !reaction_reply => path[1..]
                    .iter()
                    .map(|hex| self.control_at(actor, hex, crate::contact::Trigger::PhasingEntry))
                    .collect::<Vec<_>>(),
                _ => Vec::new(),
            };
            let controlled = entry_control
                .last()
                .and_then(|at| at.by_counter.into_iter().flatten().reduce(|a, b| a || b));
            Feedback {
                tank,
                supply: own.supply.clone(),
                entry_control,
                controlled,
                pending_response,
            }
        });
        self.audit.attempts.push(Attempt {
            actor,
            reaction_reply,
            revision,
            action,
            result: result.clone(),
            weather_draw,
            stop,
            clock: self.clock,
            boundary: self.boundary,
            tanks: [self.columns[0].tank(), self.columns[1].tank()],
            supplies: [
                self.columns[0].supply.clone(),
                self.columns[1].supply.clone(),
            ],
        });
        result
    }

    fn execute(
        &mut self,
        actor: Side,
        revision: u64,
        action: &Action,
    ) -> Result<Option<Stop>, Reject> {
        if self.actor() != Some(actor) {
            return Err(Reject::WrongSeat);
        }
        if revision != self.clock.revision() {
            return Err(Reject::Stale);
        }
        match (self.clock.required(), action) {
            (Required::ChooseOrder(_), Action::Order(choice)) => {
                let order = self
                    .initiative
                    .declare(self.stage() as u8 + 1, actor, *choice)
                    .map_err(|_| Reject::OutsideWindow)?;
                let decision = if order.player_a == actor {
                    Decision::First
                } else {
                    Decision::Second
                };
                self.clock.decide(revision, actor, decision).unwrap();
            }
            (Required::Host(Work::Movement), Action::Move(path)) => {
                let (own, enemy) = self.forces(actor);
                let stop = own.commit(path, enemy)?;
                if stop.reaction || stop.controlled || stop.broken {
                    self.boundary = Some(Boundary::AfterStop {
                        reaction_check: stop.reaction,
                        enemy_control: stop.controlled,
                        breakdown: !stop.reaction && stop.broken,
                    });
                    if stop.reaction {
                        self.prepare_reaction(actor, path);
                    }
                } else {
                    self.may_repeat = own.may_repeat(enemy);
                    self.complete(Work::Movement);
                    self.advance();
                }
                return Ok(Some(stop));
            }
            (Required::Host(Work::Movement), Action::Pass) => {
                self.columns[index(actor)].pass(revision);
                self.may_repeat = false;
                self.complete(Work::Movement);
            }
            (Required::ChooseCycle(_), Action::Repeat | Action::Finish) => {
                let decision = if *action == Action::Repeat {
                    if !self.may_repeat {
                        return Err(Reject::RepeatBarred);
                    }
                    Decision::Repeat
                } else {
                    Decision::Finish
                };
                self.clock.decide(revision, actor, decision).unwrap();
            }
            _ => return Err(Reject::OutsideWindow),
        }
        self.advance();
        Ok(None)
    }

    /// Verify the whole recording against a separately retained host count,
    /// including rejected attempts that do not advance the clock.
    pub fn replay_complete(setup: Setup, audit: &Audit, attempts: usize) -> Result<Self, usize> {
        if audit.attempts.len() != attempts {
            return Err(audit.attempts.len().min(attempts) + 1);
        }
        Self::replay(setup, audit)
    }

    /// Recover any valid prefix, including failed attempts, against an
    /// independently retained setup. Zero means the opening differed.
    pub fn replay(setup: Setup, audit: &Audit) -> Result<Self, usize> {
        if setup != audit.setup {
            return Err(0);
        }
        let mut game = Self::new(setup).map_err(|_| 0usize)?;
        if game.audit.holder != audit.holder {
            return Err(0);
        }
        for (i, expected) in audit.attempts.iter().enumerate() {
            let _ = game.record(
                expected.actor,
                expected.revision,
                expected.action.clone(),
                expected.reaction_reply,
            );
            if &game.audit.attempts[i] != expected {
                return Err(i + 1);
            }
        }
        Ok(game)
    }
}

#[cfg(test)]
mod tests;
