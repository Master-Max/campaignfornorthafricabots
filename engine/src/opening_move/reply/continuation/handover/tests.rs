//! §§48, 64. Actual opening orders and receipts through H.3.c.
//! Fixture adapted from continuation/tests.rs with variable Axis evidence.
mod split;
use super::super::handover as h;
use super::super::*;
use crate::{
    foot_supply::{Evidence, Issue, Ration, Receipt, Source, Stock, WithoutStores},
    full_clock::{self as fc, Segment},
    opening_move::{Approach, Cargo, Loads},
    setup::first_line::{self as fl, Points},
    weather::Weather,
};
use Action::{Done, Finish as End, Move, Repeat};
use Decision::{Retreated, Stayed};
use Parent::{Rha, Rnf};

const QUIET: Facts = Facts {
    quiet_and_unchanged: true,
    clear_route: true,
};
const RULES: Rulings = Rulings {
    landing: fc::Landing::ScheduledStage,
    axis_planning: fc::Planning::Arrival,
    production: fc::Planning::Arrival,
    horizon: fc::Horizon::OneMonth,
    table: fc::TableDate::PlanningMonth,
    opening_production: fc::OpeningMonth::Due,
    opening_pilots: fc::OpeningMonth::Due,
    axis_rail: fc::AxisRail::AxisTruckConvoy,
    reaction: fc::Reaction::NonPhasing,
    after_patrol: fc::AfterPatrol::ExchangeRoles,
};

struct Case {
    setup: Setup,
    ledger: FirstLineLedger,
    strength: OpeningStrength,
    libya: deployment::Ledger,
    carrier: Parent,
    extras: Vec<Member>,
    pinned: bool,
    locked: bool,
    dry: bool,
    cohesion: i32,
    rules: Rulings,
}

impl Case {
    fn new() -> Self {
        Self::with_carrier(Rha)
    }

    fn with_carrier(carrier: Parent) -> Self {
        let setup = Setup::opening().unwrap();
        let mut libya = deployment::Ledger::opening(&setup).unwrap();
        libya
            .seat(Axis)
            .unwrap()
            .submit(deployment::Order {
                revision: 0,
                choice: deployment::Choice::SeparateViOnFoot,
            })
            .unwrap();
        let mut ledger = FirstLineLedger::opening(&setup).unwrap();
        let lift = Points {
            light: 0,
            medium: 3,
            heavy: 0,
        };
        let mut shares = vec![fl::Share {
            front: "s07-r06-c15".into(),
            points: lift,
        }];
        if carrier == Rnf {
            shares[0].points = Points {
                light: 5,
                medium: 5,
                heavy: 0,
            };
        } else {
            shares.push(fl::Share {
                front: "s07-r04-c08".into(),
                points: Points {
                    light: 5,
                    medium: 2,
                    heavy: 0,
                },
            });
        }
        for (revision, action) in [fl::Action::Assign(shares), fl::Action::Finalize]
            .into_iter()
            .enumerate()
        {
            ledger
                .seat(Commonwealth)
                .unwrap()
                .submit(fl::Order {
                    revision,
                    action,
                    hex: "C3721".into(),
                })
                .unwrap();
        }
        let mut strength = OpeningStrength::opening(&setup, &ledger).unwrap();
        strength
            .seat(Commonwealth)
            .unwrap()
            .submit(Duty::CarryRnf(lift))
            .unwrap();
        Self {
            setup,
            ledger,
            strength,
            libya,
            carrier,
            extras: vec![],
            pinned: false,
            locked: false,
            dry: false,
            cohesion: 0,
            rules: RULES,
        }
    }

