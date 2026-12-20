//! opening-repeat.md. Real §59 orders, authenticated IV and V.C receipts,
//! opening departures, seals and the Italian H.3.c order precede every case.
use super::*;
use crate::{
    foot_supply::{Evidence, Issue, Ration, Receipt, Source, Stock, WithoutStores},
    full_clock::{self as fc, Segment},
    opening_move::{Approach, Cargo, Loads, NoDraw},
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

    fn settled(&self, fuel: u32, decision: Decision) -> (Reply<'_>, FullClock) {
        let mut clock = FullClock::new(RULES);
        let start = Start::bind(RULES, &clock, &self.libya).unwrap();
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
                            pasta: 1,
                        }),
                        Work::Water => Some(Issue::Water(1)),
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
        let rnf_water = if parent == Rnf { 11 } else { 4 };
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
            super::super::Facts {
                unchanged: true,
                one_retained: true,
                extras: vec![],
                clear: true,
                no_local_barrage: true,
                other_retreats_complete: true,
                pinned: false,
                locked: false,
                permitted: true,
                supply: Some(Evidence {
                    initial_cohesion: 0,
                    source: Source::DivisionFirstLine(Stock {
                        stores: 20,
                        water: 40,
                        ammo: 5,
                    }),
                    without_stores: WithoutStores::MissPasta,
                    weather: Weather::Normal,
                    receipts,
                }),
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
            .submit(super::super::Order { revision, decision })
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
            reply: super::super::Replay {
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
            terminal,
        }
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
    let order = Order {
        revision: view.clock.revision,
        occupancy_revision: view.commonwealth.unwrap().occupancy.revision,
        action,
    };
    seat.submit(order)
}

fn close(host: &mut Continuation<'_>, clock: &mut FullClock) {
    submit(host, clock, Done).unwrap();
    assert!(host.seat(clock, Commonwealth).is_none());
    certify(
        host,
        clock,
        Input::Complete(Work::Movement { reacting: Axis }),
    );
    assert_eq!(clock.view().required, Required::Joint(Work::Breakdown));
    assert_eq!(clock.view().cycle, Some(2));
    assert_eq!(host.finishes().len(), 4);
    assert_eq!(FullClock::replay(RULES, host.history()).unwrap(), *clock);
}

#[test]
fn both_italian_decisions_survive_the_quiet_closure_and_j_handover() {
    let case = Case::new(Rnf);
    for decision in [Stayed, Retreated] {
        let (mut host, mut clock) = case.open(17, decision);
        let initial = host.own.clone();
        let axis = host.reply().effect().unwrap();
        assert_eq!(axis.half_cp, if decision == Stayed { 0 } else { 2 });
        assert_eq!(axis.restriction.is_some(), decision == Retreated);
        assert_eq!(host.finishes().len(), 2);
        for finish in host.finishes() {
            assert_eq!(finish.hex, "C3821");
            assert_eq!(finish.enemies, ["C3920", "C4020"]);
            assert_eq!(finish.step, host.reply().movement.movement.step);
        }
        choice(&mut host, &mut clock);
        assert_eq!(initial, host.own);
        assert!(host.seat(&mut clock, Axis).is_none());
        assert_eq!(submit(&mut host, &mut clock, Move(Rnf)), Err(Reject));
        submit(&mut host, &mut clock, End).unwrap();
        assert_eq!(clock.view().required, Required::Host(Work::TruckConvoy));
        assert!(host.seat(&mut clock, Commonwealth).is_none());
        assert_eq!(host.own.fuel.unwrap().points, 0);
        assert_eq!(host.own.water.points, 2);
        assert_eq!(host.own.occupancy, initial.occupancy);
        let view = host.view(&clock, Axis).unwrap();
        assert!(view.commonwealth.is_none());
        let own = view.axis.unwrap();
        assert_eq!(own.foot, axis.after);
        assert_eq!(own.decision, Some(decision));
        assert_eq!(own.restriction, None);
        let vi = own.foot.unwrap().front;
        assert_eq!(
            view.counters.iter().find(|c| c.front == vi).unwrap().hex,
            if decision == Stayed { FROM } else { TO }
        );
        assert_eq!(FullClock::replay(RULES, host.history()).unwrap(), clock);
        case.replay(&host, &clock).recover(&host).unwrap();
    }
}

