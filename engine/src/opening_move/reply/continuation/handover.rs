//! §§64.3–4, 60.31, 48 V.H–M, then exchanged G through the Italian H.2
//! window. See fixtures/opening-handover.md. Host retains the original
//! continuation and independent setup, clock and command streams. Give
//! policies only their authenticated View and Seat. No new local combat,
//! patrol, reserve, draw, resupply or end-of-stage accounting here.
//! A split first departure supports only a quiet repeat and ends at
//! exchanged Italian G, even if both parents later occupy C3821.

pub mod stage;

use super::*;
use crate::setup::tank_command::{Reading, TankCommand};

const WEST: &str = "C3818";
pub const TRACK: [&str; 3] = [FROM, TO, WEST];

/// Host findings over the whole bounded interval. The supplied TankCommand
/// must agree with this exact original reading, even for equal shell sizes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Facts {
    pub reading: Reading,
    /// Complete independently certified §60.31 optional placements at
    /// C3919, in original order, each a separate battalion equivalent.
    pub extras: Vec<Member>,
    /// Existing local forces intact and unchanged except these orders.
    /// No other stacks, sites, mines, control, reaction, contact, ranged
    /// fire or restrictions along TRACK. Normal weather. C3922 still has
    /// its combat stack. No other enemy combat units within two of TRACK.
    pub quiet_patch: bool,
    /// §41.92 only. An unidentified pin is unsupported.
    pub air_pinned: bool,
}

/// §48.M vs §16.21. Only undisputed outcomes. Check the entire stage,
/// including earlier air operations, never just this patch.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Patrol {
    NoCombatAnywhere,
    CommonwealthAntiArmorOrCloseAssault,
    Unresolved,
}

/// Host sign-off at the named window, including all mandatory work,
/// eligibility checks and all other decisions without local effects.
/// For K include the monthly shutdown determination. For H.1 certify
/// other movement complete and VI last. No implicit private order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Clearance {
    Retreat { permitted: bool },
    Convoy,
    Rail,
    Tow,
    Maintain,
    Patrol(Patrol),
    Designate,
    Movement { permitted: bool },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Finish,
    DeclineConvoy,
    DeclineRail,
    DeclineTow,
    DeclineMaintenance,
    DeclinePatrol,
    NoReserves,
    /// One order at H.3.c or H.1. Only the direct continuous track path
    /// between the current hex and the destination is supported.
    Hold,
    MoveTo(&'static str),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Order {
    pub revision: u64,
    pub action: Action,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Command {
    Certified(Step),
    Cleared(u64, Clearance),
    Ordered(Side, Order),
}

/// Host only. Eligibility for another ordinary track move on the
/// unchanged board, conditional on completing the rest of this cycle.
/// This never authorizes a later window or substitutes for its checks.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Finish {
    pub step: Step,
    pub front: &'static str,
    pub hex: &'static str,
    pub enemies: Vec<String>,
    pub eligible: bool,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Italian<'a> {
    pub state: &'a AxisState,
    pub reading: Reading,
    pub foot: foot_supply::View,
    pub air_pinned: bool,
    pub locked: bool,
    pub restriction: Option<Combat>,
}

#[derive(Debug, Eq, PartialEq)]
pub struct View<'a> {
    pub clock: full_clock::View,
    pub counters: Vec<Counter>,
    pub axis: Option<Italian<'a>>,
    pub commonwealth: Option<&'a opening::View>,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Handover<'s> {
    original: Continuation<'s>,
    // Only present when both physical accounts were authenticated before
    // any exchange command. Never attach records to a running handover.
    supplies: Option<Box<stage::Supplies>>,
    facts: Facts,
    clock: FullClock,
    history: Vec<Step>,
    commands: Vec<Command>,
    clearance: Option<Clearance>,
    own: opening::View,
    axis: AxisState,
    foot: foot_supply::View,
    restriction: Option<Combat>,
    finish: Option<Finish>,
}

