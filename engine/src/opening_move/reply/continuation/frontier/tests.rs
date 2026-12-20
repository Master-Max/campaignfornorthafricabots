use super::super::{self as continuation, Action};
use super::*;
use crate::opening_move::reply;
use crate::{
    foot_supply::WithoutStores,
    full_clock::{self as fc, Segment},
    opening_move::{Approach, Cargo, Loads},
    setup::first_line::{self as fl, Points},
    weather::Weather,
};
use Decision::{Retreated, Stayed};
use Parent::{Rha, Rnf};

const QUIET: continuation::Facts = continuation::Facts {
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
}

impl Case {
    fn new(carrier: Parent) -> Self {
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
        }
    }

    fn run(&self, p: Plan) -> Run<'_> {
        let mut clock = FullClock::new(RULES);
        let start = Start::bind(RULES, &clock, &self.libya).unwrap();
        let mut history = vec![];
        let fuel = p.fuel;
        let parent = self.carrier;
        let rnf_water = if parent == Rnf { 11 } else { 4 };
        let facts = opening::Facts {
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
        };
        let mut ammo = ammo::Ammunition::open(
            ammo::Start {
                setup: &self.setup,
                ledger: &self.ledger,
                strength: &self.strength,
                facts: &facts,
            },
            &clock,
        )
        .unwrap();
        ammo.seat(&clock, Commonwealth)
            .unwrap()
            .submit(ammo::Order {
                revision: 0,
                choice: ammo::Choice::Load(p.lights.map(|points| Cargo { parent, points })),
            })
            .unwrap();
        let mut italian =
            italy::Ledger::open(self.libya.completed().unwrap(), RULES, p.italy).unwrap();
        loop {
            let v = clock.view();
            if v.required == Required::Joint(Work::Supply) {
                italian
                    .seat(&clock, &history, Axis)
                    .unwrap()
                    .submit(italy::Order {
                        revision: v.revision,
                        personal: p.personal,
                    })
                    .unwrap();
                ammo.seat(&clock, Commonwealth)
                    .unwrap()
                    .submit(ammo::Order {
                        revision: v.revision,
                        choice: ammo::Choice::Distribute(p.issue),
                    })
                    .unwrap();
            }
            let mut apply = |input| {
                let revision = clock.view().revision;
                history.push((revision, input));
                ammo.advance(&mut clock, revision, input).unwrap();
            };
            match v.required {
                Required::DetermineInitiative => apply(Input::Initiative(Axis)),
                Required::ChooseOrder(Axis) => apply(Input::Decide(Axis, fc::Decision::Second)),
                Required::ArrangeOrganization => apply(Input::Arrange(Segment::PRINTED)),
                Required::Host(Work::Movement { .. }) => break,
                Required::Host(work) => apply(Input::Complete(work)),
                Required::Joint(work) => {
                    apply(Input::Seal(Axis, work));
                    apply(Input::Seal(Commonwealth, work));
                }
                _ => panic!(),
            }
        }

        let journal = italian.journal().unwrap().clone();
        let closed = italian.finish(&clock, &history).unwrap();
        let mut opening = OpeningMove::open(
            &self.setup,
            &clock,
            &self.ledger,
            &self.strength,
            facts.clone(),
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
        history.push(opening.record().unwrap().step);

        ammo.follow(&clock, &opening).unwrap();
        let first_stop = ammo.seat(&clock, Commonwealth).unwrap().view().clone();
        let events = ammo.history().to_vec();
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
            reply::Facts {
                unchanged: true,
                one_retained: true,
                extras: vec![],
                clear: true,
                no_local_barrage: true,
                other_retreats_complete: true,
                pinned: false,
                locked: false,
                permitted: true,
                supply: Some(closed.evidence().unwrap()),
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
            .submit(reply::Order {
                revision,
                decision: p.decision,
            })
            .unwrap();

        let mut repeat =
            Continuation::open(host, &clock, &self.ledger, &self.strength, QUIET).unwrap();
        choice(&mut repeat, &mut clock);
        submit(&mut repeat, &mut clock, Action::Repeat).unwrap();
        Run {
            case: self,
            repeat,
            clock,
            journal,
            closed,
            first_stop,
            events,
        }
    }
}
struct Run<'s> {
    case: &'s Case,
    repeat: Continuation<'s>,
    clock: FullClock,
    journal: italy::Journal,
    closed: italy::Closed<'s>,
    first_stop: ammo::View,
    events: Vec<ammo::Event>,
}