#[test]
fn one_bill_per_segment_and_one_stop_per_mover() {
    for carrier in [Rnf, Rha] {
        let case = Case::new(carrier);
        let (mut host, mut clock) = case.open(35, Retreated);
        choice(&mut host, &mut clock);
        let before = host.own.clone();
        assert_eq!(before.fuel.unwrap().points, 16);
        submit(&mut host, &mut clock, Repeat).unwrap();
        assert_eq!(clock.view().cycle, Some(2));
        assert_eq!(host.own.occupancy, before.occupancy);
        assert_eq!(host.own.fuel, before.fuel);
        assert_eq!(submit(&mut host, &mut clock, End), Err(Reject));
        let first = carrier.other();
        submit(&mut host, &mut clock, Move(first)).unwrap();
        let left = if carrier == Rnf { 10 } else { 13 };
        assert_eq!(host.own.fuel.unwrap().points, left);
        assert_eq!(host.own.unit(carrier), before.unit(carrier));
        assert_eq!(submit(&mut host, &mut clock, Move(first)), Err(Reject));
        let mut host = case.replay(&host, &clock).recover(&host).unwrap();
        submit(&mut host, &mut clock, Move(carrier)).unwrap();
        assert_eq!(host.own.fuel.unwrap().points, 0);
        assert_eq!(host.stops()[0].fuel, 16 - left);
        assert_eq!(host.stops()[1].fuel, left);
        assert_eq!(host.own.water, before.water);
        assert_eq!(host.own.occupancy.revision, 4);
        for parent in [first, carrier] {
            let unit = host.own.unit(parent);
            assert_eq!(host.own.hex(parent), Some("C3720"));
            assert_eq!(unit.spent_fp, 2 * before.unit(parent).spent_fp);
            assert_eq!(unit.water_required, before.unit(parent).water_required);
            assert_eq!(unit.allowance.spent_half_cp(), 8);
            assert_eq!(unit.allowance.cohesion(), 0);
            for (group, bp) in [(unit.lights, 22), (unit.mediums, 16)] {
                if let Some(group) = group {
                    assert_eq!(group.stage.half_bp(), bp);
                    assert_eq!(group.allowance.spent_half_cp(), 8);
                }
            }
        }
        assert!(host
            .stops()
            .iter()
            .flat_map(|s| &s.trucks)
            .all(|t| t.reason == NoDraw::BelowTable));
        close(&mut host, &mut clock);
        assert!(host.finishes()[2..]
            .iter()
            .all(|f| f.hex == "C3720" && f.enemies.contains(&FROM.to_string())));
        let view = host.view(&clock, Axis).unwrap();
        assert!(view.commonwealth.is_none());
        assert_eq!(
            view.axis.unwrap().foot,
            host.reply().effect().unwrap().after
        );
        assert_eq!(view.counters.iter().filter(|c| c.hex == "C3720").count(), 2);
        case.replay(&host, &clock).recover(&host).unwrap();
    }
}

#[test]
fn short_draw_or_departed_carrier_never_undoes_the_first_stop() {
    for carrier in [Rnf, Rha] {
        let case = Case::new(carrier);
        for (fuel, first) in [(20, Rnf), (34, carrier.other()), (35, carrier)] {
            let (mut host, mut clock) = case.open(fuel, Stayed);
            choice(&mut host, &mut clock);
            submit(&mut host, &mut clock, Repeat).unwrap();
            if fuel == 20 && carrier == Rnf {
                for p in [Rnf, Rha] {
                    assert_eq!(submit(&mut host, &mut clock, Move(p)), Err(Reject));
                }
                assert!(host.stops().is_empty());
                assert_eq!(host.own.fuel.unwrap().points, 3);
            } else {
                submit(&mut host, &mut clock, Move(first)).unwrap();
                let after = host.own.clone();
                let left = after.fuel.unwrap().points;
                match fuel {
                    20 => assert_eq!(left, 0),
                    34 => assert_eq!(left, if carrier == Rnf { 9 } else { 12 }),
                    _ => assert_eq!(left, if carrier == Rnf { 6 } else { 3 }),
                }
                assert_eq!(
                    after.hex(carrier),
                    Some(if first == carrier { "C3720" } else { "C3821" })
                );
                assert_eq!(
                    submit(&mut host, &mut clock, Move(first.other())),
                    Err(Reject)
                );
                assert_eq!(host.own, after);
                assert_eq!(host.stops().len(), 1);
            }
            close(&mut host, &mut clock);
            case.replay(&host, &clock).recover(&host).unwrap();
        }
    }
}