pub struct Seat<'a, 's> {
    host: &'a mut Handover<'s>,
    clock: &'a mut FullClock,
    actor: Side,
}

impl<'s> Handover<'s> {
    /// Authenticate the live continuation and both original host journals
    /// together, before J (or the repeat H.2). The host binds the game and
    /// supplies the originals independently of any later checkpoint.
    pub fn open_funded(
        retained: &Continuation<'_>,
        replay: &super::Replay<'_, 's>,
        archive: stage::Archive<'_, '_>,
        facts: Facts,
    ) -> Result<Self, Error> {
        Self::from_replay(retained, replay, Some(archive), facts)
    }

    fn from_replay(
        retained: &Continuation<'_>,
        replay: &super::Replay<'_, 's>,
        archive: Option<stage::Archive<'_, '_>>,
        facts: Facts,
    ) -> Result<Self, Error> {
        let original = replay.recover(retained)?;
        let setup = replay.reply.setup;
        let tank = TankCommand::opening(setup, original.reply.start.deployment, facts.reading)
            .map_err(|_| Error::InvalidSetup)?;
        let mut host = Self::open(original, replay.terminal, setup, &tank, facts)?;
        if let Some(records) = archive {
            host.supplies = Some(Box::new(records.verify(&replay.reply)?));
        }
        Ok(host)
    }

    /// Component-only handover. Without physical records it ends at H.2.
    pub fn open(
        original: Continuation<'s>,
        clock: &FullClock,
        setup: &Setup,
        tank: &TankCommand<'_>,
        facts: Facts,
    ) -> Result<Self, Error> {
        let reply = &original.reply;
        let start = reply.start;
        let v = clock.view();
        if original.clock != *clock
            || start.rules.after_patrol != full_clock::AfterPatrol::ExchangeRoles
            || start.rules.reaction != full_clock::Reaction::NonPhasing
            || v.phasing != Some(Commonwealth)
            || !matches!(
                (v.required, v.cycle),
                (Required::Host(Work::TruckConvoy), None)
                    | (Required::Joint(Work::Breakdown), Some(2))
            )
            || !original.own.closed
            || original.restriction.is_some()
        {
            return Err(Error::WrongWindow);
        }
        let verified = TankCommand::opening(setup, start.deployment, facts.reading)
            .map_err(|_| Error::InvalidSetup)?;
        let owner = setup.seat(Axis);
        if tank != &verified
            || !tank.one_retained(&facts.extras)
            || tank
                .view(Axis)
                .map_err(|_| Error::InvalidSetup)?
                .aresca_trucks
                != reply.axis.aresca_trucks
            || facts.extras != reply.facts.extras
            || facts.extras.iter().any(|m| {
                !matches!(owner.find(&m.id), Ok(r)
                if r.front() == Some(m.id.as_str()) && r.arrives == "D"
                && r.placement == Placement::Area("Libya") && r.attached_to.is_none())
            })
            || !facts.quiet_patch
            || facts.air_pinned != reply.facts.pinned
        {
            return Err(Error::Unconfirmed);
        }
        let foot = reply.settled.as_ref().ok_or(Error::InvalidSetup)?.after;
        let mut axis = AxisState {
            roster: reply.axis.roster.clone(),
            truck_recipient: reply.axis.truck_recipient,
            division_trucks: reply.axis.division_trucks,
            aresca_trucks: reply.axis.aresca_trucks,
            occupancy: reply.axis.occupancy.clone(),
        };
        axis.occupancy.hexes.push(occupancy::Hex {
            id: WEST.into(),
            terrain: Terrain::Clear,
            site: AirSite::None,
        });
        let host = Self {
            history: original.history.clone(),
            commands: vec![],
            clock: *clock,
            own: original.own.clone(),
            original,
            supplies: None,
            axis,
            facts,
            foot,
            clearance: None,
            restriction: None,
            finish: None,
        };
        host.location().ok_or(Error::InvalidSetup)?;
        for hex in TRACK {
            host.nearby(hex)?;
        }
        Ok(host)
    }

