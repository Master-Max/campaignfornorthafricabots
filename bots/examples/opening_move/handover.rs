//! §48 V.H–M and the inferred exchange at G (compare §33).
//! See engine/fixtures/opening-handover.md. No later cycle is authorized.
use super::{
    fc::{Input, Required, Work},
    handoff::Exchange,
    Axis, Commonwealth,
};
use cna_engine::{
    foot_supply::Defense,
    opening_move::{
        reply::continuation::handover::{Action, Clearance, Command, Order, Patrol, Seat, TRACK},
        Error, Reject,
    },
};

#[derive(Clone, Copy)]
pub struct Goal {
    /// Seek this stop in Italy's portion.
    pub objective: &'static str,
    /// Preserve this much basic CPA in both windows. No voluntary excess.
    pub reserve_cp: u16,
}

/// No further offensive cycle or optional support work in this exercise.
/// M requires an actual opportunity. A barred patrol never gets a seat.
fn finish(mut seat: Seat<'_, '_>) -> Result<(), Reject> {
    let view = seat.view();
    let own = view.commonwealth.ok_or(Reject)?;
    if !own.closed {
        return Err(Reject);
    }
    let action = match view.clock.required {
        Required::ChooseCycle(Commonwealth) => Action::Finish,
        Required::Host(Work::TruckConvoy) => Action::DeclineConvoy,
        Required::Host(Work::CommonwealthRail) => Action::DeclineRail,
        Required::Host(Work::Towing) => Action::DeclineTow,
        Required::Host(Work::Maintenance) => Action::DeclineMaintenance,
        Required::Host(Work::PatrolEligibilityAndPatrol) => Action::DeclinePatrol,
        _ => return Err(Reject),
    };
    seat.submit(Order {
        revision: view.clock.revision,
        action,
    })
}

/// Shelter a weakened VI farther west at the second §13 opportunity.
/// For §48.H.1 prefer the closest attainable stop to the objective. Query
/// whole orders so a full C3919 can still be crossed in one paid movement.
fn italy(mut seat: Seat<'_, '_>, goal: Goal) -> Result<(), Reject> {
    let view = seat.view();
    let foot = view.axis.ok_or(Reject)?.foot;
    let action = match view.clock.required {
        Required::Host(Work::ReserveDesignation) => Action::NoReserves,
        Required::Host(work @ (Work::RetreatBeforeAssault | Work::Movement { .. })) => {
            let here = view
                .counters
                .iter()
                .find(|m| m.front == foot.front)
                .ok_or(Reject)?;
            let index = |hex: &str| TRACK.iter().position(|&h| h == hex).ok_or(Reject);
            let origin = index(&here.hex)?;
            let target = if work == Work::RetreatBeforeAssault {
                if foot.defense() == Defense::Full {
                    origin
                } else {
                    TRACK.len() - 1
                }
            } else {
                index(goal.objective)?
            };
            let remaining = foot.allowance.remaining_half_cp();
            TRACK
                .into_iter()
                .enumerate()
                .filter(|&(i, hex)| {
                    i.abs_diff(target) < origin.abs_diff(target)
                        && remaining >= 2 * (u32::from(goal.reserve_cp) + origin.abs_diff(i) as u32)
                        && seat.can_move_to(hex)
                })
                .min_by_key(|(i, _)| i.abs_diff(target))
                .map_or(Action::Hold, |(_, hex)| Action::MoveTo(hex))
        }
        _ => return Err(Reject),
    };
    seat.submit(Order {
        revision: view.clock.revision,
        action,
    })
}

/// Private findings, independently supplied for the two different windows.
/// An unresolved patrol history cannot be converted into a decline.
#[derive(Clone, Copy)]
pub struct Findings {
    /// Affirm completion of outside work at this particular window.
    pub outside_complete: bool,
    pub retreat_permitted: bool,
    pub movement_permitted: bool,
    pub patrol: Patrol,
}

/// One host input or one authenticated order. Call only with confirmed
/// outside work (including K shutdown, no local combat, losses, support,
/// new loads or reserves, and VI last). No quiet default for unknown work.
pub fn step(host: &mut Exchange<'_, '_>, findings: Findings, goal: Goal) -> Result<(), Error> {
    if !findings.outside_complete {
        return Err(Error::Unconfirmed);
    }
    let v = host.clock();
    if let Some(actor) = v.actor() {
        if let Some(seat) = host.seat(actor) {
            return match actor {
                Axis => italy(seat, goal),
                Commonwealth => finish(seat),
            }
            .map_err(|_| Error::Unconfirmed);
        }
    }
    let rev = v.revision;
    let clearance = match v.required {
        Required::Joint(work) if v.phasing == Some(Commonwealth) => {
            let side = match host.audit().commands().last() {
                Some(Command::Certified((r, Input::Seal(first, w)))) if *r == rev && *w == work => {
                    first.other()
                }
                _ => Axis,
            };
            return host.certify((rev, Input::Seal(side, work)), true);
        }
        Required::Host(
            work @ (Work::BarrageResolution
            | Work::AntiArmorLosses
            | Work::CloseAssault
            | Work::ReserveRelease),
        ) => {
            return host.certify((rev, Input::Complete(work)), true);
        }
        Required::Host(Work::RetreatBeforeAssault) => Clearance::Retreat {
            permitted: findings.retreat_permitted,
        },
        Required::Host(Work::TruckConvoy) => Clearance::Convoy,
        Required::Host(Work::CommonwealthRail) => Clearance::Rail,
        Required::Host(Work::Towing) => Clearance::Tow,
        Required::Host(Work::Maintenance) => Clearance::Maintain,
        Required::Host(Work::PatrolEligibilityAndPatrol) => Clearance::Patrol(findings.patrol),
        Required::Host(Work::ReserveDesignation) => Clearance::Designate,
        Required::Host(Work::Movement {
            reacting: Commonwealth,
        }) => Clearance::Movement {
            permitted: findings.movement_permitted,
        },
        _ => return Err(Error::WrongWindow),
    };
    host.clear(rev, clearance, true)
}
