//! Trusted fixtures. Acknowledgements outside barrage are schedule exercises
//! with eligibility, positions, initiative and unrelated work supplied by the
//! scenario. Neither clock confers permission to fire by itself.
use super::{idx, Pair, Setup, ACTORS};
use cna_engine::{
    allowance::{Action, Allowance},
    clock::{Decision, LandClock, Required, Work},
    fire::{self, Cover, Hex, Report, Shot},
    full_clock::{self as full, FullClock, Input},
    land_barrage::{self as land, Battalion, Clearance, Force, Purpose, Source},
    land_cycle::SupplyUnit,
    secrets::{Class, Order, Stack, Target, Unit},
    Side,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Position {
    Land(LandClock, Box<[Force; 2]>),
    Detailed(FullClock, [u32; 3], Option<Box<[Report; 2]>>),
}

pub enum Window<'a> {
    Land(Box<land::Barrage<'a>>),
    Detailed(
        Box<fire::Barrage>,
        &'a mut FullClock,
        &'a mut Option<Box<[Report; 2]>>,
    ),
}

// land-engagement.md. Start after A's approach, both guns Forward.
// A's 2 CP and one movement Fuel are prior inputs, never paid again.
fn land(first: Side, ammo: [u32; 2]) -> Position {
    let mut clock = LandClock::default();
    clock.resolve_initiative(0, first).unwrap();
    while clock.required() != Required::Host(Work::Barrage) {
        let rev = clock.revision();
        match clock.required() {
            Required::Host(work) => clock.complete(rev, work).unwrap(),
            Required::ChooseOrder(side) => clock.decide(rev, side, Decision::First).unwrap(),
            _ => unreachable!(),
        }
    }
    let forces = [Side::Axis, Side::Commonwealth].map(|side| {
        let moving = side == first;
        let hex = if moving { "B1220" } else { "B1221" };
        let unit = |id: &str, cpa| {
            let fresh = Allowance::new(1, cpa, 0).unwrap();
            Battalion {
                id: id.into(),
                toe: 6,
                pinned: false,
                allowance: if moving {
                    fresh.spend(Action::OwnVoluntaryMove, 4).unwrap()
                } else {
                    fresh
                },
            }
        };
        Force {
            hex,
            foot: unit("foot", 10),
            gun: unit("gun", 20),
            rating: 18,
            supply: Some(Source {
                id: format!("s-{hex}"),
                unit: SupplyUnit {
                    hex: hex.into(),
                    ammo: ammo[idx(side)],
                    fuel: if moving { 3 } else { 4 },
                },
            }),
        }
    });
    Position::Land(clock, Box::new(forces))
}

fn detailed(dumps: [u32; 3]) -> Position {
    // Full §48 through V.H.3.b. Acknowledge all prior work, including
    // Air. Use synthetic p.25 forces here, not GT1 historical deployment.
    use full::Required::*;
    let mut clock = FullClock::new(full::Rulings {
        landing: full::Landing::ScheduledStage,
        axis_planning: full::Planning::Arrival,
        production: full::Planning::Arrival,
        horizon: full::Horizon::TwoMonths,
        table: full::TableDate::PlanningMonth,
        opening_production: full::OpeningMonth::Due,
        opening_pilots: full::OpeningMonth::Due,
        axis_rail: full::AxisRail::AxisTruckConvoy,
        reaction: full::Reaction::NonPhasing,
        after_patrol: full::AfterPatrol::ExchangeRoles,
    });
    loop {
        let view = clock.view();
        let input = match view.required {
            DetermineInitiative => Input::Initiative(Side::Axis),
            ChooseOrder(side) => Input::Decide(side, Decision::First),
            ArrangeOrganization => Input::Arrange(full::Segment::PRINTED),
            Joint(full::Work::BarragePlot) => break,
            Joint(work) => {
                clock
                    .apply(view.revision, Input::Seal(Side::Axis, work))
                    .unwrap();
                Input::Seal(Side::Commonwealth, work)
            }
            Host(work) => Input::Complete(work),
            _ => unreachable!(),
        };
        clock.apply(view.revision, input).unwrap();
    }
    Position::Detailed(clock, dumps, None)
}

// p.25 A/B/C geometry, ordinary Clear, no trucks. Synthetic survivor
// variant with the final 25-pounder TOE at A, two Forward German batteries
// pooling B+C. CP and positions certified upstream, no §32 supplies.
fn exchange([a, b, c]: [u32; 3]) -> Option<fire::Barrage> {
    let unit = |id: &str, class, toe, barrage_rating| Unit {
        id: id.into(),
        class,
        toe,
        barrage_rating,
    };
    let hex = |name: &str, units, dump| Hex {
        stack: Stack {
            counter: name.into(),
            units,
        },
        cover: Cover::Clear,
        dump,
    };
    let mut game = fire::Barrage::new(
        ACTORS[0],
        ACTORS[1],
        hex(
            "A",
            vec![
                unit("25-pounder", Class::Gun, 1, Some(8)),
                unit("Stuarts", Class::Armor, 8, None),
            ],
            a,
        ),
        hex(
            "B",
            vec![
                unit("105mm B", Class::Gun, 6, Some(9)),
                unit("foot", Class::Infantry, 7, None),
            ],
            b,
        ),
        hex("C", vec![unit("105mm C", Class::Gun, 4, Some(9))], c),
    )
    .ok()?;
    game.declare_origins().ok()?;
    Some(game)
}

impl Position {
    pub(super) fn start(setup: Setup) -> Self {
        match setup {
            Setup::Land { first, ammo } => land(first, ammo),
            Setup::Detailed { dumps } => detailed(dumps),
        }
    }

    pub fn revision(&self) -> u64 {
        match self {
            Self::Land(clock, _) => clock.revision(),
            Self::Detailed(clock, ..) => clock.view().revision,
        }
    }

    pub(super) fn open(&mut self) -> Option<Window<'_>> {
        match self {
            Self::Land(clock, forces) => {
                let local = |hex| Clearance {
                    eligible: true,
                    trace: if hex == "B1220" {
                        &["B1220"]
                    } else {
                        &["B1221"]
                    },
                };
                let traces = [local(forces[0].hex), local(forces[1].hex)];
                let game =
                    land::Barrage::open(clock, ACTORS, forces, traces, Purpose::HoldingOff).ok()?;
                Some(Window::Land(Box::new(game)))
            }
            Self::Detailed(clock, dumps, reports) => {
                if reports.is_some()
                    || !matches!(
                        clock.view().required,
                        full::Required::Joint(full::Work::BarragePlot)
                            | full::Required::Host(full::Work::BarrageResolution)
                    )
                {
                    return None;
                }
                Some(Window::Detailed(
                    Box::new(exchange(*dumps)?),
                    clock,
                    reports,
                ))
            }
        }
    }

    /// Certify the retained pair together at publication. The first private
    /// submission alone must never advance the public clock.
    pub(super) fn publish(&mut self) -> Option<()> {
        if let Self::Detailed(clock, ..) = self {
            let mut next = *clock;
            let rev = clock.view().revision;
            for side in [Side::Axis, Side::Commonwealth] {
                next.apply(rev, Input::Seal(side, full::Work::BarragePlot))
                    .ok()?;
            }
            *clock = next;
        }
        Some(())
    }

    /// After a verified Holding Off, both decline optional activity. No
    /// retreats, assignments, reserves or new movement. Clear pins at combat
    /// end (§12.44). Require the full G.1–4 sequence for a fresh window.
    pub(super) fn repeat(&mut self, side: Side) -> Option<()> {
        let Self::Land(clock, forces) = self else {
            return None;
        };
        if clock.cycle() != Some(1) || clock.phasing() != Some(side) {
            return None;
        }
        for work in [
            Work::RetreatBeforeAssault,
            Work::ForceAssignment,
            Work::AntiArmor,
            Work::CloseAssault,
        ] {
            clock.complete(clock.revision(), work).ok()?;
        }
        for force in forces.iter_mut() {
            force.foot.pinned = false;
            force.gun.pinned = false;
        }
        clock
            .complete(clock.revision(), Work::ReserveRelease)
            .ok()?;
        clock
            .decide(clock.revision(), side, Decision::Repeat)
            .ok()?;
        for work in [Work::Movement, Work::Breakdown, Work::Position] {
            clock.complete(clock.revision(), work).ok()?;
        }
        self.open()?;
        Some(())
    }
}

