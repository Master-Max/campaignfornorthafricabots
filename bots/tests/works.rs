//! §§24.11–46, 26.11, 48 I–IX and engine/fixtures/{land-costs,full-clock}.md.
#[path = "../examples/works.rs"]
mod demo;

use cna_engine::{
    full_clock::{ClockError, Decision, Input as Tick, Landing, Required, Stage, Work as Slot},
    weather::Reading::{self, *},
    works::{
        Error as WorksError,
        Marker::{self, Halted, Minefield, UnderConstruction},
        Project::*,
        StageReport::*,
        Stock,
        Terrain::*,
        Weather::*,
    },
    Side::{Axis, Commonwealth},
};
use demo::{
    play, play_with,
    policy::{choose, Goal::*},
    Error, Goals, Host,
    Input::{self, *},
    Record, Script, Setup, Tape, DEFAULT_SCRIPT,
};
use Slot::{ConstructionCompletion as Finish, ConstructionStartOrContinue as Start};

fn closed(tape: &Tape, slot: Slot) -> Vec<&Record> {
    tape.records
        .iter()
        .filter(|r| {
            r.before.required == Required::Joint(slot)
                && r.owner.window.revision != r.before.revision
        })
        .collect()
}

// Focused regression for replacing an expired goal during GT1. Keep the
// new goal in force once offered. The policy still chooses the project.
fn change_goal(site: Setup, after: Stage, goals: Goals) -> Tape {
    let mut host = Host::new(site, Clarification063, demo::RULINGS);
    let mut current = Goals::new(Defend, 1);
    let mut reports = [Uninterrupted].into_iter();
    let mut records = vec![];
    while !host.done() {
        let r = host.step(current, DEFAULT_SCRIPT, &mut reports).unwrap();
        if r.before.required == Required::Host(Slot::StageEnd) && r.before.stage == Some(after) {
            current = goals;
        }
        records.push(r);
    }
    Tape {
        reading: Clarification063,
        rulings: demo::RULINGS,
        setup: site,
        records,
    }
}

const SITE: Setup = Setup {
    terrain: Clear,
    infantry_toe: 3,
    stock: Stock {
        stores: 30,
        ammo: 15,
        water: 0,
    },
};

#[test]
fn same_crew_plans_from_available_time_terrain_stock_and_goal() {
    let terrain = |terrain| Setup { terrain, ..SITE };
    let short = Setup {
        stock: Stock {
            ammo: 14,
            ..SITE.stock
        },
        ..SITE
    };
    let hot = |water| Setup {
        stock: Stock {
            water,
            ..SITE.stock
        },
        ..SITE
    };
    let weak = Setup {
        infantry_toe: 2,
        ..SITE
    };
    let empty = Setup {
        stock: Stock {
            stores: 2,
            ..SITE.stock
        },
        ..SITE
    };
    for ((site, goal, deadline, expected), dice) in [
        (SITE, Defend, 4, Some(Fortification)),
        (SITE, Defend, 3, Some(RealMinefield)),
        (SITE, Screen, 4, Some(RealMinefield)),
        (SITE, Feint, 4, Some(DummyMinefield)),
        (SITE, Screen, 1, None),
        (short, Screen, 2, Some(DummyMinefield)),
        (short, Screen, 4, Some(Fortification)),
        (weak, Defend, 4, Some(RealMinefield)),
        (terrain(Rough), Screen, 4, Some(Fortification)),
        (terrain(Rough), Screen, 2, None),
        (terrain(SaltMarsh), Defend, 4, None),
        (empty, Feint, 4, None),
    ]
    .into_iter()
    .map(|case| (case, &[1, 1][..]))
    .chain([
        ((SITE, Screen, 4, None), &[6, 2, 5][..]),
        ((hot(9), Screen, 2, None), &[5, 4][..]),
        ((hot(10), Defend, 4, Some(RealMinefield)), &[5, 4][..]),
    ]) {
        let mut host = Host::new(site, Clarification063, demo::RULINGS);
        let script = Script {
            weather: &[dice],
            ..DEFAULT_SCRIPT
        };
        let goals = Goals::new(goal, deadline);
        while host.view(Commonwealth).window.required != Required::Joint(Start) {
            host.step(goals, script, &mut std::iter::empty()).unwrap();
        }
        let view = host.view(Commonwealth);
        assert_eq!(choose(view, goal, deadline), expected);
        assert_eq!(choose(host.view(Axis), goal, deadline), None);
        let first = host.step(goals, script, &mut std::iter::empty()).unwrap();
        assert_eq!(first.input, Order(Commonwealth, expected));
        assert_eq!(first.owner, view);
        let record = host.step(goals, script, &mut std::iter::empty()).unwrap();
        let own = record.owner.own.unwrap();
        assert_eq!(own.project, expected);
        if expected.is_none() {
            assert_eq!(Some(own), view.own);
        } else {
            assert_eq!(choose(record.owner, Screen, 8), None);
            if view.local == Some(Hot) {
                assert_eq!(own.site.stock.water, 0);
            }
        }
    }
}

