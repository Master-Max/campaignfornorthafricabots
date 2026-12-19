//! Offline referee review of synthetic Land practice, never a seat feed.
//! cargo run --quiet --manifest-path bots/Cargo.toml --locked --offline --example land_review > review/land-traces.json
//! Each event is one submitted decision. Its stage and revision belong to the
//! prompt (Reaction has its own offer revision). Balances and clockRevision
//! are post-action, including any automatic reset to resetTo. Fuel is the
//! stationary Supply Unit's stock. No vacuous clock slots become decisions.
#[allow(dead_code)]
mod land_cycle;

use cna_engine::{
    clock::Stage,
    initiative::Choice,
    land_cycle::{Action, Attempt, Boundary, LandCycle, Setup},
    weather::{self, Area, Month, Section, Week},
    Side,
};
use land_cycle::{step, Bots};
use std::fmt::Write;

fn side(s: Side) -> &'static str {
    match s {
        Side::Axis => "axis",
        Side::Commonwealth => "cw",
    }
}

fn number(stage: Stage) -> u8 {
    match stage {
        Stage::First => 1,
        Stage::Second => 2,
        Stage::Third => 3,
    }
}

// The only variable strings interpolated from the map are validated IDs.
// All other text is fixed below or comes from a fieldless weather variant.
fn hex(id: &str) -> &str {
    assert!(id.len() == 5 && id.starts_with('B') && id[1..].bytes().all(|b| b.is_ascii_digit()));
    id
}

fn balances(a: &Attempt, setup: &Setup) -> String {
    let mut out = String::new();
    for (i, (key, unit)) in [("axis", &setup.axis), ("cw", &setup.commonwealth)]
        .into_iter()
        .enumerate()
    {
        let tank = &a.tanks[i];
        let cp = tank.movement.remaining_half_cp;
        let bp = tank.tank.cumulative_half_bp;
        assert_eq!((cp % 2, bp % 2), (0, 0), "Clear patch uses whole points");
        let store = a.supplies[i].as_ref().unwrap();
        assert_eq!(store.hex, unit.foot);
        if i != 0 {
            out.push(',');
        }
        write!(
            out,
            r#""{key}":{{"tank":"{}","foot":"{}","cp":{},"fuel":{},"bp":{},"mobile":{}}}"#,
            hex(&tank.movement.hex),
            hex(&unit.foot),
            cp / 2,
            store.fuel,
            bp / 2,
            tank.tank.mobile > 0
        )
        .unwrap();
    }
    out
}