    fn settled(&self, fuel: u32, decision: Decision) -> (Reply<'_>, FullClock) {
        let mut clock = FullClock::new(self.rules);
        let mut receipts = vec![];
        let mut history = vec![];
        loop {
            let v = clock.view();
            let mut apply = |input| {
                history.push((v.revision, input));
                clock.apply(v.revision, input).unwrap();
            };
            match v.required {
                Required::DetermineInitiative => apply(Input::Initiative(Axis)),
                Required::ChooseOrder(Axis) => apply(Input::Decide(Axis, fc::Decision::Second)),
                Required::ArrangeOrganization => apply(Input::Arrange(Segment::PRINTED)),
                Required::Host(Work::Movement { .. }) => break,
                Required::Host(work) => apply(Input::Complete(work)),
                Required::Joint(work) => {
                    let issue = match work {
                        Work::Stores => Some(Issue::Stores {
                            ration: Ration::Full,
                            points: 20,
                            pasta: u32::from(!self.dry),
                        }),
                        Work::Water => Some(Issue::Water(u32::from(!self.dry))),
                        Work::Supply => Some(Issue::CarryAmmo(5)),
                        _ => None,
                    };
                    if let Some(issue) = issue {
                        receipts.push(Receipt {
                            revision: v.revision,
                            issue,
                        });
                    }
                    apply(Input::Seal(Axis, work));
                    apply(Input::Seal(Commonwealth, work));
                }
                _ => panic!(),
            }
        }
        let parent = self.carrier;
        let rnf_water = 4;
        let mut opening = OpeningMove::open(
            &self.setup,
            &clock,
            &self.ledger,
            &self.strength,
            opening::Facts {
                destination: vec![],
                weather: Weather::Normal,
                clear: true,
                no_reaction: true,
                final_order: true,
                rnf_eligible: true,
                rha_eligible: true,
                prior_foot: None,
                loads: Loads {
                    actor: Commonwealth,
                    stores_light: parent,
                    stores_medium: [parent; 2],
                    fuel: Some(Cargo {
                        parent,
                        points: fuel,
                    }),
                    water: Cargo { parent, points: 20 },
                    rnf_water,
                    rha_water: 17 - rnf_water,
                },
            },
        )
        .unwrap();
        let revision = clock.view().revision;
        opening
            .seat(&mut clock, Commonwealth)
            .unwrap()
            .submit(opening::Order {
                revision,
                first: parent.other(),
                both: true,
                approach: Approach::Track,
            })
            .unwrap();
        let supply = Evidence {
            initial_cohesion: self.cohesion,
            source: Source::DivisionFirstLine(Stock {
                stores: 20,
                water: 40,
                ammo: 5,
            }),
            without_stores: WithoutStores::MissPasta,
            weather: Weather::Normal,
            receipts,
        };
        self.resolve_reply(opening, clock, history, supply, decision)
    }

    fn resolve_reply<'s>(
        &'s self,
        mut opening: OpeningMove<'s>,
        mut clock: FullClock,
        mut history: Vec<Step>,
        supply: Evidence,
        decision: Decision,
    ) -> (Reply<'s>, FullClock) {
        let start = Start::bind(self.rules, &FullClock::new(self.rules), &self.libya).unwrap();
        history.push(opening.record().unwrap().step);
        for side in [Axis, Commonwealth] {
            let rev = clock.view().revision;
            opening
                .confirm_breakdown(&mut clock, side, rev, true)
                .unwrap();
        }
        history.extend(&opening.journal().unwrap().seals);
        let mut host = Reply::open(
            start,
            &opening,
            &clock,
            &history,
            super::super::super::Facts {
                unchanged: true,
                one_retained: true,
                extras: self.extras.clone(),
                clear: true,
                no_local_barrage: true,
                other_retreats_complete: true,
                pinned: self.pinned,
                locked: self.locked,
                permitted: true,
                supply: Some(supply),
            },
        )
        .unwrap();
        for work in [Work::Position, Work::BarragePlot] {
            for actor in [Axis, Commonwealth] {
                let revision = clock.view().revision;
                host.seal(&mut clock, actor, revision, work, true).unwrap();
            }
        }
        let rev = clock.view().revision;
        host.resolve(&mut clock, rev, true).unwrap();
        let revision = clock.view().revision;
        host.seat(&mut clock, Axis)
            .unwrap()
            .submit(super::super::super::Order { revision, decision })
            .unwrap();
        (host, clock)
    }

    fn open(&self, fuel: u32, decision: Decision) -> (Continuation<'_>, FullClock) {
        let (reply, clock) = self.settled(fuel, decision);
        (
            Continuation::open(reply, &clock, &self.ledger, &self.strength, QUIET).unwrap(),
            clock,
        )
    }

    fn replay<'a, 's>(
        &'s self,
        host: &'a Continuation<'_>,
        terminal: &'a FullClock,
    ) -> Replay<'a, 's>
    where
        's: 'a,
    {
        let reply = host.reply();
        Replay {
            reply: super::super::super::Replay {
                start: Start::bind(self.rules, &FullClock::new(self.rules), &self.libya).unwrap(),
                setup: &self.setup,
                ledger: &self.ledger,
                strength: &self.strength,
                movement: &reply.movement,
                facts: &reply.facts,
                history: reply.history(),
                effect: reply.effect(),
                terminal: &reply.clock,
            },
            facts: QUIET,
            commands: host.commands(),
            terminal,
        }
    }
}

