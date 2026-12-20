//! GT1 first Italian B choice, opening-response, aresca-occupancy and
//! opening-foot-supply. Rehearse real orders and both sides' H.2 seals.
use super::super::{self as movement, Approach, Cargo, Loads};
use super::*;
use crate::{
    foot_supply::{Evidence, Issue, Ration, Receipt, Source, Stock, WithoutStores},
    full_clock::{self as fc, Segment},
    setup::{first_line as fl, strength::Duty},
    weather::Weather,
};
use deployment::Choice::{self, Intact, SeparateViOnFoot};
use Decision::{Retreated, Stayed};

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
    facts: Facts,
    clock: FullClock,
    history: Vec<Step>,
}

impl Case {
    fn new(choice: Choice, paid: bool) -> Self {
        let setup = Setup::opening().unwrap();
        let mut libya = deployment::Ledger::opening(&setup).unwrap();
        let mut clock = FullClock::new(RULES);
        assert_eq!(Start::bind(RULES, &clock, &libya), Err(Error::InvalidSetup));
        libya
            .seat(Axis)
            .unwrap()
            .submit(deployment::Order {
                revision: 0,
                choice,
            })
            .unwrap();
        Start::bind(RULES, &clock, &libya).unwrap();
        let mut ledger = FirstLineLedger::opening(&setup).unwrap();
        let all = fl::Share {
            front: "s07-r04-c08".into(),
            points: fl::Points {
                light: 5,
                medium: 5,
                heavy: 0,
            },
        };
        for (revision, action) in [fl::Action::Assign(vec![all]), fl::Action::Finalize]
            .into_iter()
            .enumerate()
        {
            ledger
                .seat(Commonwealth)
                .unwrap()
                .submit(fl::Order {
                    hex: "C3721".into(),
                    revision,
                    action,
                })
                .unwrap();
        }
        let mut strength = OpeningStrength::opening(&setup, &ledger).unwrap();
        strength
            .seat(Commonwealth)
            .unwrap()
            .submit(Duty::Empty)
            .unwrap();
        let mut history = vec![];
        let mut receipts = vec![];
        let n = u32::from(paid);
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
                            points: 20 * n,
                            pasta: n,
                        }),
                        Work::Water => Some(Issue::Water(n)),
                        Work::Supply => Some(Issue::CarryAmmo(5 * n)),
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
        let facts = Facts {
            unchanged: true,
            one_retained: true,
            extras: vec![],
            clear: true,
            no_local_barrage: true,
            other_retreats_complete: true,
            pinned: false,
            locked: false,
            permitted: true,
            supply: (choice == SeparateViOnFoot).then_some(Evidence {
                initial_cohesion: 0,
                source: if paid {
                    Source::DivisionFirstLine(Stock {
                        stores: 20,
                        water: 40,
                        ammo: 5,
                    })
                } else {
                    Source::NoAccess
                },
                without_stores: WithoutStores::MissPasta,
                weather: Weather::Normal,
                receipts,
            }),
        };
        Self {
            setup,
            ledger,
            strength,
            libya,
            facts,
            clock,
            history,
        }
    }

    fn start(&self) -> Start<'_> {
        Start::bind(RULES, &FullClock::new(RULES), &self.libya).unwrap()
    }

    fn opening(&self, both: bool) -> (OpeningMove<'_>, FullClock, Vec<Step>) {
        let mut clock = self.clock;
        let load = Cargo {
            parent: Parent::Rha,
            points: 20,
        };
        let mut movement = OpeningMove::open(
            &self.setup,
            &clock,
            &self.ledger,
            &self.strength,
            movement::Facts {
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
                    stores_light: Parent::Rha,
                    stores_medium: [Parent::Rha; 2],
                    fuel: Some(load),
                    water: load,
                    rnf_water: 1,
                    rha_water: 16,
                },
            },
        )
        .unwrap();
        let revision = clock.view().revision;
        movement
            .seat(&mut clock, Commonwealth)
            .unwrap()
            .submit(movement::Order {
                revision,
                first: Parent::Rnf,
                both,
                approach: Approach::Track,
            })
            .unwrap();
        let rev = clock.view().revision;
        let mut history = self.history.clone();
        history.push(movement.record().unwrap().step);
        for side in [Commonwealth, Axis] {
            movement
                .confirm_breakdown(&mut clock, side, rev, true)
                .unwrap();
        }
        history.extend(&movement.journal().unwrap().seals);
        (movement, clock, history)
    }

    fn plot(&self, both: bool) -> (Reply<'_>, FullClock) {
        let (movement, mut clock, history) = self.opening(both);
        let mut host = Reply::open(
            self.start(),
            &movement,
            &clock,
            &history,
            self.facts.clone(),
        )
        .unwrap();
        for work in [Work::Position, Work::BarragePlot] {
            let before = clock.view();
            let rev = before.revision;
            assert!(host.seat(&mut clock, Axis).is_none());
            assert_eq!(
                host.seal(&mut clock, Axis, rev, work, false),
                Err(Error::Unconfirmed)
            );
            host.seal(&mut clock, Axis, rev, work, true).unwrap();
            assert_eq!(host.view(&clock, Commonwealth).unwrap().clock, before);
            assert!(host.seal(&mut clock, Axis, rev, work, true).is_err());
            assert!(host.resolve(&mut clock, rev, true).is_err());
            host.seal(&mut clock, Commonwealth, rev, work, true)
                .unwrap();
        }
        (host, clock)
    }

    fn ready(&self, both: bool) -> (Reply<'_>, FullClock) {
        let (mut host, mut clock) = self.plot(both);
        let rev = clock.view().revision;
        assert_eq!(
            host.resolve(&mut clock, rev, false),
            Err(Error::Unconfirmed)
        );
        host.resolve(&mut clock, rev, true).unwrap();
        assert!(host.seat(&mut clock, Commonwealth).is_none());
        (host, clock)
    }

    fn replay<'a>(&'a self, host: &'a Reply<'_>, terminal: &'a FullClock) -> Replay<'a, 'a> {
        Replay {
            start: self.start(),
            setup: &self.setup,
            ledger: &self.ledger,
            strength: &self.strength,
            movement: &host.movement,
            facts: &self.facts,
            history: host.history(),
            terminal,
            effect: host.effect(),
        }
    }
}

