use super::{Decision::*, Required::*, Work::*, *};
use Side::{Axis, Commonwealth};

const RULES: Rulings = Rulings {
    landing: Landing::ScheduledStage,
    axis_planning: Planning::Arrival,
    production: Planning::Arrival,
    horizon: Horizon::OneMonth,
    table: TableDate::PlanningMonth,
    opening_production: OpeningMonth::Due,
    opening_pilots: OpeningMonth::Due,
    axis_rail: super::AxisRail::AxisTruckConvoy,
    reaction: Reaction::NonPhasing,
    after_patrol: AfterPatrol::ExchangeRoles,
};

fn submit(clock: &mut FullClock, input: Input) {
    clock.apply(clock.view().revision, input).unwrap();
}

fn reject(clock: &mut FullClock, input: Input, error: ClockError) {
    let before = *clock;
    assert_eq!(clock.apply(clock.view().revision, input), Err(error));
    assert_eq!(*clock, before);
}

fn check(clock: &mut FullClock, expected: Required) {
    let before = clock.view();
    assert_eq!(before.required, expected);
    match expected {
        Joint(work) => {
            reject(clock, Input::Complete(work), ClockError::UnexpectedAction);
            submit(clock, Input::Seal(Commonwealth, work));
            assert_eq!(clock.view(), before);
            reject(
                clock,
                Input::Seal(Commonwealth, work),
                ClockError::UnexpectedAction,
            );
            submit(clock, Input::Seal(Axis, work));
        }
        Host(work) => submit(clock, Input::Complete(work)),
        _ => panic!("expected work"),
    }
    assert_eq!(clock.view().revision, before.revision + 1);
}

#[test]
fn private_pending_window_and_stale_records() {
    let mut c = FullClock::new(RULES);
    reject(
        &mut c,
        Input::Initiative(Commonwealth),
        ClockError::WrongSide,
    );
    submit(&mut c, Input::Initiative(Axis));
    let mut other = c;
    submit(&mut c, Input::Seal(Axis, Designation));
    submit(&mut other, Input::Seal(Commonwealth, Designation));
    assert_ne!(c, other);
    assert_eq!(c.view(), other.view());
    assert_eq!(
        FullClock::replay(
            RULES,
            &[
                (0, Input::Initiative(Axis)),
                (1, Input::Seal(Axis, Designation)),
            ]
        ),
        Ok(c)
    );
    reject(
        &mut c,
        Input::Seal(Commonwealth, StrategicAssignment),
        ClockError::UnexpectedAction,
    );
    reject(
        &mut c,
        Input::Complete(MaltaAvailability),
        ClockError::UnexpectedAction,
    );
    submit(&mut c, Input::Seal(Commonwealth, Designation));
    submit(&mut other, Input::Seal(Axis, Designation));
    assert_eq!(c, other);
    assert_eq!(
        c.apply(1, Input::Complete(MaltaAvailability)),
        Err(ClockError::StaleRevision)
    );
    assert_eq!(c, other);
    assert_eq!(c.view().actor(), Some(Axis));
    c.view.revision = u64::MAX;
    reject(
        &mut c,
        Input::Complete(MaltaAvailability),
        ClockError::RevisionExhausted,
    );
}

