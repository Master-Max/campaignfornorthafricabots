//! Commonwealth policy for the first solo C3820 attempt. See
//! engine/fixtures/frontier-ammo.md. No Italian facts or referee result.
use cna_engine::opening_move::{
    reply::continuation::frontier::{Order, Seat},
    Parent::{Rha, Rnf},
    Reject,
};

#[derive(Clone, Copy, Debug)]
pub struct Goal {
    pub keep_fp: u32,
    /// Require a complete personal issue or at least two points travelling
    /// with this parent (§50.12–14). A dry probe is a separate policy.
    pub require_ammo: bool,
}

/// Prefer an issued unit, then one with its own cargo, then lower fuel
/// cost. Never count the other parent's cargo as an escort (§53.11).
pub fn choose(seat: &Seat<'_, '_>, goal: Goal) -> Option<Order> {
    let view = seat.view();
    let own = view.repeat.commonwealth?;
    let fuel = own.fuel?.points;
    let (_, _, parent) = [Rnf, Rha]
        .into_iter()
        .filter_map(|parent| {
            let q = seat.quote(parent)?;
            if fuel.checked_sub(q.fuel)? < goal.keep_fp {
                return None;
            }
            let rank = if q.issued > 0 {
                0
            } else if q.aboard >= 2 {
                1
            } else if goal.require_ammo {
                return None;
            } else {
                2
            };
            Some((rank, q.fuel, parent))
        })
        .min_by_key(|&(rank, fuel, _)| (rank, fuel))?;
    Some(Order {
        revision: view.repeat.clock.revision,
        occupancy_revision: own.occupancy.revision,
        parent,
    })
}

/// Only the attempted order is known. None leaves the decision open.
pub fn act(mut seat: Seat<'_, '_>, goal: Goal) -> Result<Option<Order>, Reject> {
    let order = choose(&seat, goal);
    if let Some(order) = order {
        seat.submit(order)?;
    }
    Ok(order)
}