#[test]
fn certificates_seats_and_revisions_are_bound_to_the_exact_window() {
    let case = Case::new(Rha);
    let (reply, clock) = case.settled(20, Retreated);
    assert_eq!(
        Continuation::open(
            reply,
            &clock,
            &case.ledger,
            &case.strength,
            Facts {
                clear_route: false,
                ..QUIET
            }
        ),
        Err(Error::Unconfirmed)
    );
    let (reply, clock) = case.settled(20, Retreated);
    assert_eq!(
        Continuation::open(
            reply,
            &clock,
            &case.ledger,
            &case.strength,
            Facts {
                quiet_and_unchanged: false,
                ..QUIET
            }
        ),
        Err(Error::Unconfirmed)
    );
    let (mut host, mut clock) = case.open(20, Retreated);
    let rev = clock.view().revision;
    let initial = clock;
    let step = (rev, Input::Seal(Axis, Work::ForceAssignment));
    assert!(host.seat(&mut clock, Commonwealth).is_none());
    assert_eq!(
        host.certify(&mut clock, step, false),
        Err(Error::Unconfirmed)
    );
    assert_eq!(
        host.certify(&mut clock, (rev, Input::Complete(Work::CloseAssault)), true),
        Err(Error::WrongWindow)
    );
    assert_eq!(
        host.certify(
            &mut clock,
            (rev, Input::Decide(Commonwealth, fc::Decision::Repeat)),
            true
        ),
        Err(Error::WrongWindow)
    );
    assert_eq!(clock, initial);
    assert!(host.commands().is_empty());
    let mut other = clock;
    other
        .apply(rev, Input::Seal(Commonwealth, Work::ForceAssignment))
        .unwrap();
    host.certify(&mut clock, step, true).unwrap();
    assert_eq!(other.view(), clock.view());
    assert!(host.view(&other, Axis).is_none());
    assert_eq!(
        host.certify(&mut other, step, true),
        Err(Error::WrongWindow)
    );
    assert_eq!(
        host.certify(&mut clock, step, true),
        Err(Error::WrongWindow)
    );
    assert!(case.replay(&host, &other).recover(&host).is_err());
    let mut host = case.replay(&host, &clock).recover(&host).unwrap();
    certify(
        &mut host,
        &mut clock,
        Input::Seal(Commonwealth, Work::ForceAssignment),
    );
    for actor in [Commonwealth, Axis] {
        certify(
            &mut host,
            &mut clock,
            Input::Seal(actor, Work::AntiArmorFire),
        );
    }
    for work in [
        Work::AntiArmorLosses,
        Work::CloseAssault,
        Work::ReserveRelease,
    ] {
        certify(&mut host, &mut clock, Input::Complete(work));
    }
    assert!(host.seat(&mut other, Commonwealth).is_none());
    let mut seat = host.seat(&mut clock, Commonwealth).unwrap();
    assert!(!seat.can_move(Rha));
    assert!(seat.can_move(Rnf));
    assert_eq!(
        seat.submit(Order {
            revision: rev,
            occupancy_revision: 2,
            action: Repeat
        }),
        Err(Reject)
    );
    submit(&mut host, &mut clock, Repeat).unwrap();
    let step = (
        clock.view().revision,
        Input::Complete(Work::Movement { reacting: Axis }),
    );
    assert_eq!(
        host.certify(&mut clock, step, true),
        Err(Error::WrongWindow)
    );
    submit(&mut host, &mut clock, Move(Rnf)).unwrap();
    let mut seat = host.seat(&mut clock, Commonwealth).unwrap();
    assert!(!seat.can_move(Rnf));
    assert!(!seat.can_move(Rha));
    assert_eq!(
        seat.submit(Order {
            revision: step.0,
            occupancy_revision: 2,
            action: Done
        }),
        Err(Reject)
    );
    submit(&mut host, &mut clock, Done).unwrap();
    assert_eq!(
        host.certify(&mut clock, step, false),
        Err(Error::Unconfirmed)
    );
    host.certify(&mut clock, step, true).unwrap();
    assert!(host.finishes()[..2]
        .iter()
        .all(|f| f.separate_vi.as_ref().unwrap().hex == FROM));
    let stationary = &host.finishes()[3];
    assert_eq!(stationary.hex, "C3821");
    assert_eq!(stationary.separate_vi, None);
    assert_eq!(stationary.enemies, ["C3920", "C4020"]);
    assert!(host.certify(&mut clock, step, true).is_err());
    case.replay(&host, &clock).recover(&host).unwrap();
}

