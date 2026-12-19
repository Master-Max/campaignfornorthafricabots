//! Regenerate the embedded trace from the repository root with
//! cargo run --locked --offline --manifest-path bots/Cargo.toml --example phase_clock_review
//! Append -- --check to verify it. Referee-side offline review only.
//! See §5.2 pp.11–12, engine/fixtures/land-turn.md and LandCycle::advance.
#[allow(dead_code)]
#[path = "land_cycle.rs"]
mod bots;

use cna_engine::{
    clock::{Decision, LandClock, Required, Stage, Work},
    initiative::{self, Choice, GermanCombat, Initiative, MapFacts, Rommel},
    land_cycle::{Action, Attempt, Boundary, LandCycle, Prompt, Setup, View},
    weather::{self, Area, Month, Section, Week},
    Side::{self, Axis, Commonwealth},
};
use std::{fmt::Write, fs, path::Path};

fn side(side: Side) -> &'static str {
    match side {
        Axis => "Axis",
        Commonwealth => "Commonwealth",
    }
}

fn number(stage: Stage) -> u8 {
    match stage {
        Stage::First => 1,
        Stage::Second => 2,
        Stage::Third => 3,
    }
}

struct Event {
    code: &'static str,
    label: &'static str,
    kind: &'static str,
    role: &'static str,
    title: String,
    detail: String,
}

fn event(
    code: &'static str,
    label: &'static str,
    kind: &'static str,
    role: &'static str,
    title: impl Into<String>,
    detail: impl Into<String>,
) -> Event {
    Event {
        code,
        label,
        kind,
        role,
        title: title.into(),
        detail: detail.into(),
    }
}

fn json(value: &str) -> String {
    assert!(!value.chars().any(char::is_control));
    format!(
        "\"{}\"",
        value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('<', "\\u003c")
    )
}

impl Event {
    fn row(&self, clock: LandClock) -> String {
        let stage = clock.stage().map_or(0, number);
        let lane = clock.phasing().map_or("Shared", side);
        format!(
            r#"{{"r":{},"stage":{},"lane":"{lane}","code":{},"label":{},"kind":{},"role":{},"title":{},"detail":{}}}"#,
            clock.revision(),
            stage,
            json(self.code),
            json(self.label),
            json(self.kind),
            json(self.role),
            json(&self.title),
            json(&self.detail)
        )
    }
}

fn opening(setup: &Setup, holder: Side) -> (Initiative, Event) {
    let facts = MapFacts {
        rommel: Rommel::Absent,
        on_map: GermanCombat::None,
        tripoli_tunisia_boxes: GermanCombat::None,
    };
    let mut initiative = Initiative::begin(initiative::Scenario::FullCampaign, 3, facts).unwrap();
    let ratings = initiative::chart(3, facts).unwrap();
    let mut detail = String::new();
    for &[a, c] in &setup.initiative {
        let result = initiative.roll(a, c).unwrap();
        let action = if result == initiative::Decision::NeedPair {
            "Tie. Reroll both."
        } else {
            "Initiative holds for three stages."
        };
        write!(
            detail,
            "Axis {} + {a} = {} vs Commonwealth {} + {c} = {}. {action} ",
            ratings.axis,
            ratings.axis + a,
            ratings.commonwealth,
            ratings.commonwealth + c
        )
        .unwrap();
    }
    assert_eq!(initiative.decision(), initiative::Decision::Holder(holder));
    (
        initiative,
        event(
            "I",
            "Initiative",
            "effect",
            "Both sides",
            format!("{} wins initiative", side(holder)),
            detail.trim(),
        ),
    )
}

