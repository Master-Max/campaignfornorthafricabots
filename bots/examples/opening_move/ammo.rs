//! Owner policy for the two spare Lights at C3721. See frontier-ammo.md.
//! Only complete personal loads. No combat choice, expenditure or permission.
use super::handoff::Observation;
use cna_engine::{
    ammo::{Assault, Fire},
    full_clock::{Required, Work},
    opening_move::{
        ammunition::{cost, Choice, Issue, Order, Seat, View},
        Cargo,
        Parent::{self, Rha, Rnf},
        Reject,
    },
    Side::Commonwealth,
};

#[derive(Clone, Copy, Debug)]
pub enum Goal {
    Empty,
    Retain,
    BothClose,
    AntiArmor,
}

/// Draw from L4 before L5, using only the owner's remaining physical loads.
/// A short issue fails rather than leaving a partial personal load.
fn allocate(lights: &mut [Cargo; 2], mut need: u32) -> Option<[u8; 2]> {
    let mut taken = [0; 2];
    for (load, amount) in lights.iter_mut().zip(&mut taken) {
        let n = need.min(load.points);
        *amount = n.try_into().ok()?;
        load.points -= n;
        need -= n;
    }
    (need == 0).then_some(taken)
}

pub fn choose(view: &View, goal: Goal) -> Option<Order> {
    let clock = view.clock;
    let choice = match clock.required {
        Required::DetermineInitiative if clock.revision == 0 && view.lights.is_none() => {
            let points = if matches!(goal, Goal::Empty) {
                0
            } else {
                view.capacity
            };
            // After Stores, Water, Fuel and the passenger reservations.
            let mut parents = std::iter::repeat_n(Rnf, usize::from(view.spare_rnf))
                .chain(std::iter::repeat_n(Rha, usize::from(view.spare_rha)));
            Choice::Load([
                Cargo {
                    parent: parents.next()?,
                    points,
                },
                Cargo {
                    parent: parents.next()?,
                    points,
                },
            ])
        }
        Required::Joint(Work::Supply)
            if clock.first == Some(Commonwealth) && view.personal.is_none() =>
        {
            let mut lights = view.lights?;
            let mut issue = Issue::default();
            match goal {
                Goal::Empty | Goal::Retain => {}
                Goal::BothClose => {
                    issue.rnf[0] = allocate(
                        &mut lights,
                        cost(Rnf, Fire::CloseAssault(Assault::MachineGunInfantry))?,
                    )?;
                    issue.rha[0] =
                        allocate(&mut lights, cost(Rha, Fire::CloseAssault(Assault::Gun))?)?;
                }
                Goal::AntiArmor => {
                    issue.rha[0] = allocate(&mut lights, cost(Rha, Fire::AntiArmor)?)?
                }
            }
            Choice::Distribute(issue)
        }
        _ => return None,
    };
    Some(Order {
        revision: clock.revision,
        choice,
    })
}

pub fn act(mut seat: Seat<'_, '_>, goal: Goal) -> Result<(), Reject> {
    seat.submit(choose(seat.view(), goal).ok_or(Reject)?)
}

/// Parent inventory at the supplied stop. Keep every TOE and Light separate.
/// A zero amount on an assigned Light differs from no such truck.
#[derive(Debug, Eq, PartialEq)]
pub struct Inventory<'a> {
    pub hex: &'a str,
    pub personal: Vec<u8>,
    pub lights: [Option<u32>; 2],
}

pub fn first_stop<'a>(observation: &Observation<'a>, parent: Parent) -> Option<Inventory<'a>> {
    let view = observation.first_stop_ammo?;
    inventory(view, parent, view.hex(parent))
}

pub(super) fn inventory<'a>(view: &View, parent: Parent, hex: &'a str) -> Option<Inventory<'a>> {
    let issue = view.personal?;
    let toes = match parent {
        Rnf => issue.rnf.as_slice(),
        Rha => issue.rha.as_slice(),
    };
    Some(Inventory {
        hex,
        personal: toes.iter().map(|[a, b]| a + b).collect(),
        lights: view
            .lights?
            .map(|load| (load.parent == parent).then_some(load.points)),
    })
}