// §48 pp. 66–67, including the maintenance join, both abort windows,
// role exchange per §§5.2 and 33, and §7.12's first/last/first example.
#[test]
fn ordered_week() {
    let mut c = FullClock::new(RULES);
    submit(&mut c, Input::Initiative(Axis));
    for slot in [
        Joint(Designation),
        Host(MaltaAvailability),
        Joint(StrategicAssignment),
        Host(MaltaSuppression),
        Host(MaltaAntiAircraft),
        Host(MaltaBombing),
        Host(ConvoySchedule),
        Host(ConvoyRecon),
        Joint(LaneAssignment),
        Host(ConvoyAirCombat),
        Host(ConvoySuppression),
        Host(ConvoyAntiAircraft),
        Host(ConvoyBombing(Landing::ScheduledStage)),
        Joint(Stores),
    ] {
        check(&mut c, slot);
    }
    for (stage, first) in [
        (Stage::First, Axis),
        (Stage::Second, Commonwealth),
        (Stage::Third, Axis),
    ] {
        assert_eq!(c.view().stage, Some(stage));
        assert_eq!(c.view().first, None);
        assert_eq!(c.view().phasing, None);
        assert_eq!(c.view().required, ChooseOrder(Axis));
        reject(
            &mut c,
            Input::Decide(Commonwealth, First),
            ClockError::WrongSide,
        );
        reject(
            &mut c,
            Input::Decide(Axis, Repeat),
            ClockError::UnexpectedAction,
        );
        let choice = if first == Axis { First } else { Second };
        c.decide(Axis, c.view().revision, choice).unwrap();
        assert_eq!(c.view().first, Some(first));
        assert_eq!(c.view().actor(), Some(Axis));
        check(&mut c, Host(Weather));
        reject(
            &mut c,
            Input::Arrange([Segment::Water; 7]),
            ClockError::UnexpectedAction,
        );
        let mut order = Segment::PRINTED;
        order.reverse();
        submit(&mut c, Input::Arrange(order));
        for work in [
            TacticalShipping,
            Supply,
            TrainingCompletion,
            TrainingStartOrContinue,
            ConstructionCompletion,
            ConstructionStartOrContinue,
            Attrition,
            Reorganization,
            Water,
        ] {
            check(&mut c, Joint(work));
        }
        check(&mut c, Host(ConvoyArrival(Landing::ScheduledStage)));
        if stage == Stage::First {
            check(&mut c, Joint(MonthlyPilots));
        }
        check(&mut c, Host(AxisReplacements));
        if stage == Stage::First {
            check(
                &mut c,
                Host(CommonwealthProduction(
                    Horizon::OneMonth,
                    TableDate::PlanningMonth,
                )),
            );
        }
        for slot in [
            Host(FleetAssignment),
            Host(FleetRepair),
            Joint(MissionAssignment),
            Joint(Deployment),
            Joint(ScrambleAndInterception),
            Joint(AbortBeforeCombat),
            Host(AirCombat),
            Host(Flak),
            Joint(AbortBeforeCompletion),
            Host(MissionCompletion),
            Joint(TacticalReturn),
            if stage == Stage::First {
                Host(OpeningMaintenanceProhibited)
            } else {
                Joint(OptionalTacticalMaintenance)
            },
        ] {
            check(&mut c, slot);
        }
        for side in [first, first.other()] {
            assert_eq!(c.view().phasing, Some(side));
            check(&mut c, Host(ReserveDesignation));
            for n in 1..=2 {
                assert_eq!(c.view().cycle, Some(n));
                reject(
                    &mut c,
                    Input::Decide(side, Finish),
                    ClockError::UnexpectedAction,
                );
                for slot in [
                    Host(Movement {
                        reacting: side.other(),
                    }),
                    Joint(Breakdown),
                    Joint(Position),
                    Joint(BarragePlot),
                    Host(BarrageResolution),
                    Host(RetreatBeforeAssault),
                    Joint(ForceAssignment),
                    Joint(AntiArmorFire),
                    Host(AntiArmorLosses),
                    Host(CloseAssault),
                    Host(ReserveRelease),
                ] {
                    if slot == Host(RetreatBeforeAssault) {
                        assert_eq!(c.view().actor(), Some(side.other()));
                    }
                    check(&mut c, slot);
                }
                assert_eq!(c.view().required, ChooseCycle(side));
                reject(
                    &mut c,
                    Input::Decide(side.other(), Finish),
                    ClockError::WrongSide,
                );
                submit(
                    &mut c,
                    Input::Decide(side, if n == 1 { Repeat } else { Finish }),
                );
            }
            assert_eq!(c.view().cycle, None);
            check(&mut c, Host(TruckConvoy));
            check(
                &mut c,
                Host(if side == Axis {
                    Work::AxisRail
                } else {
                    CommonwealthRail
                }),
            );
            for work in [Towing, Maintenance, PatrolEligibilityAndPatrol] {
                check(&mut c, Host(work));
            }
        }
        check(&mut c, Host(StageEnd));
    }
    assert_eq!(c.view().stage, None);
    reject(
        &mut c,
        Input::Complete(TurnEnd),
        ClockError::UnexpectedAction,
    );
    check(&mut c, Joint(StrategicReturn));
    check(&mut c, Joint(StrategicMaintenance));
    check(&mut c, Host(TurnEnd));
    assert_eq!(c.view().date.turn(), 2);
    assert_eq!(c.view().initiative, None);
    assert_eq!(c.view().required, DetermineInitiative);
    submit(&mut c, Input::Initiative(Commonwealth));
    assert_eq!(c.view().initiative, Some(Commonwealth));
}

