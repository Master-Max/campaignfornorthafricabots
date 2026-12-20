//! Seat-only policies for the single §§8.51–56 response. The referee
//! handles eligibility, detachment rulings and publication separately.
use cna_engine::opening_move::{
    reply::continuation::frontier::arrival::response::{Choice, Declaration, Order, Seat},
    Reject,
};

#[derive(Clone, Copy)]
pub enum Goal {
    Announce(Declaration),
    Withdraw { reserve_cp: u16 },
}

/// Commit immediately on the borrowed seat. Never accept an order from
/// another window with an indistinguishable engine key.
pub(super) fn act(mut seat: Seat<'_, '_>, goal: Goal) -> Result<Order, Reject> {
    let key = seat.key();
    let view = seat.view();
    let choice = match goal {
        Goal::Announce(target) => {
            view.live.board.commonwealth.ok_or(Reject)?;
            Choice::Declare(if seat.can_declare(target) {
                target
            } else {
                Declaration::Omit
            })
        }
        Goal::Withdraw { reserve_cp } => {
            let ix = view.accounts.ok_or(Reject)?.ix;
            let stores = view.live.italian.ok_or(Reject)?;
            // One CP for detachment and one on the connected Clear track.
            // Keep the reserve even if this is the last funded move.
            if ix.remaining_half_cp() >= 4 + 2 * u32::from(reserve_cp)
                && stores.water_distributed
                && stores.tank_fuel.iter().all(|&fp| fp > 0)
            {
                Choice::IxTrack
            } else {
                Choice::Hold
            }
        }
    };
    let order = Order { key, choice };
    seat.submit(order)?;
    Ok(order)
}
