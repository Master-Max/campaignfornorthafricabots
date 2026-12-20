//! Private §64.3 September opening. Survey the C3721 → C3821 track approach
//! and separately assign the §60.41 first-line grant at C3721. Only the
//! subsequent duty decision can motorize RNF. No supply loads, fuel or CP
//! expenditure, or §48 movement window.

use cna_engine::{
    allowance::Allowance,
    board::CampaignBoard,
    geography::{EntryCost, Features, Geography},
    halfaya,
    occupancy::{self, Entry, Hex, Member, Order},
    roster::Roster,
    setup::{first_line, strength, FirstLine, Placement, Setup},
    stacking::{self, AirSite, Occupant, Position, Route, Terrain, Timing, Unit, Usage},
    Side,
};

const FROM: &str = "C3721";
const TO: &str = "C3821";

/// Capacity probes only. Zero additional counters is the printed deployment.
/// Extra one-point battalions represent hypothetical friendly traffic at TO.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Input {
    pub on_track: u8,
    pub off_track: u8,
    pub keep_half_cp: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    WrongSeat,
    Unsupported,
    Mismatch,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View {
    pub origin: Vec<Member>,
    pub trucks: FirstLine,
    pub origin_track: Usage,
    pub origin_stop: Result<Usage, stacking::Error>,
    pub candidate: &'static str,
    pub allowance: Allowance,
    pub approach: EntryCost,
    pub destination: Result<Usage, occupancy::Error>,
}

pub mod policy {
    use super::{first_line, strength, Placement, View, FROM};
    use cna_engine::allowance::Action;
    use first_line::{Action as TruckAction, Error, Order, Points, Share};

    /// Nominate for review only. This policy never volunteers excess CP.
    pub fn choose(view: &View, keep_half_cp: u32) -> Option<&'static str> {
        view.destination.as_ref().ok()?;
        let cost = u32::from(view.approach.half_cp);
        let projected = view.allowance.spend(Action::OwnVoluntaryMove, cost).ok()?;
        (projected.excess_half_cp() == 0 && projected.remaining_half_cp() >= keep_half_cp)
            .then_some(view.candidate)
    }

    /// Desired final holdings in priority order. Include both fronts even
    /// when one should receive no trucks.
    pub type TruckGoals<'a> = [(&'a str, Points); 2];

    /// §59.42. Check the whole plan before filling one shortfall. A draft
    /// may already credit either recipient. No transfers between them.
    pub fn trucks(view: &first_line::View, goals: &TruckGoals<'_>) -> Result<Option<Order>, Error> {
        if view.finalized {
            return Ok(None);
        }
        if view.grant.location != Placement::Hex(FROM) || view.assigned.len() != goals.len() {
            return Err(Error::Unavailable);
        }
        if goals[0].0 == goals[1].0 {
            return Err(Error::DuplicateRecipient);
        }
        let mut left = view.remaining;
        let mut next = None;
        for &(front, target) in goals {
            let held = view.assigned.get(front).ok_or(Error::Unavailable)?;
            let points = difference(target, *held)?;
            left = difference(left, points)?;
            if next.is_none() && points != Points::default() {
                next = Some(Share {
                    front: front.into(),
                    points,
                });
            }
        }
        if left != Points::default() {
            return Err(Error::Incomplete);
        }
        Ok(Some(Order {
            revision: view.revision,
            hex: FROM.into(),
            action: match next {
                Some(share) => TruckAction::Assign(vec![share]),
                None => TruckAction::Finalize,
            },
        }))
    }

    fn difference(total: Points, used: Points) -> Result<Points, Error> {
        let subtract = |a: u16, b| a.checked_sub(b).ok_or(Error::InvalidAmount);
        Ok(Points {
            light: subtract(total.light, used.light)?,
            medium: subtract(total.medium, used.medium)?,
            heavy: subtract(total.heavy, used.heavy)?,
        })
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum DutyGoal {
        Foot,
        /// Minimum Truck Points to leave empty with RNF, by size.
        Lift {
            keep_empty: Points,
        },
    }

    /// §§8.91–95, 54.2. Prefer the fewest Lights among full lifts that
    /// protect RNF's requested capacity. Never borrow 3 RHA's trucks.
    pub fn duty(view: &strength::View, goal: DutyGoal) -> Option<strength::Duty> {
        view.choices()
            .filter(|(order, travel)| match goal {
                DutyGoal::Foot => *order == strength::Duty::Empty,
                DutyGoal::Lift { keep_empty } => {
                    travel.motorized && difference(travel.empty, keep_empty).is_ok()
                }
            })
            .min_by_key(|(_, travel)| travel.carrying.light)
            .map(|(order, _)| order)
    }
}