fn order(clock: &FullClock, decision: Decision) -> Order {
    Order {
        revision: clock.view().revision,
        decision,
    }
}

fn reject(host: &mut Reply<'_>, clock: &mut FullClock, order: Order) {
    let before = *clock;
    let steps = host.history().to_vec();
    let audit = host.audit().cloned();
    let status = host.axis_view().foot;
    let positions = host.axis.occupancy.clone();
    assert_eq!(host.seat(clock, Axis).unwrap().submit(order), Err(Reject));
    assert_eq!(*clock, before);
    assert_eq!(host.history(), steps);
    assert_eq!(host.audit(), audit.as_ref());
    assert_eq!(host.axis_view().foot, status);
    assert_eq!(host.axis.occupancy, positions);
    assert_eq!(host.effect(), None);
}

#[test]
fn real_h2_through_assignment_preserves_the_frozen_forces_and_private_balances() {
    for (choice, paid, decision) in [
        (Intact, false, Stayed),
        (SeparateViOnFoot, true, Stayed),
        (SeparateViOnFoot, true, Retreated),
        (SeparateViOnFoot, false, Retreated),
        (SeparateViOnFoot, false, Stayed),
    ] {
        let case = Case::new(choice, paid);
        let (mut host, mut clock) = case.ready(paid);
        let original = host.movement.live().clone();
        assert_eq!(original.hex(Parent::Rnf), Some("C3821"));
        assert_eq!(
            original.hex(Parent::Rha),
            Some(if paid { "C3821" } else { "C3721" })
        );
        let starting = host.audit().cloned();
        let cmd = order(&clock, decision);
        let mut stale = cmd;
        stale.revision -= 1;
        reject(&mut host, &mut clock, stale);
        if choice == Intact {
            reject(
                &mut host,
                &mut clock,
                Order {
                    decision: Retreated,
                    ..cmd
                },
            );
        }
        case.replay(&host, &clock).verify(&host).unwrap();
        let mut seat = host.seat(&mut clock, Axis).unwrap();
        assert!(seat.view().commonwealth.is_none());
        assert_eq!(
            seat.view().axis.unwrap().can_retreat,
            choice == SeparateViOnFoot
        );
        seat.submit(cmd).unwrap();
        assert_eq!(seat.submit(cmd), Err(Reject));
        assert_eq!(
            clock.view().required,
            Required::Joint(Work::ForceAssignment)
        );
        assert!(host.seat(&mut clock, Axis).is_none());
        let observer = host.view(&clock, Commonwealth).unwrap();
        assert_eq!(observer.commonwealth, Some(&original));
        assert!(observer.axis.is_none());
        assert_eq!(observer.counters, host.view(&clock, Axis).unwrap().counters);
        let effect = host.effect().unwrap();
        let moved = decision == Retreated;
        assert_eq!(effect.route, moved.then_some([FROM, TO]));
        assert_eq!(effect.half_cp, if moved { 2 } else { 0 });
        assert_eq!(host.audit(), starting.as_ref());
        let axis = host.axis_view();
        assert_eq!(axis.decision, Some(decision));
        assert!(!axis.can_retreat);
        let sealed = case.libya.completed().unwrap();
        assert_eq!(axis.state.division_trucks, sealed.axis().first_line);
        assert_eq!(
            (
                axis.state.aresca_trucks.medium,
                axis.state.aresca_trucks.heavy
            ),
            (5, 5)
        );
        let mut expected = sealed.axis().roster.clone();
        if let Some(foot) = axis.foot {
            assert_eq!(foot.toe, 5);
            assert_eq!(foot.ammo, if paid { 5 } else { 0 });
            assert_eq!(foot.allowance.spent_half_cp(), effect.half_cp);
            assert_eq!(foot.effective_cohesion(), if paid { 0 } else { -1 });
            if paid {
                assert_eq!(
                    host.audit().unwrap().remaining,
                    Stock {
                        stores: 0,
                        water: 36,
                        ammo: 0
                    }
                );
            }
            let at = if moved { TO } else { FROM };
            expected
                .iter_mut()
                .find(|r| r.front() == Some(foot.front))
                .unwrap()
                .placement = Placement::Hex(at);
            assert!(observer
                .counters
                .iter()
                .any(|c| c.front == foot.front && c.hex == at));
        } else {
            assert_eq!(choice, Intact);
            assert!(!observer.counters.iter().any(|c| c.front == "s02-r03-c09"));
        }
        assert_eq!(axis.state.roster, expected);
        assert_eq!(
            axis.restriction,
            moved.then_some(Combat {
                may_fire_anti_armor: false,
                may_withhold_from_anti_armor_effects: false,
                offensive_rating: 0,
                defensive_rating: 0,
                include_in_loss_base: true,
            })
        );
        case.replay(&host, &clock).verify(&host).unwrap();
    }
}

