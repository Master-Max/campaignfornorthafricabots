//! Owner-visible outcome for a singleton tank. No roll or referee history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StopStatus {
    pub hex: String,
    pub mobile: u32,
    pub broken: u32,
    /// Accounting balance after the movement debit.
    pub remaining_half_cp: u32,
    /// Allowance after breakdown restrictions. A closed segment stays closed.
    pub usable_half_cp: u32,
    pub segment_closed: bool,
}
