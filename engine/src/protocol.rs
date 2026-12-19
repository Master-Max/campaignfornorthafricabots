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
    /// Unspent balance after movement charges, before breakdown restrictions.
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

/// Owner's §21.42 marker and partial Vehicle Repair Control Sheet entry
/// (PDF p. 181). The number identifies a marker, never a sheet row.
/// The fixture provides no individual vehicle count or repair schedule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepairEntry {
    pub marker_id: String,
    pub location: String,
    pub vehicle_type: &'static str,
    pub state: &'static str,
    pub broken_toe_points: u32,
}

impl Tank {
    /// §21.44 excludes the broken point from all combat. This is a
    /// restriction only, not authorization for an otherwise mobile tank.
    pub fn barred_from_combat_by_breakdown(self) -> bool {
        self.mobile == 0 && self.broken != 0
    }

    fn usable_half_cp(self, movement: &View) -> u32 {
        if self.mobile == 0 {
            0
        } else {
            movement.remaining_half_cp
        }
    }
}

impl StopView {
    /// Allowance after §21.44, independent of segment closure. Even a
    /// mobile tank cannot submit another move in this one-order fixture.
    pub fn usable_half_cp(&self) -> u32 {
        self.tank.usable_half_cp(&self.movement)
    }
}

impl StopReceipt {
    /// See [StopView::usable_half_cp]. The original debit is never refunded.
    pub fn usable_half_cp(&self) -> u32 {
        self.tank.usable_half_cp(&self.movement.after)
    }
}
