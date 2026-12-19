//! §§24.11–46, 26.11 and engine/fixtures/land-costs.md.
#[path = "../examples/works.rs"]
mod demo;

use cna_engine::{
    logistics_clock::{Convoy, Input as Tick, Required, Stage::*, Work as Slot},
    works::{
        Error,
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
    Host,
    Input::*,
    Setup, View,
};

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
        let view = host.view(Commonwealth).own.unwrap();
        let order = choose(view, goal, deadline);
        assert_eq!(order, expected);
        let record = host.apply(1, Order(Commonwealth, order)).unwrap();
        let own = record.owner.own.unwrap();
        assert_eq!(own.project, expected);
        if order.is_none() {
            assert_eq!(own, view);
        } else {
            assert_eq!(choose(own, Screen, 8), None);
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
    let run = |goal| play(site, &[(Defend, 1), (goal, 3)], &[Uninterrupted]);
    let real = run(Screen);
    let dummy = run(Feint);
    assert_eq!(real, run(Screen));
    for (tape, project, stores, ammo) in [
        (&real, RealMinefield, 15, 0),
        (&dummy, DummyMinefield, 27, 15),
    ] {
        assert!(tape.replay());
        let [wait, start, finish] = tape.records.as_slice() else {
            panic!()
        };
        assert_eq!(wait.input, Order(Commonwealth, None));
        assert_eq!(wait.owner.own.unwrap().site, site);
        assert_eq!(start.input, Order(Commonwealth, Some(project)));
        for (r, marker, busy) in [(start, UnderConstruction, true), (finish, Minefield, false)] {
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
            assert_eq!(
                r.opponent,
                View {
                    marker: Some(marker),
                    own: None
                }
            );
        }
    }
    for (a, b) in real.records.iter().zip(&dummy.records) {
        assert_eq!((a.clock, a.opponent), (b.clock, b.opponent));
    }
}

#[test]
fn third_full_stage_counts_across_turn_reset_and_pause() {
    for paused in [false, true] {
        let mut reports = vec![Uninterrupted; 3];
        if paused {
            reports.insert(1, StormOrPinInPlace);
        }
        let tape = play(SITE, &[(Defend, 5)], &reports);
        assert!(tape.replay());
        assert_eq!(tape.records.len(), 4 + usize::from(paused));
        for (i, r) in tape.records.iter().enumerate() {
            assert_eq!(r.segment, i as u32 + 1);
            assert_eq!(
                r.clock.required(),
                Required::Host(if i == 0 {
                    Slot::ConstructionStartOrContinue
                } else {
                    Slot::ConstructionCompletion
                })
            );
            assert_eq!(r.clock.stage(), Some([First, Second, Third][i % 3]));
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
    let tape = play(SITE, &[(Defend, 4)], &[Uninterrupted, SpentCpOrLeft]);
    assert!(tape.replay());
    let end = tape.records.last().unwrap().owner;
    assert_eq!(end.marker, Some(Halted));
    let own = end.own.unwrap();
    assert_eq!(own.site.stock.stores, 0);
    assert!(!own.engineer_busy && !own.infantry_busy);
}

#[test]
fn replay_consumes_recorded_decisions_and_elapsed_reports() {
    let mut tape = play(SITE, &[(Defend, 4)], &[Uninterrupted; 3]);
    assert!(tape.replay());
    tape.records[1].input = Elapsed(StormOrPinInPlace);
    assert!(!tape.replay());
    tape.records[1].input = Elapsed(Uninterrupted);
    tape.records.pop();
    assert!(!tape.replay());

    let mut real = play(SITE, &[(Screen, 2)], &[Uninterrupted]);
    real.records[0].input = Order(Commonwealth, Some(DummyMinefield));
    assert!(!real.replay());
    real.records[0].input = Order(Commonwealth, Some(RealMinefield));
    real.records[1].opponent.own = real.records[1].owner.own;
    assert!(!real.replay());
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
    let baseline = play(site, &[(Defend, 4)], &[Uninterrupted; 3]);
    let mut host = Host::new(site);
    let start = Order(Commonwealth, Some(Fortification));
    let reject = |host: &mut Host, segment, input, error| {
        let before = (host.view(Commonwealth), host.view(Axis));
        assert_eq!(host.apply(segment, input), Err(error));
        assert_eq!((host.view(Commonwealth), host.view(Axis)), before);
    };
    reject(
        &mut host,
        1,
        Order(Axis, Some(Fortification)),
        Error::WrongSegment,
    );
    reject(
        &mut host,
        1,
        Order(Commonwealth, Some(RealMinefield)),
        Error::InsufficientStock,
    );
    reject(&mut host, 1, Elapsed(Uninterrupted), Error::WrongSegment);
    assert_eq!(host.apply(1, start).unwrap(), baseline.records[0]);
    reject(&mut host, 1, start, Error::WrongSegment);
    reject(
        &mut host,
        2,
        Order(Commonwealth, Some(DummyMinefield)),
        Error::WrongSegment,
    );
    reject(
        &mut host,
        2,
        Elapsed(Unsupported),
        Error::UnsupportedConditions,
    );
    reject(&mut host, 3, Elapsed(Uninterrupted), Error::WrongSegment);
    for expected in &baseline.records[1..] {
        assert_eq!(
            host.apply(expected.segment, expected.input).unwrap(),
            *expected
        );
    }
    reject(&mut host, 4, start, Error::WrongSegment);
}

#[test]
fn detailed_debit_between_completion_and_continuation_with_full_turn_trace() {
    use Slot::*;
    let mut tape = play(
        SITE,
        &[(Defend, 1), (Screen, 2), (Screen, 4)],
        &[Uninterrupted],
    );
    assert!(tape.replay());
    let [_, _, start, finish] = tape.records.as_slice() else {
        panic!()
    };
    assert_eq!(start.clock.stage(), Some(Third));
    assert_eq!(
        start.clock.required(),
        Required::Host(ConstructionStartOrContinue)
    );
    assert_eq!(start.owner.own.unwrap().site.stock.ammo, 0);
    assert_eq!(finish.clock.stage(), Some(First));
    assert_eq!(
        finish.clock.required(),
        Required::Host(ConstructionCompletion)
    );
    assert_eq!(
        finish.owner.own.unwrap().site.stock,
        start.owner.own.unwrap().site.stock
    );
    let count = |slot| {
        tape.ticks
            .iter()
            .filter(|&&t| t == Tick::Complete(slot))
            .count()
    };
    assert_eq!(count(ConvoyResolution(Convoy::AttackThenStageArrivals)), 2);
    assert_eq!(count(Stores), 2);
    assert_eq!(count(Water), 4);
    assert_eq!(count(ConstructionCompletion), 4);
    assert_eq!(count(ConstructionStartOrContinue), 4);
    assert_eq!(count(ConvoyArrival(Convoy::AttackThenStageArrivals)), 3);
    assert_eq!(count(ReserveDesignation), 6);
    assert_eq!(count(CommonwealthRail), 3);
    assert_eq!(count(PatrolEligibilityAndPatrol), 6);
    tape.ticks.remove(2);
    assert!(!tape.replay());
}