impl Window<'_> {
    pub(super) fn targets(&mut self, actor: &str) -> Option<Vec<Target>> {
        match self {
            Self::Land(game) => Some(game.seat(actor).ok()?.view().targets),
            Self::Detailed(game, ..) => Some(game.seat(actor).ok()?.view().targets),
        }
    }

    pub(super) fn plot(&mut self, actor: &str, mut order: Order) -> Option<()> {
        match self {
            Self::Land(game) => game.seat(actor).ok()?.submit(order).ok(),
            Self::Detailed(game, ..) => {
                // The host has checked the outer turn revision. The inner
                // secrets referee has its own one-step revision namespace.
                let mut seat = game.seat(actor).ok()?;
                order.expected_revision = seat.view().revision;
                seat.submit(order).ok()
            }
        }
    }

    pub(super) fn settle(&mut self) -> Option<Pair> {
        match self {
            Self::Land(game) => game.settle().ok(),
            Self::Detailed(game, ..) => game.settle().ok(),
        }
    }

    pub(super) fn resolve(self, dice: [[u8; 2]; 2]) -> Option<[Shot; 2]> {
        match self {
            Self::Land(mut game) => {
                let result = game.resolve(dice).ok()?;
                result.held_off.then_some(result.shots)
            }
            Self::Detailed(mut game, clock, reports) => {
                let shots = game.resolve(dice).ok()?;
                *reports = Some(Box::new([
                    game.report(ACTORS[0]).ok()?.clone(),
                    game.report(ACTORS[1]).ok()?.clone(),
                ]));
                clock
                    .apply(
                        clock.view().revision,
                        Input::Complete(full::Work::BarrageResolution),
                    )
                    .ok()?;
                Some(shots)
            }
        }
    }
}