impl<'s> Run<'s> {
    fn replay(&self, facts: Facts) -> Replay<'_, 's> {
        let host = &self.repeat;
        let reply = host.reply();
        Replay {
            archive: Archive {
                events: &self.events,
                first_stop: &self.first_stop,
                italian_order: &self.journal,
                closed: &self.closed,
            },
            facts,
            attempt: None,
            repeat: continuation::Replay {
                reply: reply::Replay {
                    start: Start::bind(RULES, &FullClock::new(RULES), &self.case.libya).unwrap(),
                    setup: &self.case.setup,
                    ledger: &self.case.ledger,
                    strength: &self.case.strength,
                    movement: &reply.movement,
                    facts: &reply.facts,
                    history: reply.history(),
                    effect: reply.effect(),
                    terminal: &reply.clock,
                },
                facts: QUIET,
                commands: host.commands(),
                terminal: &self.clock,
            },
        }
    }
    fn open(&self, facts: Facts) -> Frontier<'s> {
        let r = self.replay(facts);
        Frontier::open(&self.repeat, &r.repeat, r.archive, facts).unwrap()
    }
    fn order(&self, parent: Parent) -> Order {
        Order {
            revision: self.clock.view().revision,
            occupancy_revision: self.repeat.own.occupancy.revision,
            parent,
        }
    }
    fn check(&self, facts: Facts, parent: Parent) -> Finding {
        let mut host = self.open(facts);
        let order = self.order(parent);
        let mut r = self.replay(facts);
        assert_eq!(r.recover(&host).unwrap(), host);
        let mut seat = host.seat(&self.clock, Commonwealth).unwrap();
        let q = seat.quote(parent);
        seat.submit(order).unwrap();
        assert_eq!(seat.submit(order), Err(Reject));
        assert_eq!(host.repeat, self.repeat);
        assert_eq!(host.closed, self.closed);
        assert_eq!(host.first_stop, self.first_stop);
        assert!(host.seat(&self.clock, Commonwealth).is_none());
        let finding = host.finding().unwrap();
        assert_eq!(finding.quote, q);
        r.attempt = Some((Commonwealth, order));
        assert_eq!(r.recover(&host).unwrap(), host);
        finding
    }
}
fn certify(host: &mut Continuation<'_>, clock: &mut FullClock, input: Input) {
    let step = (clock.view().revision, input);
    host.certify(clock, step, true).unwrap();
}

fn choice(host: &mut Continuation<'_>, clock: &mut FullClock) {
    let restriction = host.reply().effect().unwrap().restriction;
    for work in [Work::ForceAssignment, Work::AntiArmorFire] {
        let before = clock.view();
        certify(host, clock, Input::Seal(Axis, work));
        assert_eq!(host.view(clock, Commonwealth).unwrap().clock, before);
        assert_eq!(
            host.view(clock, Axis).unwrap().axis.unwrap().restriction,
            restriction
        );
        certify(host, clock, Input::Seal(Commonwealth, work));
    }
    certify(host, clock, Input::Complete(Work::AntiArmorLosses));
    assert_eq!(
        host.view(clock, Axis).unwrap().axis.unwrap().restriction,
        restriction
    );
    certify(host, clock, Input::Complete(Work::CloseAssault));
    assert_eq!(
        host.view(clock, Axis).unwrap().axis.unwrap().restriction,
        None
    );
    certify(host, clock, Input::Complete(Work::ReserveRelease));
    assert_eq!(clock.view().required, Required::ChooseCycle(Commonwealth));
}

fn submit(
    host: &mut Continuation<'_>,
    clock: &mut FullClock,
    action: Action,
) -> Result<(), Reject> {
    let mut seat = host.seat(clock, Commonwealth).unwrap();
    let view = seat.view();
    assert!(view.axis.is_none());
    let order = continuation::Order {
        revision: view.clock.revision,
        occupancy_revision: view.commonwealth.unwrap().occupancy.revision,
        action,
    };
    seat.submit(order)
}

