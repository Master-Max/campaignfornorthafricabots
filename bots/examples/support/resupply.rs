//! Deterministic owner policies. No referee data, speculative submissions or I/O.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FuelView {
    pub onboard: u32,
    pub capacity: u32,
    pub available: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FuelGoal {
    RefillTo(u32),
    SegmentBill(u32),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FuelOrder {
    Refill(u32),
    Onboard,
    External,
}

/// Prefer onboard payment. Replenishment is always a separate objective.
pub fn fuel(view: FuelView, goal: FuelGoal) -> Option<FuelOrder> {
    match goal {
        FuelGoal::RefillTo(target) => {
            let amount = target
                .min(view.capacity)
                .saturating_sub(view.onboard)
                .min(view.available);
            (amount > 0).then_some(FuelOrder::Refill(amount))
        }
        FuelGoal::SegmentBill(0) => None,
        FuelGoal::SegmentBill(n) if view.onboard >= n => Some(FuelOrder::Onboard),
        FuelGoal::SegmentBill(n) if view.available >= n => Some(FuelOrder::External),
        _ => None,
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AmmoView {
    pub available: u32,
    pub rate: u32,
    pub empty: Vec<String>,
    pub ready: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AmmoGoal {
    Load(usize),
    Fire(usize),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Use {
    Load,
    Stock,
    Carried,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AmmoOrder {
    pub payment: Use,
    pub points: Vec<String>,
}

/// Maximize participation up to the requested count from a single source.
/// Prefer matching carried rounds on ties. Leave other loads alone.
pub fn ammo(view: &AmmoView, goal: AmmoGoal) -> Option<AmmoOrder> {
    let affordable = (view.available / view.rate) as usize;
    let (payment, ids, count) = match goal {
        AmmoGoal::Load(n) => (Use::Load, &view.empty, n.min(affordable)),
        AmmoGoal::Fire(n) => {
            let external = n.min(affordable).min(view.empty.len());
            if view.ready.len() >= external {
                (Use::Carried, &view.ready, n)
            } else {
                (Use::Stock, &view.empty, external)
            }
        }
    };
    let points = ids.iter().take(count).cloned().collect::<Vec<_>>();
    (!points.is_empty()).then_some(AmmoOrder { payment, points })
}
