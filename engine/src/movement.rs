//! Land movement costs for one planned Movement Segment.

use std::fmt;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Quote {
    /// Total movement cost in half-CP units, independent of TOE strength.
    pub half_cp: u32,
    /// Whole Fuel Points required from the unit's onboard supply.
    pub fuel: u32,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum CostError {
    EmptyPath,
    ZeroCost,
    ZeroRate,
    ZeroStrength,
    Overflow,
}

impl fmt::Display for CostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::EmptyPath => "a movement segment requires at least one step",
            Self::ZeroCost => "each movement step must cost at least half a CP",
            Self::ZeroRate => "fuel consumption rate must be positive",
            Self::ZeroStrength => "TOE strength must be positive",
            Self::Overflow => "movement cost or fuel requirement exceeds u32",
        })
    }
}

impl std::error::Error for CostError {}

/// Quote actual hex-to-hex movement by TOE points sharing one fuel rate.
/// The caller checks onboard availability and supplies only movement costs.
/// September addenda §§49.1, 49.13–14 give trucks and Recce/AC rate 1,
/// limit the nonmovement note to land units and allow other fuel sources.
///
/// Uses the five-CP groups in §49.13 and its tank example (PDF p. 67).
/// The p. 106 chart instead gives fractional fuel for 1–4 CP. Sections
/// 49.15–16 track movement since refuelling and draw fuel per segment,
/// without explicitly resolving partial groups across moves in an OpStage.
/// Each call quotes its whole path independently and carries no remainder.
pub fn quote(costs_half_cp: &[u16], rate: u32, strength: u32) -> Result<Quote, CostError> {
    if costs_half_cp.is_empty() {
        return Err(CostError::EmptyPath);
    }
    if rate == 0 {
        return Err(CostError::ZeroRate);
    }
    if strength == 0 {
        return Err(CostError::ZeroStrength);
    }

    let half_cp = costs_half_cp.iter().try_fold(0_u32, |total, &cost| {
        if cost == 0 {
            return Err(CostError::ZeroCost);
        }
        total
            .checked_add(u32::from(cost))
            .ok_or(CostError::Overflow)
    })?;

    const HALF_CP_PER_GROUP: u32 = 10;
    let fuel = half_cp
        .div_ceil(HALF_CP_PER_GROUP)
        .checked_mul(rate)
        .and_then(|per_point| per_point.checked_mul(strength))
        .ok_or(CostError::Overflow)?;
    Ok(Quote { half_cp, fuel })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn printed_tank_example() {
        assert_eq!(
            quote(&[24], 4, 1),
            Ok(Quote {
                half_cp: 24,
                fuel: 12
            })
        );
    }

    #[test]
    fn half_cp_boundaries() {
        for (cost, fuel) in [(1, 4), (9, 4), (10, 4), (11, 8), (19, 8), (20, 8), (21, 12)] {
            assert_eq!(quote(&[cost], 4, 1).unwrap().fuel, fuel, "half CP = {cost}");
        }
    }

    #[test]
    fn round_once_per_call() {
        assert_eq!(quote(&[1, 3, 6], 1, 1), quote(&[10], 1, 1));
        assert_eq!(quote(&[9], 1, 1).unwrap().fuel, 1);
        assert_eq!(quote(&[1], 1, 1).unwrap().fuel, 1);
    }

    #[test]
    fn strength_scales_only_fuel() {
        assert_eq!(
            quote(&[8, 3], 3, 5),
            Ok(Quote {
                half_cp: 11,
                fuel: 30
            })
        );
    }

    #[test]
    fn invalid_inputs() {
        assert_eq!(quote(&[], 1, 1), Err(CostError::EmptyPath));
        assert_eq!(quote(&[1, 0, 2], 1, 1), Err(CostError::ZeroCost));
        assert_eq!(quote(&[1], 0, 1), Err(CostError::ZeroRate));
        assert_eq!(quote(&[1], 1, 0), Err(CostError::ZeroStrength));
    }

    #[test]
    fn checked_cp_total_and_ceiling() {
        // (2^16 - 1) * (2^16 + 1) = 2^32 - 1.
        let mut costs = vec![u16::MAX; 65_537];
        assert_eq!(
            quote(&costs, 1, 1),
            Ok(Quote {
                half_cp: u32::MAX,
                fuel: 429_496_730
            })
        );
        costs.push(1);
        assert_eq!(quote(&costs, 1, 1), Err(CostError::Overflow));
    }

    #[test]
    fn checked_fuel_products() {
        assert_eq!(quote(&[10], u32::MAX, 1).unwrap().fuel, u32::MAX);
        assert_eq!(quote(&[11], u32::MAX, 1), Err(CostError::Overflow));
        assert_eq!(quote(&[10], 2, u32::MAX), Err(CostError::Overflow));
    }
}
