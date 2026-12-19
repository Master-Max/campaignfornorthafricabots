//! Private, bounded, versioned transcript for the one-stage transit fixture.
//! Both paths adjudicate typed orders. Replay never calls the driver.
use super::transit::{self, OWNER};
use cna_bots::Intent;
use cna_engine::{
    diagnostics::{explain_transit, Explanation},
    protocol::{StopView, MAX_PATH_HEXES},
    referee::{
        transit::{Error, Event, FuelPolicy, Setup, Transit, Window},
        TankProfile::{A10Cruiser, ValentineMkII},
    },
    route::Board,
};

pub struct Step {
    pub ordinal: u64,
    pub route: Vec<String>,
    pub expected: Option<u64>,
    pub before: StopView,
    pub after: StopView,
    pub rejection: Option<Explanation>,
    pub blocker: Option<String>,
    pub draws_before: usize,
    pub roll: Option<[u8; 2]>,
}

impl Step {
    pub fn code(&self) -> &'static str {
        self.rejection.map_or("ok", |e| e.code)
    }
}

pub struct Log {
    pub steps: Vec<Step>,
    pub tape: String,
}

fn list(ids: &[String]) -> String {
    if ids.is_empty() {
        "-".into()
    } else {
        ids.join(",")
    }
}

fn state(view: &StopView) -> String {
    let m = &view.movement;
    let t = &view.tank;
    format!(
        "{},{},{},{},{},{},{},{}",
        m.revision,
        m.hex,
        m.remaining_half_cp,
        m.onboard_fuel,
        u8::from(m.segment_closed),
        t.cumulative_half_bp,
        t.mobile,
        t.broken
    )
}

fn check(seed: u32, text: &str) -> u32 {
    text.bytes()
        .fold(seed, |n, b| n.wrapping_mul(31).wrapping_add(u32::from(b)))
}

struct Recorder {
    game: Transit,
    log: Log,
    draws: usize,
    // Detect accidental changes to inputs even when two commands have
    // identical outcomes. This small rolling check does not authenticate files.
    check: u32,
}

impl Recorder {
    fn new(setup: Setup) -> Result<Self, String> {
        let profile = match setup.profile {
            A10Cruiser => "A10",
            ValentineMkII => "Valentine",
            _ => return Err("unsupported profile".into()),
        };
        let policy = match setup.fuel_policy {
            FuelPolicy::RequireAgreement => "strict",
            FuelPolicy::ProvisionalPerSegment => "segment",
            FuelPolicy::LandSupply => return Err("Land supply needs a Land cycle recording".into()),
        };
        let dice = setup
            .dice
            .iter()
            .map(|[a, b]| format!("{a}{b}"))
            .collect::<Vec<_>>();
        let header = format!(
            "cna-transit-v1 {} {profile} {} {} {} {policy} {}",
            setup.owner,
            setup.origin,
            setup.remaining_half_cp,
            setup.onboard_fuel,
            list(&dice)
        );
        let mut recorder = Self {
            game: Transit::new(setup).map_err(|_| "invalid transit setup")?,
            log: Log {
                steps: Vec::new(),
                tape: String::new(),
            },
            draws: 0,
            check: 0,
        };
        // Compare each drawn pair at its actual attempt. The end marker also
        // checks any unused suffix in the setup.
        recorder.check = check(0, header.rsplit_once(' ').unwrap().0);
        recorder.log.tape.push_str(&header);
        recorder.log.tape.push('\n');
        Ok(recorder)
    }

    fn input(&mut self, line: &str) {
        self.check = check(self.check, line);
        self.log.tape.push_str(line);
        self.log.tape.push('\n');
    }

    fn open(&mut self, w: Window) -> Result<(), String> {
        let line = format!(
            "window {} {} {} {}",
            w.ordinal,
            u8::from(w.eligible),
            list(&w.blocked),
            list(&w.must_stop)
        );
        self.game
            .open(w)
            .map_err(|_| self.error("invalid window"))?;
        self.input(&line);
        Ok(())
    }

