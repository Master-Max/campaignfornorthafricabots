//! Two separate rehearsals, stopping at Retreat Before Assault. See
//! engine/fixtures/{land-engagement,opposed-land,logistics-costs}.md.
//! The host certifies both sides fire and binds actor IDs to this match.
//! Only View reaches a plotting policy. Keep the entire event journal
//! private, intact and ordered across restarts. This example models trusted
//! retention in memory, without disk durability or rollback protection.
#[path = "support/barrage_windows.rs"]
mod windows;

use cna_engine::{
    fire::Shot,
    orders::{OrderError, Request},
    secrets::{Announcement, Class, Error, Order, Target},
    Side,
};
pub use windows::Position;
const ACTORS: [&str; 2] = ["axis", "commonwealth"];
type Pair = [Announcement; 2];
type Rolls = [[u8; 2]; 2];
fn idx(side: Side) -> usize {
    usize::from(side == Side::Commonwealth)
}
fn seat(actor: &str) -> Option<usize> {
    ACTORS.iter().position(|a| *a == actor)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Setup {
    Land { first: Side, ammo: [u32; 2] },
    Detailed { dumps: [u32; 3] },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View {
    pub revision: u64,
    pub targets: Vec<Target>,
    pub own_plot: Option<Target>,
    pub announcements: Option<Pair>,
}

/// Own post-combat facts only. The public attacks are available in View
/// at publication. No opponent losses, private order keys or rolls.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Outcome {
    pub units: Vec<(Class, u8, bool)>,
    pub ammo: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct Goal {
    pub priority: Class,
    pub focus: Option<&'static str>,
}

/// Prefer the desired class, then the owner's geographical focus. Tie
/// break on the disclosed blind handles alone (§§12.23–24, p.45 addenda).
pub fn choose(view: &View, goal: Goal) -> Option<Order> {
    if view.own_plot.is_some() || view.announcements.is_some() {
        return None;
    }
    let target = *view.targets.iter().min_by_key(|t| {
        (
            t.class != goal.priority,
            Some(t.hex) != goal.focus,
            t.hex,
            t.number,
        )
    })?;
    Some(Order {
        expected_revision: view.revision,
        target,
    })
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Event {
    Plot(usize, Order, Option<String>),
    Published(u64, Pair),
    Dice(u64, Rolls),
    Repeat(usize, u64),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Journal {
    setup: Setup,
    events: Vec<Event>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Pending {
    orders: [Option<Order>; 2],
    published: Option<Pair>,
    partial: Option<Rolls>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Host {
    journal: Journal,
    position: Position,
    pending: Pending,
    shots: Vec<[Shot; 2]>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    CorrectMalformedFaces,
    Applied,
}

/// For a host-authorized §32 repeat opportunity. Budget one more firing
/// battalion while respecting the phasing owner's desired Ammo reserve.
pub fn press_again(own: &Outcome, reserve: u32) -> bool {
    own.ammo >= 4 + u64::from(reserve)
        && own
            .units
            .iter()
            .any(|&(class, toe, _)| class == Class::Gun && toe > 0)
}

impl Host {
    pub fn new(setup: Setup) -> Option<Self> {
        let mut position = Position::start(setup);
        position.open()?;
        Some(Self {
            journal: Journal {
                setup,
                events: vec![],
            },
            position,
            pending: Pending::default(),
            shots: vec![],
        })
    }
    pub fn position(&self) -> &Position {
        &self.position
    }
    pub fn journal(&self) -> &Journal {
        &self.journal
    }
    pub fn shots(&self) -> &[[Shot; 2]] {
        &self.shots
    }

    pub fn outcome(&self, actor: &str) -> Option<Outcome> {
        let i = seat(actor)?;
        match &self.position {
            Position::Land(clock, forces)
                if clock.required()
                    == cna_engine::clock::Required::Host(
                        cna_engine::clock::Work::RetreatBeforeAssault,
                    ) =>
            {
                let f = &forces[i];
                Some(Outcome {
                    units: vec![
                        (Class::Gun, f.gun.toe, f.gun.pinned),
                        (Class::Infantry, f.foot.toe, f.foot.pinned),
                    ],
                    ammo: f.supply.as_ref().map_or(0, |s| u64::from(s.unit.ammo)),
                })
            }
            Position::Detailed(_, _, Some(reports)) => {
                let r = &reports[i];
                Some(Outcome {
                    units: r
                        .units
                        .iter()
                        .map(|(t, u)| (t.class, u.toe, r.pinned.contains(t)))
                        .collect(),
                    ammo: r.ammo.stocks.values().map(|s| u64::from(s.points)).sum(),
                })
            }
            _ => None,
        }
    }

    pub fn view(&mut self, actor: &str) -> Option<View> {
        let i = seat(actor)?;
        Some(View {
            revision: self.position.revision(),
            targets: self.position.open()?.targets(actor)?,
            own_plot: self.pending.orders[i].map(|o| o.target),
            announcements: self.pending.published,
        })
    }

    /// One-shot fixture convenience. Give each detailed policy its own
    /// first request ID. Explicit retries go through request directly.
    pub fn submit(&mut self, actor: &str, order: Order) -> Option<()> {
        let i = seat(actor)?;
        match self.journal.setup {
            Setup::Land { .. } => self.plot(i, order, None).ok(),
            Setup::Detailed { .. } => {
                if self.pending.orders[i].is_some() || !self.shots.is_empty() {
                    return None;
                }
                self.request(
                    actor,
                    Request {
                        id: "001",
                        intent: order,
                    },
                )
                .ok()?;
                Some(())
            }
        }
    }

    /// One §48 H.3.b exchange per detailed host. The caller authenticates
    /// actor independently. A receipt echoes only that seat's original plot,
    /// even after publication, malformed host input or completed resolution.
    pub fn request(
        &mut self,
        actor: &str,
        request: Request<'_, Order>,
    ) -> Result<Order, OrderError<Error>> {
        let i = seat(actor).ok_or(OrderError::Rejected(Error::WrongSeat))?;
        if !matches!(self.journal.setup, Setup::Detailed { .. }) {
            return Err(OrderError::Rejected(Error::WrongPhase));
        }
        let accepted = self.journal.events.iter().find_map(|event| match event {
            Event::Plot(owner, order, Some(id)) if *owner == i => Some((id.as_str(), *order)),
            _ => None,
        });
        if let Some(receipt) = request.retry(accepted, Order::eq)? {
            return Ok(receipt);
        }
        self.plot(i, request.intent, Some(request.id))
            .map_err(OrderError::Rejected)?;
        Ok(request.intent)
    }

    fn plot(&mut self, i: usize, order: Order, id: Option<&str>) -> Result<(), Error> {
        if order.expected_revision != self.position.revision() {
            return Err(Error::StaleRevision);
        }
        if self.pending.published.is_some() {
            return Err(Error::WrongPhase);
        }
        if self.pending.orders[i].is_some() {
            return Err(Error::AlreadyPlotted);
        }
        self.position
            .open()
            .ok_or(Error::WrongPhase)?
            .plot(ACTORS[i], order)
            .ok_or(Error::InvalidTarget)?;
        self.pending.orders[i] = Some(order);
        self.journal
            .events
            .push(Event::Plot(i, order, id.map(str::to_owned)));
        Ok(())
    }

    /// Reconstruct only the retained commitments, never call a policy.
    fn locked<'a>(
        position: &'a mut Position,
        pending: &Pending,
    ) -> Option<(windows::Window<'a>, Pair)> {
        let mut game = position.open()?;
        for (actor, order) in ACTORS.into_iter().zip(pending.orders) {
            game.plot(actor, order?)?;
        }
        let pair = game.settle()?;
        Some((game, pair))
    }

    pub fn publish(&mut self, revision: u64) -> Option<Pair> {
        if self.position.revision() != revision || self.pending.published.is_some() {
            return None;
        }
        let (_, pair) = Self::locked(&mut self.position, &self.pending)?;
        self.position.publish()?;
        // Persist the immutable disclosure before releasing it to either seat.
        self.journal.events.push(Event::Published(revision, pair));
        self.pending.published = Some(pair);
        Some(pair)
    }

    pub fn resolve(&mut self, revision: u64, dice: Rolls) -> Option<Status> {
        let public = self.pending.published?;
        if revision != self.position.revision() {
            return None;
        }
        // A correction fills only malformed faces. Even a valid face in
        // the other half of an invalid pair is already committed.
        let valid = |d: &u8| (1..=6).contains(d);
        if let Some(old) = self.pending.partial {
            if old
                .iter()
                .flatten()
                .zip(dice.iter().flatten())
                .any(|(a, b)| valid(a) && a != b)
            {
                return None;
            }
        }
        let status = if dice.iter().flatten().all(valid) {
            let mut next = self.position.clone();
            let (game, pair) = Self::locked(&mut next, &self.pending)?;
            if pair != public {
                return None;
            }
            let shots = game.resolve(dice)?;
            self.shots.push(shots);
            self.position = next;
            self.pending = Pending::default();
            Status::Applied
        } else {
            self.pending.partial = Some(dice);
            Status::CorrectMalformedFaces
        };
        self.journal.events.push(Event::Dice(revision, dice));
        Some(status)
    }

    /// Host confirms the remainder of G is idle after Holding Off. Only
    /// the phasing seat may request a second exchange in this rehearsal.
    pub fn repeat(&mut self, actor: &str, revision: u64) -> Option<()> {
        let i = seat(actor)?;
        if revision != self.position.revision()
            || self.shots.len() != 1
            || self.pending != Pending::default()
        {
            return None;
        }
        let mut next = self.position.clone();
        next.repeat([Side::Axis, Side::Commonwealth][i])?;
        self.journal.events.push(Event::Repeat(i, revision));
        self.position = next;
        Some(())
    }

    pub fn restart(journal: &Journal) -> Option<Self> {
        let mut host = Self::new(journal.setup)?;
        for event in &journal.events {
            match *event {
                Event::Plot(i, order, None) => host.submit(ACTORS.get(i)?, order)?,
                Event::Plot(i, order, Some(ref id)) => {
                    host.request(ACTORS.get(i)?, Request { id, intent: order })
                        .ok()?;
                }
                Event::Published(rev, expected) => {
                    if host.publish(rev)? != expected {
                        return None;
                    }
                }
                Event::Dice(rev, dice) => {
                    host.resolve(rev, dice)?;
                }
                Event::Repeat(i, rev) => host.repeat(ACTORS.get(i)?, rev)?,
            }
        }
        Some(host)
    }

    pub fn plot_both(&mut self, goals: [Goal; 2]) -> Option<Pair> {
        let rev = self.position.revision();
        for (actor, goal) in ACTORS.into_iter().zip(goals) {
            let order = choose(&self.view(actor)?, goal)?;
            self.submit(actor, order)?;
        }
        self.publish(rev)
    }
}

#[cfg(not(test))]
fn main() {
    let guns = Goal {
        priority: Class::Gun,
        focus: Some("C"),
    };
    let foot = Goal {
        priority: Class::Infantry,
        focus: None,
    };
    let land_setup = Setup::Land {
        first: Side::Axis,
        ammo: [8, 8],
    };
    for (setup, goals) in [
        (land_setup, [guns, guns]),
        (land_setup, [foot, guns]),
        (Setup::Detailed { dumps: [4, 24, 18] }, [guns, guns]),
    ] {
        let mut host = Host::new(setup).unwrap();
        let land = matches!(setup, Setup::Land { .. });
        let pair = host.plot_both(goals).unwrap();
        let rev = host.position().revision();
        let dice = if land {
            [[6, 5], [2, 3]]
        } else {
            [[4, 1], [6, 2]]
        };
        let mut bad = dice;
        bad[1][1] = 0;
        assert_eq!(host.resolve(rev, bad), Some(Status::CorrectMalformedFaces));
        host = Host::restart(host.journal()).unwrap();
        assert_eq!(host.resolve(rev, dice), Some(Status::Applied));
        println!(
            "{} · {:?}, Actual {:?}, losses {:?}, recovered with plots locked",
            if land { "Land §32" } else { "Logistics §48" },
            pair.map(|a| a.target.class),
            pair.map(|a| a.actual_points),
            host.shots()[0].map(|s| s.lost)
        );
        if land && press_again(&host.outcome(ACTORS[0]).unwrap(), 0) {
            host.repeat(ACTORS[0], host.position().revision()).unwrap();
            let pair = host.plot_both(goals).unwrap();
            host.resolve(host.position().revision(), [[6, 5], [3, 6]])
                .unwrap();
            println!(
                "Land repeat · Actual {:?}, pins {:?}",
                pair.map(|a| a.actual_points),
                host.shots()[1].map(|s| s.pinned)
            );
        }
        assert_eq!(Host::restart(host.journal()), Some(host));
    }
}