    pub fn original(&self) -> &Continuation<'s> {
        &self.original
    }
    pub fn history(&self) -> &[Step] {
        &self.history
    }
    pub fn commands(&self) -> &[Command] {
        &self.commands
    }
    pub fn finish(&self) -> Option<&Finish> {
        self.finish.as_ref()
    }

    fn location(&self) -> Option<(usize, &'static str)> {
        let (index, r) = self
            .axis
            .roster
            .iter()
            .enumerate()
            .find(|(_, r)| r.front() == Some(self.foot.front) && r.attached_to.is_none())?;
        let Placement::Hex(hex) = r.placement else {
            return None;
        };
        self.axis
            .occupancy
            .members
            .iter()
            .any(|m| m.id == self.foot.front && m.hex == hex && m.occupant.unit == Unit::Battalion)
            .then_some((index, hex))
    }

    // §8.23 uses physical separation, not path access or control. Count
    // either surviving battalion, including a lone anti-tank battalion.
    fn nearby(&self, hex: &str) -> Result<Vec<String>, Error> {
        let board = CampaignBoard::atlas();
        let mut result = vec![];
        for target in [
            self.own.hex(Parent::Rnf),
            self.own.hex(Parent::Rha),
            Some("C3922"),
        ] {
            let enemy = target.ok_or(Error::InvalidSetup)?;
            if !separated(hex, enemy) {
                return Err(Error::Unconfirmed);
            }
            if board
                .neighbors(hex)
                .map_err(|_| Error::InvalidSetup)?
                .any(|(_, via)| board.adjacent(via.id, enemy) == Ok(true))
            {
                result.push(enemy.to_owned());
            }
        }
        result.sort();
        result.dedup();
        Ok(result)
    }

    pub fn view(&self, clock: &FullClock, actor: Side) -> Option<View<'_>> {
        if *clock != self.clock {
            return None;
        }
        let counters = self
            .axis
            .occupancy
            .members
            .iter()
            .chain(
                self.own
                    .occupancy
                    .members
                    .iter()
                    .filter(|m| m.id == self.own.rnf.front || m.id == self.own.rha.front),
            )
            .map(|m| Counter {
                front: m.id.clone(),
                hex: m.hex.clone(),
            })
            .collect();
        Some(View {
            clock: clock.view(),
            counters,
            axis: (actor == Axis).then_some(Italian {
                state: &self.axis,
                foot: self.foot,
                reading: self.facts.reading,
                air_pinned: self.facts.air_pinned,
                locked: self.original.reply.facts.locked,
                restriction: self.restriction,
            }),
            commonwealth: (actor == Commonwealth).then_some(&self.own),
        })
    }

    fn advance(&mut self, clock: &mut FullClock, step: Step) -> Result<(), Error> {
        if self.clock != *clock {
            return Err(Error::WrongWindow);
        }
        clock
            .apply(step.0, step.1)
            .map_err(|_| Error::WrongWindow)?;
        self.clock = *clock;
        self.history.push(step);
        self.clearance = None;
        Ok(())
    }

    /// Private seals and certified outside work. H.2 preserves the funded
    /// stops and no-draw findings. The Italian H.2 is a terminal boundary.
    pub fn certify(
        &mut self,
        clock: &mut FullClock,
        step: Step,
        complete: bool,
    ) -> Result<(), Error> {
        if !complete {
            return Err(Error::Unconfirmed);
        }
        if clock.view().phasing != Some(Commonwealth)
            || !matches!(
                step.1,
                Input::Seal(
                    _,
                    Work::Breakdown
                        | Work::Position
                        | Work::BarragePlot
                        | Work::ForceAssignment
                        | Work::AntiArmorFire
                ) | Input::Complete(
                    Work::BarrageResolution
                        | Work::AntiArmorLosses
                        | Work::CloseAssault
                        | Work::ReserveRelease
                )
            )
        {
            return Err(Error::WrongWindow);
        }
        self.advance(clock, step)?;
        if step.1 == Input::Complete(Work::CloseAssault) {
            self.restriction = None;
        }
        self.commands.push(Command::Certified(step));
        Ok(())
    }

    pub fn clear(
        &mut self,
        clock: &mut FullClock,
        revision: u64,
        clearance: Clearance,
        complete: bool,
    ) -> Result<(), Error> {
        use Clearance::*;
        if !complete {
            return Err(Error::Unconfirmed);
        }
        if self.clock != *clock || clock.view().revision != revision || self.clearance.is_some() {
            return Err(Error::WrongWindow);
        }
        // Split-opening evidence ends at the exchange. In particular, do
        // not pass a reunited pair on to the joint-only stage accounts.
        if self.original.split() && matches!(clearance, Designate | Movement { .. }) {
            return Err(Error::WrongWindow);
        }
        let work = match clearance {
            Retreat { .. } => Work::RetreatBeforeAssault,
            Convoy => Work::TruckConvoy,
            Rail => Work::CommonwealthRail,
            Tow => Work::Towing,
            Maintain => Work::Maintenance,
            Patrol(_) => Work::PatrolEligibilityAndPatrol,
            Designate => Work::ReserveDesignation,
            Movement { .. } => Work::Movement {
                reacting: Commonwealth,
            },
        };
        if clock.view().required != Required::Host(work) {
            return Err(Error::WrongWindow);
        }
        match clearance {
            Patrol(self::Patrol::Unresolved) => return Err(Error::Unconfirmed),
            Patrol(self::Patrol::NoCombatAnywhere) if self.facts.air_pinned => {
                return Err(Error::Unconfirmed)
            }
            Patrol(self::Patrol::CommonwealthAntiArmorOrCloseAssault) => {
                self.advance(clock, (revision, Input::Complete(work)))?
            }
            _ => self.clearance = Some(clearance),
        }
        self.commands.push(Command::Cleared(revision, clearance));
        Ok(())
    }

    pub fn seat<'a>(&'a mut self, clock: &'a mut FullClock, actor: Side) -> Option<Seat<'a, 's>> {
        if self.clock != *clock
            || clock.view().actor() != Some(actor)
            || (self.clearance.is_none()
                && clock.view().required != Required::ChooseCycle(Commonwealth))
        {
            return None;
        }
        Some(Seat {
            host: self,
            clock,
            actor,
        })
    }

    // §§8.31–34, 8.37 note 8, 9.33, 13.21–28, 41.92. Entry by
    // foot costs one CP, without motorized passage, BP or a new issue.
    fn movement(
        &self,
        action: Action,
    ) -> Option<(usize, &'static str, foot_supply::View, occupancy::View)> {
        let (index, origin) = self.location()?;
        let (retreat, permitted) = match self.clearance? {
            Clearance::Retreat { permitted } => (true, permitted),
            Clearance::Movement { permitted } => (false, permitted),
            _ => return None,
        };
        if action == Action::Hold {
            return Some((index, origin, self.foot, self.axis.occupancy.clone()));
        }
        let Action::MoveTo(stop) = action else {
            return None;
        };
        if self.original.split()
            || !permitted
            || self.original.reply.facts.locked
            || retreat && self.facts.air_pinned
        {
            return None;
        }
        let (foot, board) = project(
            self.foot,
            &self.axis.occupancy,
            origin,
            stop,
            retreat,
            self.facts.air_pinned,
        )?;
        Some((index, stop, foot, board))
    }

    fn act(&mut self, clock: &mut FullClock, actor: Side, order: Order) -> Result<(), Reject> {
        if self.clock != *clock
            || clock.view().actor() != Some(actor)
            || order.revision != clock.view().revision
        {
            return Err(Reject);
        }
        use self::Action::*;
        use Clearance::*;
        let mut moved = None;
        let mut finish = None;
        let mut restriction = self.restriction;
        let input = match (self.clearance, order.action) {
            (None, Finish) if clock.view().required == Required::ChooseCycle(Commonwealth) => {
                Input::Decide(Commonwealth, full_clock::Decision::Finish)
            }
            (Some(Convoy), DeclineConvoy) => Input::Complete(Work::TruckConvoy),
            (Some(Rail), DeclineRail) => Input::Complete(Work::CommonwealthRail),
            (Some(Tow), DeclineTow) => Input::Complete(Work::Towing),
            (Some(Maintain), DeclineMaintenance) => Input::Complete(Work::Maintenance),
            (Some(Patrol(self::Patrol::NoCombatAnywhere)), DeclinePatrol) => {
                Input::Complete(Work::PatrolEligibilityAndPatrol)
            }
            (Some(Designate), NoReserves) => Input::Complete(Work::ReserveDesignation),
            (Some(Retreat { .. } | Movement { .. }), Hold | MoveTo(_)) => {
                let (idx, hex, foot, board) = self.movement(order.action).ok_or(Reject)?;
                let input = if let Some(Movement { permitted }) = self.clearance {
                    let input = Input::Complete(Work::Movement {
                        reacting: Commonwealth,
                    });
                    let enemies = self.nearby(hex).map_err(|_| Reject)?;
                    let eligible = !enemies.is_empty()
                        && permitted
                        && !self.original.reply.facts.locked
                        && TRACK.iter().any(|&next| {
                            project(foot, &board, hex, next, false, self.facts.air_pinned).is_some()
                        });
                    finish = Some(self::Finish {
                        step: (order.revision, input),
                        front: foot.front,
                        hex,
                        enemies,
                        eligible,
                    });
                    input
                } else {
                    restriction = (order.action != Hold).then_some(Combat {
                        may_fire_anti_armor: false,
                        may_withhold_from_anti_armor_effects: false,
                        offensive_rating: 0,
                        defensive_rating: 0,
                        include_in_loss_base: true,
                    });
                    Input::Complete(Work::RetreatBeforeAssault)
                };
                moved = Some((idx, hex, foot, board));
                input
            }
            _ => return Err(Reject),
        };
        self.advance(clock, (order.revision, input))
            .map_err(|_| Reject)?;
        if let Some((index, hex, foot, board)) = moved {
            self.axis.roster[index].placement = Placement::Hex(hex);
            self.axis.occupancy = board;
            self.foot = foot;
        }
        self.restriction = restriction;
        self.finish = finish;
        self.commands.push(Command::Ordered(actor, order));
        Ok(())
    }
}