#[test]
fn changed_objective_after_wait_and_identical_enemy_mine_histories() {
    let site = Setup {
        terrain: SandGravel,
        ..SITE
    };
    let run = |goal| change_goal(site, Stage::First, Goals::new(goal, 3));
    let real = run(Screen);
    let dummy = run(Feint);
    assert_eq!(real, run(Screen));
    for (tape, project, stores, ammo) in [
        (&real, RealMinefield, 15, 0),
        (&dummy, DummyMinefield, 27, 15),
    ] {
        assert!(tape.replay());
        let orders: Vec<_> = tape
            .records
            .iter()
            .filter_map(|r| match r.input {
                Order(Commonwealth, project) => Some(project),
                _ => None,
            })
            .collect();
        assert_eq!(orders, [None, Some(project)]);
        let starts = closed(tape, Start);
        assert_eq!(starts[0].owner.own.unwrap().site, site);
        let finish = closed(tape, Finish)[2];
        for (r, marker, busy) in [
            (starts[1], UnderConstruction, true),
            (finish, Minefield, false),
        ] {
            let own = r.owner.own.unwrap();
            assert_eq!(
                own.site.stock,
                Stock {
                    stores,
                    ammo,
                    water: 0
                }
            );
            assert_eq!(own.project, Some(project));
            assert_eq!((own.engineer_busy, own.infantry_busy), (busy, false));
            assert_eq!(r.opponent.marker, Some(marker));
        }
    }
    assert!(real.records.iter().all(|r| r.opponent.own.is_none()));
    assert!(real
        .records
        .iter()
        .map(|r| r.opponent)
        .eq(dummy.records.iter().map(|r| r.opponent)));
}

#[test]
fn third_full_stage_counts_across_turn_boundary_and_pause() {
    for paused in [false, true] {
        let mut reports = vec![Uninterrupted; 3];
        if paused {
            reports.insert(1, StormOrPinInPlace);
        }
        let tape = play(SITE, Goals::new(Defend, 5), &reports);
        assert!(tape.replay());
        let starts = closed(&tape, Start);
        let completions = closed(&tape, Finish);
        assert_eq!(starts.len(), 4 + usize::from(paused));
        assert_eq!(completions.len(), starts.len());
        assert_eq!(completions[0].owner.own.unwrap().site, SITE);
        for (i, r) in starts.iter().enumerate() {
            assert_eq!(r.before.date.turn(), 1 + (i / 3) as u8);
            assert_eq!(
                r.before.stage,
                Some([Stage::First, Stage::Second, Stage::Third][i % 3])
            );
            assert_eq!(completions[i].owner.window, r.before);
            if i > 0 {
                assert_eq!(completions[i].owner.own, r.owner.own);
            }
            let busy = i < reports.len();
            let own = r.owner.own.unwrap();
            assert_eq!(
                own.site.stock,
                Stock {
                    stores: 0,
                    ..SITE.stock
                }
            );
            assert_eq!(own.project, Some(Fortification));
            assert_eq!((own.engineer_busy, own.infantry_busy), (busy, busy));
            assert_eq!(r.opponent.own, None);
            assert_eq!(
                r.opponent.marker,
                Some(if busy {
                    UnderConstruction
                } else {
                    Marker::Fortification(1)
                })
            );
        }
    }
}

#[test]
fn forced_cp_halts_and_releases_without_refund() {
    let tape = play(SITE, Goals::new(Defend, 4), &[Uninterrupted, SpentCpOrLeft]);
    assert!(tape.replay());
    let end = closed(&tape, Finish)[2].owner;
    assert_eq!(end.marker, Some(Halted));
    let own = end.own.unwrap();
    assert_eq!(own.site.stock.stores, 0);
    assert!(!own.engineer_busy && !own.infantry_busy);
    assert_eq!(tape.records.last().unwrap().owner.own, Some(own));
}