fn event(a: &Attempt, setup: &Setup, stage: u8, weather: &str) -> String {
    let name = match a.actor {
        Side::Axis => "Axis",
        Side::Commonwealth => "Commonwealth",
    };
    let (phase, kind, label) = match (&a.action, a.reaction_reply) {
        (Action::Order(choice), false) => {
            let order = match choice {
                Choice::First => "first",
                Choice::Second => "second",
            };
            (
                "Initiative declaration",
                "order",
                format!("{name} chooses to go {order}."),
            )
        }
        (Action::Move(path), reacting) => {
            let (phase, kind, verb) = if reacting {
                ("Reaction", "react", "reacts")
            } else {
                ("Movement", "move", "moves")
            };
            (
                phase,
                kind,
                format!(
                    "{name} {verb} from {} to {}.",
                    hex(&path[0]),
                    hex(path.last().unwrap())
                ),
            )
        }
        (Action::Pass, true) => ("Reaction", "hold", format!("{name} declines Reaction.")),
        (Action::Pass, false) => ("Movement", "pass", format!("{name} passes on movement.")),
        (Action::Finish, false) => (
            "Movement and combat",
            "finish",
            format!("{name} ends its movement and combat phase."),
        ),
        (Action::Repeat, false) => (
            "Movement and combat",
            "repeat",
            format!("{name} repeats the cycle."),
        ),
        _ => unreachable!("invalid Reaction reply"),
    };
    let path = match &a.action {
        Action::Move(path) => path
            .iter()
            .map(|h| format!(r#""{}""#, hex(h)))
            .collect::<Vec<_>>()
            .join(","),
        _ => String::new(),
    };
    let mut extra = String::new();
    if let Some(next) = a.clock.stage().map(number).filter(|&n| n != stage) {
        assert_eq!(next, stage + 1);
        write!(extra, r#","resetTo":{next}"#).unwrap();
    }
    if let Some(dice) = &a.weather_draw {
        write!(extra, r#","weatherDice":{dice:?}"#).unwrap();
    }
    // Transit privately precomputes a check on approach. Do not present
    // those dice as a resolved breakdown while Reaction is pending.
    if a.result.as_ref().unwrap().pending_response {
        extra.push_str(r#","reactionPending":true"#);
    } else if let Some(dice) = a.stop.and_then(|s| s.dice) {
        write!(extra, r#","breakdownDice":{dice:?}"#).unwrap();
    }
    format!(
        r#"{{"stage":{stage},"phase":"{phase}","actor":"{}","kind":"{kind}","path":[{path}],"revision":{},"label":"{label}",{},"weather":"{weather}","clockRevision":{}{extra}}}"#,
        side(a.actor),
        a.revision,
        balances(a, setup),
        a.clock.revision()
    )
}

fn run(id: &str, title: &str, bots: Bots) -> String {
    let setup = Setup::practice();
    let mut game = LandCycle::new(setup.clone()).unwrap();
    let mut count = 0;
    while step(&mut game, bots).expect("practice decision rejected") {
        count += 1;
    }
    let replay = LandCycle::replay_complete(setup, game.audit(), count).unwrap();
    assert_eq!(game.boundary(), replay.boundary());
    let audit = replay.audit();
    let setup = &audit.setup;
    // The first declaration draws weather but moves no units and spends
    // nothing. Use its two host snapshots for the opening balances.
    let first = &audit.attempts[0];
    assert!(matches!(first.action, Action::Order(_)));
    assert_eq!(first.tanks[0].movement.hex, setup.axis.tank);
    assert_eq!(first.tanks[1].movement.hex, setup.commonwealth.tank);
    assert_eq!(
        first.supplies,
        [setup.axis.supply.clone(), setup.commonwealth.supply.clone()]
    );
    let mut stage = first.clock.stage().unwrap();
    let mut local = None;
    let mut events = Vec::new();
    for a in &audit.attempts {
        if let Some(draw) = &a.weather_draw {
            local = Some(
                weather::determine(Month::October, Week::I, draw)
                    .unwrap()
                    .at(Area::Ordinary(Section::B))
                    .unwrap(),
            );
        }
        events.push(event(
            a,
            setup,
            number(stage),
            &format!("{:?}", local.unwrap()),
        ));
        if let Some(next) = a.clock.stage() {
            if next != stage {
                stage = next;
                local = None;
            }
        }
    }
    let end = replay.boundary().unwrap();
    let ending = match end {
        Boundary::TurnEnd => "All three operations stages completed.",
        Boundary::AfterStop { reaction_check: false, enemy_control: true, breakdown: false } =>
            "Enemy control remains. Play stops before required combat.",
        Boundary::AfterStop { reaction_check: true, .. } if id == "withdraw" =>
            "New control leaves Reaction eligibility unresolved under §8.53(c). No reply was requested.",
        _ => panic!("unexpected boundary for {id}: {end:?}"),
    };
    format!(
        r#"{{"id":"{id}","title":"{title}","initial":{{{}}},"initiative":"{}","initiativeDice":{:?},"events":[
{}
],"ending":"{ending}","complete":{}}}"#,
        balances(first, setup),
        side(audit.holder),
        setup.initiative,
        events.join(",\n"),
        end == Boundary::TurnEnd
    )
}

fn traces() -> String {
    let runs = [
        run("quiet", "Quiet advance", Bots::quiet()),
        run("hold", "Hold position", Bots::opposed("B1221")),
        run("withdraw", "Withdraw and return", Bots::opposed("B1220")),
    ];
    format!("{{\"runs\":[\n{}\n]}}\n", runs.join(",\n"))
}

fn main() {
    print!("{}", traces());
}

#[test]
fn checked_in_review_matches_replayed_practice() {
    assert_eq!(traces(), include_str!("../../review/land-traces.json"));
}