// §§8.23, 9.31–33. Check each paid entry, then validate the continuous
// order. An intermediate friendly stack need not have room for a stop.
fn project(
    mut foot: foot_supply::View,
    board: &occupancy::View,
    origin: &'static str,
    stop: &'static str,
    retreat: bool,
    pinned: bool,
) -> Option<(foot_supply::View, occupancy::View)> {
    let entries = path(origin, stop)?;
    for _ in &entries {
        foot = charge(foot, retreat, pinned)?;
    }
    let mut after = board.clone();
    relocate(&mut after, foot.front, origin, &entries)?;
    Some((foot, after))
}

fn path(from: &'static str, to: &'static str) -> Option<Vec<&'static str>> {
    let entries = match (from, to) {
        (FROM, TO) | (TO, WEST) | (WEST, TO) | (TO, FROM) => vec![to],
        (FROM, WEST) | (WEST, FROM) => vec![TO, to],
        _ => return None,
    };
    let atlas = Geography::atlas();
    let mut prev = from;
    for &hex in &entries {
        if !halfaya::supported(prev)
            || !halfaya::supported(hex)
            || !matches!(atlas.side(prev,hex), Ok(Features::Assessed(s))
                if !s.uncertain && s.high_side.is_none() && s.marks == ["track"])
        {
            return None;
        }
        prev = hex;
    }
    Some(entries)
}

