//! Headless campaign mechanics, order validation and replay.
//! The trusted host owns the referee and authenticates the seat separately.
#![forbid(unsafe_code)]

pub mod airfields;
pub mod allowance;
pub mod ammo;
pub mod armor;
pub mod assault;
pub mod assault_chart;
pub mod board;
pub mod breakdown;
pub mod calendar;
pub mod campaign_route;
pub mod clock;
pub mod contact;
pub mod convoy_plan;
pub mod diagnostics;
pub mod engagement;
pub mod equipment;
pub mod fire;
pub mod foot_assault;
pub mod foot_supply;
pub mod fuel;
pub mod full_clock;
pub mod geography;
pub mod halfaya;
pub mod initiative;
pub mod land_barrage;
pub mod land_cycle;
pub mod libyan_supply;
pub mod logistics_clock;
pub mod morale;
pub mod movement;
pub mod occupancy;
pub mod opening_move;
pub mod orders;
pub mod ports;
pub mod protocol;
pub mod referee;
pub mod reserve;
pub mod response;
pub mod retreat;
pub mod roster;
pub mod route;
pub mod secrets;
pub mod setup;
pub mod stacking;
pub mod supply_plan;
pub mod trucks;
pub mod victory;
pub mod water;
pub mod weather;
pub mod works;

/// A campaign side, independent of seat or initiative order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Side {
    Axis,
    Commonwealth,
}

impl Side {
    #[must_use]
    pub const fn other(self) -> Self {
        match self {
            Self::Axis => Self::Commonwealth,
            Self::Commonwealth => Self::Axis,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Side;

    #[test]
    fn other_side_swaps_axis_and_commonwealth() {
        const OPPONENT: Side = Side::Axis.other();
        assert_eq!(OPPONENT, Side::Commonwealth);
        assert_eq!(OPPONENT.other(), Side::Axis);
    }
}
