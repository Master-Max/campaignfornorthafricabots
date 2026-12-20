//! §64 split-opening.md. Keep the actual M1–2 stores and M3–5 lift.
use super::*;
use crate::{libyan_supply as italy, opening_move::ammunition as ammo};
use Action::Join;

struct Accounts<'s> {
    events: Vec<ammo::Event>,
    first_stop: ammo::View,
    journal: italy::Journal,
    closed: italy::Closed<'s>,
}

impl Accounts<'_> {
    fn archive(&self) -> h::stage::Archive<'_, '_> {
        h::stage::Archive {
            events: &self.events,
            first_stop: &self.first_stop,
            italian_order: &self.journal,
            closed: &self.closed,
        }
    }
}

impl Case {
    fn split(
        &self,
        first: Parent,
        fuel: u32,
        decision: Decision,
        partner_eligible: bool,
        partner_shortfall: u16,
    ) -> (Continuation<'_>, FullClock, Accounts<'_>) {
        let mut clock = FullClock::new(RULES);
        let mut history = vec![];
        let parent = self.carrier;
        let rnf_water = if parent == Rnf { 11 } else { 4 };
        let facts = opening::Facts {
            destination: vec![],
            weather: Weather::Normal,
            clear: true,
            no_reaction: true,
            final_order: true,
            prior_foot: None,
            rnf_eligible: first == Rnf || partner_eligible,
            rha_eligible: first == Rha || partner_eligible,
            loads: Loads {
                actor: Commonwealth,
                stores_light: parent,
                stores_medium: [parent; 2],
                fuel: Some(Cargo {
                    parent,
                    points: fuel,
                }),
                water: Cargo { parent, points: 20 },
                rnf_water: rnf_water - if first == Rha { partner_shortfall } else { 0 },
                rha_water: 17 - rnf_water - if first == Rnf { partner_shortfall } else { 0 },
            },
        };
        let start = ammo::Start {
            setup: &self.setup,
            ledger: &self.ledger,
            strength: &self.strength,
            facts: &facts,
        };
        let mut ammo = ammo::Ammunition::open(start, &clock).unwrap();
        ammo.seat(&clock, Commonwealth)
            .unwrap()
            .submit(ammo::Order {
                revision: 0,
                choice: ammo::Choice::Load([Cargo { parent, points: 2 }; 2]),
            })
            .unwrap();
        let mut other = italy::Ledger::open(
            self.libya.completed().unwrap(),
            RULES,
            italy::Facts {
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
        )
        .unwrap();
        loop {
            let v = clock.view();
            if v.required == Required::Joint(Supply) {
                other
                    .seat(&clock, &history, Axis)
                    .unwrap()
                    .submit(italy::Order {
                        revision: v.revision,
                        personal: [5, 5, 5, 0, 0, 0],
                    })
                    .unwrap();
                ammo.seat(&clock, Commonwealth)
                    .unwrap()
                    .submit(ammo::Order {
                        revision: v.revision,
                        choice: ammo::Choice::Distribute(ammo::Issue {
                            rnf: [[1, 1], [0, 0], [0, 0]],
                            ..Default::default()
                        }),
                    })
                    .unwrap();
            }
            let mut apply = |input| {
                let rev = clock.view().revision;
                history.push((rev, input));
                ammo.advance(&mut clock, rev, input).unwrap();
            };
            match v.required {
                Required::DetermineInitiative => apply(Input::Initiative(Axis)),
                Required::ChooseOrder(Axis) => apply(Input::Decide(Axis, fc::Decision::Second)),
                Required::ArrangeOrganization => apply(Input::Arrange(Segment::PRINTED)),
                Required::Host(Movement { .. }) => break,
                Required::Host(work) => apply(Input::Complete(work)),
                Required::Joint(work) => {
                    apply(Input::Seal(Axis, work));
                    apply(Input::Seal(Commonwealth, work));
                }
                _ => panic!(),
            }
        }
        let journal = other.journal().unwrap().clone();
        let closed = other.finish(&clock, &history).unwrap();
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
                first,
                both: false,
                approach: Approach::Track,
            })
            .unwrap();
        ammo.follow(&clock, &opening).unwrap();
        let first_stop = ammo.seat(&clock, Commonwealth).unwrap().view().clone();
        let events = ammo.history().to_vec();
        let mut resumed =
            ammo::Ammunition::replay(start, &FullClock::new(RULES), &events, &clock).unwrap();
        assert_eq!(
            resumed.seat(&clock, Commonwealth).unwrap().view(),
            &first_stop
        );
        let (reply, clock) = self.resolve_reply(
            opening,
            clock,
            history,
            closed.evidence().unwrap(),
            decision,
        );
        let host = Continuation::open(reply, &clock, &self.ledger, &self.strength, QUIET).unwrap();
        self.replay(&host, &clock)
            .reply
            .verify(host.reply())
            .unwrap();
        (
            host,
            clock,
            Accounts {
                events,
                first_stop,
                journal,
                closed,
            },
        )
    }
}

