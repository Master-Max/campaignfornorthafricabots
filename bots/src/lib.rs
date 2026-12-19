//! Stateless policies for the single-order movement fixture.
#![forbid(unsafe_code)]

pub mod capacity;
pub mod commander;
pub mod movement;
pub mod stop_status;
pub mod supply;

#[derive(Debug, Clone, Copy)]
pub struct Observation<'a> {
    pub revision: u64,
    pub hex: &'a str,
    pub remaining_half_cp: u32,
    pub onboard_fuel: u32,
    pub segment_closed: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct Cost {
    pub half_cp: u32,
    pub fuel: u32,
}

/// Unique hexes in order along a bidirectional line of uniform clear crossings.
pub struct ClearRoute<'a> {
    pub hexes: &'a [&'a str],
    /// Whole-order totals for one entry, two entries, and so on.
    pub totals: Vec<Cost>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Intent<'a> {
    Abstain,
    Move {
        expected_revision: u64,
        path: Vec<&'a str>,
    },
}
