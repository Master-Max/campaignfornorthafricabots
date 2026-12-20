//! §48 VI.C.1–3 and §§52.41–53, 53.14. See opening-water.md.
//! Owner policies see only their authenticated seat. No new draws, transfers,
//! movement or CP expenditure. Reserve vehicles on the original carrier.
use cna_engine::{
    full_clock::{Required, Work},
    libyan_supply::INFANTRY,
    opening_move::{
        reply::continuation::handover::stage::water::{
            Effect, Group, Issue, Order, Recipient, Seat, View,
        },
        Parent, Reject,
    },
};
use Recipient::{Libyan, Rnf, Vehicles};

/// Named priorities, independent of the order in which claims were recorded.
/// Skip absent groups. Omit a name to withhold its issue deliberately.
pub const ESCORT: [Recipient; 4] = [
    Rnf,
    Vehicles(Group::Trucks(Parent::Rnf)),
    Vehicles(Group::RhaGuns),
    Vehicles(Group::Trucks(Parent::Rha)),
];

pub fn infantry() -> [Recipient; 6] {
    INFANTRY.map(Libyan)
}

pub fn choose(view: &View<'_>, priority: &[Recipient]) -> Option<Order> {
    let book = view.book;
    if view.clock.required != Required::Joint(Work::Water) || book.sealed || view.complete {
        return None;
    }
    let mut free: Vec<_> = book.loads.iter().map(|load| load.free()).collect();
    let mut issues = Vec::new();
    for (i, &to) in priority.iter().enumerate() {
        if priority[..i].contains(&to) {
            return None;
        }
        let Some(claim) = book.claims.iter().find(|c| c.recipient == to) else {
            continue;
        };
        let mut need = claim.demand - claim.allocated;
        // Consume the division's Light 1 before Light 2 in manifest order.
        for (load, left) in book.loads.iter().zip(&mut free) {
            if !claim.eligible.contains(&load.carrier) {
                continue;
            }
            let points = need.min(*left);
            if points > 0 {
                issues.push(Issue {
                    from: load.carrier,
                    to,
                    points,
                });
                *left -= points;
                need -= points;
            }
        }
    }
    Some(Order {
        revision: view.clock.revision,
        issues,
    })
}

pub fn act(mut seat: Seat<'_, '_>, priority: &[Recipient]) -> Result<(), Reject> {
    let order = choose(&seat.view(), priority).ok_or(Reject)?;
    seat.submit(order)
}

/// Downstream owner check. Wait for the second Attrition seal before
/// reporting strength. The stage entry snapshot still has the old TOE.
pub fn outcome(view: &View<'_>, recipient: Recipient) -> Option<Effect> {
    view.complete.then_some(())?;
    Some(
        view.book
            .claims
            .iter()
            .find(|c| c.recipient == recipient)?
            .effect,
    )
}