#[derive(Clone, Copy)]
struct Plan {
    decision: Decision,
    lights: [u32; 2],
    issue: ammo::Issue,
    fuel: u32,
    italy: italy::Facts,
    personal: [u32; 6],
}
impl Default for Plan {
    fn default() -> Self {
        Self {
            decision: Stayed,
            lights: [2, 2],
            issue: ammo::Issue::default(),
            fuel: 35,
            italy: italy::Facts {
                cargo: italy::Cargo::WITNESS,
                hq: italy::HqCost::UnitsOnly,
                stores_access: italy::Access::SameHex,
                water_access: italy::Access::SameHex,
                ammo_access: italy::Access::SameHex,
                users: italy::Users {
                    tanks: 9,
                    artillery: 12,
                    hq_guns: 2,
                    light: 15,
                    medium: 15,
                },
                weather: Weather::Normal,
                initial_cohesion: 0,
                without_stores: WithoutStores::MissPasta,
            },
            personal: [5, 5, 5, 0, 0, 0],
        }
    }
}
const BORDER: Facts = Facts {
    projection: Projection::BorderAndMayEnter,
    dump: Dump::Absent,
    unchanged: true,
    division_cohesion: Some(0),
};
const STOP: Entry = Entry::RequiresReactionCheck {
    mandatory_stop: true,
};
const CLEAR: Entry = Entry::RequiresReactionCheck {
    mandatory_stop: false,
};

#[test]
fn travelling_loads_only_and_no_automatic_spending() {
    for (carrier, bill, other_bill) in [(Rnf, 10, 6), (Rha, 13, 3)] {
        let case = Case::new(carrier);
        let run = case.run(Plan::default());
        let owner = run.check(BORDER, carrier);
        assert_eq!(owner.entry, STOP);
        assert_eq!(
            owner.quote.unwrap(),
            Quote {
                half_cp: 4,
                fuel: bill,
                issued: 0,
                aboard: 4,
                other_parent_aboard: 0
            }
        );
        let partner = run.check(BORDER, carrier.other());
        assert_eq!(
            partner.quote.unwrap(),
            Quote {
                half_cp: 4,
                fuel: other_bill,
                issued: 0,
                aboard: 0,
                other_parent_aboard: 4
            }
        );
        assert_eq!(partner.entry, Entry::DryLeaderBarred);
    }
}

#[test]
fn issues_travel_with_their_toe_and_residue_is_not_a_paid_use() {
    let case = Case::new(Rnf);
    let mut p = Plan::default();
    p.issue.rnf[0] = [2, 0];
    p.issue.rha[0] = [0, 2];
    let run = case.run(p);
    for parent in [Rnf, Rha] {
        let f = run.check(BORDER, parent);
        assert_eq!(f.entry, STOP);
        let q = f.quote.unwrap();
        assert_eq!((q.issued, q.aboard, q.other_parent_aboard), (2, 0, 0));
    }
    p.issue.rnf[0] = [0, 0];
    p.issue.rha[0] = [2, 1];
    let gun = case.run(p);
    let one = gun.check(BORDER, Rnf);
    assert_eq!(one.entry, Entry::ResidualPoint);
    assert_eq!(one.quote.unwrap().aboard, 1);
    let three = gun.check(BORDER, Rha);
    assert_eq!(three.entry, STOP);
    assert_eq!(three.quote.unwrap().issued, 3);
    assert_eq!(gun.first_stop.personal.unwrap().rha[0], [2, 1]);
}

#[test]
fn no_virtual_escort_or_dump_and_no_inferred_terrain() {
    let case = Case::new(Rha);
    let run = case.run(Plan {
        lights: [0, 0],
        ..Plan::default()
    });
    for (dump, expected) in [
        (Dump::Unknown, Entry::UnresolvedDump),
        (Dump::Dummy, Entry::DryLeaderBarred),
        (Dump::Absent, Entry::DryLeaderBarred),
        (Dump::Real { remaining: 0 }, Entry::UnresolvedDump),
        (Dump::Real { remaining: 1 }, Entry::UnresolvedDump),
        (Dump::Real { remaining: 500 }, STOP),
    ] {
        assert_eq!(run.check(Facts { dump, ..BORDER }, Rnf).entry, expected);
    }
    for (projection, control, entry) in [
        (
            Projection::Unknown,
            Control::UnresolvedTerrain,
            Entry::UnresolvedControl,
        ),
        (Projection::Escarpment, Control::None, CLEAR),
        (Projection::CannotEnter, Control::None, CLEAR),
        (
            Projection::BorderAndMayEnter,
            Control::Projects,
            Entry::DryLeaderBarred,
        ),
    ] {
        let f = run.check(
            Facts {
                projection,
                ..BORDER
            },
            Rnf,
        );
        assert_eq!((f.control, f.entry), (control, entry));
        assert!(f.vi_adjacent);
    }
    for facts in [
        Facts {
            unchanged: false,
            ..BORDER
        },
        Facts {
            dump: Dump::Real { remaining: 501 },
            ..BORDER
        },
    ] {
        let r = run.replay(facts);
        assert_eq!(
            Frontier::open(&run.repeat, &r.repeat, r.archive, facts),
            Err(Error::Unconfirmed)
        );
    }
}

