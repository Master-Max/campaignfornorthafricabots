//! Land Game §5.2 (PDF p. 12), Weather Determination Phase, one Operations
//! Stage. The host schedules this after initiative declaration, supplies the
//! initiative holder's dice in order and identifies the calendar week and
//! geography. No RNG or persistence across stages.
//!
//! §29 (p. 41) and charts pp. 101, 103 determine weather only. Movement,
//! construction, supply, air and breakdown effects are downstream, including
//! rule-8-41/storm-railroad and rule-21-37/sandstorm-basis.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Month {
    January,
    February,
    March,
    April,
    May,
    June,
    July,
    August,
    September,
    October,
    November,
    December,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Week {
    I,
    II,
    III,
    IV,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Season {
    Spring,
    Summer,
    Fall,
    Winter,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Weather {
    Normal,
    Hot,
    Sandstorm,
    Rainstorm,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Section {
    A,
    B,
    C,
    D,
    E,
}

/// Ordinary includes coastal hexes. Delta is always on E. Mediterranean
/// denotes water beyond the coastal hexes of the supplied map section.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Area {
    Ordinary(Section),
    NileDelta,
    Mediterranean(Section),
    AlliedOffMapAirfield,
    Malta,
    Italy,
    Sicily,
    Crete,
    TunisiaTripoli,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    AmbiguousSeason,
    MissingWeatherDice,
    InvalidWeatherDie,
    MissingLocationDie,
    InvalidLocationDie,
    UnexpectedDice,
}

/// Host policy for calendar/season-boundaries. Neither reading uses
/// p. 101's rejected Game-Turn columns.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reading {
    /// §29.1 and sep1979-063, Spring begins March III.
    Clarification063,
    /// sep1979-064, Spring begins March IV. The corresponding shift
    /// in September and December is inferred from "and so forth".
    Correction064,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SeasonBasis {
    Agreed(Season),
    Boundary {
        clarification: Season,
        correction: Season,
        correction_inferred: bool,
        reading: Option<Reading>,
    },
}

impl SeasonBasis {
    /// Common weather on an unpinned boundary still has no single season.
    pub fn resolved(self) -> Result<Season, Error> {
        match self {
            Self::Agreed(s) => Ok(s),
            Self::Boundary {
                clarification,
                reading: Some(Reading::Clarification063),
                ..
            } => Ok(clarification),
            Self::Boundary {
                correction,
                reading: Some(Reading::Correction064),
                ..
            } => Ok(correction),
            Self::Boundary { reading: None, .. } => Err(Error::AmbiguousSeason),
        }
    }
}

/// Inspect this before drawing when a host requires a settled season.
pub fn season_basis(month: Month, week: Week, reading: Option<Reading>) -> SeasonBasis {
    use Month::*;
    use Season::*;
    use Week::*;
    let boundary = |correction, clarification| SeasonBasis::Boundary {
        clarification,
        correction,
        correction_inferred: matches!(month, September | December),
        reading,
    };
    match (month, week) {
        (March, III) => boundary(Winter, Spring),
        (June, III) => boundary(Spring, Summer),
        (September, III) => boundary(Summer, Fall),
        (December, III) => boundary(Fall, Winter),
        (March, IV) | (April | May, _) | (June, I | II) => SeasonBasis::Agreed(Spring),
        (June, IV) | (July | August, _) | (September, I | II) => SeasonBasis::Agreed(Summer),
        (September, IV) | (October | November, _) | (December, I | II) => SeasonBasis::Agreed(Fall),
        (December, IV) | (January | February, _) | (March, I | II) => SeasonBasis::Agreed(Winter),
    }
}

pub fn season(month: Month, week: Week) -> Result<Season, Error> {
    season_basis(month, week, None).resolved()
}

/// §29.61, PDF p. 101. The pair has already been validated as sequential d6.
fn lookup(season: Season, pair: u8) -> Weather {
    use Season::*;
    use Weather::*;
    match (season, pair) {
        (Spring, 11..=42) | (Summer, 11..=23) | (Fall, 11..=35) | (Winter, 11..=52) => Normal,
        (Spring, 43..=55) | (Summer, 24..=55) | (Fall, 36..=54) => Hot,
        (Spring, 56..=64) | (Summer, 56..=66) | (Fall, 55..=61) => Sandstorm,
        (Spring, 65..=66) | (Fall, 62..=66) | (Winter, 53..=66) => Rainstorm,
        _ => unreachable!("validated sequential dice"),
    }
}

// §29.1 identifies the named table as §29.7 (PDF p. 103), despite
// the §29.61 footnote pointing to 29.62.
const LOCATIONS: [&[Section]; 6] = {
    use Section::*;
    [&[A, B], &[C, D], &[D, E], &[B, C], &[B, D], &[B, C, D]]
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StageWeather<S = Season> {
    season: S,
    weather: Weather,
    storm_sections: &'static [Section],
}

impl<S> StageWeather<S> {
    pub fn season(self) -> S {
        self.season
    }

    /// The chart result before location and geography exceptions.
    pub fn rolled(self) -> Weather {
        self.weather
    }

    /// Empty for both map-wide results (§§29.2, 29.31).
    pub fn storm_sections(self) -> &'static [Section] {
        self.storm_sections
    }

    /// §29.1 excludes five areas entirely and extends E to Allied off-map
    /// airfields. §§29.41, 29.46 and the §29.7 note limit sandstorms only.
    /// Rainstorms extend into the Mediterranean (§29.52).
    pub fn at(self, area: Area) -> Option<Weather> {
        use Area::*;
        use Weather::*;
        let section = match area {
            Malta | Italy | Sicily | Crete | TunisiaTripoli => return None,
            NileDelta | Mediterranean(_) if self.weather == Sandstorm => return Some(Normal),
            NileDelta | AlliedOffMapAirfield => Section::E,
            Ordinary(section) | Mediterranean(section) => section,
        };
        if self.storm_sections.is_empty() || self.storm_sections.contains(&section) {
            Some(self.weather)
        } else {
            Some(Normal)
        }
    }
}

/// Supply exactly the two ordered dice plus one location die only on a
/// storm. Rejection consumes nothing. A missing location die can be retried
/// by appending one roll to the original pair.
pub fn determine(month: Month, week: Week, dice: &[u8]) -> Result<StageWeather, Error> {
    let season = season(month, week)?;
    let (pair, rest) = ordered_pair(dice)?;
    locate(season, lookup(season, pair), rest)
}

/// With no host pin, accept only weather shared by both readings. Compare
/// the pair before requesting a location, even if both results are storms.
/// Retry an ambiguous result with the same pair and a named reading.
pub fn determine_with_reading(
    month: Month,
    week: Week,
    reading: Option<Reading>,
    dice: &[u8],
) -> Result<StageWeather<SeasonBasis>, Error> {
    let basis = season_basis(month, week, reading);
    let (pair, rest) = ordered_pair(dice)?;
    let weather = match basis {
        SeasonBasis::Boundary {
            clarification,
            correction,
            reading: None,
            ..
        } => {
            let common = lookup(clarification, pair);
            if common != lookup(correction, pair) {
                return Err(Error::AmbiguousSeason);
            }
            common
        }
        _ => lookup(basis.resolved()?, pair),
    };
    locate(basis, weather, rest)
}

fn ordered_pair(dice: &[u8]) -> Result<(u8, &[u8]), Error> {
    let &[first, second, ref rest @ ..] = dice else {
        return Err(Error::MissingWeatherDice);
    };
    if !(1..=6).contains(&first) || !(1..=6).contains(&second) {
        return Err(Error::InvalidWeatherDie);
    }
    Ok((first * 10 + second, rest))
}

fn locate<S>(season: S, weather: Weather, rest: &[u8]) -> Result<StageWeather<S>, Error> {
    let storm_sections = match (weather, rest) {
        (Weather::Normal | Weather::Hot, []) => &[][..],
        (Weather::Normal | Weather::Hot, _) => return Err(Error::UnexpectedDice),
        (_, []) => return Err(Error::MissingLocationDie),
        (_, [die @ 1..=6]) => LOCATIONS[usize::from(*die - 1)],
        (_, [_]) => return Err(Error::InvalidLocationDie),
        _ => return Err(Error::UnexpectedDice),
    };
    Ok(StageWeather {
        season,
        weather,
        storm_sections,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use Area::*;
    use Error::*;
    use Month::*;
    use Season::*;
    use Section::*;
    use Weather::*;
    use Week::*;

    #[test]
    fn calendar_and_disputed_weeks() {
        for (month, before, after) in [
            (March, Winter, Spring),
            (June, Spring, Summer),
            (September, Summer, Fall),
            (December, Fall, Winter),
        ] {
            for week in [I, II] {
                assert_eq!(season(month, week), Ok(before));
            }
            assert_eq!(determine(month, III, &[]), Err(AmbiguousSeason));
            assert_eq!(determine(month, III, &[1, 1]), Err(AmbiguousSeason));
            assert_eq!(season(month, IV), Ok(after));
        }
        for (months, expected) in [
            ([January, February], Winter),
            ([April, May], Spring),
            ([July, August], Summer),
            ([October, November], Fall),
        ] {
            for month in months {
                for week in [I, II, III, IV] {
                    assert_eq!(season(month, week), Ok(expected));
                }
            }
        }
    }

    #[test]
    fn alternative_readings_and_provenance() {
        for (month, correction, clarification, inferred, pair, old, new) in [
            (March, Winter, Spring, false, [5, 3], Rainstorm, Hot),
            (June, Spring, Summer, false, [2, 4], Normal, Hot),
            (September, Summer, Fall, true, [5, 5], Hot, Sandstorm),
            (December, Fall, Winter, true, [5, 3], Hot, Rainstorm),
        ] {
            let check = |reading, dice: &[u8]| determine_with_reading(month, III, reading, dice);
            assert_eq!(check(None, &pair), Err(AmbiguousSeason));
            for (pin, expected, result) in [
                (Reading::Clarification063, clarification, new),
                (Reading::Correction064, correction, old),
            ] {
                let rolls = [pair[0], pair[1], 1];
                let n = if matches!(result, Sandstorm | Rainstorm) {
                    3
                } else {
                    2
                };
                let stage = check(Some(pin), &rolls[..n]).unwrap();
                assert_eq!(stage.rolled(), result);
                assert_eq!(stage.season().resolved(), Ok(expected));
                assert_eq!(
                    stage.season(),
                    SeasonBasis::Boundary {
                        clarification,
                        correction,
                        correction_inferred: inferred,
                        reading: Some(pin)
                    }
                );
            }
            let common = check(None, &[1, 1]).unwrap();
            assert_eq!(common.rolled(), Normal);
            assert_eq!(common.season().resolved(), Err(AmbiguousSeason));
            assert_eq!(check(None, &[1, 1, 1]), Err(UnexpectedDice));
        }
    }

    #[test]
    fn compare_before_location() {
        let roll = |dice: &[u8]| determine_with_reading(September, III, None, dice);
        assert_eq!(roll(&[]), Err(MissingWeatherDice));
        assert_eq!(roll(&[0, 1]), Err(InvalidWeatherDie));
        assert_eq!(roll(&[6, 2]), Err(AmbiguousSeason)); // sand versus rain
        assert_eq!(roll(&[5, 6]), Err(MissingLocationDie));
        assert_eq!(roll(&[5, 6, 0]), Err(InvalidLocationDie));
        assert_eq!(roll(&[5, 6, 3, 1]), Err(UnexpectedDice));
        let common = roll(&[5, 6, 3]).unwrap();
        assert_eq!(common.storm_sections(), &[D, E]);
        assert_eq!(common.at(Ordinary(E)), Some(Sandstorm));
        assert_eq!(common.at(NileDelta), Some(Normal));
        assert_eq!(common.season(), season_basis(September, III, None));
    }

    #[test]
    fn summer_example_and_order() {
        // §29.1 example and a reversal crossing the summer normal/hot cut.
        assert_eq!(determine(July, I, &[5, 3]).unwrap().rolled(), Hot);
        assert_eq!(determine(July, I, &[2, 3]).unwrap().rolled(), Normal);
        assert_eq!(determine(July, I, &[3, 2]).unwrap().rolled(), Hot);
    }

    #[test]
    fn all_sequential_pairs_and_locations() {
        // PDF p. 101, one string per first die. PDF p. 103 membership
        // transposed to one list of location rolls per map section.
        let sections = [(A, "1"), (B, "1456"), (C, "246"), (D, "2356"), (E, "3")];
        for (month, expected, rows) in [
            (
                April,
                Spring,
                ["NNNNNN", "NNNNNN", "NNNNNN", "NNHHHH", "HHHHHS", "SSSSRR"],
            ),
            (
                July,
                Summer,
                ["NNNNNN", "NNNHHH", "HHHHHH", "HHHHHH", "HHHHHS", "SSSSSS"],
            ),
            (
                October,
                Fall,
                ["NNNNNN", "NNNNNN", "NNNNNH", "HHHHHH", "HHHHSS", "SRRRRR"],
            ),
            (
                January,
                Winter,
                ["NNNNNN", "NNNNNN", "NNNNNN", "NNNNNN", "NNRRRR", "RRRRRR"],
            ),
        ] {
            for first in 1u8..=6 {
                for second in 1u8..=6 {
                    let weather =
                        match rows[usize::from(first - 1)].as_bytes()[usize::from(second - 1)] {
                            b'N' => Normal,
                            b'H' => Hot,
                            b'S' => Sandstorm,
                            b'R' => Rainstorm,
                            _ => unreachable!(),
                        };
                    let pair = [first, second];
                    let storm = matches!(weather, Sandstorm | Rainstorm);
                    if storm {
                        assert_eq!(determine(month, II, &pair), Err(MissingLocationDie));
                    } else {
                        assert_eq!(
                            determine(month, II, &[first, second, 1]),
                            Err(UnexpectedDice)
                        );
                    }
                    for location in 1..=if storm { 6 } else { 1 } {
                        let rolls = [first, second, location];
                        let dice = if storm { &rolls[..] } else { &pair[..] };
                        let result = determine(month, II, dice).unwrap();
                        assert_eq!(determine(month, II, dice), Ok(result));
                        assert_eq!((result.season(), result.rolled()), (expected, weather));
                        let mut affected = Vec::new();
                        for (section, rolls) in sections {
                            let hit = storm && rolls.as_bytes().contains(&(b'0' + location));
                            if hit {
                                affected.push(section);
                            }
                            let local = if !storm || hit { weather } else { Normal };
                            assert_eq!(result.at(Ordinary(section)), Some(local));
                            let sheltered = if local == Sandstorm { Normal } else { local };
                            assert_eq!(result.at(Mediterranean(section)), Some(sheltered));
                            if section == E {
                                assert_eq!(result.at(NileDelta), Some(sheltered));
                                assert_eq!(result.at(AlliedOffMapAirfield), Some(local));
                            }
                        }
                        assert_eq!(result.storm_sections(), affected);
                        for area in [Malta, Italy, Sicily, Crete, TunisiaTripoli] {
                            assert_eq!(result.at(area), None);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn reject_invalid_missing_and_surplus_dice() {
        for bad in [0, 7, 255] {
            for dice in [[bad, 1], [1, bad]] {
                assert_eq!(determine(April, I, &dice), Err(InvalidWeatherDie));
            }
            assert_eq!(determine(April, I, &[6, 6, bad]), Err(InvalidLocationDie));
        }
        for dice in [&[][..], &[1]] {
            assert_eq!(determine(April, I, dice), Err(MissingWeatherDice));
        }
        for dice in [[6, 6, 1, 1], [5, 6, 6, 1], [1, 1, 1, 1]] {
            assert_eq!(determine(April, I, &dice), Err(UnexpectedDice));
        }
    }
}