/// The host retains the ledger, its private journal and the completed
/// assignment for subsequent §8.95 duty selection.
pub fn assign_trucks(
    mut seat: first_line::Seat<'_>,
    goals: &policy::TruckGoals<'_>,
) -> Result<(), first_line::Error> {
    while let Some(order) = policy::trucks(seat.view(), goals)? {
        seat.submit(order)?;
    }
    Ok(())
}

/// An unavailable lift leaves duty open for a new goal. A completed seat
/// offers no further choices, even if a different goal is requested.
pub fn select_duty(
    mut seat: strength::Seat<'_>,
    goal: policy::DutyGoal,
) -> Result<Option<strength::Duty>, strength::Error> {
    let order = policy::duty(seat.view(), goal);
    if let Some(duty) = order {
        seat.submit(duty)?;
    }
    Ok(order)
}

fn member(id: &str, hex: &str, unit: Unit, position: Position) -> Member {
    Member {
        id: id.into(),
        hex: hex.into(),
        occupant: Occupant { unit, position },
    }
}

pub fn survey(actor: Side, input: Input) -> Result<View, Error> {
    if actor != Side::Commonwealth {
        return Err(Error::WrongSeat);
    }
    // Only probe initially legal destination loads.
    if input.on_track > 5 || input.on_track.saturating_add(input.off_track) > 6 {
        return Err(Error::Unsupported);
    }
    let setup = Setup::opening().map_err(|_| Error::Unsupported)?;
    let seat = setup.seat(actor);
    let roster = Roster::opening().map_err(|_| Error::Unsupported)?;
    let private = roster.seat(actor);
    let board = CampaignBoard::atlas();
    let map = Geography::atlas();
    let here = |p| matches!(p, Placement::Hex(FROM | TO));
    let pools: Vec<_> = seat
        .first_line()
        .filter(|p| here(p.location))
        .copied()
        .collect();
    let [trucks] = pools.as_slice() else {
        return Err(Error::Unsupported);
    };
    let points = map.hex(FROM).map_err(|_| Error::Unsupported)?.points();
    if !matches!(points, Features::Provisional(marks) if marks.iter().any(|m| m.kind == "village_bir"))
        || trucks.location != Placement::Hex(FROM)
        || board.adjacent(FROM, TO) != Ok(true)
        || !matches!(map.side(FROM, TO), Ok(Features::Assessed(s)) if !s.uncertain && s.marks == ["track"])
    {
        return Err(Error::Unsupported);
    }
    // §§8.33, 8.37, 8.46–47, September 021. The assessed track is
    // connected. Ignore the unfinished railway. No fallback to Clear cost.
    let approach = halfaya::quote(&[FROM, TO]).map_err(|_| Error::Unsupported)?;

    // §§4.25, 9.21–24, 9.4, 60.41. OA pp117 (aa), 122 (u), p133.
    // Model the two full battalion equivalents, not a 7Spt HQ. RNF is
    // present in Setup but absent from this provisional Roster slice.
    let mut origin = Vec::new();
    let mut candidate = None;
    for r in seat.owned().filter(|r| here(r.placement)) {
        if r.placement != Placement::Hex(FROM) || r.attached_to.is_some() || r.arrives != "D" {
            return Err(Error::Unsupported);
        }
        let id = r.front().ok_or(Error::Unsupported)?;
        let unit = match r.label {
            Some("1 RNF") => Unit::Battalion,
            Some("3 RHA") => {
                let selected = private.select(&[id]).map_err(|_| Error::Unsupported)?;
                let counter = selected[0];
                if counter.hex != Some(FROM)
                    || counter.label != "3 RHA"
                    || counter.parent != r.formation
                    || counter.toe != r.toe
                    || r.toe != Some("6 x 2-pounders")
                {
                    return Err(Error::Unsupported);
                }
                candidate = Some(id);
                Unit::Artillery
            }
            _ => return Err(Error::Unsupported),
        };
        // Worst case for departure traffic: both are on the track.
        origin.push(member(id, FROM, unit, Position::OnRoute));
    }
    if origin.len() != 2 || !origin.iter().any(|m| m.occupant.unit == Unit::Battalion) {
        return Err(Error::Unsupported);
    }
    let candidate = candidate.ok_or(Error::Unsupported)?;
    // §§59.42, 8.18, 9.29. Preserve the unallocated pool separately.
    // Its eventual first-line distribution adds no points in either count.
    let mut occupants: Vec<_> = origin.iter().map(|m| m.occupant).collect();
    occupants.push(Occupant {
        unit: Unit::FirstLineTrucks,
        position: Position::OnRoute,
    });
    let source = Terrain::VillageBirOasis;
    let origin_track = stacking::check(
        source,
        AirSite::None,
        Timing::FriendlyTransit,
        Route::MotorizedTrack,
        &occupants,
    )
    .map_err(|_| Error::Unsupported)?;
    // §8.37 r11 has no separate printed limit. Retain that dispute rather
    // than constructing an authoritative Occupancy with a Clear origin.
    let origin_stop = stacking::check(
        source,
        AirSite::None,
        Timing::AllStopped,
        Route::NoClaim,
        &occupants,
    );
    let destination = check_stop(&origin, candidate, source, input);
    // §4.46a aa, §6.14. Fresh basic CPA, neutral practice cohesion.
    let allowance =
        Allowance::new(setup.start().stage.into(), 15, 0).map_err(|_| Error::Unsupported)?;
    Ok(View {
        origin,
        trucks: *trucks,
        origin_track,
        origin_stop,
        candidate,
        allowance,
        approach,
        destination,
    })
}