#[test]
fn complete_calendar_alternate_readings_and_replay() {
    let rules = Rulings {
        landing: Landing::ConvoyCompletion,
        axis_planning: Planning::Schedule,
        production: Planning::Schedule,
        horizon: Horizon::TwoMonths,
        table: TableDate::ArrivalMonth,
        opening_production: OpeningMonth::AlreadyCovered,
        opening_pilots: OpeningMonth::AlreadyCovered,
        axis_rail: super::AxisRail::NavalConvoy,
        reaction: Reaction::PrintedA,
        after_patrol: AfterPatrol::NextStage,
    };
    let mut clock = FullClock::new(rules);
    let mut history = vec![];
    let mut production = vec![];
    let mut pilots = vec![];
    let mut stages = vec![];
    let mut recovery = vec![];
    let mut rail = vec![];
    let mut replacements = vec![];
    let mut cycles = 0;
    let mut previous = DetermineInitiative;
    loop {
        let v = clock.view();
        let turn = v.date.turn();
        let mut send = |input| {
            history.push((v.revision, input));
            submit(&mut clock, input);
        };
        match v.required {
            DetermineInitiative => send(Input::Initiative(if turn == 1 {
                Axis
            } else {
                Commonwealth
            })),
            ChooseOrder(owner) => {
                assert_eq!(owner, if turn == 1 { Axis } else { Commonwealth });
                send(Input::Decide(owner, Second));
            }
            ArrangeOrganization => send(Input::Arrange(Segment::PRINTED)),
            ChooseCycle(owner) => {
                assert_eq!(Some(owner), v.first);
                cycles += 1;
                send(Input::Decide(owner, Finish));
            }
            Joint(work) => {
                match work {
                    MonthlyPilots => {
                        assert_eq!(v.stage, Some(Stage::First));
                        pilots.push(turn);
                    }
                    StrategicMaintenance => recovery.push(turn),
                    _ => {}
                }
                send(Input::Seal(Axis, work));
                send(Input::Seal(Commonwealth, work));
            }
            Host(work) => {
                match work {
                    AxisReplacements => {
                        assert_eq!(previous, Host(ConvoySchedule));
                        replacements.push(turn);
                    }
                    CommonwealthProduction(h, table) => {
                        assert_eq!(previous, Host(AxisReplacements));
                        assert_eq!((h, table), (Horizon::TwoMonths, TableDate::ArrivalMonth));
                        production.push(turn);
                    }
                    Work::AxisRail => {
                        assert_eq!(v.stage, None);
                        rail.push(turn);
                    }
                    ConvoyArrival(l) | ConvoyBombing(l) => assert_eq!(l, Landing::ConvoyCompletion),
                    Movement { reacting } => assert_eq!(Some(reacting), v.first),
                    StageEnd => stages.push((turn, v.stage.unwrap())),
                    _ => {}
                }
                send(Input::Complete(work));
            }
            CampaignEnd => break,
            AutomaticVictory(_) => unreachable!(),
        }
        previous = v.required;
        assert!(history.len() < 50_000);
    }
    let months: Vec<_> = (3..=111).step_by(4).collect();
    assert_eq!(production, months);
    assert_eq!(pilots, months);
    assert_eq!(rail, (1..=111).collect::<Vec<_>>());
    assert_eq!(replacements, rail);
    assert_eq!(recovery, (1..111).collect::<Vec<_>>());
    assert_eq!(stages.len(), 333);
    assert_eq!(cycles, 333);
    assert_eq!(stages.last(), Some(&(111, Stage::Third)));
    assert_eq!(FullClock::replay(rules, &history), Ok(clock));
    reject(
        &mut clock,
        Input::Initiative(Axis),
        ClockError::UnexpectedAction,
    );
    reject(
        &mut clock,
        Input::AutomaticVictory(Axis),
        ClockError::UnexpectedAction,
    );

    // Host may certify an earlier ending, even before the GT35 declaration.
    let mut c = FullClock::new(rules);
    for (rev, input) in history {
        if matches!(c.view().required, ChooseOrder(_)) {
            if c.view().date.turn() == 35 {
                submit(&mut c, Input::AutomaticVictory(Commonwealth));
                assert_eq!(c.view().required, AutomaticVictory(Commonwealth));
                reject(&mut c, input, ClockError::UnexpectedAction);
                return;
            }
            reject(
                &mut c,
                Input::AutomaticVictory(Commonwealth),
                ClockError::UnexpectedAction,
            );
        }
        if c.view().date.turn() == 1 && c.view().required == Host(StageEnd) {
            if c.view().stage == Some(Stage::Third) {
                let mut won = c;
                submit(&mut won, Input::AutomaticVictory(Axis));
                reject(&mut won, input, ClockError::UnexpectedAction);
            } else {
                reject(
                    &mut c,
                    Input::AutomaticVictory(Axis),
                    ClockError::UnexpectedAction,
                );
            }
        }
        c.apply(rev, input).unwrap();
    }
    panic!("missing GT35");
}