fn movement(v: &View, a: &Attempt) -> Event {
    let Action::Move(path) = &a.action else {
        panic!("quiet run requires a move")
    };
    assert_eq!(v.prompt, Prompt::Movement);
    let f = a.result.as_ref().unwrap();
    let stop = a.stop.unwrap();
    assert!(!stop.reaction && !stop.controlled && !stop.broken && !f.pending_response);
    assert_eq!(path.first(), Some(&v.tank.movement.hex));
    assert_eq!(path.last(), Some(&f.tank.movement.hex));
    let before = v.tank.usable_half_cp();
    let after = f.tank.usable_half_cp();
    let bp = f.tank.tank.cumulative_half_bp;
    let fuel = f.supply.as_ref().unwrap().fuel;
    assert_eq!((before, after, bp), (30, 26, 8));
    assert_eq!(v.supply.as_ref().unwrap().fuel, fuel + 2);
    assert_eq!(stop.raw_percent, 0);
    assert!(stop.column.is_some() && stop.dice.is_some());
    event("G.1","Move","decision",side(a.actor),path.join(" → "),
        format!("One Clear entry costs 2 CP and adds 4 BP. The §32 store pays 2 FP, leaving {fuel} FP. 13 CP remain. No Reaction or loss at the stop."))
}

fn host_slot(work: Work, clock: LandClock, prior: Option<&Attempt>, next: Option<&View>) -> Event {
    use Work::*;
    let active = clock.phasing().map_or("Both sides", side);
    let both = "Both sides";
    let empty = |code, label, role, title, text| event(code, label, "empty", role, title, text);
    match work {
        ConvoySchedule => empty("II.A","Schedule",both,"Naval convoy schedule","This rehearsal has no ships or replacement pool. Neither cargo routes nor future arrivals are scheduled."),
        TacticalShipping => empty("II.B","Shipping",both,"Tactical shipping","Neither side plans cargo transfers between ports. The first Operations Stage follows."),
        Weather => {
            let roll = prior.unwrap().weather_draw.as_ref().unwrap();
            assert_eq!(roll.len(), 2);
            let local = weather::determine(Month::October,Week::I,roll).unwrap().at(Area::Ordinary(Section::B)).unwrap();
            assert_eq!(local, cna_engine::weather::Weather::Normal);
            assert_eq!(next.unwrap().weather, Some(local));
            event("B","Weather","effect",side(clock.initiative().unwrap()),format!("{local:?} weather on sheet B"),
                format!("The initiative holder rolls {}{} for October, week I. The fall table gives normal conditions. No storm location draw or movement modifier applies.",roll[0],roll[1]))
        }
        Organization => empty("C","Organize",both,"Organization","One clock slot covers reorganization, construction and training in any order. No attachments, projects or training change in this run."),
        ConvoyArrival => empty("D","Arrivals",both,"Naval convoy arrivals","No reinforcements, replacements or ammunition are scheduled to arrive in this exercise."),
        FleetAssignment => empty("E.1","Fleet",side(Commonwealth),"Fleet assignment","The Commonwealth has no ships to assign in this fixture. Fleet repair still has its own slot."),
        FleetRepair => empty("E.2","Repair",side(Commonwealth),"Fleet repair","No ships need repair. The common phases end and the first player begins F through L."),
        ReserveDesignation => empty("F","Reserve",active,"Reserve designation","No units enter reserve. This phase comes before the movement and combat cycle and would not repeat with it."),
        Movement => unreachable!(),
        Breakdown => {
            let checked = prior.unwrap().stop.unwrap();
            assert!(checked.dice.is_some() && !checked.broken);
            event("G.2","Breakdown","checked",both,"Breakdown already checked",
                format!("The moving tank checked at cessation under §21.24. Column {} gave no loss. The other side did not react. No second roll or marker is due here.",checked.column.unwrap()))
        }
        Position => empty("G.3a","Position",both,"Combat positions","No combat takes place. Neither player designates gun or armor positions for an engagement."),
        Barrage => empty("G.3b","Barrage",both,"Barrage","There is no barrage to plot or execute. No fire result or ammunition charge is generated."),
        RetreatBeforeAssault => empty("G.3c","Retreat",side(clock.phasing().unwrap().other()),"Retreat before assault","This option belongs to the non-phasing side. No assault is pending, so no retreat order is requested."),
        ForceAssignment => empty("G.3d","Assign",both,"Force assignment","Neither side secretly divides strength between anti-armor fire and close assault. There is no probe or attack to assign."),
        AntiArmor => empty("G.3e","Anti-armor",both,"Anti-armor fire","No forces were assigned. The simultaneous fire step passes without shots, losses or destroyed tank markers."),
        CloseAssault => empty("G.3f","Assault",active,"Close assault","No mandatory attack arose and the exercise excludes voluntary assaults. There is no assault or probe result."),
        ReserveRelease => empty("G.4","Release",active,"Reserve release","No reserves were designated at F. The phasing side next chooses whether to repeat the entire G cycle."),
        TruckConvoy => empty("H","Convoy",active,"Truck convoy movement","No independent trucks, prisoners or guards move. Only a Commonwealth portion opens the J rail slot in this Land clock."),
        CommonwealthRail => {
            assert_eq!(clock.phasing(),Some(Commonwealth));
            empty("J","Rail",active,"Commonwealth rail movement","No rail order is issued. The separate Axis logistics rail provision is outside this Land-only rehearsal.")
        }
        Towing => empty("K.1","Tow",active,"Towing","No broken or recovered vehicle needs a tow. The clock advances to maintenance."),
        Maintenance => empty("K.2","Maintain",active,"Maintenance","No repair is attempted. Nothing changes the tank or supply balances."),
        PatrolEligibilityAndPatrol => {
            let text = if clock.phasing() == clock.first() {
                "No patrol is ordered. The other side takes over at F, keeping this stage’s CP, BP and fuel payments."
            } else {
                "No patrol is ordered. Both portions are now complete. The clock proceeds to the stage boundary."
            };
            empty("L","Patrol",active,"Patrol opportunity",text)
        }
        StageEnd => {
            let a = prior.unwrap();
            let fuel = a.supplies[0].as_ref().unwrap().fuel;
            assert!(a.supplies.iter().all(|s|s.as_ref().unwrap().fuel==fuel));
            let reset = if clock.stage()==Some(Stage::Third) {
                assert!(a.tanks.iter().all(|t|t.movement.remaining_half_cp==26 && t.tank.cumulative_half_bp==8));
                "Both portions are complete. No fourth stage opens."
            } else {
                assert!(a.tanks.iter().all(|t|t.movement.remaining_half_cp==30 && t.tank.cumulative_half_bp==0));
                "Both tanks reset to 15 CP and 0 BP for the next stage."
            };
            event("End","Stage end","effect",both,"Operations stage complete",format!("{reset} Each Supply Unit retains {fuel} FP. Positions carry forward."))
        }
    }
}

