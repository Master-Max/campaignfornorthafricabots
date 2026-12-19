#[path = "../examples/debug_transit.rs"]
mod debug;
use debug::{run, tape};
use std::ffi::OsString;

fn cli(args: &[&str]) -> Result<String, String> {
    run(args.iter().map(OsString::from))
}

#[test]
fn owner_sees_a_recoverable_failure_and_one_retry_at_the_same_revision() {
    let text = cli(&[]).unwrap();
    assert_eq!(text.lines().count(), 1);
    for part in [
        "#2 window 2",
        "B1220→B1221",
        "rev 3→3",
        "CP 13→13",
        "FP 4→4",
        "blocked",
        "8.13, 8.14",
        "Choose a different route",
        "retry accepted",
    ] {
        assert!(text.contains(part), "{part}");
    }
    let all = cli(&["--all"]).unwrap();
    assert_eq!(all.lines().count(), 4);
    assert!(all.lines().nth(2).unwrap().contains("B1220→B1121 rev 3→4"));
    let last_line = all.lines().last().unwrap();
    assert!(last_line.contains("unspent CP 11→9 usable CP 11→0"));
    assert!(last_line.contains("broken TOE 0→1"));
    let json = cli(&["--all", "--jsonl"]).unwrap();
    let last_row = json.lines().last().unwrap();
    assert!(last_row.contains(r#""unspent_cp_before":11,"unspent_cp_after":9"#));
    assert!(last_row.contains(r#""usable_cp_before":11,"usable_cp_after":0"#));
    assert!(last_row.contains(r#""broken_toe_before":0,"broken_toe_after":1"#));
    let actual = tape::live("B1225").unwrap();
    let [first, denied, retry, last] = actual.steps.as_slice() else {
        panic!()
    };
    assert_eq!(denied.before, denied.after);
    assert_eq!(denied.after, retry.before);
    assert_eq!(denied.expected, retry.expected);
    assert_eq!(first.roll, Some([1, 1]));
    assert_eq!(denied.draws_before, 1);
    assert_eq!(denied.roll, None);
    assert_eq!(retry.roll, None);
    assert_eq!(last.roll, Some([6, 2]));
    assert_eq!(last.after.usable_half_cp(), 0);
    assert_eq!(last.after.movement.remaining_half_cp, 18);
}

#[test]
fn no_private_fields_without_explicit_host_output() {
    for args in [
        vec![],
        vec!["--all"],
        vec!["--jsonl"],
        vec!["--jsonl", "--all"],
    ] {
        let text = cli(&args).unwrap();
        for secret in [
            "entry B1221",
            "B1325",
            "blocker",
            "draws",
            "roll",
            "tank-owner",
            "[1,1]",
            "[6,2]",
        ] {
            assert!(!text.contains(secret), "{secret}");
        }
    }
    let row = cli(&["--jsonl"]).unwrap();
    assert_eq!(row.lines().count(), 1);
    assert!(row.starts_with(r#"{"attempt":2,"window":2,"order":"move","route":["B1220","B1221"]"#));
    assert!(row.contains(r#""code":"blocked""#));
    assert!(row.ends_with("}\n"));
    let host = cli(&["--host", "--jsonl", "--all"]).unwrap();
    assert!(
        host.contains(r#""blocker":"entry B1221","draws_before":1,"draws_after":1,"roll":null"#)
    );
    assert!(host.contains(r#""roll":[6,2]"#));
    assert!(!host.contains("B1325"));
}

#[test]
fn replay_uses_actual_windows_and_typed_decisions_even_after_goal_changes() {
    let original = tape::live("B1225").unwrap();
    let changed = tape::live("B1220").unwrap();
    assert_ne!(original.tape, changed.tape);
    assert!(changed.tape.contains("\npass\n"));
    for log in [original, changed] {
        let rebuilt = tape::replay(&log.tape).unwrap();
        assert_eq!(rebuilt.tape, log.tape);
        assert_eq!(
            rebuilt.steps.last().unwrap().after,
            log.steps.last().unwrap().after
        );
    }
}

#[test]
fn first_difference_is_local_even_for_a_rejected_order_or_a_later_die() {
    let log = tape::live("B1225").unwrap();
    for (from, to, attempt) in [
        ("30 6 segment", "28 6 segment", 1),
        ("window 2 1", "window 2 0", 2),
        ("B1221,B1325", "B1221,B1324", 2),
        ("move 3 B1220,B1221", "move 2 B1220,B1221", 2),
        ("result 2 blocked", "result 2 ok", 2),
        ("move 3 B1220,B1121", "move 3 B1220,B1221", 3),
        ("11,62", "11,63", 4),
    ] {
        let edited = log.tape.replacen(from, to, 1);
        let message = tape::replay(&edited).err().expect(from);
        assert!(
            message.starts_with(&format!("attempt {attempt} ")),
            "{from} {message}"
        );
    }
}

#[test]
fn malformed_and_truncated_inputs_are_rejected_without_echo() {
    let log = tape::live("B1225").unwrap();
    let t = log.tape;
    for invalid in [
        String::new(),
        t.replace("v1", "v9"),
        t.replace("11,62", "19,62"),
        t.replace("move 1", "move 1\x1b[2J"),
        t.replace("B1121", "target\r"),
        t.replace("result 2", "result 2\u{202e}"),
        t.replace("B1221,B1325", "B1221,"),
        t.lines().take(5).collect::<Vec<_>>().join("\n"),
        t.trim_end().into(),
        format!("{t}pass\n"),
    ] {
        let msg = tape::replay(&invalid).err().expect("invalid recording");
        assert!(!msg.contains(['\x1b', '\r', '\u{202e}']));
    }
    assert!(cli(&["--record"]).is_err());
    assert!(cli(&["--replay", "--all"]).is_err());
    assert!(cli(&["--record", "a", "--replay", "b"]).is_err());
    assert!(!cli(&["--bad\x1b"]).unwrap_err().contains('\x1b'));
}

#[cfg(unix)]
#[test]
fn private_recording_is_create_new_and_replay_checks_the_file() {
    use std::{fs, os::unix::fs::PermissionsExt, time::SystemTime};
    let id = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let file = std::env::temp_dir().join(format!("cna-transit-{}-{id}", std::process::id()));
    let path = file.as_os_str().to_os_string();
    let live = run(["--record".into(), path.clone()]).unwrap();
    assert_eq!(
        fs::metadata(&file).unwrap().permissions().mode() & 0o777,
        0o600
    );
    let original = fs::read_to_string(&file).unwrap();
    assert!(original.contains("window 2 1 B1221,B1325 -"));
    assert!(original.contains("11,62"));
    assert!(run(["--record".into(), path.clone()]).is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    assert_eq!(run(["--replay".into(), path.clone()]).unwrap(), live);
    fs::write(&file, original.replace("result 2 blocked", "result 2 ok")).unwrap();
    assert!(run(["--replay".into(), path.clone()])
        .unwrap_err()
        .starts_with("attempt 2 "));
    fs::write(&file, vec![b'x'; 65537]).unwrap();
    assert!(run(["--replay".into(), path.clone()]).is_err());
    fs::write(&file, [255]).unwrap();
    assert!(run(["--replay".into(), path]).is_err());
    fs::remove_file(file).unwrap();
}