fn certify(host: &mut Continuation<'_>, clock: &mut FullClock, input: Input) {
    let step = (clock.view().revision, input);
    host.certify(clock, step, true).unwrap();
}

use h::{Action as A, Clearance as C, Handover, Patrol, Reading, TankCommand, WEST};
use Work::*;

impl Case {
    fn begin(
        &self,
        first: Decision,
        movers: &[Parent],
        reading: Reading,
        evidence: Reading,
    ) -> Result<(Handover<'_>, FullClock), Error> {
        let (mut host, mut clock) = self.open(35, first);
        for work in [ForceAssignment, AntiArmorFire] {
            for side in [Axis, Commonwealth] {
                certify(&mut host, &mut clock, Input::Seal(side, work));
            }
        }
        for work in [AntiArmorLosses, CloseAssault, ReserveRelease] {
            certify(&mut host, &mut clock, Input::Complete(work));
        }
        let mut order = |action| {
            let revision = clock.view().revision;
            let occupancy_revision = host.own.occupancy.revision;
            host.seat(&mut clock, Commonwealth)
                .unwrap()
                .submit(Order {
                    revision,
                    occupancy_revision,
                    action,
                })
                .unwrap();
        };
        if movers.is_empty() {
            order(End)
        } else {
            order(Repeat);
            for &m in movers {
                order(Move(m));
            }
            order(Done);
            certify(
                &mut host,
                &mut clock,
                Input::Complete(Movement { reacting: Axis }),
            );
        }
        let tank =
            TankCommand::opening(&self.setup, self.libya.completed().unwrap(), evidence).unwrap();
        let facts = h::Facts {
            reading,
            extras: self.extras.clone(),
            quiet_patch: true,
            air_pinned: self.pinned,
        };
        Ok((
            Handover::open(host, &clock, &self.setup, &tank, facts)?,
            clock,
        ))
    }

    fn start(&self, first: Decision, movers: &[Parent]) -> (Handover<'_>, FullClock) {
        self.begin(first, movers, Reading::RetainXxi, Reading::RetainXxi)
            .unwrap()
    }

    fn recover<'a, 's>(&'s self, host: &'a Handover<'_>, clock: &'a FullClock) -> h::Replay<'a, 's>
    where
        's: 'a,
    {
        h::Replay {
            continuation: self.replay(&host.original, &host.original.clock),
            facts: &host.facts,
            commands: host.commands(),
            terminal: clock,
        }
    }
}

fn sign(host: &mut Handover<'_>, clock: &mut FullClock, input: Input) {
    let rev = clock.view().revision;
    host.certify(clock, (rev, input), true).unwrap();
}

fn clear(host: &mut Handover<'_>, clock: &mut FullClock, c: C) {
    let rev = clock.view().revision;
    host.clear(clock, rev, c, true).unwrap();
}

fn submit(host: &mut Handover<'_>, clock: &mut FullClock, action: A) {
    let actor = clock.view().actor().unwrap();
    let revision = clock.view().revision;
    assert!(host.seat(clock, actor.other()).is_none());
    host.seat(clock, actor)
        .unwrap()
        .submit(h::Order { revision, action })
        .unwrap();
}

fn repeat(host: &mut Handover<'_>, clock: &mut FullClock, action: A) {
    for work in [Breakdown, Position, BarragePlot] {
        for side in [Commonwealth, Axis] {
            sign(host, clock, Input::Seal(side, work));
        }
    }
    sign(host, clock, Input::Complete(BarrageResolution));
    clear(host, clock, C::Retreat { permitted: true });
    if host.original.split() {
        denied(host, clock, A::MoveTo(TO));
        denied(host, clock, A::MoveTo(WEST));
    }
    assert!(host
        .view(clock, Axis)
        .unwrap()
        .axis
        .unwrap()
        .restriction
        .is_none());
    submit(host, clock, action);
    for work in [ForceAssignment, AntiArmorFire] {
        for side in [Axis, Commonwealth] {
            sign(host, clock, Input::Seal(side, work));
        }
    }
    sign(host, clock, Input::Complete(AntiArmorLosses));
    assert_eq!(
        host.view(clock, Axis)
            .unwrap()
            .axis
            .unwrap()
            .restriction
            .is_some(),
        action != A::Hold
    );
    sign(host, clock, Input::Complete(CloseAssault));
    assert!(host
        .view(clock, Axis)
        .unwrap()
        .axis
        .unwrap()
        .restriction
        .is_none());
    sign(host, clock, Input::Complete(ReserveRelease));
    submit(host, clock, A::Finish);
}

