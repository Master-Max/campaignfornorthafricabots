//! September 1940 static motorized survey. §§64.3, 60.31 and 60.41 supply
//! the origin only. See engine/fixtures/geography.md for §§8.33–47 and
//! September correction 021. The budget is hypothetical. No inference of
//! motorization, traffic, stacking, control, fuel or permission to enter any
//! occupied hex. No unit moves and no breakdown check is rolled.
use cna_engine::{
    board::CampaignBoard,
    geography::Geography,
    roster::{self, Roster},
    Side,
};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap},
};

type Hex = &'static str;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Survey {
    pub owner: Side,
    pub counter: &'static str,
    pub budget_half_cp: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Estimate {
    pub path: Vec<Hex>,
    pub half_cp: u16,
    pub half_bp: u32,
}

/// Owner-private. Keep the selection bound to the original host input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    survey: Survey,
    pub origin: Hex,
    pub estimate: Option<Estimate>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Unauthorized,
    Selection(roster::Error),
    UnknownHex,
    InvalidRoute,
    Mismatch,
}

fn canonical(address: &str) -> Result<Hex, Error> {
    Geography::atlas()
        .hex(address)
        .map(|h| h.cell.id)
        .map_err(|_| Error::UnknownHex)
}

impl Survey {
    fn origin(self, authenticated: Option<Side>) -> Result<Hex, Error> {
        if authenticated != Some(self.owner) {
            return Err(Error::Unauthorized);
        }
        let roster = Roster::opening().map_err(Error::Selection)?;
        let seat = roster.seat(self.owner);
        let selected = seat.select(&[self.counter]).map_err(Error::Selection)?;
        canonical(selected[0].hex.expect("selected deployed representative"))
    }
}

// Dijkstra over public neighbors. Keep one cheapest label per hex, breaking
// ties on BP then stable expansion order. Never ask for full routes or for
// the occupants of an intermediate hex. None means an unpriced crossing.
fn choose(origin: Hex, budget: u16, goals: &[Hex]) -> Option<Vec<Hex>> {
    let mut best = BTreeMap::from([(origin, ((0u16, 0u32), None))]);
    let mut queue = BinaryHeap::from([Reverse(((0u16, 0u32), origin))]);
    while let Some(Reverse((cost, here))) = queue.pop() {
        if cost != best[here].0 {
            continue;
        }
        if goals.first() == Some(&here) {
            break;
        }
        for (_, neighbor) in CampaignBoard::atlas().neighbors(here).expect("board hex") {
            let next = neighbor.id;
            let Some(step) = Geography::atlas()
                .motorized_cost(here, next)
                .expect("adjacent")
            else {
                continue;
            };
            let Some(cp) = cost.0.checked_add(step.half_cp).filter(|cp| *cp <= budget) else {
                continue;
            };
            let price = (cp, cost.1 + step.half_bp);
            if best.get(next).is_none_or(|&(old, _)| price < old) {
                best.insert(next, (price, Some(here)));
                queue.push(Reverse((price, next)));
            }
        }
    }
    let mut at = *goals.iter().find(|&&id| best.contains_key(id))?;
    if at == origin {
        return None;
    }
    let mut path = vec![at];
    while let Some(from) = best[at].1 {
        path.push(from);
        at = from;
    }
    path.reverse();
    Some(path)
}

// Price just the proposed path. Never trust a policy's totals or origin.
fn price(survey: Survey, origin: Hex, path: Option<Vec<Hex>>) -> Result<Record, Error> {
    let estimate = if let Some(path) = path {
        if path.len() < 2 || path[0] != origin {
            return Err(Error::InvalidRoute);
        }
        let (mut half_cp, mut half_bp) = (0u16, 0u32);
        for pair in path.windows(2) {
            let step = Geography::atlas()
                .motorized_cost(pair[0], pair[1])
                .map_err(|_| Error::InvalidRoute)?
                .ok_or(Error::InvalidRoute)?;
            half_cp = half_cp
                .checked_add(step.half_cp)
                .filter(|cp| *cp <= survey.budget_half_cp)
                .ok_or(Error::InvalidRoute)?;
            half_bp += step.half_bp;
        }
        Some(Estimate {
            path,
            half_cp,
            half_bp,
        })
    } else {
        None
    };
    Ok(Record {
        survey,
        origin,
        estimate,
    })
}

/// First reachable objective in priority order. Already there or none in
/// budget on priced crossings means abstain.
pub fn practice(
    authenticated: Option<Side>,
    survey: Survey,
    objectives: &[&str],
) -> Result<Record, Error> {
    let origin = survey.origin(authenticated)?;
    let goals = objectives
        .iter()
        .map(|id| canonical(id))
        .collect::<Result<Vec<_>, _>>()?;
    price(
        survey,
        origin,
        choose(origin, survey.budget_half_cp, &goals),
    )
}

/// Recheck the recorded choice against the retained selection and budget.
/// Current policy preferences and optimality are deliberately irrelevant.
pub fn replay(
    authenticated: Option<Side>,
    survey: Survey,
    recorded: &Record,
) -> Result<Record, Error> {
    let origin = survey.origin(authenticated)?;
    let result = price(
        survey,
        origin,
        recorded.estimate.as_ref().map(|e| e.path.clone()),
    )?;
    if &result != recorded {
        return Err(Error::Mismatch);
    }
    Ok(result)
}

#[cfg(not(test))]
fn main() {
    use Side::*;
    println!("September static cost estimates only. Occupancy and movement authority unchecked.");
    if Geography::atlas().motorized_cost("C3920", "C3921") == Ok(None) {
        println!("C3920 → C3921 has no reviewed price. The planner skips this crossing.");
    }
    for (owner, counter, budget_half_cp, goal) in [
        (Axis, "s01-r01-c17", 1, "C4020"),
        (Commonwealth, "s07-r04-c08", 2, "C3821"),
        (Axis, "s01-r01-c17", 12, "C3718"),
        (Axis, "s01-r10-c04", 30, "C3921"),
    ] {
        let survey = Survey {
            owner,
            counter,
            budget_half_cp,
        };
        let record = practice(Some(owner), survey, &[goal]).unwrap();
        assert_eq!(replay(Some(owner), survey, &record).unwrap(), record);
        match record.estimate {
            Some(e) => println!(
                "{}   {} CP, {} BP",
                e.path.join(" → "),
                f64::from(e.half_cp) / 2.,
                f64::from(e.half_bp) / 2.
            ),
            None => println!(
                "{} → {goal}   abstain, no priced route within budget",
                record.origin
            ),
        }
    }
}