#[test]
fn recovery_rejects_equal_clock_histories_changed_setup_and_intermediate_outcomes() {
    let case = Case::new(Rha);
    let (mut host, mut clock) = case.open(35, Stayed);
    choice(&mut host, &mut clock);
    submit(&mut host, &mut clock, Repeat).unwrap();
    submit(&mut host, &mut clock, Move(Rnf)).unwrap();
    submit(&mut host, &mut clock, Move(Rha)).unwrap();
    close(&mut host, &mut clock);
    let mut commands = host.commands().to_vec();
    commands.swap(0, 1);
    let mut replay = case.replay(&host, &clock);
    replay.commands = &commands;
    assert_eq!(replay.recover(&host), Err(Error::ReplayMismatch));
    let mut commands = host.commands().to_vec();
    let Some(Command::Ordered(actor, _)) = commands
        .iter_mut()
        .find(|c| matches!(c, Command::Ordered(..)))
    else {
        panic!()
    };
    *actor = Axis;
    let mut replay = case.replay(&host, &clock);
    replay.commands = &commands;
    assert!(replay.recover(&host).is_err());
    let mut replay = case.replay(&host, &clock);
    replay.commands = &host.commands()[..host.commands().len() - 1];
    assert!(replay.recover(&host).is_err());
    let mut replay = case.replay(&host, &clock);
    let mut original = replay.reply.movement.clone();
    original.movement.facts.loads.fuel.as_mut().unwrap().points -= 1;
    replay.reply.movement = &original;
    assert!(replay.recover(&host).is_err());
    let mut replay = case.replay(&host, &clock);
    let mut history = replay.reply.history.to_vec();
    let first = history
        .iter()
        .position(|s| {
            matches!(
                s.1,
                Input::Seal(_, Work::ForceAssignment | Work::BarragePlot)
            )
        })
        .unwrap();
    history.swap(first, first + 1);
    replay.reply.history = &history;
    assert_eq!(replay.recover(&host), Err(Error::ReplayMismatch));
    // The same allocation is not evidence of the same setup order.
    let mut orders = case.ledger.journal().to_vec();
    let fl::Action::Assign(shares) = &mut orders[0].1.action else {
        panic!()
    };
    shares.reverse();
    let other = FirstLineLedger::replay(&case.setup, &orders).unwrap();
    assert_eq!(other.completed(), case.ledger.completed());
    let mut replay = case.replay(&host, &clock);
    replay.reply.ledger = &other;
    assert_eq!(replay.recover(&host), Err(Error::ReplayMismatch));
    host.stops[0].after.water.points += 1;
    assert_eq!(
        case.replay(&host, &clock).recover(&host),
        Err(Error::ReplayMismatch)
    );
    host.stops[0].after.water.points -= 1;
    host.finishes[0].enemies.clear();
    assert_eq!(
        case.replay(&host, &clock).recover(&host),
        Err(Error::ReplayMismatch)
    );
}

#[test]
fn exact_one_parent_thresholds_and_owner_preview_are_non_consuming() {
    for (carrier, mover, minimum) in [
        (Rnf, Rnf, 28),
        (Rnf, Rha, 24),
        (Rha, Rnf, 20),
        (Rha, Rha, 31),
    ] {
        let case = Case::new(carrier);
        for fuel in [minimum - 1, minimum] {
            let (mut host, mut clock) = case.open(fuel, Stayed);
            choice(&mut host, &mut clock);
            let before = host.own.clone();
            let seat = host.seat(&mut clock, Commonwealth).unwrap();
            assert_eq!(seat.can_move(mover), fuel == minimum);
            assert_eq!(seat.can_move(mover), fuel == minimum);
            assert_eq!(host.own, before);
            submit(&mut host, &mut clock, Repeat).unwrap();
            let result = submit(&mut host, &mut clock, Move(mover));
            if fuel == minimum {
                result.unwrap();
                assert_eq!(host.own.fuel.unwrap().points, 0);
                assert_eq!(host.own.unit(mover.other()), before.unit(mover.other()));
            } else {
                assert_eq!(result, Err(Reject));
                assert_eq!(host.own.occupancy, before.occupancy);
                assert_eq!(host.own.fuel, before.fuel);
            }
        }
    }
}
