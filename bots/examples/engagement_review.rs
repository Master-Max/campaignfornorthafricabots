//! Private host review of engine/fixtures/land-engagement.md, first stage only.
//! Rebuild with cargo run --quiet --locked --offline --manifest-path bots/Cargo.toml \
//! --example engagement_review > review/engagement.json
//! The paired ledgers, secret commitments and dice must stay outside seat feeds.
use cna_engine::{
    engagement::{Action, Engagement, Event, Prompt},
    land_barrage::Force,
    Side::{self, Axis, Commonwealth},
};

pub mod policy {
    use cna_engine::{
        engagement::{Action, Prompt, View},
        secrets::Class,
        Side,
    };

    #[derive(Clone, Copy)]
    pub struct Bot {
        pub owner: Side,
        pub reserve: u32,
    }

    impl Bot {
        // The fixture mandates the approach, Forward, all fire at Gun #1
        // and the paid departure. Only the repeat is discretionary.
        pub fn decide(self, view: &View) -> Option<Action> {
            if self.owner != view.side {
                return None;
            }
            Some(match view.prompt {
                Prompt::Move { destination } => Action::Move(destination),
                Prompt::Forward => Action::Forward,
                Prompt::Plot => Action::Plot(*view.targets.iter().find(|t| {
                    t.hex == view.enemy_hex && t.class == Class::Gun && t.number == "1"
                })?),
                Prompt::Cycle { may_repeat } => {
                    // §§32.21–22. Four Ammo for one phasing Gun battalion,
                    // irrespective of the surviving number of TOE points.
                    let affordable = view.own.supply.as_ref().is_some_and(|s| {
                        s.unit
                            .ammo
                            .checked_sub(4)
                            .is_some_and(|left| left >= self.reserve)
                    });
                    if may_repeat && view.own.gun.toe > 0 && affordable {
                        Action::Repeat
                    } else {
                        Action::Finish
                    }
                }
                Prompt::Wait | Prompt::Done => return None,
            })
        }
    }
}

use policy::Bot;

/// Host dispatch. The order affects only simultaneous commitments. Bind
/// each draw to its firing side, with the large die first (§12.6, p. 97).
pub fn play(axis_reserve: u32, first: Side) -> Engagement {
    let bots = [first, first.other()].map(|owner| Bot {
        owner,
        reserve: if owner == Axis { axis_reserve } else { 0 },
    });
    let mut game = Engagement::practice();
    loop {
        let next = bots.iter().find_map(|bot| {
            let view = game.seat(bot.owner).view();
            bot.decide(&view)
                .map(|action| (bot.owner, view.revision, action))
        });
        if let Some((side, revision, action)) = next {
            game.seat(side).submit(revision, action).unwrap();
            continue;
        }
        let view = game.seat(Axis).view();
        if view.prompt == Prompt::Done {
            assert_eq!(game.seat(Commonwealth).view().prompt, Prompt::Done);
            assert_eq!(Engagement::replay(game.events()).unwrap(), game);
            return game;
        }
        assert!(view.announcements.is_some(), "no action or settled plots");
        let dice = [[[6, 5], [2, 3]], [[2, 6], [3, 6]]][game.settlements().len()];
        game.draw(view.revision, dice).unwrap();
    }
}

fn balance(force: &Force) -> String {
    let spent = force.foot.allowance.spent_half_cp();
    assert_eq!(spent, force.gun.allowance.spent_half_cp());
    assert_eq!(spent % 2, 0, "whole CP on this patch");
    let store = &force.supply.as_ref().unwrap().unit;
    // The only dynamic string comes from the engine's fixed Clear patch.
    assert!(matches!(
        force.hex,
        "B1219" | "B1220" | "B1221" | "B1222" | "B1223"
    ));
    format!(
        r#"{{"hex":"{}","toe":{},"spent":{},"cohesion":{},"ammo":{},"fuel":{}}}"#,
        force.hex,
        force.gun.toe,
        spent / 2,
        force.foot.allowance.cohesion(),
        store.ammo,
        store.fuel
    )
}

// All fields, including the clock, are post-commit. Two private
// commitments can share a clock revision. Preserve their event order.
fn frame(game: &mut Engagement) -> String {
    let axis = game.seat(Axis).view();
    let cw = game.seat(Commonwealth).view();
    assert_eq!(axis.announcements, cw.announcements);
    let mut announced = axis.announcements;
    let mut dice = String::from("null");
    let mut losses = String::from("null");
    let (kind, actor) = match game.events().last() {
        None => ("start", "host"),
        Some(Event::Choice { action, side, .. }) => {
            let kind = match action {
                Action::Move(_) => "move",
                Action::Forward => "forward",
                Action::Plot(_) => "plot",
                Action::Repeat => "repeat",
                Action::Finish => "finish",
            };
            (kind, if *side == Axis { "axis" } else { "cw" })
        }
        Some(Event::Draw { dice: drawn, .. }) => {
            let shots = game.settlements().last().unwrap().shots;
            assert_eq!(shots.map(|s| s.dice), *drawn);
            announced = Some(shots.map(|s| s.announcement));
            let [[a, b], [c, d]] = drawn;
            dice = format!(r#"["{a}{b}","{c}{d}"]"#);
            // Dice and actual points by shooter. Losses by victim.
            losses = format!("[{},{}]", shots[1].lost, shots[0].lost);
            ("fire", "host")
        }
    };
    let points = announced.map_or_else(
        || "null".into(),
        |pair| {
            assert_eq!(pair.map(|s| s.firing_side), [Axis, Commonwealth]);
            format!("[{},{}]", pair[0].actual_points, pair[1].actual_points)
        },
    );
    let cycle = axis.cycle.map_or_else(|| "null".into(), |n| n.to_string());
    format!(
        r#"{{"kind":"{kind}","actor":"{actor}","revision":{},"cycle":{cycle},"axis":{},"cw":{},"points":{points},"dice":{dice},"losses":{losses}}}"#,
        axis.revision,
        balance(&axis.own),
        balance(&cw.own)
    )
}

/// Reconstruct the initial state and each accepted event, without running
/// policy again. Never emit an incomplete branch as a finished stage.
pub fn export_run(id: &str, events: &[Event]) -> String {
    let exchanges = match id {
        "repeat" => 2,
        "once" => 1,
        _ => panic!("unrecognized branch"),
    };
    let mut frames = Vec::with_capacity(events.len() + 1);
    for n in 0..=events.len() {
        let mut game = Engagement::replay(&events[..n]).expect("invalid engagement recording");
        assert_eq!(game.events(), &events[..n]);
        if n == events.len() {
            assert_eq!(game.seat(Commonwealth).view().prompt, Prompt::Done);
            assert_eq!(game.settlements().len(), exchanges);
        }
        frames.push(frame(&mut game));
    }
    format!(r#"{{"id":"{id}","frames":[{}]}}"#, frames.join(",\n"))
}

pub fn traces() -> String {
    let repeat = export_run("repeat", play(0, Axis).events());
    let once = export_run("once", play(4, Axis).events());
    format!("{{\"runs\":[{repeat},\n{once}]}}\n")
}

#[cfg(not(test))]
fn main() {
    print!("{}", traces());
}
