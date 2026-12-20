//! Actual GT1 setup and funded movement, adapted from frontier and handover tests.
use super::*;
use crate::opening_move::reply;
use crate::opening_move::reply::continuation::handover::stage::Archive;
use crate::opening_move::reply::continuation::{
    self,
    handover::{self as h, Action as A, Clearance as C},
    Action,
};
use crate::{
    foot_supply::WithoutStores,
    full_clock::{self as fc, Segment},
    opening_move::{Approach, Cargo, Loads},
    setup::first_line::{self as fl, Points},
    weather::Weather,
};
use Parent::Rha;
use Work::{
    AntiArmorFire, AntiArmorLosses, BarragePlot, BarrageResolution, Breakdown, CloseAssault,
    ForceAssignment, Position, ReserveRelease,
};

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

#[derive(Clone, Copy, PartialEq)]
pub(super) enum History {
    Original,
    LessWater,
    OtherRecipients,
    LaterIssue,
    LeaveAboard,
    Plain,
}

pub(super) struct Case {
    setup: Setup,
    ledger: FirstLineLedger,
    strength: OpeningStrength,
    libya: deployment::Ledger,
}

impl Case {
    pub(super) fn new() -> Self {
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
        let shares = vec![
            fl::Share {
                front: "s07-r06-c15".into(),
                points: lift,
            },
            fl::Share {
                front: "s07-r04-c08".into(),
                points: Points {
                    light: 5,
                    medium: 2,
                    heavy: 0,
                },
            },
        ];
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
        }
    }

    fn replay<'a, 's>(&'s self, host: &'a Continuation<'s>) -> continuation::Replay<'a, 's> {
        let reply = host.reply();
        continuation::Replay {
            reply: reply::Replay {
                start: Start::bind(RULES, &FullClock::new(RULES), &self.libya).unwrap(),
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
            terminal: &host.clock,
        }
    }

    pub(super) fn run(&self, decision: Decision, movers: &[Parent], last: A, dry: bool) -> Run<'_> {
        self.run_with(decision, movers, last, dry, History::Original)
    }

    pub(super) fn run_with(
        &self,
        decision: Decision,
        movers: &[Parent],
        last: A,
        dry: bool,
        variant: History,
    ) -> Run<'_> {
        let access = if dry {
            italy::Access::AttachedOnly
        } else {
            italy::Access::SameHex
        };
        let manifest = italy::Facts {
            cargo: italy::Cargo {
                water: if variant == History::LessWater {
                    [40, 36]
                } else {
                    [40; 2]
                },
                ..italy::Cargo::WITNESS
            },
            hq: italy::HqCost::UnitsOnly,
            stores_access: access,
            water_access: access,
            ammo_access: italy::Access::SameHex,
            users: italy::Users {
                tanks: 9,
                artillery: 12,
                hq_guns: 2,
                light: 15,
                medium: 15,
            },
            weather: Weather::Normal,
            initial_cohesion: -7,
            without_stores: WithoutStores::MissPasta,
        };
        let mut clock = FullClock::new(RULES);
        let start = Start::bind(RULES, &clock, &self.libya).unwrap();
        let mut history = vec![];
        let parent = Rha;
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
                fuel: Some(Cargo { parent, points: 35 }),
                water: Cargo { parent, points: 20 },
                rnf_water: 4,
                rha_water: 13,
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
                choice: ammo::Choice::Load([Cargo { parent, points: 2 }; 2]),
            })
            .unwrap();
        let mut italian =
            italy::Ledger::open(self.libya.completed().unwrap(), RULES, manifest).unwrap();
        loop {
            let v = clock.view();
            if v.required == Required::Joint(Work::Supply) {
                italian
                    .seat(&clock, &history, Axis)
                    .unwrap()
                    .submit(italy::Order {
                        revision: v.revision,
                        personal: if variant == History::OtherRecipients {
                            [5, 5, 0, 5, 0, 0]
                        } else {
                            [5, 5, 5, 0, 0, 0]
                        },
                    })
                    .unwrap();
                if variant == History::LaterIssue {
                    let input = Input::Seal(Axis, Work::Supply);
                    history.push((v.revision, input));
                    ammo.advance(&mut clock, v.revision, input).unwrap();
                }
                ammo.seat(&clock, Commonwealth)
                    .unwrap()
                    .submit(ammo::Order {
                        revision: v.revision,
                        choice: ammo::Choice::Distribute(ammo::Issue {
                            rnf: if variant == History::LeaveAboard {
                                [[0; 2]; 3]
                            } else {
                                [[1, 1], [0, 0], [0, 0]]
                            },
                            ..ammo::Issue::default()
                        }),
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
                    if work != Work::Supply || variant != History::LaterIssue {
                        apply(Input::Seal(Axis, work));
                    }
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
            .submit(reply::Order { revision, decision })
            .unwrap();

        let mut repeat =
            Continuation::open(host, &clock, &self.ledger, &self.strength, QUIET).unwrap();

        for work in [Work::ForceAssignment, Work::AntiArmorFire] {
            for side in [Axis, Commonwealth] {
                let rev = clock.view().revision;
                repeat
                    .certify(&mut clock, (rev, Input::Seal(side, work)), true)
                    .unwrap();
            }
        }
        for work in [
            Work::AntiArmorLosses,
            Work::CloseAssault,
            Work::ReserveRelease,
        ] {
            let rev = clock.view().revision;
            repeat
                .certify(&mut clock, (rev, Input::Complete(work)), true)
                .unwrap();
        }
        let mut order = |action| {
            let revision = clock.view().revision;
            let occupancy_revision = repeat.own.occupancy.revision;
            repeat
                .seat(&mut clock, Commonwealth)
                .unwrap()
                .submit(continuation::Order {
                    revision,
                    occupancy_revision,
                    action,
                })
                .unwrap();
        };
        if movers.is_empty() {
            order(Action::Finish);
        } else {
            order(Action::Repeat);
            for &m in movers {
                order(Action::Move(m));
            }
            order(Action::Done);
            let rev = clock.view().revision;
            repeat
                .certify(
                    &mut clock,
                    (rev, Input::Complete(Work::Movement { reacting: Axis })),
                    true,
                )
                .unwrap();
        }
        let reading = Reading::RetainXxi;
        let facts = h::Facts {
            reading,
            extras: vec![],
            quiet_patch: true,
            air_pinned: false,
        };
        let mut host = if variant == History::Plain {
            let tank = TankCommand::opening(&self.setup, self.libya.completed().unwrap(), reading)
                .unwrap();
            Handover::open(repeat, &clock, &self.setup, &tank, facts)
        } else {
            Handover::open_funded(
                &repeat,
                &self.replay(&repeat),
                Archive {
                    events: &events,
                    first_stop: &first_stop,
                    italian_order: &journal,
                    closed: &closed,
                },
                facts,
            )
        }
        .unwrap();
        if !movers.is_empty() {
            second_cycle(&mut host, &mut clock);
        }
        for (clearance, action) in [
            (C::Convoy, A::DeclineConvoy),
            (C::Rail, A::DeclineRail),
            (C::Tow, A::DeclineTow),
            (C::Maintain, A::DeclineMaintenance),
            (C::Patrol(Patrol::NoCombatAnywhere), A::DeclinePatrol),
            (C::Designate, A::NoReserves),
            (C::Movement { permitted: true }, last),
        ] {
            clear(&mut host, &mut clock, clearance);
            submit(&mut host, &mut clock, action);
        }
        Run {
            case: self,
            host,
            clock,
            journal,
            closed,
            first_stop,
            events,
        }
    }
}

pub(super) struct Run<'s> {
    case: &'s Case,
    pub(super) host: Handover<'s>,
    pub(super) clock: FullClock,
    journal: italy::Journal,
    pub(super) closed: italy::Closed<'s>,
    pub(super) first_stop: ammo::View,
    events: Vec<ammo::Event>,
}
impl<'s> Run<'s> {
    pub(super) fn replay(&self) -> h::Replay<'_, 's> {
        h::Replay {
            facts: &self.host.facts,
            commands: self.host.commands(),
            terminal: &self.clock,
            continuation: self.case.replay(&self.host.original),
        }
    }
    pub(super) fn archive(&self) -> Archive<'_, 's> {
        Archive {
            events: &self.events,
            first_stop: &self.first_stop,
            italian_order: &self.journal,
            closed: &self.closed,
        }
    }
    pub(super) fn open(&self) -> Stage<'s> {
        Stage::open(&self.host, &self.replay(), self.archive()).unwrap()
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

fn second_cycle(host: &mut Handover<'_>, clock: &mut FullClock) {
    for work in [Breakdown, Position, BarragePlot] {
        for side in [Commonwealth, Axis] {
            sign(host, clock, Input::Seal(side, work));
        }
    }
    sign(host, clock, Input::Complete(BarrageResolution));
    clear(host, clock, C::Retreat { permitted: true });
    submit(host, clock, A::Hold);
    for work in [ForceAssignment, AntiArmorFire] {
        for side in [Axis, Commonwealth] {
            sign(host, clock, Input::Seal(side, work));
        }
    }
    sign(host, clock, Input::Complete(AntiArmorLosses));
    sign(host, clock, Input::Complete(CloseAssault));
    sign(host, clock, Input::Complete(ReserveRelease));
    submit(host, clock, A::Finish);
}
