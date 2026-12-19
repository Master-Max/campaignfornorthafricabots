//! September 1940 static motorized survey and separate live rehearsal.
//! In the static survey §§64.3, 60.31 and 60.41 supply only the origin.
//! See engine/fixtures/geography.md for §§8.33–47 and
//! September correction 021. The budget is hypothetical. No inference of
//! motorization, traffic, stacking, control, fuel or permission to enter any
//! occupied hex. The live example uses the synthetic Land battalion in
//! engine/fixtures/halfaya-movement.md, independent of the opening roster.
//! Keep Setup, dice and the full audit on the host.
use cna_engine::{
    board::CampaignBoard,
    breakdown::Vehicle,
    geography::{EntryCost, Geography},
    halfaya::{self, Halfaya, Receipt, Setup, Window},
    land_cycle::SupplyUnit,
    protocol::Move,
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
fn choose(
    origin: Hex,
    budget: u16,
    goals: &[Hex],
    crossing: impl Fn(Hex, Hex) -> Option<EntryCost>,
) -> Option<Vec<Hex>> {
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
            let Some(step) = crossing(here, next) else {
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
        choose(origin, survey.budget_half_cp, &goals, |from, to| {
            Geography::atlas()
                .motorized_cost(from, to)
                .expect("adjacent")
        }),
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

pub mod policy {
    use super::{canonical, choose, Hex};
    use cna_engine::halfaya::{quote, View};

    /// One fresh §32.23–24 tank battalion. Two Fuel Points cover the
    /// movement irrespective of TOE count. Only the owner view and public
    /// quotes enter the choice. A denial identifies no particular blocker.
    pub fn plan(view: &View, goal: &str, denied: Option<&[Hex]>) -> Option<Vec<Hex>> {
        if view.tank.mobile == 0 || view.supply.as_ref()?.fuel < 2 {
            return None;
        }
        let origin = canonical(&view.hex).ok()?;
        let goal = canonical(goal).ok()?;
        let budget = view
            .allowance
            .remaining_half_cp()
            .min(view.budget_half_cp.into()) as u16;
        let search = |omit: Option<&[Hex]>| {
            choose(origin, budget, &[goal], |from, to| {
                let edge = [from, to];
                if omit == Some(&edge[..]) {
                    return None;
                }
                quote(&edge).ok()
            })
        };
        match denied {
            None => search(None),
            // Every distinct simple path omits at least one old edge.
            // Compare all such searches locally, submit only one alternative.
            Some(path) => path
                .windows(2)
                .filter_map(|edge| search(Some(edge)))
                .min_by_key(|path| {
                    let cost = quote(path).expect("priced simple path on the 25-cell patch");
                    (cost.half_cp, cost.half_bp)
                }),
        }
    }
}

/// Host driver. Re-read the seat after a real denial. Stop after a second
/// denial and propagate unexpected errors without trying another path.
/// Halfaya records each submitted order, including refusals, for replay.
pub fn drive(
    game: &mut Halfaya,
    actor: Side,
    goal: &str,
) -> Result<Option<Receipt>, halfaya::Error> {
    let mut denied = None;
    loop {
        let view = game.view(actor)?;
        let Some(path) = policy::plan(&view, goal, denied.as_deref()) else {
            return Ok(None);
        };
        let order = Move {
            expected_revision: view.revision,
            path: &path,
        };
        match game.submit(actor, order) {
            Err(halfaya::Error::NotCleared) if denied.is_none() => denied = Some(path),
            Err(halfaya::Error::NotCleared) => return Ok(None),
            result => return result.map(Some),
        }
    }
}

/// Private fixture. The host can certify the three Clear hexes but may
/// withhold traffic clearance for the connecting C4119/C4019 track.
pub fn opening(origin: Hex, track_clear: bool) -> Setup {
    let occupancy: Vec<_> = ["C4018", "C4019", "C4119"].map(String::from).into();
    Setup {
        owner: Side::Commonwealth,
        origin: origin.into(),
        mobile: 1,
        bar: Vehicle::TankRightOne,
        limit_half_cp: 8,
        supply: Some(SupplyUnit {
            hex: origin.into(),
            fuel: 4,
            ammo: 0,
        }),
        window: Window {
            eligible: true,
            traffic: if track_clear {
                occupancy.clone()
            } else {
                vec![]
            },
            occupancy,
        },
        dice: Some([5, 6]),
    }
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

    println!("Private host rehearsal, synthetic Land battalion");
    let mut denied = opening("C4018", true);
    denied.window.occupancy.retain(|id| id != "C4019");
    for setup in [
        opening("C4018", true),
        denied,
        opening("C4119", true),
        opening("C4119", false),
    ] {
        let owner = setup.owner;
        let mut game = Halfaya::new(setup.clone()).unwrap();
        let stop = drive(&mut game, owner, "C4019").unwrap();
        for attempt in &game.audit().attempts {
            println!(
                "{} {:?}",
                attempt.path.join(" → "),
                attempt.result.as_ref().map(|r| r.cost)
            );
        }
        let replayed = Halfaya::replay(setup, game.audit()).unwrap();
        assert_eq!(replayed.view(owner), game.view(owner));
        assert_eq!(replayed.audit(), game.audit());
        if stop.is_none() {
            println!("Abstain");
        }
    }
}