fn charge(mut foot: foot_supply::View, retreat: bool, pinned: bool) -> Option<foot_supply::View> {
    if !retreat {
        let next = foot.project_own_move(2).ok()?;
        return (!pinned
            || next.allowance.spent_half_cp() <= 2 * u32::from(next.allowance.basic_cp() / 2))
        .then_some(next);
    }
    if pinned || !foot.mobile() || foot.capped_at_cpa() && foot.allowance.remaining_half_cp() < 2 {
        return None;
    }
    foot.allowance = foot.allowance.spend(Spend::ExemptMove, 2).ok()?;
    Some(foot)
}

fn relocate(board: &mut occupancy::View, front: &str, origin: &str, path: &[&str]) -> Option<()> {
    board
        .check(&occupancy::Order {
            expected_revision: board.revision,
            members: vec![front.into()],
            origin: origin.into(),
            entries: path
                .iter()
                .map(|&hex| occupancy::Entry {
                    hex: hex.into(),
                    route: Route::NoClaim,
                })
                .collect(),
        })
        .ok()?;
    let member = board.members.iter_mut().find(|m| m.id == front)?;
    member.hex = path.last()?.to_string();
    member.occupant.position = Position::OnRoute;
    board.revision = board.revision.checked_add(1)?;
    Some(())
}