fn choose(host: &mut Continuation<'_>, clock: &mut FullClock) {
    assert!(host.seat(clock, Commonwealth).is_none());
    for work in [ForceAssignment, AntiArmorFire] {
        for side in [Axis, Commonwealth] {
            certify(host, clock, Input::Seal(side, work));
        }
    }
    for work in [AntiArmorLosses, CloseAssault, ReserveRelease] {
        certify(host, clock, Input::Complete(work));
    }
    assert_eq!(clock.view().required, Required::ChooseCycle(Commonwealth));
}

fn order(host: &mut Continuation<'_>, clock: &mut FullClock, action: Action) -> Result<(), Reject> {
    assert!(host.seat(clock, Axis).is_none());
    let mut seat = host.seat(clock, Commonwealth).unwrap();
    let v = seat.view();
    assert!(v.axis.is_none());
    let order = Order {
        revision: v.clock.revision,
        occupancy_revision: v.commonwealth.unwrap().occupancy.revision,
        action,
    };
    seat.submit(order)
}

fn reject(host: &mut Continuation<'_>, clock: &mut FullClock, action: Action) {
    let before = (
        *clock,
        host.own.clone(),
        host.commands.len(),
        host.stops.len(),
    );
    assert_eq!(order(host, clock, action), Err(Reject));
    assert_eq!(
        (
            *clock,
            host.own.clone(),
            host.commands.len(),
            host.stops.len()
        ),
        before
    );
}

fn exchange(
    case: &Case,
    original: &Continuation<'_>,
    clock: &mut FullClock,
    accounts: &Accounts<'_>,
) {
    let archive = accounts.archive();
    let mut host = Handover::open_funded(
        original,
        &case.replay(original, clock),
        archive,
        h::Facts {
            reading: Reading::RetainXxi,
            extras: vec![],
            quiet_patch: true,
            air_pinned: false,
        },
    )
    .unwrap();
    if clock.view().required == Required::Joint(Breakdown) {
        repeat(&mut host, clock, A::Hold);
    }
    assert_eq!(clock.view().required, Required::Host(TruckConvoy));
    to_patrol(&mut host, clock);
    clear(&mut host, clock, C::Patrol(Patrol::NoCombatAnywhere));
    let mut host = case
        .recover(&host, clock)
        .recover_funded(&host, archive)
        .unwrap();
    submit(&mut host, clock, A::DeclinePatrol);
    assert_eq!(clock.view().phasing, Some(Axis));
    assert_eq!(clock.view().required, Required::Host(ReserveDesignation));
    assert_eq!(host.own, original.own);
    assert_eq!(host.foot, original.reply.settled.as_ref().unwrap().after);
    assert_eq!(
        host.foot.ammo,
        accounts.closed.audit().after.personal[italy::VI]
    );
    assert_eq!(
        host.view(clock, Commonwealth)
            .unwrap()
            .commonwealth
            .unwrap(),
        &original.own
    );
    let axis = host.view(clock, Axis).unwrap();
    assert!(axis.commonwealth.is_none());
    for p in [Rnf, Rha] {
        assert!(axis
            .counters
            .iter()
            .any(|c| c.front == host.own.unit(p).front && Some(c.hex.as_str()) == host.own.hex(p)));
    }
    let rev = clock.view().revision;
    assert_eq!(
        host.clear(clock, rev, C::Designate, true),
        Err(Error::WrongWindow)
    );
    assert!(host.seat(clock, Axis).is_none());
    let replay = case.recover(&host, clock);
    assert_eq!(replay.recover_funded(&host, archive).unwrap(), host);
    assert!(replay.recover(&host).is_err());
    assert!(matches!(
        h::stage::Stage::open(&host, &replay, archive),
        Err(Error::WrongWindow)
    ));
    assert_eq!(FullClock::replay(RULES, host.history()).unwrap(), *clock);
    let mut changed = accounts.first_stop.clone();
    changed.lights.as_mut().unwrap()[0].points += 1;
    assert!(replay
        .recover_funded(
            &host,
            h::stage::Archive {
                first_stop: &changed,
                ..archive
            }
        )
        .is_err());
}