fn to_patrol(host: &mut Handover<'_>, clock: &mut FullClock) {
    for (c, a) in [
        (C::Convoy, A::DeclineConvoy),
        (C::Rail, A::DeclineRail),
        (C::Tow, A::DeclineTow),
        (C::Maintain, A::DeclineMaintenance),
    ] {
        assert!(host.seat(clock, Commonwealth).is_none());
        clear(host, clock, c);
        submit(host, clock, a);
    }
}

fn italy(host: &mut Handover<'_>, clock: &mut FullClock) {
    to_patrol(host, clock);
    if host.facts.air_pinned {
        clear(
            host,
            clock,
            C::Patrol(Patrol::CommonwealthAntiArmorOrCloseAssault),
        );
    } else {
        clear(host, clock, C::Patrol(Patrol::NoCombatAnywhere));
        submit(host, clock, A::DeclinePatrol);
    }
    assert_eq!(clock.view().phasing, Some(Axis));
    clear(host, clock, C::Designate);
    submit(host, clock, A::NoReserves);
    clear(host, clock, C::Movement { permitted: true });
}

#[test]
fn all_finishes_preserve_paid_stops_and_use_italian_segment_only() {
    let case = Case::new();
    for movers in [&[][..], &[Rnf], &[Rha], &[Rnf, Rha]] {
        for (first, second, order, hex, cp) in [
            (Stayed, A::Hold, A::MoveTo(TO), TO, 1),
            (Stayed, A::Hold, A::MoveTo(WEST), WEST, 2),
            (Retreated, A::Hold, A::MoveTo(FROM), FROM, 2),
            (Retreated, A::Hold, A::MoveTo(WEST), WEST, 2),
            (Retreated, A::MoveTo(WEST), A::Hold, WEST, 2),
            (Retreated, A::MoveTo(WEST), A::MoveTo(TO), TO, 3),
            (Stayed, A::MoveTo(TO), A::MoveTo(WEST), WEST, 2),
        ] {
            if movers.is_empty() && second != A::Hold {
                continue;
            }
            let (mut host, mut clock) = case.start(first, movers);
            let paid = host.own.clone();
            if !movers.is_empty() {
                repeat(&mut host, &mut clock, second);
            }
            italy(&mut host, &mut clock);
            let rev = clock.view().revision;
            submit(&mut host, &mut clock, order);
            assert_eq!(clock.view().required, Required::Joint(Breakdown));
            assert_eq!(clock.view().cycle, Some(1));
            assert_eq!(clock.view().stage, Some(fc::Stage::First));
            assert_eq!(host.own, paid);
            assert_eq!(paid.water.points, 2);
            assert_eq!(
                paid.fuel.unwrap().points,
                16 - 3 * u32::from(movers.contains(&Rnf)) - 13 * u32::from(movers.contains(&Rha))
            );
            for p in [Rnf, Rha] {
                let moved = movers.contains(&p);
                let unit = paid.unit(p);
                assert_eq!(unit.allowance.spent_half_cp(), if moved { 8 } else { 2 });
                assert_eq!(
                    unit.mediums.unwrap().stage.half_bp(),
                    if moved { 16 } else { 4 }
                );
                if let Some(l) = unit.lights {
                    assert_eq!(l.stage.half_bp(), if moved { 22 } else { 6 })
                }
            }
            let axis = host.view(&clock, Axis).unwrap();
            let cw = host.view(&clock, Commonwealth).unwrap();
            assert!(axis.commonwealth.is_none() && cw.axis.is_none());
            assert_eq!(axis.counters, cw.counters);
            let own = axis.axis.unwrap();
            assert!(axis
                .counters
                .iter()
                .any(|m| m.front == own.foot.front && m.hex == hex));
            assert_eq!(own.foot.allowance.spent_half_cp(), 2 * cp);
            assert_eq!(own.foot.allowance.remaining_half_cp(), 20 - 2 * cp);
            assert_eq!(own.foot.allowance.cohesion(), 0);
            let finish = host.finish().unwrap();
            assert_eq!(
                finish.step,
                (
                    rev,
                    Input::Complete(Movement {
                        reacting: Commonwealth
                    })
                )
            );
            assert_eq!(finish.hex, hex);
            assert_eq!(finish.eligible, hex == FROM || !movers.is_empty());
            assert_eq!(finish.enemies.contains(&"C3720".into()), !movers.is_empty());
            assert_eq!(finish.enemies.contains(&"C3922".into()), hex == FROM);
            assert_eq!(FullClock::replay(RULES, host.history()).unwrap(), clock);
            assert_eq!(case.recover(&host, &clock).recover(&host).unwrap(), host);
            assert!(host
                .certify(&mut clock, (rev + 1, Input::Seal(Axis, Breakdown)), true)
                .is_err());
        }
    }
}