#[test]
fn live_vi_and_division_funding_are_distinct() {
    let case = Case::new(Rha);
    for decision in [Stayed, Retreated] {
        let mut p = Plan {
            decision,
            ..Plan::default()
        };
        let full = case.run(p);
        let f = full.check(BORDER, Rnf);
        assert_eq!(f.retained_issued, 10);
        assert_eq!(f.vi_adjacent, decision == Stayed);
        assert_eq!(f.vi_issued_here, if decision == Stayed { 5 } else { 0 });
        assert_eq!(f.entry, Entry::DryLeaderBarred);
        for (cohesion, expected) in [
            (None, Control::UnresolvedStrength),
            (Some(-26), Control::None),
            (Some(-25), Control::Projects),
        ] {
            assert_eq!(
                full.check(
                    Facts {
                        division_cohesion: cohesion,
                        ..BORDER
                    },
                    Rnf
                )
                .control,
                expected
            );
        }

        p.personal = [5, 5, 0, 0, 0, 0];
        p.italy.cargo.ammo = [2, 2, 2, 2, 2, 0, 0, 0];
        let ten = case.run(p).check(BORDER, Rnf);
        assert_eq!(
            ten.control,
            if decision == Stayed {
                Control::Projects
            } else {
                Control::UnresolvedStrength
            }
        );

        p.personal = [0, 5, 0, 0, 0, 0];
        p.italy.cargo.ammo = [2, 2, 1, 0, 0, 0, 0, 0];
        assert_eq!(case.run(p).check(BORDER, Rnf).entry, CLEAR);
        p.personal = [0; 6];
        let pooled = case.run(p).check(BORDER, Rnf);
        assert_eq!(pooled.unallocated, 5);
        assert_eq!(pooled.control, Control::UnresolvedStrength);
        p.italy.cargo.ammo = [0; 8];
        assert_eq!(case.run(p).check(BORDER, Rnf).entry, CLEAR);
    }
}

#[test]
fn quotes_recheck_the_first_paid_stop_and_repeat_must_be_fresh() {
    for (carrier, parent, minimum) in [
        (Rnf, Rnf, 28),
        (Rnf, Rha, 24),
        (Rha, Rnf, 20),
        (Rha, Rha, 31),
    ] {
        let case = Case::new(carrier);
        let low = case.run(Plan {
            fuel: minimum - 1,
            ..Plan::default()
        });
        let f = low.check(BORDER, parent);
        assert_eq!((f.quote, f.entry), (None, Entry::DepartureUnavailable));
        let mut run = case.run(Plan {
            fuel: minimum,
            ..Plan::default()
        });
        let q = run.check(BORDER, parent).quote.unwrap();
        assert_eq!(q.fuel, run.repeat.own.fuel.unwrap().points);
        let clock = run.clock;
        submit(&mut run.repeat, &mut run.clock, Action::Move(parent)).unwrap();
        assert_eq!(clock, run.clock);
        let r = run.replay(BORDER);
        assert_eq!(
            Frontier::open(&run.repeat, &r.repeat, r.archive, BORDER),
            Err(Error::WrongWindow)
        );
    }
}

#[test]
fn private_findings_are_indistinguishable_even_on_denial() {
    let case = Case::new(Rha);
    let funded = case.run(Plan::default());
    let mut p = Plan {
        personal: [0; 6],
        ..Plan::default()
    };
    p.italy.cargo.ammo = [0; 8];
    let dry = case.run(p);
    let mut a = funded.open(BORDER);
    let mut b = dry.open(BORDER);
    let clock = &funded.clock;
    assert_eq!(a.view(clock, Commonwealth), b.view(clock, Commonwealth));
    let axis = a.view(clock, Axis).unwrap();
    assert!(
        axis.repeat.commonwealth.is_none() && axis.first_stop.is_none() && axis.own_dump.is_none()
    );
    assert_eq!(axis.italian.unwrap(), funded.closed.audit().after);
    let changed = case.run(Plan {
        lights: [0, 0],
        ..Plan::default()
    });
    assert_eq!(axis, changed.open(BORDER).view(clock, Axis).unwrap());
    let order = funded.order(Rnf);
    for host in [&mut a, &mut b] {
        assert!(host.seat(clock, Axis).is_none());
        assert!(host.seat(&FullClock::new(RULES), Commonwealth).is_none());
        let mut seat = host.seat(clock, Commonwealth).unwrap();
        let v = seat.view();
        assert!(v.italian.is_none() && v.repeat.axis.is_none());
        assert_eq!(v.first_stop, Some(&funded.first_stop));
        assert_eq!(
            seat.submit(Order {
                revision: 0,
                ..order
            }),
            Err(Reject)
        );
        assert_eq!(
            seat.submit(Order {
                occupancy_revision: 0,
                ..order
            }),
            Err(Reject)
        );
        assert_eq!(seat.submit(order), Ok(()));
        assert_eq!(
            seat.view().repeat,
            funded.repeat.view(clock, Commonwealth).unwrap()
        );
    }
    assert_eq!(a.finding().unwrap().entry, Entry::DryLeaderBarred);
    assert_eq!(b.finding().unwrap().entry, CLEAR);
    assert_eq!(a.view(clock, Commonwealth), b.view(clock, Commonwealth));
    assert_eq!(a.repeat, funded.repeat);
    assert_eq!(b.repeat, dry.repeat);
}

