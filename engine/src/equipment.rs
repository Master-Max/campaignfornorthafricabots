//! Host lookup for individual tank TOE points (§§4.46–49). Model identity
//! comes from the host. A chart entry establishes neither ownership nor
//! availability. Mixed-unit CPA, combat assignments, strength conversion
//! (§11.3) and movement fuel bills are downstream decisions.
//!
//! Sources: reconciled data/chart-readings/p{138,172,173}, including the
//! separate amended row in p173/assessment.json, and September 1979
//! crosswalk items 017–018, 052, 096–098. The truck and Recce/AC fuel
//! amendment does not change these tank rates.

use crate::{breakdown::Vehicle, calendar::CampaignDate};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tank {
    PzIIIE,
    Cv33,
    M13_40,
    A10Cruiser,
    ValentineMkII,
    ChurchillII,
}

/// The chart keys define a dash as “not applicable or zero”. They assign
/// no meaning to a blank. Neither mark is a printed numeric zero.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mark {
    Dash,
    Blank,
}

/// A dated §21 breakdown input. Keep the disputed BAR local to this
/// field so callers can still use the M 13/40's other ratings.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Bar {
    Known(Vehicle),
    /// §4.48 and §21.26 agree. The §21.12 example differs. September
    /// item 052 appears to say 1R but its first glyph is uncertain (IR
    /// in the retyping). See rule-21-26/m13-rating.
    DisputedM13 {
        chart_and_21_26: Vehicle,
        example_21_12: Vehicle,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ratings {
    pub cpa: u32,
    pub anti_air: u8,
    pub barrage: Mark,
    pub anti_armor: u8,
    pub vulnerability: Mark,
    pub armor_protection: u8,
    pub close_offense: u8,
    pub close_defense: u8,
    /// Fuel Points per five movement CP (§49.13). Use with fuel::capacity
    /// for the §49.14 tank capacity, independent of segment rounding.
    pub fuel_rate: u32,
    pub bar: Bar,
}

/// Inputs for one homogeneous movement order. A disputed BAR cannot
/// supply a breakdown check, even when the fuel rate alone is known.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct MovementRatings {
    pub cpa: u32,
    pub fuel_rate: u32,
    pub bar: Vehicle,
}

impl Tank {
    pub(crate) fn movement(self, date: CampaignDate) -> Option<MovementRatings> {
        let ratings = self.ratings(date);
        let Bar::Known(bar) = ratings.bar else {
            return None;
        };
        Some(MovementRatings {
            cpa: ratings.cpa,
            fuel_rate: ratings.fuel_rate,
            bar,
        })
    }

