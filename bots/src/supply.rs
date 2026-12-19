//! Independent practice decisions for a newly entered Bir and a same-hex
//! water convoy. The host supplies only the acting side's observations.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BirView {
    pub known_unavailable: bool,
    pub cp: u32,
    pub room: u32,
}

/// The fixture only handles draws with space for every possible Bir yield.
pub fn try_draw(view: BirView) -> bool {
    !view.known_unavailable && view.cp > 0 && view.room >= 400
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ConvoyView {
    pub capacity: u32,
    pub aboard: u32,
    pub stock: u32,
    pub dump_room: u32,
    pub unloaded_this_stage: u32,
    pub remaining_cp: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Handling {
    Load(u32),
    Unload(u32),
}

/// Own Truck Convoy Movement at a friendly dump. Stop at the requested
/// inventory or when no eligible transfer brings us closer to it.
pub fn handle(view: ConvoyView, goal: u32) -> Option<Handling> {
    if view.remaining_cp < 2 {
        return None;
    }
    if view.aboard > goal {
        let n = (view.aboard - goal).min(view.dump_room);
        return (n > 0).then_some(Handling::Unload(n));
    }
    let available = view.stock.checked_sub(view.unloaded_this_stage)?;
    let room = view.capacity.checked_sub(view.aboard)?;
    let n = (goal - view.aboard).min(room).min(available);
    (n > 0).then_some(Handling::Load(n))
}