fn denied(host: &mut Handover<'_>, clock: &mut FullClock, action: A) {
    let actor = clock.view().actor().unwrap();
    let before = *clock;
    let journal = host.commands.clone();
    let history = host.history.clone();
    let board = host.axis.occupancy.clone();
    let foot = host.foot;
    let rev = clock.view().revision;
    let mut seat = host.seat(clock, actor).unwrap();
    if let A::MoveTo(hex) = action {
        assert!(!seat.can_move_to(hex));
    }
    assert_eq!(
        seat.submit(h::Order {
            revision: rev,
            action
        }),
        Err(Reject)
    );
    assert_eq!(
        seat.submit(h::Order {
            revision: rev - 1,
            action: A::Hold
        }),
        Err(Reject)
    );
    assert_eq!(*clock, before);
    assert_eq!(host.commands, journal);
    assert_eq!(host.history, history);
    assert_eq!(host.axis.occupancy, board);
    assert_eq!(host.foot, foot);
}

#[test]
fn no_shortcuts_or_implicit_patrol_and_no_new_clock() {
    let mut case = Case::new();
    case.rules.after_patrol = fc::AfterPatrol::NextStage;
    assert!(matches!(
        case.begin(Stayed, &[], Reading::RetainXxi, Reading::RetainXxi),
        Err(Error::WrongWindow)
    ));
    case.rules = RULES;
    let (mut host, mut clock) = case.start(Stayed, &[]);
    let mut other = FullClock::new(RULES);
    let rev = clock.view().revision;
    assert!(host.view(&other, Axis).is_none());
    assert!(host.clear(&mut other, rev, C::Convoy, true).is_err());
    assert!(host.clear(&mut clock, rev, C::Rail, true).is_err());
    assert!(host.clear(&mut clock, rev, C::Convoy, false).is_err());
    assert!(host
        .certify(&mut clock, (rev, Input::Complete(TruckConvoy)), true)
        .is_err());
    assert!(host.commands().is_empty());
    to_patrol(&mut host, &mut clock);
    let rev = clock.view().revision;
    assert!(host
        .clear(&mut clock, rev, C::Patrol(Patrol::Unresolved), true)
        .is_err());
    assert!(host.seat(&mut clock, Commonwealth).is_none());
    clear(&mut host, &mut clock, C::Patrol(Patrol::NoCombatAnywhere));
    assert!(host
        .clear(
            &mut clock,
            rev,
            C::Patrol(Patrol::CommonwealthAntiArmorOrCloseAssault),
            true
        )
        .is_err());
    denied(&mut host, &mut clock, A::DeclineMaintenance);
    submit(&mut host, &mut clock, A::DeclinePatrol);
    assert_eq!(clock.view().required, Required::Host(ReserveDesignation));
    assert!(host.seat(&mut clock, Axis).is_none());
    clear(&mut host, &mut clock, C::Designate);
    denied(&mut host, &mut clock, A::MoveTo(TO));
    submit(&mut host, &mut clock, A::NoReserves);
    clear(&mut host, &mut clock, C::Movement { permitted: false });
    denied(&mut host, &mut clock, A::MoveTo(TO));
    submit(&mut host, &mut clock, A::Hold);
    assert!(!host.finish().unwrap().eligible);
    assert_eq!(host.foot.allowance.spent_half_cp(), 0);
}