#[test]
fn original_records_required_even_when_clocks_receipts_or_totals_agree() {
    let case = Case::new(Rha);
    let run = case.run(Plan::default());
    let mut host = run.open(BORDER);
    let order = run.order(Rnf);
    host.seat(&run.clock, Commonwealth)
        .unwrap()
        .submit(order)
        .unwrap();
    let replay = || {
        let mut r = run.replay(BORDER);
        r.attempt = Some((Commonwealth, order));
        r
    };
    let mut r = replay();
    r.attempt = Some((Axis, order));
    assert!(r.recover(&host).is_err());
    r.attempt = Some((Commonwealth, run.order(Rha)));
    assert!(r.recover(&host).is_err());
    let mut r = replay();
    r.facts.dump = Dump::Dummy;
    assert!(r.recover(&host).is_err());
    let mut r = replay();
    r.archive.events = &[];
    assert!(r.recover(&host).is_err());
    let mut missing = run.first_stop.clone();
    missing.personal = None;
    let mut r = replay();
    r.archive.first_stop = &missing;
    assert!(r.recover(&host).is_err());
    let mut swapped = run.events.clone();
    let i = swapped
        .iter()
        .position(|event| {
            matches!(
                event,
                ammo::Event::Clock(_, Input::Seal(Axis, Work::Stores))
            )
        })
        .unwrap();
    swapped.swap(i, i + 1);
    let mut r = replay();
    r.archive.events = &swapped;
    assert!(r.recover(&host).is_err());
    let retreat = case.run(Plan {
        decision: Retreated,
        ..Plan::default()
    });
    assert_eq!(retreat.clock, run.clock);
    let mut r = replay();
    r.repeat = retreat.replay(BORDER).repeat;
    assert!(r.recover(&host).is_err());
    let mut revised = Plan::default();
    revised.italy.hq = italy::HqCost::PlusGuns;
    let more_stores = case.run(revised);
    assert_eq!(more_stores.journal, run.journal);
    assert_eq!(more_stores.closed.evidence(), run.closed.evidence());
    let mut r = replay();
    r.archive.closed = &more_stores.closed;
    assert!(r.recover(&host).is_err());
    let mut commands = run.repeat.commands.clone();
    commands.swap(0, 1);
    let mut r = replay();
    r.repeat.commands = &commands;
    assert!(r.recover(&host).is_err());

    let changed = case.run(Plan {
        personal: [5, 5, 0, 5, 0, 0],
        ..Plan::default()
    });
    assert_eq!(changed.clock, run.clock);
    assert_eq!(changed.closed.evidence(), run.closed.evidence());
    let mut r = replay();
    r.archive.italian_order = &changed.journal;
    assert!(r.recover(&host).is_err());
    r.archive.closed = &changed.closed;
    assert!(r.recover(&host).is_err());
    let mut p = Plan::default();
    p.issue.rha[0] = [0, 2];
    let reassigned = case.run(p);
    let mut r = replay();
    r.archive.events = &reassigned.events;
    r.archive.first_stop = &reassigned.first_stop;
    assert!(r.recover(&host).is_err());
    let without_vi = case.run(Plan {
        personal: [5, 0, 5, 0, 0, 0],
        ..Plan::default()
    });
    let mut r = replay();
    r.archive.italian_order = &without_vi.journal;
    r.archive.closed = &without_vi.closed;
    assert_eq!(
        Frontier::open(&run.repeat, &r.repeat, r.archive, BORDER),
        Err(Error::ReplayMismatch)
    );
}

mod paid;
#[path = "arrival/tests.rs"]
mod response;
