//! Private host rehearsal of two independent §5.2 G fixtures. See
//! engine/fixtures/opposed-land.md and data/rules/land.txt (pp. 12, 15,
//! 18–20, 25 and addenda p. 45). Only the policy arguments cross to seats.
//! Fixed host inputs below, no dice. Records stay with the host.

use cna_engine::{
    allowance::{Action, Allowance},
    clock::{Decision, LandClock, Required, Stage, Work},
    contact::{Control, Occupancy, Site},
    response::{Assault, Choice, Entry, Marker, Offer, Reaction, Reject, Size},
    route::Board,
    secrets::{Announcement, Class, Order, Referee, Stack, Unit, View},
    Side::{self, Axis, Commonwealth},
};

pub mod policy {
    use cna_engine::{
        response::{Choice, Offer},
        secrets::{Class, Order, View},
    };

    #[derive(Clone, Copy, Debug)]
    pub enum Defense {
        Hold,
        Withdraw,
    }

    // Public fixture corridor, no ZOC, one Clear entry costs four half-CP.
    pub fn respond(offer: &Offer, goal: Defense) -> Choice<'static> {
        match goal {
            Defense::Withdraw
                if offer.origin == "B1221" && offer.allowance.remaining_half_cp() >= 4 =>
            {
                Choice::React(&["B1221", "B1222"])
            }
            _ => Choice::Decline,
        }
    }

    // Prefer the requested class. Resolve ties in public report order.
    pub fn plot(view: &View, priority: Class) -> Option<Order> {
        if view.own_plot.is_some() || view.announcements.is_some() {
            return None;
        }
        let target = view
            .targets
            .iter()
            .find(|t| t.class == priority)
            .or_else(|| view.targets.first())?;
        Some(Order {
            expected_revision: view.revision,
            target: *target,
        })
    }
}

// Scripted initial conditions for both scenarios. Normal weather, no
// reserves or other opening work, initiative holder elects to go first.
fn movement(first: Side) -> LandClock {
    use Work::*;
    let mut clock = LandClock::default();
    clock.resolve_initiative(0, first).unwrap();
    for work in [ConvoySchedule, TacticalShipping] {
        clock.complete(clock.revision(), work).unwrap();
    }
    clock
        .decide(clock.revision(), first, Decision::First)
        .unwrap();
    for work in [
        Weather,
        Organization,
        ConvoyArrival,
        FleetAssignment,
        FleetRepair,
        ReserveDesignation,
    ] {
        clock.complete(clock.revision(), work).unwrap();
    }
    clock
}