fn no_frontier(case: &Case, host: &Continuation<'_>, clock: &FullClock, records: &Accounts<'_>) {
    let archive = frontier::Archive {
        events: &records.events,
        first_stop: &records.first_stop,
        italian_order: &records.journal,
        closed: &records.closed,
    };
    let facts = frontier::Facts {
        projection: frontier::Projection::BorderAndMayEnter,
        dump: frontier::Dump::Absent,
        unchanged: true,
        division_cohesion: Some(0),
    };
    assert!(matches!(
        frontier::Frontier::open(host, &case.replay(host, clock), archive, facts),
        Err(Error::ReplayMismatch)
    ));
}

fn wear(unit: &opening::Unit, cp: u32, medium: u32, light: u32) {
    assert_eq!(unit.allowance.spent_half_cp(), 2 * cp);
    for (group, count, bp) in [
        (unit.lights, unit.assigned.light, light),
        (unit.mediums, unit.assigned.medium, medium),
    ] {
        assert_eq!(group.is_some(), count != 0);
        if let Some(g) = group {
            assert_eq!(g.allowance.spent_half_cp(), 2 * cp);
            assert_eq!(g.stage.mobile(), u32::from(count));
            assert_eq!(g.stage.half_bp(), 2 * bp);
        }
    }
}

fn check_stop(
    run: &Continuation<'_>,
    before: &opening::View,
    first: Parent,
    action: Action,
    points: u32,
    next: u32,
) {
    let carrier = before.fuel.unwrap().parent;
    let joining = action == Join(carrier);
    let paid = &run.stops()[0];
    assert_eq!(paid.fuel, next);
    assert_eq!(paid.after, run.own);
    assert_eq!(
        run.own.fuel,
        Some(Cargo {
            parent: carrier,
            points
        })
    );
    assert_eq!(run.own.water, before.water);
    assert_eq!(run.own.unit(carrier.other()), before.unit(carrier.other()));
    assert_eq!(run.own.hex(carrier.other()), before.hex(carrier.other()));
    let unit = run.own.unit(carrier);
    assert_eq!(unit.spent_fp, before.unit(carrier).spent_fp + next);
    assert_eq!(unit.water_required, unit.water_issued);
    assert_eq!(unit.water_issued, before.unit(carrier).water_issued);

    assert_eq!(
        run.own.hex(carrier),
        Some(if joining { "C3821" } else { "C3720" })
    );
    let member = run
        .own
        .occupancy
        .members
        .iter()
        .find(|m| m.id == unit.front)
        .unwrap();
    assert_eq!(
        member.occupant.position,
        if joining {
            crate::stacking::Position::OnRoute
        } else {
            crate::stacking::Position::OffRoute
        }
    );
    if joining {
        wear(unit, 1, 2, 3);
    } else if first == carrier {
        wear(unit, 4, 8, 11);
    } else {
        wear(unit, 2, 4, 5);
    }
}