    #[must_use]
    pub fn ratings(self, date: CampaignDate) -> Ratings {
        use Bar::Known;
        use Mark::{Blank, Dash};
        use Vehicle::{TankNeutral, TankRightOne, TankRightTwo};

        // Columns 2–10 in chart order. Column 4 is a dash throughout.
        let (cpa, anti_air, anti_armor, vulnerability, armor_protection, close, fuel_rate, bar) =
            match self {
                // §4.49 p. 173 row 3. September item 018 replaces the full
                // misaligned row. BAR* overrides its 0 until stage 1 of GT 31.
                Self::PzIIIE => {
                    let bar = if date.turn() < 31 {
                        TankRightOne
                    } else {
                        TankNeutral
                    };
                    (25, 1, 4, Dash, 3, (4, 4), 3, Known(bar))
                }
                // §4.48 p. 172 rows 1 and 4. Row 1 column 6 is blank.
                Self::Cv33 => (25, 0, 0, Blank, 1, (1, 2), 1, Known(TankRightTwo)),
                Self::M13_40 => {
                    let bar = Bar::DisputedM13 {
                        chart_and_21_26: TankRightOne,
                        example_21_12: TankRightTwo,
                    };
                    (20, 1, 3, Dash, 3, (3, 3), 2, bar)
                }
                // §4.47 p. 138 rows 2, 4 and 13.
                Self::A10Cruiser => (15, 1, 3, Dash, 2, (3, 3), 2, Known(TankRightOne)),
                Self::ChurchillII => (15, 1, 6, Dash, 7, (5, 6), 7, Known(TankNeutral)),
                Self::ValentineMkII => (15, 0, 3, Dash, 5, (3, 4), 3, Known(TankNeutral)),
            };
        Ratings {
            cpa,
            anti_air,
            barrage: Dash,
            anti_armor,
            vulnerability,
            armor_protection,
            close_offense: close.0,
            close_defense: close.1,
            fuel_rate,
            bar,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fuel;
    use Bar::Known;
    use Tank::*;
    use Vehicle::{TankNeutral, TankRightOne, TankRightTwo};

    fn date(turn: u8) -> CampaignDate {
        CampaignDate::from_turn(turn).unwrap()
    }

    #[test]
    fn corrected_panzer_changes_only_bar_at_start_of_turn_31() {
        let corrected = Ratings {
            cpa: 25,
            anti_air: 1,
            barrage: Mark::Dash,
            anti_armor: 4,
            vulnerability: Mark::Dash,
            armor_protection: 3,
            close_offense: 4,
            close_defense: 4,
            fuel_rate: 3,
            bar: Known(TankNeutral),
        };
        for turn in [1, 30] {
            assert_eq!(PzIIIE.movement(date(turn)).unwrap().bar, TankRightOne);
            assert_eq!(
                PzIIIE.ratings(date(turn)),
                Ratings {
                    bar: Known(TankRightOne),
                    ..corrected
                }
            );
        }
        for turn in [31, 111] {
            assert_eq!(PzIIIE.movement(date(turn)).unwrap().bar, TankNeutral);
            assert_eq!(PzIIIE.ratings(date(turn)), corrected);
        }
    }

    #[test]
    fn combat_columns_distinguish_zeros_dashes_and_the_blank() {
        for (tank, aa, attack, protection, offense, defense) in [
            (Cv33, 0, 0, 1, 1, 2),
            (M13_40, 1, 3, 3, 3, 3),
            (A10Cruiser, 1, 3, 2, 3, 3),
            (ChurchillII, 1, 6, 7, 5, 6),
            (ValentineMkII, 0, 3, 5, 3, 4),
        ] {
            let r = tank.ratings(date(31));
            assert_eq!(r.anti_air, aa);
            assert_eq!(r.anti_armor, attack);
            assert_eq!(r.armor_protection, protection);
            assert_eq!((r.close_offense, r.close_defense), (offense, defense));
            assert_eq!(r.barrage, Mark::Dash);
            assert_eq!(
                r.vulnerability,
                if tank == Cv33 {
                    Mark::Blank
                } else {
                    Mark::Dash
                }
            );
        }
    }

    #[test]
    fn movement_inputs_and_fuel_capacity_per_toe() {
        for (tank, cpa, rate, capacity) in [
            (PzIIIE, 25, 3, 15),
            (Cv33, 25, 1, 5),
            (M13_40, 20, 2, 8),
            (A10Cruiser, 15, 2, 6),
            (ChurchillII, 15, 7, 21),
            (ValentineMkII, 15, 3, 9),
        ] {
            let r = tank.ratings(date(30));
            assert_eq!((r.cpa, r.fuel_rate), (cpa, rate));
            assert_eq!(fuel::capacity(r.cpa, r.fuel_rate, 1), Ok(capacity));
        }
    }

    #[test]
    fn non_german_bar_keeps_both_m13_readings_across_boundary() {
        for turn in [30, 31] {
            let d = date(turn);
            assert_eq!(M13_40.movement(d), None);
            assert_eq!(Cv33.ratings(d).bar, Known(TankRightTwo));
            assert_eq!(
                M13_40.ratings(d).bar,
                Bar::DisputedM13 {
                    chart_and_21_26: TankRightOne,
                    example_21_12: TankRightTwo,
                }
            );
            assert_eq!(A10Cruiser.ratings(d).bar, Known(TankRightOne));
            assert_eq!(ChurchillII.ratings(d).bar, Known(TankNeutral));
            assert_eq!(ValentineMkII.ratings(d).bar, Known(TankNeutral));
        }
    }
}