    fn error(&self, reason: &str) -> String {
        format!("attempt {} — {reason}", self.log.steps.len() + 1)
    }

    fn attempt(&mut self, order: &Intent<'_>) -> Result<(), String> {
        let Some(Event::Opened(window)) = self.game.history().last() else {
            return Err(self.error("missing open window"));
        };
        let ordinal = window.ordinal;
        let (expected, route, command) = match order {
            Intent::Abstain => (None, vec![], "pass".into()),
            Intent::Move {
                expected_revision,
                path,
            } => (
                Some(*expected_revision),
                path.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
                format!("move {expected_revision} {}", path.join(",")),
            ),
        };
        let blocker = route.iter().enumerate().skip(1).find_map(|(i, id)| {
            if window.blocked.contains(id) {
                Some(format!("entry {id}"))
            } else if i + 1 < route.len() && window.must_stop.contains(id) {
                Some(format!("stop {id}"))
            } else {
                None
            }
        });
        let before = self.game.view(OWNER).map_err(|_| "invalid owner")?;
        let history_len = self.game.history().len();
        let result = transit::apply(&mut self.game, ordinal, order);
        let after = self.game.view(OWNER).map_err(|_| "invalid owner")?;
        if result.is_err() && (before != after || history_len != self.game.history().len()) {
            return Err(self.error("rejected order changed state"));
        }
        let (roll, breakdown) = match self.game.history().last() {
            Some(Event::Moved {
                dice,
                column,
                raw_percent,
                ..
            }) => (
                *dice,
                format!(
                    "{},{raw_percent}",
                    column.map_or("-".into(), |v| v.to_string())
                ),
            ),
            _ => (None, "-".into()),
        };
        let step = Step {
            ordinal,
            route,
            expected,
            before,
            after,
            rejection: result.err().map(explain_transit),
            blocker: if result == Err(Error::Blocked) {
                blocker
            } else {
                None
            },
            draws_before: self.draws,
            roll,
        };
        self.draws += usize::from(roll.is_some());
        self.input(&command);
        let die = roll.map_or("-".into(), |[a, b]| format!("{a}{b}"));
        self.input(&format!(
            "result {} {} {} {} {} {die} {breakdown} {:08x}",
            self.log.steps.len() + 1,
            step.code(),
            state(&step.before),
            state(&step.after),
            self.draws,
            self.check
        ));
        self.log.steps.push(step);
        Ok(())
    }

    fn finish(mut self) -> Result<Log, String> {
        if self.log.steps.is_empty() || matches!(self.game.history().last(), Some(Event::Opened(_)))
        {
            return Err(self.error("incomplete window"));
        }
        self.input(&format!(
            "end {} {} {:08x}",
            self.log.steps.len(),
            self.draws,
            check(0, &self.log.tape)
        ));
        Ok(self.log)
    }
}

pub fn live(goal: &str) -> Result<Log, String> {
    let start = transit::setup(A10Cruiser, vec![[1, 1], [6, 2]]);
    let mut offers = [1, 2, 3, 4].map(transit::window);
    offers[1].blocked = vec!["B1221".into(), "B1325".into()];
    let run = transit::play(start.clone(), goal, 1, &offers);
    let mut log = Recorder::new(start)?;
    let mut windows = run.game.history().iter().filter_map(|event| match event {
        Event::Opened(w) => Some(w),
        _ => None,
    });
    for decision in &run.decisions {
        if !matches!(log.game.history().last(), Some(Event::Opened(_))) {
            log.open(
                windows
                    .next()
                    .ok_or_else(|| log.error("missing window"))?
                    .clone(),
            )?;
        }
        log.attempt(&decision.intent)?;
        if log.log.steps.last().unwrap().rejection != decision.result.err().map(explain_transit) {
            return Err(format!(
                "attempt {} — live result changed",
                log.log.steps.len()
            ));
        }
    }
    if log.game.history() != run.game.history() {
        return Err("live history changed".into());
    }
    log.finish()
}