#[test]
fn both_funded_splits_finish_or_take_one_local_bill_then_exchange() {
    for (carrier, first, debit, balances, next, remaining) in [
        (Rnf, Rnf, 10, [9, 22], 10, [None, Some(12)]),
        (Rnf, Rha, 6, [13, 26], 10, [Some(3), Some(16)]),
        (Rha, Rnf, 3, [16, 29], 13, [Some(3), Some(16)]),
        (Rha, Rha, 13, [6, 19], 13, [None, Some(6)]),
    ] {
        let case = Case::with_carrier(carrier);
        for decision in [Stayed, Retreated] {
            for (i, fuel) in [20, 35].into_iter().enumerate() {
                let (mut host, mut clock, accounts) = case.split(first, fuel, decision, true, 0);
                let before = host.own.clone();
                assert_eq!(before.hex(first), Some("C3821"));
                assert_eq!(before.hex(first.other()), Some("C3721"));
                assert_eq!(
                    before.fuel,
                    Some(Cargo {
                        parent: carrier,
                        points: balances[i]
                    })
                );
                assert_eq!(
                    before.water,
                    Cargo {
                        parent: carrier,
                        points: 2
                    }
                );
                assert_eq!(before.unit(first).spent_fp, debit);
                assert_eq!(before.unit(first.other()).spent_fp, 0);
                wear(before.unit(first), 1, 2, 3);
                wear(before.unit(first.other()), 0, 0, 0);
                assert_eq!(before.rnf.carrying_rnf.medium, 3);
                assert_eq!(
                    host.reply.movement.movement.facts.loads.stores_medium,
                    [carrier; 2]
                );
                assert_eq!(
                    accounts.first_stop.lights,
                    Some(
                        [Cargo {
                            parent: carrier,
                            points: 1
                        }; 2]
                    )
                );
                assert_eq!(accounts.first_stop.personal.unwrap().rnf[0], [1, 1]);
                assert_eq!(host.finishes().len(), 2);
                for f in host.finishes() {
                    assert_eq!(Some(f.hex.as_str()), before.hex(f.parent));
                    assert_eq!(accounts.first_stop.hex(f.parent), f.hex);
                    assert_eq!(f.separate_vi.as_ref().unwrap().hex, FROM);
                    assert!(f.enemies.iter().any(|h| h == FROM));
                    assert_eq!(f.enemies.iter().any(|h| h == "C4020"), f.parent == first);
                }
                choose(&mut host, &mut clock);
                reject(&mut host, &mut clock, Move(carrier));
                let seat = host.seat(&mut clock, Commonwealth).unwrap();
                assert_eq!(seat.can_move(carrier), remaining[i].is_some());
                assert_eq!(seat.can_join(carrier), first != carrier);
                assert!(!seat.can_move(carrier.other()));
                assert!(!seat.can_join(carrier.other()));
                let mut finish = case.replay(&host, &clock).recover(&host).unwrap();
                let mut end_clock = clock;
                order(&mut finish, &mut end_clock, End).unwrap();
                exchange(&case, &finish, &mut end_clock, &accounts);

                order(&mut host, &mut clock, Repeat).unwrap();
                no_frontier(&case, &host, &clock, &accounts);
                reject(&mut host, &mut clock, Move(carrier.other()));
                reject(&mut host, &mut clock, Join(first));
                for action in [Move(carrier), Join(carrier)] {
                    if action == Join(first) {
                        continue;
                    }
                    let mut run = case.replay(&host, &clock).recover(&host).unwrap();
                    let mut current = clock;
                    if let Some(points) = remaining[i] {
                        order(&mut run, &mut current, action).unwrap();
                        let mut restored = case.replay(&run, &current).recover(&run).unwrap();
                        assert_eq!(restored, run);
                        reject(&mut restored, &mut current, Move(carrier));
                        reject(&mut restored, &mut current, Join(carrier));
                        reject(&mut restored, &mut current, Move(carrier.other()));
                        run = restored;
                        check_stop(&run, &before, first, action, points, next);
                    } else {
                        reject(&mut run, &mut current, action);
                        assert_eq!(run.own.fuel, before.fuel);
                    }
                    order(&mut run, &mut current, Done).unwrap();
                    certify(
                        &mut run,
                        &mut current,
                        Input::Complete(Movement { reacting: Axis }),
                    );
                    assert_eq!(&run.finishes()[..2], host.finishes());
                    for f in &run.finishes()[2..] {
                        assert_eq!(Some(f.hex.as_str()), run.own.hex(f.parent));
                        assert_eq!(
                            f.separate_vi.is_some(),
                            decision == Stayed || f.hex == "C3720"
                        );
                        assert!(f.enemies.iter().any(|h| h == FROM));
                    }
                    exchange(&case, &run, &mut current, &accounts);
                }
            }
        }
    }
}

#[test]
fn stationary_proximity_alone_never_lifts_a_lock_or_issues_water() {
    for carrier in [Rnf, Rha] {
        let case = Case::with_carrier(carrier);
        for (eligible, short) in [(false, 0), (true, 1)] {
            let (mut host, mut clock, _) =
                case.split(carrier.other(), 35, Retreated, eligible, short);
            choose(&mut host, &mut clock);
            let seat = host.seat(&mut clock, Commonwealth).unwrap();
            assert!(!seat.can_move(carrier));
            assert!(!seat.can_join(carrier));
            order(&mut host, &mut clock, Repeat).unwrap();
            reject(&mut host, &mut clock, Move(carrier));
            reject(&mut host, &mut clock, Join(carrier));
        }
    }
}

#[test]
fn identical_counter_positions_hide_the_carrier_and_its_choices() {
    let a = Case::with_carrier(Rnf);
    let b = Case::with_carrier(Rha);
    let (mut scarce, mut one, _) = a.split(Rnf, 20, Retreated, true, 0);
    let (mut supplied, mut two, _) = b.split(Rnf, 35, Retreated, true, 0);
    choose(&mut scarce, &mut one);
    choose(&mut supplied, &mut two);
    assert_eq!(one, two);
    assert_eq!(scarce.view(&one, Axis), supplied.view(&two, Axis));
    assert_ne!(
        scarce.view(&one, Commonwealth),
        supplied.view(&two, Commonwealth)
    );
    assert!(!scarce.seat(&mut one, Commonwealth).unwrap().can_join(Rha));
    assert!(supplied.seat(&mut two, Commonwealth).unwrap().can_join(Rha));
    // A different parent's observation cannot replace the standing one.
    supplied.finishes.retain(|f| f.parent != Rha);
    assert!(!supplied.seat(&mut two, Commonwealth).unwrap().can_join(Rha));
    assert_eq!(
        b.replay(&supplied, &two).recover(&supplied),
        Err(Error::ReplayMismatch)
    );
}