#[test]
fn replay_uses_recorded_inputs_independently_of_changed_preferences() {
    let mut goals = Goals::new(Defend, 4);
    let original = play(SITE, goals, &[Uninterrupted; 3]);
    goals.project = Feint;
    goals.axis.wait_for_builders = false;
    goals.axis.press = false;
    goals.commonwealth.press = true;
    let changed = play(SITE, goals, &[Uninterrupted]);
    assert!(original.replay() && changed.replay());
    let decisions = |tape: &Tape| {
        tape.records
            .iter()
            .filter_map(|r| match r.input {
                Clock(Tick::Decide(side, decision)) => Some((side, decision)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert!(decisions(&original).contains(&(Axis, Decision::Second)));
    assert!(!decisions(&changed).contains(&(Axis, Decision::Second)));
    assert!(decisions(&changed).contains(&(Commonwealth, Decision::Repeat)));
    assert!(!decisions(&changed).contains(&(Axis, Decision::Repeat)));
    assert_eq!(
        closed(&changed, Start)[0].owner.own.unwrap().project,
        Some(DummyMinefield)
    );

    let mut bad = original.clone();
    bad.records
        .iter_mut()
        .find(|r| matches!(r.input, Elapsed(..)))
        .unwrap()
        .input = Elapsed(Axis, StormOrPinInPlace);
    assert!(!bad.replay());
    let mut bad = original.clone();
    bad.records.pop();
    assert!(!bad.replay());

    let mut real = play(SITE, Goals::new(Screen, 2), &[Uninterrupted]);
    let index = real
        .records
        .iter()
        .position(|r| matches!(r.input, Order(..)))
        .unwrap();
    real.records[index].input = Order(Commonwealth, Some(DummyMinefield));
    assert!(!real.replay());
    real.records[index].input = Order(Commonwealth, Some(RealMinefield));
    real.records[index].opponent.own = real.records[index].owner.own;
    assert!(!real.replay());
}

fn reject(host: &mut Host, rev: u64, input: Input, expected: Error) {
    let before = (host.view(Commonwealth), host.view(Axis));
    assert_eq!(host.apply(rev, input), Err(expected));
    assert_eq!((host.view(Commonwealth), host.view(Axis)), before);
}

#[test]
fn rejected_inputs_preserve_stock_clock_commitment_and_future_progress() {
    let site = Setup {
        stock: Stock {
            ammo: 14,
            ..SITE.stock
        },
        ..SITE
    };
    let baseline = play(site, Goals::new(Defend, 4), &[Uninterrupted; 3]);
    let mut host = Host::new(site, Clarification063, demo::RULINGS);
    let start = Order(Commonwealth, Some(Fortification));
    let stale = Error::Clock(ClockError::StaleRevision);
    let unexpected = Error::Clock(ClockError::UnexpectedAction);
    let mut start_rev = 0;
    for expected in &baseline.records {
        let rev = expected.before.revision;
        match expected.input {
            Order(..) => {
                start_rev = rev;
                reject(
                    &mut host,
                    rev,
                    Order(Axis, Some(Fortification)),
                    Error::InvalidContribution,
                );
                reject(
                    &mut host,
                    rev,
                    Clock(Tick::Seal(Commonwealth, Start)),
                    Error::InvalidContribution,
                );
                reject(
                    &mut host,
                    rev,
                    Order(Commonwealth, Some(RealMinefield)),
                    Error::Works(WorksError::InsufficientStock),
                );
                reject(&mut host, rev, Elapsed(Axis, Uninterrupted), unexpected);
                reject(&mut host, rev + 1, start.clone(), stale);
            }
            Elapsed(..) => {
                reject(&mut host, start_rev, start.clone(), stale);
                reject(&mut host, rev, start.clone(), unexpected);
                reject(
                    &mut host,
                    rev,
                    Elapsed(Axis, Unsupported),
                    Error::Works(WorksError::UnsupportedConditions),
                );
                reject(
                    &mut host,
                    rev,
                    Clock(Tick::Seal(Axis, Finish)),
                    Error::InvalidContribution,
                );
                reject(&mut host, rev - 1, Elapsed(Axis, Uninterrupted), stale);
            }
            Clock(Tick::Seal(Commonwealth, Start)) => {
                reject(
                    &mut host,
                    rev,
                    Order(Commonwealth, Some(DummyMinefield)),
                    Error::InvalidContribution,
                );
            }
            _ => {}
        }
        assert_eq!(host.apply(rev, expected.input.clone()).unwrap(), *expected);
        if expected.input == start {
            reject(&mut host, rev, start.clone(), unexpected);
            reject(&mut host, rev, Order(Commonwealth, None), unexpected);
            reject(&mut host, rev, Clock(Tick::Seal(Axis, Finish)), unexpected);
        }
    }
    reject(&mut host, start_rev, start.clone(), stale);
}

#[test]
fn both_seal_orders_freeze_both_views_and_publish_one_debit_then_completion() {
    let tape = play(SITE, Goals::new(Screen, 2), &[Uninterrupted]);
    for first in [Commonwealth, Axis] {
        let mut host = Host::new(SITE, Clarification063, demo::RULINGS);
        let mut reversed = Tape {
            reading: tape.reading,
            rulings: tape.rulings,
            setup: SITE,
            records: vec![],
        };
        let mut debits = 0;
        for r in &tape.records {
            let before = (host.view(Commonwealth), host.view(Axis));
            let rev = r.before.revision;
            let closing = rev != r.owner.window.revision;
            let side = if closing { first.other() } else { first };
            let input = match r.before.required {
                Required::Joint(Start)
                    if r.before.stage == Some(Stage::First) && side == Commonwealth =>
                {
                    Order(side, Some(RealMinefield))
                }
                Required::Joint(Finish) if r.before.stage == Some(Stage::Second) && closing => {
                    Elapsed(side, Uninterrupted)
                }
                Required::Joint(slot) => Clock(Tick::Seal(side, slot)),
                _ => r.input.clone(),
            };
            let actual = host.apply(rev, input.clone()).unwrap();
            if !closing {
                assert_eq!((actual.owner, actual.opponent), before);
                reject(
                    &mut host,
                    rev,
                    input,
                    Error::Clock(ClockError::UnexpectedAction),
                );
            }
            assert_eq!((actual.owner, actual.opponent), (r.owner, r.opponent));
            if actual.owner.own.unwrap().site.stock != before.0.own.unwrap().site.stock {
                debits += 1;
                assert!(closing);
                assert_eq!(actual.before.required, Required::Joint(Start));
                assert_eq!(actual.before.stage, Some(Stage::First));
                assert_eq!(
                    actual.owner.own.unwrap().site.stock,
                    Stock {
                        stores: 15,
                        ammo: 0,
                        water: 0
                    }
                );
            }
            reversed.records.push(actual);
        }
        assert!(reversed.replay());
        assert_eq!(debits, 1);
        let completion = closed(&reversed, Finish);
        assert_eq!(completion[0].opponent.marker, None);
        assert_eq!(completion[1].opponent.marker, Some(Minefield));
        assert_eq!(completion[1].owner.window.required, Required::Joint(Start));
        assert!(!completion[1].owner.own.unwrap().engineer_busy);
    }
}

fn count(tape: &Tape, slot: Slot) -> usize {
    tape.records
        .iter()
        .filter(|r| {
            matches!(r.before.required, Required::Joint(s) | Required::Host(s) if s == slot)
                && r.owner.window.revision != r.before.revision
        })
        .count()
}

#[test]
fn detailed_debit_on_third_stage_and_next_turn_completion() {
    let mut tape = change_goal(SITE, Stage::Second, Goals::new(Screen, 4));
    assert!(tape.replay());
    let start = closed(&tape, Start)[2];
    let finish = closed(&tape, Finish)[3];
    assert_eq!(start.before.stage, Some(Stage::Third));
    assert_eq!(start.owner.own.unwrap().site.stock.ammo, 0);
    assert_eq!(finish.before.stage, Some(Stage::First));
    assert_eq!(finish.before.date.turn(), 2);
    assert_eq!(finish.before.initiative, Some(Commonwealth));
    assert_eq!(finish.owner.marker, Some(Minefield));
    assert_eq!(
        finish.owner.own.unwrap().site.stock,
        start.owner.own.unwrap().site.stock
    );
    for (slot, n) in [
        (Slot::ConvoyBombing(Landing::ScheduledStage), 2),
        (Slot::Stores, 2),
        (Slot::Water, 4),
        (Finish, 4),
        (Start, 4),
        (Slot::ConvoyArrival(Landing::ScheduledStage), 3),
        (Slot::ReserveDesignation, 6),
        (Slot::CommonwealthRail, 3),
        (Slot::PatrolEligibilityAndPatrol, 6),
    ] {
        assert_eq!(count(&tape, slot), n, "{slot:?}");
    }
    tape.records.remove(2);
    assert!(!tape.replay());
}

#[test]
fn opening_week_runs_all_air_windows_and_both_portions_including_repeat() {
    use Slot::*;
    let tape = play(SITE, Goals::new(Screen, 2), &[Uninterrupted]);
    assert!(tape.replay());
    let last = tape.records.last().unwrap();
    assert_eq!(last.input, Clock(Tick::Complete(TurnEnd)));
    assert_eq!(last.owner.window.date.turn(), 2);
    assert_eq!(last.owner.window.required, Required::DetermineInitiative);
    assert_eq!(last.owner.window.initiative, None);
    for slot in [
        Designation,
        MaltaAvailability,
        StrategicAssignment,
        MaltaSuppression,
        MaltaAntiAircraft,
        MaltaBombing,
        ConvoySchedule,
        ConvoyRecon,
        LaneAssignment,
        ConvoyAirCombat,
        ConvoySuppression,
        ConvoyAntiAircraft,
        ConvoyBombing(Landing::ScheduledStage),
        Stores,
        OpeningMaintenanceProhibited,
        StrategicReturn,
        StrategicMaintenance,
        TurnEnd,
    ] {
        assert_eq!(count(&tape, slot), 1, "{slot:?}");
    }
    for slot in [
        Weather,
        Finish,
        Start,
        ConvoyArrival(Landing::ScheduledStage),
        FleetAssignment,
        FleetRepair,
        MissionAssignment,
        Deployment,
        ScrambleAndInterception,
        AbortBeforeCombat,
        AirCombat,
        Flak,
        AbortBeforeCompletion,
        MissionCompletion,
        TacticalReturn,
        CommonwealthRail,
        StageEnd,
    ] {
        assert_eq!(count(&tape, slot), 3, "{slot:?}");
    }
    assert_eq!(count(&tape, OptionalTacticalMaintenance), 2);
    for slot in [
        ReserveDesignation,
        TruckConvoy,
        Towing,
        Maintenance,
        PatrolEligibilityAndPatrol,
    ] {
        assert_eq!(count(&tape, slot), 6, "{slot:?}");
    }
    for slot in [
        Breakdown,
        Position,
        BarragePlot,
        BarrageResolution,
        RetreatBeforeAssault,
        ForceAssignment,
        AntiArmorFire,
        AntiArmorLosses,
        CloseAssault,
        ReserveRelease,
    ] {
        assert_eq!(count(&tape, slot), 7, "{slot:?}");
    }
    let mut portions = vec![];
    for r in &tape.records {
        if let Clock(Tick::Decide(side, _)) = r.input {
            assert_eq!(r.before.actor(), Some(side));
        }
        if let Required::Host(Movement { reacting }) = r.before.required {
            let side = r.before.phasing.unwrap();
            assert_eq!(reacting, side.other());
            portions.push((r.before.stage.unwrap(), side, r.before.cycle.unwrap()));
        }
    }
    assert_eq!(
        portions,
        [
            (Stage::First, Axis, 1),
            (Stage::First, Axis, 2),
            (Stage::First, Commonwealth, 1),
            (Stage::Second, Commonwealth, 1),
            (Stage::Second, Axis, 1),
            (Stage::Third, Axis, 1),
            (Stage::Third, Commonwealth, 1),
        ]
    );
}

#[test]
fn authority_and_repeat_eligibility_survive_rejected_decisions() {
    let tape = play(SITE, Goals::new(Screen, 2), &[Uninterrupted]);
    let mut host = Host::new(SITE, Clarification063, demo::RULINGS);
    let mut exhausted = 0;
    for record in &tape.records {
        let rev = record.before.revision;
        if let Clock(Tick::Decide(side, decision)) = record.input {
            reject(
                &mut host,
                rev,
                Clock(Tick::Decide(side.other(), decision)),
                Error::Clock(ClockError::WrongSide),
            );
            if record.before.cycle == Some(2) {
                assert!(!host.view(side).may_repeat);
                reject(
                    &mut host,
                    rev,
                    Clock(Tick::Decide(side, Decision::Repeat)),
                    Error::InvalidContribution,
                );
                exhausted += 1;
            }
        }
        assert_eq!(host.apply(rev, record.input.clone()).unwrap(), *record);
    }
    assert_eq!(exhausted, 1);
}

#[test]
fn shortage_passes_without_public_work_or_debit_through_recovery() {
    let site = Setup {
        stock: Stock {
            stores: 2,
            ..SITE.stock
        },
        ..SITE
    };
    let tape = play(site, Goals::new(Screen, 4), &[]);
    assert!(tape.replay());
    assert_eq!(
        tape.records
            .iter()
            .filter(|r| r.input == Order(Commonwealth, None))
            .count(),
        3
    );
    assert!(tape.records.iter().all(|r| {
        r.owner.own.unwrap().site == site
            && r.opponent.marker.is_none()
            && r.opponent.own.is_none()
            && !matches!(r.input, Elapsed(..))
    }));
    assert_eq!(count(&tape, Slot::TurnEnd), 1);
    assert_eq!(count(&tape, Slot::ReserveRelease), 6);
}

#[test]
fn fixed_opening_then_tie_and_either_gt2_holder_declare_once_before_each_weather() {
    use cna_engine::weather::{Month::September, Season::Fall, Week};
    for (decider, holder) in [([4, 1], Axis), ([2, 4], Commonwealth)] {
        let tape = play_with(
            SITE,
            Goals::new(Defend, 5),
            &[
                Uninterrupted,
                StormOrPinInPlace,
                Uninterrupted,
                Uninterrupted,
            ],
            Clarification063,
            Script {
                gt2_pairs: &[[5, 3], decider],
                ..DEFAULT_SCRIPT
            },
        )
        .unwrap();
        assert!(tape.replay());
        let mut contests = 0;
        let mut stages = vec![];
        for (i, r) in tape.records.iter().enumerate() {
            let w = r.before;
            let actor = if w.date.turn() == 1 { Axis } else { holder };
            if let Contest(facts, ref pairs) = r.input {
                contests += 1;
                assert_eq!(facts, demo::FACTS);
                assert_eq!(w.required, Required::DetermineInitiative);
                assert_eq!(w.initiative, None);
                assert_eq!(r.owner.window.initiative, Some(actor));
                if contests == 1 {
                    assert!(pairs.is_empty());
                } else {
                    assert_eq!(pairs, &[[5, 3], decider]);
                }
            }
            if let Required::ChooseOrder(side) = w.required {
                assert_eq!(side, actor);
                assert_eq!(w.first, None);
                assert_eq!(r.owner.local, None);
                assert_eq!(r.owner.window.required, Required::Host(Slot::Weather));
                assert!(matches!(tape.records[i+1].input, Forecast(s, _) if s == actor));
            }
            if let Forecast(side, _) = r.input {
                assert_eq!(side, actor);
                assert_eq!(w.actor(), Some(actor));
                assert_eq!(w.initiative, Some(actor));
                assert!(w.first.is_some());
                assert_eq!(w.required, Required::Host(Slot::Weather));
                assert!(
                    matches!(tape.records[i-1].before.required, Required::ChooseOrder(s) if s == actor)
                );
                assert_eq!(
                    w.date.date(),
                    (
                        1940,
                        September,
                        if w.date.turn() == 1 {
                            Week::III
                        } else {
                            Week::IV
                        }
                    )
                );
                assert_eq!(r.forecast.unwrap().season().resolved(), Ok(Fall));
                assert_eq!(r.owner.local, Some(Normal));
                assert_eq!(r.opponent.local, Some(Normal));
                if w.date.turn() == 1 && w.stage == Some(Stage::Second) {
                    assert_eq!(w.first, Some(Commonwealth)); // Italy still rolls.
                }
                stages.push((w.date.turn(), w.stage.unwrap()));
            }
        }
        assert_eq!(contests, 2);
        assert_eq!(
            stages,
            [
                (1, Stage::First),
                (1, Stage::Second),
                (1, Stage::Third),
                (2, Stage::First),
                (2, Stage::Second)
            ]
        );
    }
}

#[test]
fn boundary_reading_changes_local_cost_and_decision_from_the_same_ordered_pair() {
    use cna_engine::weather::Season::{Fall, Summer};
    let site = Setup {
        stock: Stock {
            water: 10,
            ..SITE.stock
        },
        ..SITE
    };
    let run = |reading: Reading, reports: &[_]| {
        play_with(
            site,
            Goals::new(Defend, 4),
            reports,
            reading,
            Script {
                weather: &[&[3, 5], &[1, 1], &[1, 1], &[1, 1]],
                ..DEFAULT_SCRIPT
            },
        )
        .unwrap()
    };
    let fall = run(Clarification063, &[Uninterrupted; 3]);
    let summer = run(Correction064, &[Uninterrupted]);
    for (tape, season, weather, project, stock) in [
        (
            &fall,
            Fall,
            Normal,
            Fortification,
            Stock {
                stores: 0,
                ammo: 15,
                water: 10,
            },
        ),
        (
            &summer,
            Summer,
            Hot,
            RealMinefield,
            Stock {
                stores: 15,
                ammo: 0,
                water: 0,
            },
        ),
    ] {
        assert!(tape.replay());
        let forecast = tape
            .records
            .iter()
            .find(|r| matches!(r.input, Forecast(..)))
            .unwrap();
        assert_eq!(forecast.forecast.unwrap().season().resolved(), Ok(season));
        assert_eq!(forecast.owner.local, Some(weather));
        let start = closed(tape, Start)[0];
        assert_eq!(start.owner.own.unwrap().project, Some(project));
        assert_eq!(start.owner.own.unwrap().site.stock, stock);
        assert_eq!(start.opponent.own, None);
    }
    let mut altered = fall;
    altered.reading = Correction064;
    assert!(!altered.replay());
}

#[test]
fn storm_location_controls_the_legal_start_and_the_next_stage_resets_weather() {
    for (dice, local) in [
        ([5, 5, 3], Normal),
        ([5, 5, 1], Sandstorm),
        ([6, 2, 5], Rainstorm),
    ] {
        let tape = play_with(
            SITE,
            Goals::new(Screen, 3),
            &[Uninterrupted],
            Clarification063,
            Script {
                weather: &[&dice, &[1, 1], &[1, 1]],
                ..DEFAULT_SCRIPT
            },
        )
        .unwrap();
        assert!(tape.replay());
        let start = closed(&tape, Start);
        assert_eq!(start[0].owner.local, Some(local));
        assert_eq!(start[1].owner.local, Some(Normal));
        let delayed = local != Normal;
        if delayed {
            assert_eq!(start[0].owner.own.unwrap().site.stock, SITE.stock);
            assert_eq!(start[0].opponent.marker, None);
        }
        let i = usize::from(delayed);
        assert_eq!(start[i].owner.own.unwrap().project, Some(RealMinefield));
        assert_eq!(
            closed(&tape, Finish)[i + 1].opponent.marker,
            Some(Minefield)
        );
    }
}

#[test]
fn dice_and_reroll_count_are_private_when_observed_results_match() {
    let goals = Goals::new(Defend, 4);
    let reports = &[Uninterrupted; 3];
    let baseline = play(SITE, goals, reports);
    let alternative = play_with(
        SITE,
        goals,
        reports,
        Clarification063,
        Script {
            gt2_pairs: &[[1, 6]],
            weather: &[&[2, 2], &[3, 5], &[1, 1], &[2, 2]],
        },
    )
    .unwrap();
    assert_ne!(alternative, baseline);
    assert!(alternative.replay() && baseline.replay());
    let views = |tape: &Tape| {
        tape.records
            .iter()
            .map(|r| (r.owner, r.opponent))
            .collect::<Vec<_>>()
    };
    assert_eq!(views(&alternative), views(&baseline));
}

#[test]
fn malformed_or_bypassed_draws_and_repeat_declarations_leave_the_same_future() {
    use cna_engine::{initiative::Error as Init, weather::Error as BadWeather};
    use demo::conditions::Error::{Initiative, Weather};
    let baseline = play(SITE, Goals::new(Defend, 4), &[Uninterrupted; 3]);
    let mut host = Host::new(SITE, Clarification063, demo::RULINGS);
    let stale = Error::Clock(ClockError::StaleRevision);
    let unexpected = Error::Clock(ClockError::UnexpectedAction);
    for record in baseline.records {
        let rev = record.before.revision;
        reject(&mut host, rev + 1, record.input.clone(), stale);
        match record.input {
            Contest(facts, _) => {
                reject(
                    &mut host,
                    rev,
                    Clock(Tick::Initiative(Axis)),
                    Error::InvalidContribution,
                );
                if record.before.date.turn() == 1 {
                    reject(
                        &mut host,
                        rev,
                        Contest(facts, vec![[1, 6]]),
                        Error::Conditions(Initiative(Init::NoRollDue)),
                    );
                } else {
                    for (pairs, error) in [
                        (vec![], Init::RollRequired),
                        (vec![[5, 3]], Init::RollRequired),
                        (vec![[5, 3], [0, 1]], Init::InvalidDie),
                        (vec![[5, 3], [4, 1], [2, 4]], Init::NoRollDue),
                    ] {
                        reject(
                            &mut host,
                            rev,
                            Contest(facts, pairs),
                            Error::Conditions(Initiative(error)),
                        );
                    }
                }
            }
            Clock(Tick::Decide(side, Decision::First | Decision::Second)) => {
                reject(&mut host, rev, Forecast(side, vec![1, 1]), unexpected);
            }
            Forecast(actor, _) => {
                reject(
                    &mut host,
                    rev,
                    Clock(Tick::Complete(Slot::Weather)),
                    Error::InvalidContribution,
                );
                reject(
                    &mut host,
                    rev,
                    Clock(Tick::Decide(actor, Decision::Second)),
                    unexpected,
                );
                reject(
                    &mut host,
                    rev,
                    Forecast(actor.other(), vec![1, 1]),
                    Error::Clock(ClockError::WrongSide),
                );
                for (dice, error) in [
                    (vec![], BadWeather::MissingWeatherDice),
                    (vec![5], BadWeather::MissingWeatherDice),
                    (vec![7, 1], BadWeather::InvalidWeatherDie),
                    (vec![5, 5], BadWeather::MissingLocationDie),
                    (vec![6, 2, 0], BadWeather::InvalidLocationDie),
                    (vec![1, 1, 2], BadWeather::UnexpectedDice),
                ] {
                    reject(
                        &mut host,
                        rev,
                        Forecast(actor, dice),
                        Error::Conditions(Weather(error)),
                    );
                }
                if record.owner.marker == Some(UnderConstruction) {
                    for dice in [vec![5, 5, 1], vec![6, 2, 5], vec![5, 4]] {
                        reject(
                            &mut host,
                            rev,
                            Forecast(actor, dice),
                            Error::Works(WorksError::UnsupportedConditions),
                        );
                    }
                }
            }
            _ => {}
        }
        assert_eq!(host.apply(rev, record.input.clone()).unwrap(), record);
        if matches!(
            record.input,
            Contest(..) | Forecast(..) | Clock(Tick::Decide(_, Decision::First | Decision::Second))
        ) {
            reject(&mut host, rev, record.input.clone(), stale);
            reject(&mut host, rev + 1, record.input, unexpected);
        }
    }
}

#[test]
fn incomplete_weather_and_storm_orders_cannot_skip_the_current_window() {
    let mut host = Host::new(SITE, Clarification063, demo::RULINGS);
    let goals = Goals::new(Screen, 3);
    let script = Script {
        weather: &[&[6, 2, 5]],
        ..DEFAULT_SCRIPT
    };
    while host.view(Axis).window.required != Required::Host(Slot::Weather) {
        host.step(goals, script, &mut std::iter::empty()).unwrap();
    }
    let before = host.view(Axis);
    assert_eq!(
        host.step(
            goals,
            Script {
                weather: &[],
                ..script
            },
            &mut std::iter::empty()
        ),
        Err(Error::Conditions(demo::conditions::Error::Weather(
            cna_engine::weather::Error::MissingWeatherDice
        )))
    );
    assert_eq!(host.view(Axis), before);
    while host.view(Axis).window.required != Required::Joint(Start) {
        host.step(goals, script, &mut std::iter::empty()).unwrap();
    }
    let w = host.view(Axis);
    assert_eq!(w.local, Some(Rainstorm));
    reject(
        &mut host,
        w.window.revision,
        Order(Commonwealth, Some(RealMinefield)),
        Error::Works(WorksError::UnsupportedConditions),
    );
    let pass = host.step(goals, script, &mut std::iter::empty()).unwrap();
    assert_eq!(pass.input, Order(Commonwealth, None));
    assert_eq!(pass.opponent, w);
    assert_eq!(pass.owner.own.unwrap().site, SITE);
}