fn ids(s: &str) -> Option<Vec<&str>> {
    if s == "-" {
        return Some(vec![]);
    }
    let ids = s.split(',').collect::<Vec<_>>();
    (ids.len() <= MAX_PATH_HEXES && ids.iter().all(|id| Board::route_patch().contains(id)))
        .then_some(ids)
}

fn header(line: &str) -> Option<Setup> {
    let parts = line.split(' ').collect::<Vec<_>>();
    let ["cna-transit-v1", OWNER, profile, origin, cp, fuel, mode, dice] = parts.as_slice() else {
        return None;
    };
    let dice = if *dice == "-" {
        vec![]
    } else {
        dice.split(',')
            .map(|pair| {
                let [a @ b'1'..=b'6', b @ b'1'..=b'6'] = *pair.as_bytes() else {
                    return None;
                };
                Some([a - b'0', b - b'0'])
            })
            .collect::<Option<Vec<_>>>()?
    };
    Some(Setup {
        owner: OWNER.into(),
        profile: match *profile {
            "A10" => A10Cruiser,
            "Valentine" => ValentineMkII,
            _ => return None,
        },
        origin: origin.to_string(),
        remaining_half_cp: cp.parse().ok()?,
        onboard_fuel: fuel.parse().ok()?,
        fuel_policy: match *mode {
            "strict" => FuelPolicy::RequireAgreement,
            "segment" => FuelPolicy::ProvisionalPerSegment,
            _ => return None,
        },
        dice,
    })
}

fn opening(fields: &[&str]) -> Option<Window> {
    let ["window", ordinal, "1", blocked, stop] = fields else {
        return None;
    };
    Some(Window {
        ordinal: ordinal.parse().ok()?,
        eligible: true,
        blocked: ids(blocked)?.into_iter().map(str::to_owned).collect(),
        must_stop: ids(stop)?.into_iter().map(str::to_owned).collect(),
    })
}

pub fn replay(text: &str) -> Result<Log, String> {
    let mut lines = text.split_terminator('\n');
    let first = lines.next().ok_or("missing transit header")?;
    let mut log = Recorder::new(header(first).ok_or("malformed transit header or version")?)?;
    if first != log.log.tape.trim_end() {
        return Err("noncanonical transit header".into());
    }
    while let Some(line) = lines.next() {
        let fields = line.split(' ').collect::<Vec<_>>();
        let start = log.log.tape.len();
        match fields.as_slice() {
            ["end", ..] => {
                let result = log.finish()?;
                if result.tape[start..].trim_end() != line
                    || lines.next().is_some()
                    || !text.ends_with('\n')
                {
                    return Err("invalid end marker or trailing data".into());
                }
                return Ok(result);
            }
            ["window", ..] => {
                log.open(opening(&fields).ok_or_else(|| log.error("malformed window"))?)?;
                if log.log.tape[start..].trim_end() != line {
                    return Err(log.error("noncanonical window"));
                }
            }
            _ => {
                let order = match fields.as_slice() {
                    ["pass"] => Intent::Abstain,
                    ["move", rev, path] => Intent::Move {
                        expected_revision: rev
                            .parse()
                            .map_err(|_| log.error("invalid revision"))?,
                        path: ids(path)
                            .filter(|p| p.len() >= 2)
                            .ok_or_else(|| log.error("invalid route"))?,
                    },
                    _ => return Err(log.error("malformed order")),
                };
                let expected = lines.next().ok_or_else(|| log.error("missing result"))?;
                log.attempt(&order)?;
                if log.log.tape[start..] != format!("{line}\n{expected}\n") {
                    return Err(format!(
                        "attempt {} — recorded result or input differs",
                        log.log.steps.len()
                    ));
                }
            }
        }
    }
    Err(log.error("missing end marker"))
}