impl Seat<'_, '_> {
    pub fn view(&self) -> View<'_> {
        self.host
            .view(self.clock, self.actor)
            .expect("exclusive authenticated seat")
    }

    /// Owner-only projection for this one H.3.c or H.1.
    pub fn can_move_to(&self, hex: &'static str) -> bool {
        self.actor == Axis && self.host.movement(Action::MoveTo(hex)).is_some()
    }

    pub fn submit(&mut self, order: Order) -> Result<(), Reject> {
        self.host.act(self.clock, self.actor, order)
    }
}

/// Retain independent inputs, including the continuation's terminal
/// clock, original seals, decisions, reading and all host endorsements.
/// A clock match alone cannot authenticate partial joint windows.
pub struct Replay<'a, 's> {
    pub continuation: super::Replay<'a, 's>,
    pub facts: &'a Facts,
    pub commands: &'a [Command],
    pub terminal: &'a FullClock,
}

impl<'s> Replay<'_, 's> {
    /// Recover a component handover opened without physical accounts.
    /// A funded handover must use recover_funded, even mid-window.
    pub fn recover(&self, retained: &Handover<'_>) -> Result<Handover<'s>, Error> {
        self.rebuild(retained, None)
    }

    /// Revalidate the original journals against the retained binding,
    /// including silent owner decisions and the exact order of seals.
    pub fn recover_funded(
        &self,
        retained: &Handover<'_>,
        archive: stage::Archive<'_, '_>,
    ) -> Result<Handover<'s>, Error> {
        self.rebuild(retained, Some(archive))
    }

    fn rebuild(
        &self,
        retained: &Handover<'_>,
        archive: Option<stage::Archive<'_, '_>>,
    ) -> Result<Handover<'s>, Error> {
        let mut host = Handover::from_replay(
            &retained.original,
            &self.continuation,
            archive,
            self.facts.clone(),
        )?;
        let mut clock = *self.continuation.terminal;
        let mismatch = Error::ReplayMismatch;
        for &command in self.commands {
            match command {
                Command::Certified(step) => host.certify(&mut clock, step, true)?,
                Command::Cleared(rev, c) => host.clear(&mut clock, rev, c, true)?,
                Command::Ordered(actor, order) => host
                    .seat(&mut clock, actor)
                    .ok_or(mismatch)?
                    .submit(order)
                    .map_err(|_| mismatch)?,
            }
        }
        if clock != *self.terminal || host != *retained {
            return Err(mismatch);
        }
        Ok(host)
    }
}

#[cfg(test)]
mod tests;