// September III can have different prior bookkeeping for §34.83 and
// §20.72. Scheduling Axis replacements need not move CW production.
#[test]
fn opening_obligations_are_independent() {
    for (pilots, production, expected) in [
        (
            OpeningMonth::AlreadyCovered,
            OpeningMonth::Due,
            Host(CommonwealthProduction(
                Horizon::OneMonth,
                TableDate::PlanningMonth,
            )),
        ),
        (
            OpeningMonth::Due,
            OpeningMonth::AlreadyCovered,
            Joint(MonthlyPilots),
        ),
    ] {
        let mut clock = FullClock::new(Rulings {
            opening_pilots: pilots,
            opening_production: production,
            axis_planning: Planning::Schedule,
            ..RULES
        });
        submit(&mut clock, Input::Initiative(Axis));
        let mut scheduled = false;
        loop {
            let v = clock.view();
            match v.required {
                ChooseOrder(owner) => submit(&mut clock, Input::Decide(owner, First)),
                ArrangeOrganization => submit(&mut clock, Input::Arrange(Segment::PRINTED)),
                Host(ConvoyArrival(landing)) => {
                    assert!(scheduled);
                    check(&mut clock, Host(ConvoyArrival(landing)));
                    break;
                }
                Host(AxisReplacements) => {
                    assert!(!scheduled && v.stage.is_none());
                    scheduled = true;
                    check(&mut clock, v.required);
                }
                Host(CommonwealthProduction(..)) | Joint(MonthlyPilots) => panic!("premature"),
                other => check(&mut clock, other),
            }
        }
        check(&mut clock, expected);
        assert_eq!(clock.view().required, Host(FleetAssignment));
    }
}
