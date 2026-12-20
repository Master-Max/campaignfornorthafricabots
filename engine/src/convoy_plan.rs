//! §§64.2–3, 60.37. Before the full campaign, book the two remaining
//! September weeks in date order. Each gets one §56.21 die. GT1 III.A
//! already has its next-turn plan. GT2 III.A resumes ordinary scheduling.
//! Sealing GT1 before revealing GT2 capacity is a bookkeeping choice.
//! No proration, optional September 107 rearrangement or capacity carry.
//!
//! §56.22 supplies only. No earlier §20.63 replacement orders are assumed.
//! Those would take priority under §20.64. Scheduled arrivals bypass the
//! convoy (§56.24). Never debit §60.34 or credit an African dump here.
//! A stage designation (September 106) does not decide landing at §41.65G
//! (September 084) vs §48 V.D. Capture cancellation, bombing, other port
//! traffic, changed efficiency, discharge and use are downstream work.
//!
//! The host binds the §2.3 role and game externally. Keep the planner,
//! dice, journal and schedule handoffs private. Give the owner only Seat.

pub mod receipt;

use crate::{
    calendar::{CampaignDate, Month, Week},
    full_clock::{ClockError, FullClock, Input, Required, Stage, Work},
    ports::{Port, PortStage, Supplies},
    Side,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Interval {
    /// Chart §55.3, p. 110.
    OperationsStage,
    /// Also enforce §55.16's cumulative receipt limit for the Game-Turn.
    GameTurn,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tobruk {
    /// §60.7's level 7 exceeds the listed peak 5. Do not infer a rate.
    Unresolved,
    /// §55.3 dagger and §55.25 instead reduce the listed peak by three.
    ChartLessBlockage,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rulings {
    pub interval: Interval,
    pub tobruk: Tobruk,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Route {
    pub lane: &'static str,
    pub port: Port,
    /// Applies to the designated interval at unchanged opening efficiency.
    pub tons: Option<u32>,
}

impl Rulings {
    // §§56.11–15, 56.18 (p. 72) and 60.37. Origin is fixed by lane.
    // Name the port without resolving §60.31's conflicting Benghazi hex.
    fn routes(self) -> [Route; 3] {
        [
            ("2", Port::Tripoli),
            ("3", Port::Benghazi),
            ("6", Port::Tobruk),
        ]
        .map(|(lane, port)| {
            let peak = port.listed().peak;
            let efficiency = match (port, self.tobruk) {
                (Port::Tobruk, Tobruk::Unresolved) => None,
                (Port::Tobruk, Tobruk::ChartLessBlockage) => Some(peak - 3),
                _ => Some(peak),
            };
            Route {
                lane,
                port,
                tons: efficiency.map(|n| {
                    PortStage::new(port, n)
                        .expect("opening efficiency within chart")
                        .effective_tons()
                }),
            }
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Capacity {
    pub due: CampaignDate,
    pub level: &'static str,
    pub tons: u32,
}

/// One §56.12 convoy per lane for the entire week. The three cargoes are
/// designations for stages 1, 2, 3 respectively. Zero skips that stage.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Convoy {
    pub lane: String,
    pub port: Port,
    pub stages: [Supplies; 3],
}

impl Convoy {
    pub fn cargo(&self, stage: Stage) -> Supplies {
        self.stages[match stage {
            Stage::First => 0,
            Stage::Second => 1,
            Stage::Third => 2,
        }]
    }

    pub fn ton_24ths(&self) -> u64 {
        self.stages.map(Supplies::ton_24ths).into_iter().sum()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Order {
    /// Also serves as a unique decision token within this opening.
    pub due: CampaignDate,
    pub convoys: Vec<Convoy>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Plan {
    pub capacity: Capacity,
    pub convoys: Vec<Convoy>,
    /// Unshipped when sealed. Cannot be allocated again.
    pub unused_24ths: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    WrongDate,
    InvalidDie,
    AlreadyRolled,
    MissingRoll,
    Closed,
    InvalidConvoyCount,
    InvalidRoute,
    DuplicateLane,
    UnresolvedPort,
    Water,
    EmptyConvoy,
    PortLimit,
    ShippingLimit,
    ReplayMismatch,
    Incomplete,
    WrongWindow,
    Clock(ClockError),
}

impl Capacity {
    fn commit(self, rules: Rulings, order: Order) -> Result<Plan, Error> {
        if order.due != self.due {
            return Err(Error::WrongDate);
        }
        let routes = rules.routes();
        if !(1..=routes.len()).contains(&order.convoys.len()) {
            return Err(Error::InvalidConvoyCount);
        }
        let mut unused = u64::from(self.tons) * 24;
        for (i, convoy) in order.convoys.iter().enumerate() {
            let route = routes
                .iter()
                .find(|r| r.lane == convoy.lane && r.port == convoy.port)
                .ok_or(Error::InvalidRoute)?;
            if order.convoys[..i].iter().any(|c| c.lane == convoy.lane) {
                return Err(Error::DuplicateLane);
            }
            let limit = u64::from(route.tons.ok_or(Error::UnresolvedPort)?) * 24;
            if convoy.stages.iter().any(|cargo| cargo.water != 0) {
                return Err(Error::Water);
            }
            let total = convoy.ton_24ths();
            if total == 0 {
                return Err(Error::EmptyConvoy);
            }
            if convoy.stages.iter().any(|cargo| cargo.ton_24ths() > limit)
                || (rules.interval == Interval::GameTurn && total > limit)
            {
                return Err(Error::PortLimit);
            }
            unused = unused.checked_sub(total).ok_or(Error::ShippingLimit)?;
        }
        Ok(Plan {
            capacity: self,
            convoys: order.convoys,
            unused_24ths: unused,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Principal {
    Logistics(Side),
    Other,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct View<'a> {
    pub interval: Interval,
    pub routes: [Route; 3],
    pub pending: Option<Capacity>,
    pub committed: &'a [Plan],
}

pub struct Seat<'a>(&'a mut OpeningConvoys);

impl Seat<'_> {
    pub fn view(&self) -> View<'_> {
        View {
            interval: self.0.rules.interval,
            routes: self.0.rules.routes(),
            pending: self.0.pending,
            committed: &self.0.plans,
        }
    }

    pub fn submit(&mut self, order: Order) -> Result<(), Error> {
        let state = &mut *self.0;
        let capacity = state.pending.ok_or(Error::MissingRoll)?;
        let plan = capacity.commit(state.rules, order)?;
        state.journal.push(Record::Commit(plan.clone()));
        state.plans.push(plan);
        state.pending = None;
        Ok(())
    }
}

/// Only the Axis Logistics seat can produce a Commit. Retain the rulings
/// and terminal record count independently, as well as the clock's inputs.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Record {
    Roll { die: u8, capacity: Capacity },
    Commit(Plan),
}

pub struct OpeningConvoys {
    rules: Rulings,
    plans: Vec<Plan>,
    pending: Option<Capacity>,
    journal: Vec<Record>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Schedule<'a> {
    Preplanned {
        current: &'a Plan,
        next: &'a Plan,
    },
    Ordinary {
        current: &'a Plan,
        plan_for: CampaignDate,
    },
}

impl OpeningConvoys {
    pub fn new(rules: Rulings) -> Self {
        Self {
            rules,
            plans: Vec::new(),
            pending: None,
            journal: Vec::new(),
        }
    }

    pub fn seat(&mut self, authenticated: Principal) -> Option<Seat<'_>> {
        (authenticated == Principal::Logistics(Side::Axis)).then_some(Seat(self))
    }

    /// Check before taking a host die. Retries of a rejected order retain
    /// the existing offer. No further draw once September IV is booked.
    pub fn needs_roll(&self) -> Option<CampaignDate> {
        if self.pending.is_some() {
            return None;
        }
        let week = match self.plans.len() {
            0 => Week::III,
            1 => Week::IV,
            _ => return None,
        };
        Some(CampaignDate::from_date(1940, Month::September, week).expect("opening week"))
    }

    pub fn roll(&mut self, due: CampaignDate, die: u8) -> Result<(), Error> {
        if self.pending.is_some() {
            return Err(Error::AlreadyRolled);
        }
        if due != self.needs_roll().ok_or(Error::Closed)? {
            return Err(Error::WrongDate);
        }
        if !(1..=6).contains(&die) {
            return Err(Error::InvalidDie);
        }
        // §56.4 September 1940, §56.5 B and note (p. 179). Round the
        // combined weekly allowance up once to a whole thousand tons.
        let capacity = Capacity {
            due,
            level: "B",
            tons: (7_000 + 1_500 * u32::from(die)).div_ceil(1_000) * 1_000,
        };
        self.journal.push(Record::Roll { die, capacity });
        self.pending = Some(capacity);
        Ok(())
    }

    /// Required before starting the clock. These are planned manifests,
    /// never authority to land goods or reveal a convoy to the opponent.
    pub fn plans(&self) -> Result<&[Plan; 2], Error> {
        self.plans
            .as_slice()
            .try_into()
            .map_err(|_| Error::Incomplete)
    }

    /// Host-only III.A handoff. Current is for subsequent III.B resolution.
    pub fn schedule(&self, clock: &FullClock) -> Result<Schedule<'_>, Error> {
        let [first, second] = self.plans()?;
        let view = clock.view();
        if view.required != Required::Host(Work::ConvoySchedule) {
            return Err(Error::WrongWindow);
        }
        if view.date == first.capacity.due {
            Ok(Schedule::Preplanned {
                current: first,
                next: second,
            })
        } else if view.date == second.capacity.due {
            Ok(Schedule::Ordinary {
                current: second,
                plan_for: view.date.next_turn().expect("October I"),
            })
        } else {
            Err(Error::WrongWindow)
        }
    }

    /// GT1 only. Journal the returned clock input with its revision for
    /// FullClock replay. GT2 remains pending for the ordinary GT3 planner.
    pub fn confirm_preplanned(&self, clock: &mut FullClock, revision: u64) -> Result<Input, Error> {
        if !matches!(self.schedule(clock)?, Schedule::Preplanned { .. }) {
            return Err(Error::WrongWindow);
        }
        let input = Input::Complete(Work::ConvoySchedule);
        clock.apply(revision, input).map_err(Error::Clock)?;
        Ok(input)
    }

    pub fn journal(&self) -> &[Record] {
        &self.journal
    }

    pub fn replay(rules: Rulings, journal: &[Record], count: usize) -> Result<Self, Error> {
        if count != journal.len() {
            return Err(Error::ReplayMismatch);
        }
        let mut state = Self::new(rules);
        for record in journal {
            match record {
                Record::Roll { die, capacity } => state.roll(capacity.due, *die)?,
                Record::Commit(plan) => Seat(&mut state).submit(Order {
                    due: plan.capacity.due,
                    convoys: plan.convoys.clone(),
                })?,
            }
            if state.journal.last() != Some(record) {
                return Err(Error::ReplayMismatch);
            }
        }
        Ok(state)
    }
}

#[cfg(test)]
mod tests;
