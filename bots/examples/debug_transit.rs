//! Offline owner diagnostics. Only --host and the optional recording include
//! private facts. This example adds no logging to the ordinary transit bot.
#[path = "support/debug_tape.rs"]
pub mod tape;
#[allow(dead_code)]
#[path = "transit.rs"]
mod transit;

use std::{ffi::OsString, fmt::Write as _, fs::File, io::Read, path::Path};
use tape::{Log, Step};

const HELP: &str = "debug_transit [--all] [--jsonl] [--host] [--record FILE | --replay FILE]\nDefault shows owner rejections. --host and record files are private referee data.\n";
const MAX_BYTES: u64 = 65536;

#[derive(Default)]
struct Display {
    all: bool,
    json: bool,
    host: bool,
}

// The tape parser restricts locations to the known patch. Escape text from
// diagnostic definitions too, including any future quoted rule descriptions.
fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => write!(out, "\\u{:04x}", c as u32).unwrap(),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn response(step: &Step, next: Option<&Step>) -> &'static str {
    match next.filter(|n| n.ordinal == step.ordinal) {
        None => "",
        Some(n) if n.rejection.is_some() => "retry rejected",
        Some(n) if n.expected.is_none() => "abstained",
        Some(_) => "retry accepted",
    }
}

fn report(log: &Log, display: Display) -> String {
    let mut out = String::new();
    for (idx, step) in log.steps.iter().enumerate() {
        if step.rejection.is_none() && !display.all {
            continue;
        }
        let n = idx + 1;
        let window = step.ordinal;
        let order = if step.expected.is_some() {
            "move"
        } else {
            "pass"
        };
        let rev = step.before.movement.revision;
        let end_rev = step.after.movement.revision;
        let cp = step.before.movement.remaining_half_cp as f64 / 2.;
        let end_cp = step.after.movement.remaining_half_cp as f64 / 2.;
        let usable = step.before.usable_half_cp() as f64 / 2.;
        let end_usable = step.after.usable_half_cp() as f64 / 2.;
        let broken = step.before.tank.broken;
        let end_broken = step.after.tank.broken;
        let fuel = step.before.movement.onboard_fuel;
        let end_fuel = step.after.movement.onboard_fuel;
        let reply = response(step, log.steps.get(idx + 1));
        let code = step.code();
        let (rule, reason, hint) = step
            .rejection
            .map_or(("", "", ""), |e| (e.rule, e.reason, e.hint));
        if display.json {
            let route = step
                .route
                .iter()
                .map(|x| quote(x))
                .collect::<Vec<_>>()
                .join(",");
            let expected = step.expected.map_or("null".into(), |r| r.to_string());
            write!(
                out,
                r#"{{"attempt":{n},"window":{window},"order":"{order}","route":[{route}]"#
            )
            .unwrap();
            write!(out, r#","expected_revision":{expected},"revision_before":{rev},"revision_after":{end_rev}"#).unwrap();
            write!(out, r#","unspent_cp_before":{cp},"unspent_cp_after":{end_cp},"usable_cp_before":{usable},"usable_cp_after":{end_usable}"#).unwrap();
            write!(out, r#","broken_toe_before":{broken},"broken_toe_after":{end_broken},"fuel_before":{fuel},"fuel_after":{end_fuel}"#).unwrap();
            write!(
                out,
                r#","code":{},"rule":{},"reason":{},"hint":{},"response":"{reply}""#,
                quote(code),
                quote(rule),
                quote(reason),
                quote(hint)
            )
            .unwrap();
        } else {
            write!(
                out,
                "#{n} window {window} {order} {} rev {rev}→{end_rev}",
                step.route.join("→")
            )
            .unwrap();
            write!(out, " unspent CP {cp}→{end_cp} usable CP {usable}→{end_usable} FP {fuel}→{end_fuel} broken TOE {broken}→{end_broken} {code}").unwrap();
            if let Some(requested) = step.expected.filter(|v| *v != rev) {
                write!(out, " (requested rev {requested})").unwrap();
            }
            if step.rejection.is_some() {
                write!(out, " [{rule}] {reason} {hint}").unwrap();
            }
            if !reply.is_empty() {
                write!(out, " ({reply})").unwrap();
            }
        }
        if display.host {
            let count = step.draws_before;
            let end = count + usize::from(step.roll.is_some());
            let roll = step
                .roll
                .map_or("null".into(), |[a, b]| format!("[{a},{b}]"));
            let blocker = step.blocker.as_deref();
            if display.json {
                write!(out, r#","host":{{"blocker":{},"draws_before":{count},"draws_after":{end},"roll":{roll}}}"#, blocker.map_or("null".into(),quote)).unwrap();
            } else {
                write!(
                    out,
                    " | private blocker {} draws {count}→{end} roll {roll}",
                    blocker.unwrap_or("-")
                )
                .unwrap();
            }
        }
        if display.json {
            out.push('}');
        }
        out.push('\n');
    }
    out
}

#[cfg(unix)]
fn save(path: &Path, text: &str) -> Result<(), String> {
    use std::{fs::OpenOptions, io::Write, os::unix::fs::OpenOptionsExt};
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .map_err(|_| "cannot create new private recording")?;
    file.write_all(text.as_bytes())
        .and_then(|_| file.sync_all())
        .map_err(|_| "cannot finish private recording".into())
}

#[cfg(not(unix))]
fn save(_: &Path, _: &str) -> Result<(), String> {
    Err("private recording requires Unix file permissions".into())
}

fn load(path: &Path) -> Result<Log, String> {
    if !path.is_file() {
        return Err("expected a regular transit recording".into());
    }
    let mut text = String::new();
    File::open(path)
        .and_then(|f| f.take(MAX_BYTES + 1).read_to_string(&mut text))
        .map_err(|_| "cannot read transit recording as UTF-8")?;
    if text.len() as u64 > MAX_BYTES {
        return Err("transit recording exceeds 64 KiB".into());
    }
    tape::replay(&text)
}

pub fn run(args: impl IntoIterator<Item = OsString>) -> Result<String, String> {
    let mut args = args.into_iter();
    let mut display = Display::default();
    let mut replay = None;
    let mut record = None;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--all") => display.all = true,
            Some("--jsonl") => display.json = true,
            Some("--host") => display.host = true,
            Some("--help" | "-h") => return Ok(HELP.into()),
            Some("--record" | "--replay") if record.is_none() && replay.is_none() => {
                let path = args
                    .next()
                    .filter(|p| !p.is_empty() && !p.to_string_lossy().starts_with("--"))
                    .ok_or("expected a file name")?;
                if arg == "--record" {
                    record = Some(path)
                } else {
                    replay = Some(path)
                }
            }
            _ => return Err(HELP.into()),
        }
    }
    let log = if let Some(path) = replay {
        load(Path::new(&path))?
    } else {
        tape::live("B1225")?
    };
    if let Some(path) = record {
        save(Path::new(&path), &log.tape)?;
    }
    Ok(report(&log, display))
}

#[cfg(not(test))]
fn main() -> std::process::ExitCode {
    match run(std::env::args_os().skip(1)) {
        Ok(text) => {
            print!("{text}");
            std::process::ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("debug_transit — {reason}");
            std::process::ExitCode::FAILURE
        }
    }
}
