//! Land Game §5.2 (PDF p. 12), Weather Determination Phase, one Operations
//! Stage. The host schedules this after initiative declaration, supplies the
//! initiative holder's dice in order and identifies the calendar week and
//! geography. No turn-number conversion, RNG, or persistence across stages.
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

/// §29.1 and September 1979 p. 2 (sep1979-063, sep1979-064). The
/// correction rejects the printed game-turn column but gives March IV
/// through June III, against March III through June II in the clarification.
/// Conservatively exclude September and December III too because the
/// correction continues "and so forth" without specifying those dates.
pub fn season(month: Month, week: Week) -> Result<Season, Error> {
    use Month::*;
    use Season::*;
    use Week::*;
    match (month, week) {
        (March | June | September | December, III) => Err(Error::AmbiguousSeason),
        (March, IV) | (April | May, _) | (June, I | II) => Ok(Spring),
        (June, IV) | (July | August, _) | (September, I | II) => Ok(Summer),
        (September, IV) | (October | November, _) | (December, I | II) => Ok(Fall),
        (December, IV) | (January | February, _) | (March, I | II) => Ok(Winter),
    }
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
pub struct StageWeather {
    season: Season,
    weather: Weather,
    storm_sections: &'static [Section],
}

impl StageWeather {
    pub fn season(self) -> Season {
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
    let &[first, second, ref rest @ ..] = dice else {
        return Err(Error::MissingWeatherDice);
    };
    if !(1..=6).contains(&first) || !(1..=6).contains(&second) {
        return Err(Error::InvalidWeatherDie);
    }
    let weather = lookup(season, first * 10 + second);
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
