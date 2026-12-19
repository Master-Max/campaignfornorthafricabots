//! Referee-only replay checks. Use the accepted opening JSON verbatim,
//! then verify every later choice against the seats and the public clock.
#[path = "../examples/turn_review.rs"]
mod review;

use cna_engine::{
    clock::{Required, Stage},
    engagement::{
        turn::{Action, Prompt, Turn, View},
        Engagement,
    },
    Side::{Axis, Commonwealth},
};
use review::{
    export_run,
    practice::{play, Bots},
    traces,
};

fn split(run: &str) -> (String, Vec<&str>) {
    let (opening, later) = run.split_once(",\"continuation\":[\n").unwrap();
    (
        format!("{opening}}}"),
        later.strip_suffix("]}").unwrap().split(",\n").collect(),
    )
}

#[test]
fn checked_in_runs_reproduce_the_original_opening_json_byte_for_byte() {
    let repeat = export_run("repeat", &play(0, Bots::default()));
    let once = export_run("once", &play(4, Bots::default()));
    let wrap = |a: &str, b: &str| format!("{{\"runs\":[{a},\n{b}]}}\n");
    let original = wrap(&split(&repeat).0, &split(&once).0);
    assert_eq!(original, include_str!("../../review/engagement.json"));
    assert_eq!(wrap(&repeat, &once), traces());
    assert_eq!(traces(), include_str!("../../review/turn.json"));
}

fn check_side(row: &str, key: &str, owner: &View) {
    let store = &owner.supply.as_ref().unwrap().unit;
    assert_eq!(owner.foot.spent_half_cp, owner.gun.spent_half_cp);
    assert!(row.contains(&format!(
        r#""{key}":{{"hex":"{}","toe":{},"spent":{},"cohesion":{},"ammo":{},"fuel":{}}}"#,
        owner.hex,
        owner.gun.toe,
        owner.gun.spent_half_cp / 2,
        owner.foot.cohesion,
        store.ammo,
        store.fuel
    )));
}

#[test]
fn six_live_orders_per_branch_keep_the_cost_of_the_last_move_across_the_reset() {
    for (id, reserve) in [("repeat", 0), ("once", 4)] {
        let record = play(reserve, Bots::default());
        let json = export_run(id, &record);
        let (_, rows) = split(&json);
        assert_eq!(rows.len(), 6);
        let mut turn = Turn::from_stage(Engagement::replay(record.events()).unwrap()).unwrap();
        let mut spent = [0, 0];
        for (n, (row, order)) in rows.iter().zip(record.orders()).enumerate() {
            let (stage, label) = if n < 3 {
                (Stage::Second, "IV")
            } else {
                (Stage::Third, "V")
            };
            assert_eq!(turn.clock().stage(), Some(stage));
            let side = usize::from(order.side == Commonwealth);
            let actor = ["axis", "cw"][side];
            let (kind, target, cost) = match order.action {
                Action::First => ("first", "null".into(), 0),
                Action::Second => ("second", "null".into(), 0),
                Action::Hold => ("hold", "null".into(), 0),
                Action::Move(to) => ("move", format!(r#""{to}""#), 2),
            };
            spent[side] += cost;
            turn.seat(order.side)
                .submit(order.revision, order.action)
                .unwrap();
            let end = n == 5;
            let reset = n == 2;
            let recovery = if reset && reserve == 0 { 2 } else { 0 };
            let cycle = if reset || end { "null" } else { "1" };
            assert!(row.starts_with(&format!(
                r#"{{"kind":"{kind}","actor":"{actor}","stage":"{label}","target":{target},"revision":{},"cycle":{cycle},"turnEnd":{end},"reset":{reset},"cost":{cost},"stageSpent":[{},{}],"recovery":[{recovery},0],"#,
                turn.clock().revision(), spent[0], spent[1],
            )));
            if reset {
                assert_eq!(spent, [0, 2]);
                spent = [0, 0];
            }
            for (i, (side, key)) in [(Axis, "axis"), (Commonwealth, "cw")]
                .into_iter()
                .enumerate()
            {
                let view = turn.seat(side).view();
                assert_eq!(view.prompt == Prompt::Done, end);
                assert_eq!(view.foot.spent_half_cp, 2 * spent[i]);
                check_side(row, key, &view);
            }
        }
        assert_eq!(spent, [2, 0]);
        assert_eq!(turn.clock().required(), Required::TurnEnd);
        assert_eq!(record, turn);
    }
}

#[test]
fn changed_priority_replays_the_recorded_move_and_terminal_rest() {
    let mut bots = Bots::default();
    bots.axis.rest_first = false;
    let rush = play(0, bots);
    let standard = play(0, Bots::default());
    assert_eq!(rush.events(), standard.events());
    assert_ne!(rush.orders(), standard.orders());
    let run = export_run("repeat", &rush);
    let (_, rows) = split(&run);
    assert!(rows[1].contains(r#""stage":"IV","target":"B1219""#));
    assert!(rows[2].contains(r#""stageSpent":[2,2],"recovery":[0,0]"#));
    assert!(rows[5]
        .contains(r#""turnEnd":true,"reset":false,"cost":0,"stageSpent":[0,0],"recovery":[2,0]"#));
}
