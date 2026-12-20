//! §§6, 7, 48, 60.6 and 64.4. Quiet Italian H.2 through VI.A.
//! See opening-stage-close.md. Only the host handles seals and subsequent
//! §29 dice. Even Normal leaves VI.C.1 pending (opening-water.md).
use super::{
    fc::{Input, Required, Work},
    handoff::StageClose,
    Axis, Commonwealth,
};
use cna_engine::opening_move::{
    reply::continuation::handover::{
        stage::{Action, Certification, Clearance, Command, Order, Seat},
        Patrol,
    },
    Error, Reject,
};

#[derive(Clone, Copy)]
pub struct Goal {
    pub objective: &'static str,
    pub minimum_cohesion: i64,
}

fn hold(mut seat: Seat<'_, '_>) -> Result<(), Reject> {
    let view = seat.view();
    if view.commonwealth.is_none()
        || view.clock.required != Required::Host(Work::RetreatBeforeAssault)
    {
        return Err(Reject);
    }
    seat.submit(Order {
        revision: view.clock.revision,
        action: Action::DeclineRetreat,
    })
}

/// Seek consecutive Italian portions
/// only with VI in place, rested enough and without a prior shortage.
/// Its last receipt is a warning signal, never a new issue or movement grant.
fn italy(mut seat: Seat<'_, '_>, goal: Goal) -> Result<(), Reject> {
    let view = seat.view();
    let action = match view.clock.required {
        Required::ChooseCycle(Axis) => Action::Finish,
        Required::Host(Work::TruckConvoy) => Action::DeclineConvoy,
        Required::Host(Work::Towing) => Action::DeclineTow,
        Required::Host(Work::Maintenance) => Action::DeclineMaintenance,
        Required::Host(Work::PatrolEligibilityAndPatrol) => Action::DeclinePatrol,
        Required::ChooseOrder(Axis) => {
            let own = view.axis.ok_or(Reject)?;
            let foot = own.closing;
            let here = view
                .counters
                .iter()
                .find(|c| c.front == foot.front)
                .ok_or(Reject)?;
            if here.hex == goal.objective
                && own.allowance.cohesion() >= goal.minimum_cohesion
                && foot.short_turns() == 0
                && foot.dry_stages() == 0
                && foot.ammo > 0
            {
                Action::First
            } else {
                Action::Second
            }
        }
        _ => return Err(Reject),
    };
    seat.submit(Order {
        revision: view.clock.revision,
        action,
    })
}

/// One certification or authenticated decision. The host must establish
/// all outside work for the current window, including forward replacements
/// at J, no combat anywhere at M, and ordinary rest eligibility at close
/// (no training or rail, September 023). Stop before rolling weather.
pub fn step(host: &mut StageClose<'_, '_>, quiet_complete: bool, goal: Goal) -> Result<(), Error> {
    if !quiet_complete {
        return Err(Error::Unconfirmed);
    }
    let v = host.clock();
    if let Some(actor) = v.actor() {
        if let Some(seat) = host.seat(actor) {
            return match actor {
                Axis => italy(seat, goal),
                Commonwealth => hold(seat),
            }
            .map_err(|_| Error::Unconfirmed);
        }
    }
    use Certification::{Clear, Work as Confirm};
    let cert = match v.required {
        Required::Joint(work) if v.phasing == Some(Axis) => {
            // The first private seal leaves the public revision unchanged.
            let side = match host.audit().commands().last() {
                Some(Command::Certified(rev, Confirm(Input::Seal(first, w))))
                    if *rev == v.revision && *w == work =>
                {
                    first.other()
                }
                _ => Commonwealth,
            };
            Confirm(Input::Seal(side, work))
        }
        Required::Host(
            work @ (Work::BarrageResolution
            | Work::AntiArmorLosses
            | Work::CloseAssault
            | Work::ReserveRelease
            | Work::AxisRail),
        ) => Confirm(Input::Complete(work)),
        Required::Host(Work::RetreatBeforeAssault) => Clear(Clearance::Retreat),
        Required::Host(Work::TruckConvoy) => Clear(Clearance::Convoy {
            forward_replacements_accounted: true,
        }),
        Required::Host(Work::Towing) => Clear(Clearance::Tow),
        Required::Host(Work::Maintenance) => Clear(Clearance::Maintenance),
        Required::Host(Work::PatrolEligibilityAndPatrol) => {
            Clear(Clearance::Patrol(Patrol::NoCombatAnywhere))
        }
        Required::Host(Work::StageEnd) => Certification::Close,
        _ => return Err(Error::WrongWindow),
    };
    host.certify(v.revision, cert, true)
}
