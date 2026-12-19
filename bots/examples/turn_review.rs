//! Private referee export for engine/fixtures/engagement-turn.md. Combines
//! both ledgers, orders and host dice. Never send the recording to a seat.
//! cargo run --quiet --locked --offline --manifest-path bots/Cargo.toml \
//! --example turn_review > review/turn.json
// The standalone turn example keeps its own opening module private.
// Import the original exporter here too, without changing either example.
#[allow(dead_code, clippy::duplicate_mod)]
#[path = "engagement_review.rs"]
mod opening;
#[allow(dead_code)]
#[path = "engagement_turn.rs"]
pub mod practice;

use cna_engine::{
    clock::{Required, Stage},
    engagement::{
        turn::{Action, Order, Prompt, Turn, View},
        Engagement,
    },
    Side::{Axis, Commonwealth},
};

fn spent(view: &View) -> u32 {
    let half = view.foot.spent_half_cp;
    assert_eq!(half, view.gun.spent_half_cp);
    assert_eq!(half % 2, 0);
    half / 2
}

fn balance(view: &View) -> String {
    // Only fixed patch identifiers from accepted moves are interpolated.
    let store = &view.supply.as_ref().unwrap().unit;
    format!(
        r#"{{"hex":"{}","toe":{},"spent":{},"cohesion":{},"ammo":{},"fuel":{}}}"#,
        view.hex,
        view.gun.toe,
        spent(view),
        view.foot.cohesion,
        store.ammo,
        store.fuel
    )
}

/// The stage belongs to the originating prompt. Revision, cycle and owner
/// balances follow submission. Pair indices always mean Axis, Commonwealth.
fn advance(turn: &mut Turn, order: Order) -> String {
    let before = [Axis, Commonwealth].map(|side| turn.seat(side).view());
    let stage = match before[0].stage {
        Some(Stage::Second) => "IV",
        Some(Stage::Third) => "V",
        _ => panic!("outside engagement continuation"),
    };
    let i = usize::from(order.side == Commonwealth);
    let actor = ["axis", "cw"][i];
    let mut cost = 0;
    let mut target = String::from("null");
    let kind = match order.action {
        Action::First => "first",
        Action::Second => "second",
        Action::Hold => "hold",
        Action::Move(to) => {
            let Prompt::Movement(menu) = &before[i].prompt else {
                panic!("missing movement prompt");
            };
            // The second portion can close IV immediately. Read its quote
            // before the engine clears expenditure for V (§§5.2, 6.14–16).
            let quote = menu.iter().find(|step| step.to == to).unwrap();
            assert_eq!(quote.half_cp % 2, 0);
            cost = u32::from(quote.half_cp / 2);
            target = format!(r#""{to}""#);
            "move"
        }
    };
    turn.seat(order.side)
        .submit(order.revision, order.action)
        .unwrap();
    let after = [Axis, Commonwealth].map(|side| turn.seat(side).view());
    let reset = before[0].stage == Some(Stage::Second) && after[0].stage == Some(Stage::Third);
    let done = after[0].prompt == Prompt::Done;
    assert_eq!(done, after[1].prompt == Prompt::Done);
    assert_eq!(done, turn.clock().required() == Required::TurnEnd);
    let mut stage_spent = before.each_ref().map(spent);
    stage_spent[i] += cost;
    assert_eq!(
        after.each_ref().map(spent),
        if reset { [0, 0] } else { stage_spent }
    );
    // §6.24 recovery, including the end-of-V projection. No fourth stage.
    let recovery = [0, 1].map(|j| after[j].foot.cohesion - before[j].foot.cohesion);
    let cycle = turn
        .clock()
        .cycle()
        .map_or_else(|| "null".into(), |n| n.to_string());
    format!(
        r#"{{"kind":"{kind}","actor":"{actor}","stage":"{stage}","target":{target},"revision":{},"cycle":{cycle},"turnEnd":{done},"reset":{reset},"cost":{cost},"stageSpent":[{},{}],"recovery":[{},{}],"axis":{},"cw":{}}}"#,
        after[0].revision,
        stage_spent[0],
        stage_spent[1],
        recovery[0],
        recovery[1],
        balance(&after[0]),
        balance(&after[1])
    )
}

/// Export only the recorded decisions. Verify both the engine's complete
/// replay and the state produced while rendering one order at a time.
pub fn export_run(id: &str, record: &Turn) -> String {
    assert_eq!(record.orders().len(), 6);
    assert_eq!(
        &Turn::replay_complete(record.events(), record.orders()).unwrap(),
        record
    );
    let mut opening = opening::export_run(id, record.events());
    assert_eq!(opening.pop(), Some('}'));
    let mut turn = Turn::from_stage(Engagement::replay(record.events()).unwrap()).unwrap();
    let rows = record
        .orders()
        .iter()
        .map(|&order| advance(&mut turn, order))
        .collect::<Vec<_>>();
    assert_eq!(&turn, record);
    assert_eq!(turn.clock().required(), Required::TurnEnd);
    format!("{opening},\"continuation\":[\n{}]}}", rows.join(",\n"))
}

pub fn traces() -> String {
    let repeat = export_run("repeat", &practice::play(0, practice::Bots::default()));
    let once = export_run("once", &practice::play(4, practice::Bots::default()));
    format!("{{\"runs\":[{repeat},\n{once}]}}\n")
}

#[cfg(not(test))]
fn main() {
    print!("{}", traces());
}