#[test]
fn actual_shell_extras_and_capacity_apply_in_both_windows() {
    use Reading::*;
    let mut case = Case::new();
    for (reading, evidence) in [
        (RetainXxi, AttachXx),
        (AttachXx, RetainXxi),
        (StrictSubtraction, StrictSubtraction),
    ] {
        assert!(case.begin(Stayed, &[], reading, evidence).is_err());
    }
    let extra = |id: &str| Member {
        id: id.into(),
        hex: TO.into(),
        occupant: Occupant {
            unit: Unit::Battalion,
            position: crate::stacking::Position::OffRoute,
        },
    };
    for id in ["s02-r06-c06", "s02-r06-c02", "synthetic", "s02-r07-c08 "] {
        case.extras = vec![extra(id)];
        assert!(case.begin(Stayed, &[], RetainXxi, RetainXxi).is_err());
    }
    case.extras = ["s02-r07-c08", "s02-r07-c09", "s02-r07-c10", "s02-r08-c01"]
        .map(extra)
        .into();
    let (mut host, mut clock) = case.begin(Stayed, &[], AttachXx, AttachXx).unwrap();
    italy(&mut host, &mut clock);
    denied(&mut host, &mut clock, A::MoveTo("C3819"));
    denied(&mut host, &mut clock, A::MoveTo(FROM));
    submit(&mut host, &mut clock, A::MoveTo(TO));
    assert_eq!(
        host.view(&clock, Commonwealth)
            .unwrap()
            .counters
            .iter()
            .filter(|m| m.hex == TO)
            .count(),
        6
    );
    case.extras.push(extra("s02-r06-c12"));
    let (mut host, mut clock) = case.start(Stayed, &[Rha]);
    for work in [Breakdown, Position, BarragePlot] {
        for side in [Axis, Commonwealth] {
            sign(&mut host, &mut clock, Input::Seal(side, work));
        }
    }
    sign(&mut host, &mut clock, Input::Complete(BarrageResolution));
    clear(&mut host, &mut clock, C::Retreat { permitted: true });
    denied(&mut host, &mut clock, A::MoveTo(TO));
    let (mut host, mut clock) = case.start(Stayed, &[]);
    italy(&mut host, &mut clock);
    denied(&mut host, &mut clock, A::MoveTo(TO));
    submit(&mut host, &mut clock, A::Hold);
    assert!(host.finish().unwrap().eligible);

    // §9.32 permits foot transit in either direction. The occupied middle
    // hex is never a valid stop. Only the actual order spends CP.
    for (withdrawal, action, hex, spent) in [
        (A::Hold, A::Hold, FROM, 0),
        (A::Hold, A::MoveTo(WEST), WEST, 2),
        (A::MoveTo(WEST), A::Hold, WEST, 2),
        (A::MoveTo(WEST), A::MoveTo(FROM), FROM, 4),
    ] {
        let (mut host, mut clock) = case.start(Stayed, &[Rnf]);
        repeat(&mut host, &mut clock, withdrawal);
        italy(&mut host, &mut clock);
        denied(&mut host, &mut clock, A::MoveTo(TO));
        let beyond = if withdrawal == A::Hold { WEST } else { FROM };
        assert!(host.seat(&mut clock, Axis).unwrap().can_move_to(beyond));
        submit(&mut host, &mut clock, action);
        let finish = host.finish().unwrap();
        assert_eq!(finish.hex, hex);
        assert!(finish.eligible);
        assert_eq!(host.foot.allowance.spent_half_cp(), 2 * spent);
        assert_eq!(case.recover(&host, &clock).recover(&host).unwrap(), host);
    }
}

#[test]
fn pins_locks_and_shortages_survive_both_portions_without_public_disclosure() {
    for (pinned, locked, dry, cohesion, mobile) in [
        (true, false, false, 0, true),
        (false, true, false, 0, false),
        (false, false, true, -9, true),
        (false, false, true, -10, false),
        (false, false, false, -26, false),
    ] {
        let mut case = Case::new();
        case.pinned = pinned;
        case.locked = locked;
        case.dry = dry;
        case.cohesion = cohesion;
        let (mut host, mut clock) = case.start(Stayed, &[Rnf]);
        let prior = host.foot;
        repeat(&mut host, &mut clock, A::Hold);
        italy(&mut host, &mut clock);
        assert_eq!(host.foot, prior);
        assert_eq!(host.foot.capped_at_cpa(), dry);
        assert_eq!(host.foot.allowance.cohesion(), i64::from(cohesion));
        assert_eq!(host.seat(&mut clock, Axis).unwrap().can_move_to(TO), mobile);
        if mobile {
            submit(&mut host, &mut clock, A::MoveTo(TO));
            assert_eq!(host.foot.allowance.spent_half_cp(), 2);
        } else {
            denied(&mut host, &mut clock, A::MoveTo(TO));
            submit(&mut host, &mut clock, A::Hold);
        }
        assert_eq!(host.finish().unwrap().eligible, mobile);
        assert!(host.view(&clock, Commonwealth).unwrap().axis.is_none());
        assert_eq!(case.recover(&host, &clock).recover(&host).unwrap(), host);
    }
}