#[test]
fn current_stack_and_mobility_gate_only_the_move() {
    for variant in 0..8 {
        let mut case = Case::new(SeparateViOnFoot, false);
        let evidence = case.facts.supply.as_mut().unwrap();
        match variant {
            0 => case.facts.locked = true,
            1 => case.facts.pinned = true,
            2 => case.facts.permitted = false,
            3 => evidence.initial_cohesion = -25, // −26 after the stores DP
            4 | 5 => {
                evidence.initial_cohesion = -9;
                if variant == 5 {
                    evidence.without_stores = WithoutStores::NoPastaDue;
                }
            }
            6 | 7 => {
                // Aresca + 4 leaves one slot. Aresca + 5 is full.
                case.facts.extras = (0..variant - 2)
                    .map(|i| Member {
                        id: format!("other-{i}"),
                        hex: TO.into(),
                        occupant: Occupant {
                            unit: Unit::Battalion,
                            position: Position::OnRoute,
                        },
                    })
                    .collect();
            }
            _ => unreachable!(),
        }
        let (mut host, mut clock) = case.ready(false);
        let axis = host.view(&clock, Axis).unwrap().axis.unwrap();
        if matches!(variant, 4 | 5) {
            let foot = axis.foot.unwrap();
            assert_eq!(foot.allowance.cohesion(), -10);
            assert_eq!(
                foot.effective_cohesion(),
                if variant == 4 { -26 } else { -10 }
            );
        }
        let allowed = matches!(variant, 5 | 6);
        assert_eq!(axis.can_retreat, allowed);
        let mut action = order(&clock, Retreated);
        if !allowed {
            reject(&mut host, &mut clock, action);
            action.decision = Stayed;
        }
        host.seat(&mut clock, Axis).unwrap().submit(action).unwrap();
        let observer = host.view(&clock, Commonwealth).unwrap();
        assert!(observer
            .counters
            .iter()
            .all(|m| !m.front.starts_with("other-")));
        assert_eq!(host.axis.occupancy.revision, u64::from(allowed));
        if variant >= 6 {
            assert_eq!(
                host.axis
                    .occupancy
                    .members
                    .iter()
                    .filter(|m| m.hex == TO)
                    .count(),
                6
            );
        }
        case.replay(&host, &clock).verify(&host).unwrap();
    }
}

