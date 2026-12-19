//! Client intent and owner-visible results. Hex and seat identifiers are strings.

/// One origin plus at most 30 half-CP steps at the fixture's basic CPA.
pub const MAX_PATH_HEXES: usize = 31;
pub const MAX_ID_BYTES: usize = 64;

/// The entire movement order, including the current hex as the first entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move<'a> {
    pub expected_revision: u64,
    pub path: &'a [&'a str],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    pub revision: u64,
    pub hex: String,
    pub remaining_half_cp: u32,
    pub onboard_fuel: u32,
    pub segment_closed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub spent_half_cp: u32,
    pub spent_fuel: u32,
    pub after: View,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reject {
    WrongSeat,
    StaleRevision,
    SegmentClosed,
    InvalidPath,
    WrongOrigin,
    UnsupportedEdge,
    InvalidCost,
    OverBudget,
    InsufficientFuel,
}

/// Owner-visible tank state for the first stop of this Operations Stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tank {
    pub cumulative_half_bp: u32,
    pub mobile: u32,
    pub broken: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StopView {
    pub movement: View,
    pub tank: Tank,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StopReceipt {
    pub movement: Receipt,
    pub tank: Tank,
}