#[test]
fn partial_and_complete_replay_bind_seal_order_reading_decisions_and_private_clearances() {
    let case = Case::new();
    let (mut host, mut clock) = case.start(Retreated, &[Rha]);
    let before = clock.view();
    sign(&mut host, &mut clock, Input::Seal(Commonwealth, Breakdown));
    assert_eq!(host.view(&clock, Axis).unwrap().clock, before);
    assert_eq!(case.recover(&host, &clock).recover(&host).unwrap(), host);
    let rev = clock.view().revision;
    assert!(host
        .certify(
            &mut clock,
            (rev, Input::Seal(Commonwealth, Breakdown)),
            true
        )
        .is_err());
    let (mut host, mut clock) = case.start(Retreated, &[Rha]);
    repeat(&mut host, &mut clock, A::MoveTo(WEST));
    italy(&mut host, &mut clock);
    assert_eq!(case.recover(&host, &clock).recover(&host).unwrap(), host);
    submit(&mut host, &mut clock, A::MoveTo(TO));
    let mut replay = case.recover(&host, &clock);
    let alternate = h::Facts {
        reading: Reading::AttachXx,
        ..host.facts.clone()
    };
    replay.facts = &alternate;
    assert!(replay.recover(&host).is_err());
    for variant in 0..4 {
        let mut commands = host.commands.clone();
        match variant {
            0 => commands.swap(0, 1),
            1 => {
                let last = commands.last_mut().unwrap();
                let h::Command::Ordered(_, order) = last else {
                    panic!()
                };
                order.action = A::Hold;
            }
            2 => {
                let h::Command::Ordered(actor, _) = commands.last_mut().unwrap() else {
                    panic!()
                };
                *actor = Commonwealth;
            }
            _ => {
                commands.remove(commands.len() - 2);
            }
        }
        let mut replay = case.recover(&host, &clock);
        replay.commands = &commands;
        assert!(replay.recover(&host).is_err());
    }
    let mut earlier = host.original.commands.clone();
    earlier.swap(0, 1);
    let mut replay = case.recover(&host, &clock);
    replay.continuation.commands = &earlier;
    assert!(replay.recover(&host).is_err());
}

#[test]
fn fresh_withdrawal_is_private_and_pin_cap_uses_the_same_allowance() {
    let mut case = Case::new();
    case.pinned = true;
    let (mut host, mut clock) = case.start(Stayed, &[Rnf]);
    for work in [Breakdown, Position, BarragePlot] {
        for side in [Axis, Commonwealth] {
            sign(&mut host, &mut clock, Input::Seal(side, work));
        }
    }
    sign(&mut host, &mut clock, Input::Complete(BarrageResolution));
    let public = host.view(&clock, Commonwealth).unwrap().counters;
    clear(&mut host, &mut clock, C::Retreat { permitted: true });
    denied(&mut host, &mut clock, A::MoveTo(TO));
    assert_eq!(host.view(&clock, Commonwealth).unwrap().counters, public);
    submit(&mut host, &mut clock, A::Hold);
    assert!(host.restriction.is_none());
    let mut projected = host.foot;
    for _ in 0..4 {
        projected = h::charge(projected, false, true).unwrap();
    }
    // At four CP a pinned VI can pay for one entry, but not two.
    let board = &host.axis.occupancy;
    assert!(h::project(projected, board, FROM, TO, false, true).is_some());
    assert!(h::project(projected, board, FROM, WEST, false, true).is_none());
    assert!(h::project(projected, board, FROM, WEST, false, false).is_some());
    projected = h::charge(projected, false, true).unwrap();
    assert_eq!(projected.allowance.remaining_half_cp(), 10);
    assert!(h::charge(projected, false, true).is_none());
    assert!(h::charge(projected, false, false).is_some());
    assert_eq!(host.foot.allowance.spent_half_cp(), 0);
}