fn check_stop(
    origin: &[Member],
    candidate: &str,
    source: Terrain,
    input: Input,
) -> Result<Usage, occupancy::Error> {
    let mut members = origin.to_vec();
    for i in 0..u16::from(input.on_track) + u16::from(input.off_track) {
        let position = if i < input.on_track.into() {
            Position::OnRoute
        } else {
            Position::OffRoute
        };
        members.push(member(&format!("probe-{i}"), TO, Unit::Battalion, position));
    }
    // View::check only evaluates the entered hex. This local shape cannot
    // be applied to a host and provides no clearance or movement receipt.
    let patch = occupancy::View {
        revision: 0,
        hexes: [(FROM, source), (TO, Terrain::Clear)]
            .map(|(id, terrain)| Hex {
                id: id.into(),
                terrain,
                site: AirSite::None,
            })
            .into(),
        members,
    };
    patch.check(&Order {
        expected_revision: patch.revision,
        members: vec![candidate.into()],
        origin: FROM.into(),
        entries: vec![Entry {
            hex: TO.into(),
            route: Route::MotorizedTrack,
        }],
    })
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Record {
    pub input: Input,
    pub view: View,
    pub nomination: Option<&'static str>,
}

pub fn practice(actor: Side, input: Input) -> Result<Record, Error> {
    let view = survey(actor, input)?;
    let nomination = policy::choose(&view, input.keep_half_cp);
    Ok(Record {
        input,
        view,
        nomination,
    })
}

pub fn replay(actor: Side, record: &Record) -> Result<(), Error> {
    if practice(actor, record.input)? != *record {
        return Err(Error::Mismatch);
    }
    Ok(())
}

#[cfg(not(test))]
fn main() {
    println!("Private Commonwealth survey. C3721 village stacking remains unresolved.");
    for on_track in [0, 4, 5] {
        let record = practice(
            Side::Commonwealth,
            Input {
                on_track,
                ..Input::default()
            },
        )
        .unwrap();
        replay(Side::Commonwealth, &record).unwrap();
        let v = &record.view;
        println!(
            "{FROM} → {TO}, +{on_track} track points. Quote {} CP, {} BP. Destination {:?}. Review {}. No movement.",
            f32::from(v.approach.half_cp) / 2.0,
            f64::from(v.approach.half_bp) / 2.0,
            v.destination,
            record.nomination.unwrap_or("none")
        );
    }

    use first_line::{FirstLineLedger, Points};
    let setup = Setup::opening().unwrap();
    let mut ledger = FirstLineLedger::opening(&setup).unwrap();
    // OA pp. 122 and 117. Give RNF all ten points, then decide separately
    // which of its own trucks carry the three infantry TOE.
    let goals = [
        (
            "s07-r06-c15",
            Points {
                light: 5,
                medium: 5,
                heavy: 0,
            },
        ),
        ("s07-r04-c08", Points::default()),
    ];
    assign_trucks(ledger.seat(Side::Commonwealth).unwrap(), &goals).unwrap();
    let grant = ledger.completed().unwrap();
    let mut duties = strength::OpeningStrength::opening(&setup, &ledger).unwrap();
    let goal = policy::DutyGoal::Lift {
        keep_empty: Points {
            light: 5,
            medium: 2,
            heavy: 0,
        },
    };
    select_duty(duties.seat(Side::Commonwealth).unwrap(), goal).unwrap();
    let profiles = duties.completed().unwrap();

    // The host reconstructs both ledgers from commands alone.
    let restored = FirstLineLedger::replay(&setup, ledger.journal()).unwrap();
    assert_eq!(restored.completed(), Some(grant));
    assert_eq!(restored.journal(), ledger.journal());
    let replayed = strength::OpeningStrength::replay(&setup, &restored, duties.journal()).unwrap();
    assert_eq!(replayed.completed(), Some(profiles));
    assert_eq!(replayed.journal(), duties.journal());
    println!(
        "Private {FROM} assignments {:?}. RNF {:?}. 3 RHA {:?}. No movement.",
        grant.assigned,
        profiles.rnf.travel.unwrap(),
        profiles.rha.travel.unwrap()
    );
}