// LandCycle compresses vacuous host slots between seat prompts. Walk them
// separately with LandClock. Every span must end at the exact audited clock,
// including stage, initiative, phasing side, first player and cycle number.
fn trace() -> Vec<String> {
    let setup = Setup::practice();
    let mut game = LandCycle::new(setup.clone()).unwrap();
    let mut views = vec![];
    while let Some(actor) = game.actor() {
        views.push(game.view(actor).unwrap());
        assert!(bots::step(&mut game, bots::Bots::quiet()).unwrap());
    }
    assert_eq!(game.boundary(), Some(Boundary::TurnEnd));
    let audit = game.audit();
    // The board labels the two fixed roles for this specific quiet run.
    assert_eq!(audit.holder, Axis);
    let replay = LandCycle::replay_complete(setup.clone(), audit, views.len()).unwrap();
    assert_eq!(replay.audit(), audit);
    assert_eq!(replay.boundary(), Some(Boundary::TurnEnd));
    let (mut initiative, start) = opening(&setup, audit.holder);
    let mut clock = LandClock::default();
    let mut rows = vec![start.row(clock)];
    clock.resolve_initiative(0, audit.holder).unwrap();
    let mut i = 0usize;
    loop {
        let before = clock;
        let prior = i.checked_sub(1).map(|n| &audit.attempts[n]);
        let item = match clock.required() {
            Required::DetermineInitiative => unreachable!(),
            Required::Host(work) if work != Work::Movement => {
                let e = host_slot(work, clock, prior, views.get(i));
                clock.complete(before.revision(), work).unwrap();
                e
            }
            Required::TurnEnd => {
                assert_eq!(prior.unwrap().clock, clock);
                assert_eq!(i, views.len());
                rows.push(event("VI","Turn end","end","Both sides","One Land turn completed",
                    format!("Three stages, six movement orders and six decisions to finish. All {i} bot orders replayed. No combat, recovery or campaign outcome is implied.")).row(before));
                break;
            }
            required => {
                if let Some(prev) = prior {
                    assert_eq!(prev.clock, clock);
                }
                let a = &audit.attempts[i];
                let v = &views[i];
                assert_eq!(
                    (v.revision, a.revision),
                    (clock.revision(), clock.revision())
                );
                assert_eq!(Some(v.stage), clock.stage());
                assert!(a.result.is_ok() && !a.reaction_reply);
                i += 1;
                match required {
                    Required::ChooseOrder(actor) => {
                        assert_eq!(a.actor, actor);
                        assert_eq!(v.prompt, Prompt::Order);
                        let Action::Order(choice) = a.action else {
                            unreachable!()
                        };
                        let order = initiative.declare(number(v.stage), actor, choice).unwrap();
                        assert_eq!(choice, Choice::First);
                        clock
                            .decide(before.revision(), actor, Decision::First)
                            .unwrap();
                        assert_eq!(clock.first(), Some(order.player_a));
                        event("A","Order","decision",side(actor),"Axis chooses to move first",
                              format!("{} is Player A. {} follows as Player B. This choice applies only to the current stage. The initiative holder rolls weather next.",side(order.player_a),side(order.player_b)))
                    }
                    Required::Host(Work::Movement) => {
                        assert_eq!(Some(a.actor), clock.phasing());
                        assert_eq!(clock.cycle(), Some(1));
                        clock.complete(before.revision(), Work::Movement).unwrap();
                        movement(v, a)
                    }
                    Required::ChooseCycle(actor) => {
                        assert_eq!(a.actor, actor);
                        assert_eq!(a.action, Action::Finish);
                        let Prompt::Continue { may_repeat } = v.prompt else {
                            unreachable!()
                        };
                        clock
                            .decide(before.revision(), actor, Decision::Finish)
                            .unwrap();
                        event(
                            "G→H",
                            "Finish",
                            "decision",
                            side(actor),
                            "Finish the movement cycle",
                            if may_repeat {
                                "A repeat is available, but this policy takes one voluntary segment per portion. It chooses Finish and advances to H."
                            } else {
                                "No repeat is available in this position. The bot chooses Finish and the clock proceeds to truck convoys at H."
                            },
                        )
                    }
                    _ => unreachable!(),
                }
            }
        };
        assert_eq!(clock.revision(), before.revision() + 1);
        if let Some(a) = i.checked_sub(1).map(|n| &audit.attempts[n]) {
            assert!(clock.revision() <= a.clock.revision());
        }
        rows.push(item.row(before));
    }
    assert_eq!((i, rows.len(), clock.revision()), (15, 118, 117));
    rows
}

fn main() {
    const START: &str = r#"<script id="trace" type="application/json">"#;
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../review/phase-clock.html");
    let html = fs::read_to_string(&path).unwrap();
    let (header, rest) = html.split_once(START).unwrap();
    let (_, tail) = rest.split_once("</script>").unwrap();
    let rows = trace();
    let updated = format!(
        "{header}{START}\n[\n{}\n]\n</script>{tail}",
        rows.join(",\n")
    );
    match std::env::args().nth(1).as_deref() {
        Some("--check") => assert!(html == updated, "stale phase clock"),
        None => fs::write(path, updated).unwrap(),
        _ => panic!("use --check or no arguments"),
    }
    println!(
        "{} clock observations · 15 bot orders · complete Land replay verified",
        rows.len()
    );
}

#[test]
fn every_revision_reconciles() {
    assert_eq!(trace().len(), 118);
}