const CLEAR: Site = Site {
    enemy: Control::Clear,
    occupancy: Occupancy::Empty,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Approach {
    pub clock: LandClock,
    pub entry: Entry,
    pub attacker: Allowance,
    pub defender: Reaction,
}

impl Approach {
    // §§8.51–55. Scripted phasing entry and announcement, two independent
    // motorized battalions, adequate fuel/stacking, no other counters or
    // control. Track CP only. Stop before Breakdown, no fuel or BP ledger.
    pub fn new(first: Side) -> Self {
        let clock = movement(first);
        let cost = Board::route_patch().edge_cost("B1219", "B1220").unwrap();
        let attacker = Allowance::new(1, 25, 0)
            .unwrap()
            .spend(Action::OwnVoluntaryMove, cost.into())
            .unwrap();
        let entry = Entry {
            sequence: 1,
            clock_revision: clock.revision(),
            side: first,
            hex: "B1220".into(),
            combat: true,
            cpa: attacker.basic_cp(),
            size: Size::Battalion,
            assault: Assault::AnnouncedAgainstUnit,
            prior: CLEAR,
            disputed_prior_pin: false,
            marker: Marker::None,
            in_combat: false,
        };
        let mut defender = Reaction::new(
            first.other(),
            Stage::First,
            Size::Battalion,
            "B1221",
            Allowance::new(1, 20, 0).unwrap(),
        )
        .unwrap();
        defender.open(&clock, &entry).unwrap();
        Self {
            clock,
            entry,
            attacker,
            defender,
        }
    }

    pub fn view(&self, actor: Side) -> Option<Offer> {
        self.defender.view(&self.clock, &self.entry, actor)
    }

    pub fn submit(
        &mut self,
        actor: Side,
        revision: u64,
        choice: Choice<'_>,
    ) -> Result<u32, Reject> {
        self.defender.submit(
            &self.clock,
            &self.entry,
            actor,
            revision,
            choice,
            |prefix| (prefix == ["B1221", "B1222"]).then_some(CLEAR),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResponseRecord {
    pub first: Side,
    pub before: Offer,
    pub choice: Choice<'static>,
    pub spent_half_cp: u32,
    pub after: Approach,
}

fn reaction(
    first: Side,
    decide: impl FnOnce(&Offer) -> (u64, Choice<'static>),
) -> Result<ResponseRecord, Reject> {
    let mut host = Approach::new(first);
    let actor = first.other();
    let before = host.view(actor).unwrap();
    let (revision, choice) = decide(&before);
    let spent_half_cp = host.submit(actor, revision, choice)?;
    host.clock
        .complete(host.clock.revision(), Work::Movement)
        .unwrap();
    Ok(ResponseRecord {
        first,
        before,
        choice,
        spent_half_cp,
        after: host,
    })
}

pub fn react(first: Side, goal: policy::Defense) -> ResponseRecord {
    reaction(first, |offer| {
        (offer.revision, policy::respond(offer, goal))
    })
    .unwrap()
}

pub fn replay_response(record: &ResponseRecord) -> bool {
    reaction(record.first, |_| (record.before.revision, record.choice)).as_ref() == Ok(record)
}

// Separate p. 25 combat example. The forces already occupy A/B/C.
// G.1 and G.2 certified idle/no breakdown. G.3.a positions as printed
// (German guns Forward, Commonwealth artillery Back), CP, ammunition,
// attachments and firing eligibility supplied by fixture. No position bot.
pub fn combat() -> (LandClock, Referee) {
    let mut clock = movement(Axis);
    for work in [Work::Movement, Work::Breakdown, Work::Position] {
        clock.complete(clock.revision(), work).unwrap();
    }
    assert_eq!(clock.required(), Required::Host(Work::Barrage));
    use Class::*;
    let unit = |id: &str, class, toe, barrage_rating| Unit {
        id: id.into(),
        class,
        toe,
        barrage_rating,
    };
    let stack = |face: &str, units| Stack {
        counter: face.into(),
        units,
    };
    let a = stack(
        "Armored Brigade Group",
        vec![
            unit("Stuarts", Armor, 8, None),
            unit("Crusader II", Armor, 7, None),
            unit("Motorized infantry", Infantry, 5, None),
            unit("2-pounders", Gun, 6, None),
            unit("25-pounders", Gun, 6, Some(8)),
        ],
    );
    let b = stack(
        "Kampfgruppe",
        vec![
            unit("PzIII Specials", Armor, 8, None),
            unit("Infantry I", Infantry, 7, None),
            unit("Infantry II", Infantry, 7, None),
            unit("105mm regiment", Gun, 6, Some(9)),
        ],
    );
    let c = stack(
        "Group C",
        vec![
            unit("Infantry III", Infantry, 7, None),
            unit("105mm battery", Gun, 4, Some(9)),
        ],
    );
    (
        clock,
        Referee::new(actor(Axis), actor(Commonwealth), a, b, c).unwrap(),
    )
}

pub fn actor(side: Side) -> &'static str {
    match side {
        Axis => "ax",
        Commonwealth => "cw",
    }
}

pub fn views(host: &mut Referee) -> [View; 2] {
    [Axis, Commonwealth].map(|side| host.seat(actor(side)).unwrap().view())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BarrageRecord {
    pub clock: LandClock,
    pub first: Side,
    pub map: [View; 2],
    // In submission order, each containing only that actor's input.
    pub plots: [(View, Order); 2],
    pub sealed: [View; 2],
    pub reports: [Announcement; 2],
    pub published: [View; 2],
}

fn barrage(
    first: Side,
    mut decide: impl FnMut(&View) -> Option<Order>,
) -> Result<BarrageRecord, cna_engine::secrets::Error> {
    use cna_engine::secrets::Error;
    let (clock, mut host) = combat();
    let map = views(&mut host);
    host.declare_origins()?;
    let mut submit = |side| {
        let mut seat = host.seat(actor(side))?;
        let view = seat.view();
        let order = decide(&view).ok_or(Error::MissingPlot)?;
        seat.submit(order)?;
        Ok::<_, Error>((view, order))
    };
    let plots = [submit(first)?, submit(first.other())?];
    let sealed = views(&mut host);
    let reports = host.settle()?;
    let published = views(&mut host);
    // Leave G.3.b pending. No CRT, ammunition debit or casualties.
    Ok(BarrageRecord {
        clock,
        first,
        map,
        plots,
        sealed,
        reports,
        published,
    })
}

pub fn fire(first: Side, axis: Class, commonwealth: Class) -> BarrageRecord {
    barrage(first, |view| {
        let priority = match view.side {
            Axis => axis,
            Commonwealth => commonwealth,
        };
        policy::plot(view, priority)
    })
    .unwrap()
}

pub fn replay_fire(record: &BarrageRecord) -> bool {
    let mut orders = record.plots.iter();
    barrage(record.first, |_| orders.next().map(|(_, order)| *order)).as_ref() == Ok(record)
}

#[cfg(not(test))]
fn main() {
    println!("Sheet B — Reaction only, stopping before Breakdown");
    for first in [Axis, Commonwealth] {
        for goal in [policy::Defense::Hold, policy::Defense::Withdraw] {
            let record = react(first, goal);
            assert!(replay_response(&record));
            println!(
                "{:?} {goal:?} at {}, {} CP",
                first.other(),
                record.after.defender.state().0,
                record.spent_half_cp / 2
            );
        }
    }
    println!("Separate p. 25 scenario — Barrage announcements only");
    for first in [Axis, Commonwealth] {
        let record = fire(first, Class::Armor, Class::Infantry);
        assert!(replay_fire(&record));
        println!("{first:?} plotted first, {:?}", record.reports);
    }
}
