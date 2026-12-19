//! Two independent owner policies for a single handling or maintenance window.

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Cargo {
    pub ammo: u32,
    pub stores: u32,
    pub fuel: u32,
    pub water: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PortView {
    pub inbound: Cargo,
    /// Stock earmarked for another carrier before this window.
    pub export_fuel: u32,
    pub remaining_24ths: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Shipment {
    Unload(Cargo),
    LoadFuel(u32),
}

/// Prefer imports, taking ammo then stores then fuel then water (§54.5).
/// Greedy packing may leave a fraction of a ton unused.
pub fn manifest(view: PortView) -> Option<Shipment> {
    let mut room = view.remaining_24ths;
    let mut take = |stock: u32, weight: u64| {
        let count = u64::from(stock).min(room / weight);
        room -= count * weight;
        count as u32
    };
    let stock = view.inbound;
    let cargo = Cargo {
        ammo: take(stock.ammo, 96),
        stores: take(stock.stores, 24),
        fuel: take(stock.fuel, 3),
        water: take(stock.water, 4),
    };
    if cargo != Cargo::default() {
        return Some(Shipment::Unload(cargo));
    }
    let fuel = take(view.export_fuel, 3);
    (fuel > 0).then_some(Shipment::LoadFuel(fuel))
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Squadron {
    pub sgsu: String,
    pub regular: Vec<String>,
    pub reserve: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FieldView {
    pub free_levels: usize,
    pub waiting: Vec<Squadron>,
}

/// Each choice services an entire squadron. Prefer the most regular aircraft,
/// then reserves, then the lexically first SGSU identifier.
pub fn prioritize(view: &FieldView) -> Option<&Squadron> {
    if view.free_levels == 0 {
        return None;
    }
    view.waiting
        .iter()
        .filter(|s| !s.regular.is_empty() || !s.reserve.is_empty())
        .max_by_key(|s| (s.regular.len(), s.reserve.len(), std::cmp::Reverse(&s.sgsu)))
}
