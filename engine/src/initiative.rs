//! Standard Land Game initiative, original PDF pp. 13, 42 and 97.
//! Host-side state for one turn. Only the declaration choice comes from a
//! player. The referee authenticates the side, supplies complete map facts and
//! fresh dice, and calls declare only in each §5.2 declaration phase.
//! No player projection, random generator, scenario deployment or clock here.
//!
//! See docs/initiative-sources.md, questions 1–5. Neither the at-press
//! addenda (pp. 45–46) nor September 1979 resolves these distinctions.

use crate::Side;
use std::cmp::Ordering;

/// Existence of German combat units in one region. Land includes mixed forces.
/// The host classifies units. Noncombat pieces do not contribute.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GermanCombat {
    None,
    NonLandOnly,
    IncludesLand,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rommel {
    /// Neither present nor due to return from Germany.
    Absent,
    OnMap,
    TripoliTunisiaBox,
    Germany,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MapFacts {
    pub rommel: Rommel,
    pub on_map: GermanCombat,
    /// Separate even though drawn on map A (§7.2 footnote).
    pub tripoli_tunisia_boxes: GermanCombat,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidTurn,
    UnsupportedScenario,
    NonLandOnly,
    RommelTiming,
    InvalidDie,
    NoRollDue,
    RollRequired,
    NotHolder,
    WrongStage,
    TurnComplete,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ratings {
    pub axis: u8,
    pub commonwealth: u8,
}

/// Read the six printed §7.2 rows only. No additional Axis date adjustment
/// is specified by §7.13. This lookup does not authorize a roll.
pub fn chart(turn: u8, facts: MapFacts) -> Result<Ratings, Error> {
    let commonwealth = match turn {
        1..=42 => 3,
        43..=90 => 4,
        91..=111 => 5,
        _ => return Err(Error::InvalidTurn),
    };
    let axis = match facts.rommel {
        Rommel::OnMap => 6,
        // A §31 absence on a 12 and a pending return cannot be distinguished
        // by location alone. Neither is an ordinary missing counter.
        Rommel::Germany => return Err(Error::RommelTiming),
        Rommel::Absent | Rommel::TripoliTunisiaBox => match facts.on_map {
            GermanCombat::IncludesLand => 3,
            GermanCombat::None => 1,
            GermanCombat::NonLandOnly => return Err(Error::NonLandOnly),
        },
    };
    Ok(Ratings { axis, commonwealth })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Scenario {
    FullCampaign,
    Other,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Choice {
    First,
    Second,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Order {
    pub player_a: Side,
    pub player_b: Side,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision {
    NeedPair,
    Holder(Side),
}

#[derive(Debug, Eq, PartialEq)]
pub struct Initiative {
    turn: u8,
    ratings: Ratings,
    decision: Decision,
    next_stage: u8,
}

impl Initiative {
    /// §§64.2–64.4 (p. 88) refer the full campaign to §60.6 (p. 79).
    /// Exclude all other scenarios, including §61.5's different opening
    /// and §§62.7 and 63.6's stage-specific instructions.
    pub fn begin(scenario: Scenario, turn: u8, facts: MapFacts) -> Result<Self, Error> {
        if scenario != Scenario::FullCampaign {
            return Err(Error::UnsupportedScenario);
        }
        let ratings = chart(turn, facts)?;
        // §31 calls for two dice at turn start when present. A 12 lowers
        // initiative to 3 and another 12 delays return. Neither precedence
        // over §7.12 nor presence in the boxes is settled. Fail closed.
        if facts.rommel != Rommel::Absent {
            return Err(Error::RommelTiming);
        }
        Ok(Self {
            turn,
            ratings,
            decision: if turn == 1 {
                Decision::Holder(Side::Axis)
            } else {
                Decision::NeedPair
            },
            next_stage: 1,
        })
    }

    pub fn turn(&self) -> u8 {
        self.turn
    }

    pub fn decision(&self) -> Decision {
        self.decision
    }

    /// §7.14. A tie retains neither die. Equal values on a fresh pair
    /// are legal, so freshness is a property of the host's dice stream.
    pub fn roll(&mut self, axis: u8, commonwealth: u8) -> Result<Decision, Error> {
        if self.decision != Decision::NeedPair {
            return Err(Error::NoRollDue);
        }
        if !(1..=6).contains(&axis) || !(1..=6).contains(&commonwealth) {
            return Err(Error::InvalidDie);
        }
        self.decision =
            match (axis + self.ratings.axis).cmp(&(commonwealth + self.ratings.commonwealth)) {
                Ordering::Greater => Decision::Holder(Side::Axis),
                Ordering::Less => Decision::Holder(Side::Commonwealth),
                Ordering::Equal => Decision::NeedPair,
            };
        Ok(self.decision)
    }

    /// §§7.11–12, 7.16. Stage comes from the host's current phase.
    pub fn declare(&mut self, stage: u8, actor: Side, choice: Choice) -> Result<Order, Error> {
        let Decision::Holder(holder) = self.decision else {
            return Err(Error::RollRequired);
        };
        if self.next_stage > 3 {
            return Err(Error::TurnComplete);
        }
        if actor != holder {
            return Err(Error::NotHolder);
        }
        if stage != self.next_stage {
            return Err(Error::WrongStage);
        }
        let player_a = match choice {
            Choice::First => holder,
            Choice::Second => holder.other(),
        };
        self.next_stage += 1;
        Ok(Order {
            player_a,
            player_b: player_a.other(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Choice::*;
    use Decision::*;
    use GermanCombat::*;
    use Scenario::FullCampaign;
    use Side::*;

    const EMPTY: MapFacts = MapFacts {
        rommel: Rommel::Absent,
        on_map: GermanCombat::None,
        tripoli_tunisia_boxes: GermanCombat::None,
    };

    #[test]
    fn printed_inclusive_ranges_and_turn_limits() {
        for (turn, commonwealth) in [(1, 3), (42, 3), (43, 4), (90, 4), (91, 5), (111, 5)] {
            for (rommel, on_map, axis) in [
                (Rommel::Absent, GermanCombat::None, 1),
                (Rommel::Absent, IncludesLand, 3),
                (Rommel::OnMap, GermanCombat::None, 6),
                (Rommel::OnMap, IncludesLand, 6),
                (Rommel::OnMap, NonLandOnly, 6),
            ] {
                assert_eq!(
                    chart(
                        turn,
                        MapFacts {
                            rommel,
                            on_map,
                            ..EMPTY
                        }
                    ),
                    Ok(Ratings { axis, commonwealth })
                );
            }
        }
        for turn in [0, 112, 255] {
            assert_eq!(
                Initiative::begin(FullCampaign, turn, EMPTY),
                Err(Error::InvalidTurn)
            );
        }
    }

    #[test]
    fn map_a_footnote_and_gap_between_axis_rows() {
        for rommel in [Rommel::Absent, Rommel::TripoliTunisiaBox] {
            for tripoli_tunisia_boxes in [IncludesLand, NonLandOnly] {
                let facts = MapFacts {
                    rommel,
                    tripoli_tunisia_boxes,
                    ..EMPTY
                };
                assert_eq!(chart(45, facts).unwrap().axis, 1);
                assert_eq!(
                    chart(
                        45,
                        MapFacts {
                            on_map: IncludesLand,
                            ..facts
                        }
                    )
                    .unwrap()
                    .axis,
                    3
                );
                assert_eq!(
                    chart(
                        45,
                        MapFacts {
                            on_map: NonLandOnly,
                            ..facts
                        }
                    ),
                    Err(Error::NonLandOnly)
                );
            }
        }
    }

    #[test]
    fn unsupported_timing_never_enters_the_roll() {
        for rommel in [Rommel::OnMap, Rommel::Germany, Rommel::TripoliTunisiaBox] {
            assert_eq!(
                Initiative::begin(FullCampaign, 47, MapFacts { rommel, ..EMPTY }),
                Err(Error::RommelTiming)
            );
        }
        assert_eq!(
            Initiative::begin(
                FullCampaign,
                47,
                MapFacts {
                    on_map: NonLandOnly,
                    ..EMPTY
                }
            ),
            Err(Error::NonLandOnly)
        );
        assert_eq!(
            Initiative::begin(Scenario::Other, 26, EMPTY),
            Err(Error::UnsupportedScenario)
        );
    }

    #[test]
    fn full_campaign_first_turn_is_fixed_then_rolls() {
        let mut game = Initiative::begin(FullCampaign, 1, EMPTY).unwrap();
        assert_eq!(game.turn(), 1);
        assert_eq!(game.roll(1, 6), Err(Error::NoRollDue));
        for stage in 1..=3 {
            assert_eq!(game.declare(stage, Axis, Second).unwrap().player_b, Axis);
        }
        assert_eq!(
            Initiative::begin(FullCampaign, 2, EMPTY)
                .unwrap()
                .decision(),
            NeedPair
        );
    }

    #[test]
    fn october_example_and_first_last_first_across_stages() {
        let mut game = Initiative::begin(FullCampaign, 4, EMPTY).unwrap();
        assert_eq!(game.roll(4, 1), Ok(Holder(Axis))); // §7.14: 5 beats 4
        assert_eq!(game.roll(1, 6), Err(Error::NoRollDue));
        for stage in [0, 2, 4] {
            assert_eq!(game.declare(stage, Axis, First), Err(Error::WrongStage));
        }
        let first = Order {
            player_a: Axis,
            player_b: Commonwealth,
        };
        assert_eq!(game.declare(1, Axis, First), Ok(first));
        assert_eq!(game.declare(1, Axis, Second), Err(Error::WrongStage));
        assert_eq!(game.declare(2, Commonwealth, First), Err(Error::NotHolder));
        assert_eq!(
            game.declare(2, Axis, Second),
            Ok(Order {
                player_a: Commonwealth,
                player_b: Axis
            })
        );
        assert_eq!(game.declare(3, Axis, First), Ok(first));
        assert_eq!(game.declare(4, Axis, First), Err(Error::TurnComplete));
        assert_eq!(game.decision(), Holder(Axis));
    }

    #[test]
    fn boxed_land_units_do_not_change_the_turn_43_result() {
        let boxed = MapFacts {
            tripoli_tunisia_boxes: IncludesLand,
            ..EMPTY
        };
        // Same dice: 1 + 4 beats 3 + 1, then ties 4 + 1.
        let mut early = Initiative::begin(FullCampaign, 42, boxed).unwrap();
        assert_eq!(early.roll(4, 1), Ok(Holder(Axis)));
        let mut late = Initiative::begin(FullCampaign, 43, boxed).unwrap();
        assert_eq!(late.roll(4, 1), Ok(NeedPair));
        assert_eq!(late.roll(1, 6), Ok(Holder(Commonwealth)));
        let mut deployed = Initiative::begin(
            FullCampaign,
            43,
            MapFacts {
                on_map: IncludesLand,
                ..EMPTY
            },
        )
        .unwrap();
        assert_eq!(deployed.roll(4, 1), Ok(Holder(Axis)));
    }

    #[test]
    fn ties_invalid_pairs_and_commonwealth_choice() {
        let mut game = Initiative::begin(
            FullCampaign,
            91,
            MapFacts {
                on_map: IncludesLand,
                ..EMPTY
            },
        )
        .unwrap();
        for (a, b) in [(6, 4), (3, 1)] {
            // 3+6 = 5+4, then 3+3 = 5+1
            assert_eq!(game.roll(a, b), Ok(NeedPair));
            assert_eq!(game.declare(1, Axis, First), Err(Error::RollRequired));
            for bad in [0, 7, 255] {
                assert_eq!(game.roll(bad, 1), Err(Error::InvalidDie));
                assert_eq!(game.roll(6, bad), Err(Error::InvalidDie));
                assert_eq!(game.decision(), NeedPair);
            }
        }
        assert_eq!(game.roll(6, 5), Ok(Holder(Commonwealth)));
        assert_eq!(game.declare(1, Axis, First), Err(Error::NotHolder));
        assert_eq!(
            game.declare(1, Commonwealth, Second).unwrap().player_a,
            Axis
        );
        assert_eq!(
            game.declare(2, Commonwealth, First).unwrap().player_a,
            Commonwealth
        );
    }
}