#[test]
fn missing_proof_or_changed_position_never_authorizes_a_choice() {
    let mut case = Case::new(SeparateViOnFoot, false);
    assert_eq!(
        Start::bind(RULES, &case.clock, &case.libya),
        Err(Error::WrongWindow)
    );
    let (opening, clock, mut steps) = case.opening(false);
    for variant in 0..7 {
        let mut facts = case.facts.clone();
        match variant {
            0 => facts.unchanged = false,
            1 => facts.clear = false,
            2 => facts.one_retained = false,
            3 => facts.no_local_barrage = false,
            4 => facts.other_retreats_complete = false,
            5 => facts.supply = None,
            _ => {
                let n = steps.len();
                steps.swap(n - 1, n - 2);
            }
        }
        assert!(Reply::open(case.start(), &opening, &clock, &steps, facts).is_err());
    }
    case.facts.supply.as_mut().unwrap().receipts.pop();
    let (mut host, mut clock) = case.plot(false);
    let before = clock;
    let history = host.history().to_vec();
    assert_eq!(
        host.resolve(&mut clock, before.view().revision, true),
        Err(Error::InvalidSetup)
    );
    assert_eq!(clock, before);
    assert_eq!(host.history(), history);
    assert!(host.seat(&mut clock, Axis).is_none());
    assert!(host.audit().is_none());
}

#[test]
fn equal_clocks_do_not_substitute_for_the_authenticated_history_or_receipt() {
    let case = Case::new(SeparateViOnFoot, true);
    let (mut host, mut clock) = case.ready(true);
    let cmd = order(&clock, Retreated);
    let stale = clock;
    host.seat(&mut clock, Axis).unwrap().submit(cmd).unwrap();
    assert!(host.view(&stale, Axis).is_none());
    let mut stale = stale;
    assert!(host.seat(&mut stale, Axis).is_none());
    let mut reversed = host.history().to_vec();
    let i = reversed
        .iter()
        .position(|s| s.1 == Input::Seal(Axis, Work::Position))
        .unwrap();
    reversed.swap(i, i + 1);
    assert_eq!(FullClock::replay(RULES, &reversed), Ok(clock));
    let mut changed = case.facts.clone();
    if let Source::DivisionFirstLine(ref mut stock) = changed.supply.as_mut().unwrap().source {
        stock.water -= 1;
    }
    let mut journal = host.movement.clone();
    journal.settlement.as_mut().unwrap().after.rha.spent_fp = 0;
    let (mut stayed, mut same) = case.ready(true);
    let hold = order(&same, Stayed);
    stayed.seat(&mut same, Axis).unwrap().submit(hold).unwrap();
    assert_eq!(same, clock);
    for variant in 0..10 {
        let mut replay = case.replay(&host, &clock);
        let effect = replay.effect.as_mut().unwrap();
        match variant {
            0 => replay.history = &reversed,
            1 => replay.facts = &changed,
            2 => replay.movement = &journal,
            3 => replay.effect = stayed.effect(),
            4 => effect.actor = Commonwealth,
            5 => effect.route = None,
            6 => effect.half_cp = 0,
            7 => effect.restriction = None,
            8 => effect.after.as_mut().unwrap().ammo = 0,
            _ => replay.terminal = &stale,
        }
        assert!(replay.verify(&host).is_err(), "forgery {variant}");
    }
}

#[test]
fn private_partial_seals_require_the_exact_clock() {
    let case = Case::new(SeparateViOnFoot, true);
    let (opening, mut clock, steps) = case.opening(true);
    let mut host = Reply::open(case.start(), &opening, &clock, &steps, case.facts.clone()).unwrap();
    for work in [Work::Position, Work::BarragePlot] {
        let mut other = clock;
        let rev = clock.view().revision;
        other.apply(rev, Input::Seal(Axis, work)).unwrap();
        host.seal(&mut clock, Commonwealth, rev, work, true)
            .unwrap();
        assert_eq!(other.view(), clock.view());
        assert!(host.view(&other, Commonwealth).is_none());
        assert!(host.seal(&mut other, Axis, rev, work, true).is_err());
        case.replay(&host, &clock).verify(&host).unwrap();
        let mut replay = case.replay(&host, &other);
        assert!(replay.rebuild().is_err());
        replay.terminal = &clock;
        replay.verify(&host).unwrap();
        host.seal(&mut clock, Axis, rev, work, true).unwrap();
    }
}
