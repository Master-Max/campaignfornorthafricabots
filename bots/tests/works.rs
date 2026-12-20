//! §§24.11–46, 26.11, 48 I–IX and engine/fixtures/{land-costs,full-clock}.md.
#[path = "../examples/works.rs"]
mod demo;

use cna_engine::{
    full_clock::{ClockError, Decision, Input as Tick, Landing, Required, Stage, Work as Slot},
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
    play,
    policy::{choose, Goal::*},
    Error, Goals, Host,
    Input::{self, *},
    Record, Setup, Tape,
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
    let mut host = Host::new(site);
    let mut current = Goals::new(Defend, 1);
    let mut reports = [Uninterrupted].into_iter();
    let mut records = vec![];
    while !host.done() {
        let r = host.step(current, &mut reports);
        if r.before.required == Required::Host(Slot::StageEnd) && r.before.stage == Some(after) {
            current = goals;
        }
        records.push(r);
    }
    Tape {
        rulings: demo::RULINGS,
        setup: site,
        records,
    }
}

const SITE: Setup = Setup {
    terrain: Clear,
    weather: Normal,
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
    let weather = |weather| Setup { weather, ..SITE };
    let short = Setup {
        stock: Stock {
            ammo: 14,
            ..SITE.stock
        },
        ..SITE
    };
    let hot = |water| Setup {
        weather: Hot,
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
    for (site, goal, deadline, expected) in [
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
        (weather(Rainstorm), Screen, 4, None),
        (hot(9), Screen, 2, None),
        (hot(10), Defend, 4, Some(RealMinefield)),
        (empty, Feint, 4, None),
    ] {
        let mut host = Host::new(site);
        let goals = Goals::new(goal, deadline);
        while host.view(Commonwealth).window.required != Required::Joint(Start) {
            host.step(goals, &mut std::iter::empty());
        }
        let view = host.view(Commonwealth);
        assert_eq!(choose(view, goal, deadline), expected);
        assert_eq!(choose(host.view(Axis), goal, deadline), None);
        let first = host.step(goals, &mut std::iter::empty());
        assert_eq!(first.input, Order(Commonwealth, expected));
        assert_eq!(first.owner, view);
        let record = host.step(goals, &mut std::iter::empty());
        let own = record.owner.own.unwrap();
        assert_eq!(own.project, expected);
        if expected.is_none() {
            assert_eq!(Some(own), view.own);
        } else {
            assert_eq!(choose(record.owner, Screen, 8), None);
            if site.weather == Hot {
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
    let mut host = Host::new(site);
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
                reject(&mut host, rev + 1, start, stale);
            }
            Elapsed(..) => {
                reject(&mut host, start_rev, start, stale);
                reject(&mut host, rev, start, unexpected);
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
        assert_eq!(host.apply(rev, expected.input).unwrap(), *expected);
        if expected.input == start {
            reject(&mut host, rev, start, unexpected);
            reject(&mut host, rev, Order(Commonwealth, None), unexpected);
            reject(&mut host, rev, Clock(Tick::Seal(Axis, Finish)), unexpected);
        }
    }
    reject(&mut host, start_rev, start, stale);
}

#[test]
fn both_seal_orders_freeze_both_views_and_publish_one_debit_then_completion() {
    let tape = play(SITE, Goals::new(Screen, 2), &[Uninterrupted]);
    for first in [Commonwealth, Axis] {
        let mut host = Host::new(SITE);
        let mut reversed = Tape {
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
                _ => r.input,
            };
            let actual = host.apply(rev, input).unwrap();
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
    let mut host = Host::new(SITE);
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
        assert_eq!(host.apply(rev, record.input).unwrap(), *record);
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
