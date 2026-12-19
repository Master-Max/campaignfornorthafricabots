//! Campaign weeks, independent of the Operations Stage within each turn.
//! §64.2 (p. 88) begins the full campaign at GT 1 stage 1 in September
//! 1940 and ends it after GT 111 stage 3. The host owns stage progression
//! and checks for automatic wins. Later dates are campaign checkpoints.
//!
//! Four weeks per game month follow the arrival schedules (pp. 143, 177),
//! including GT 2 September IV and GT 23–26 March 1941. See
//! calendar/november and calendar/final-week for schedule limitations.

use crate::weather::{self, Reading, SeasonBasis, StageWeather};
pub use crate::weather::{Month, Week};

const MONTHS: [Month; 12] = {
    use Month::*;
    [
        January, February, March, April, May, June, July, August, September, October, November,
        December,
    ]
};
const WEEKS: [Week; 4] = [Week::I, Week::II, Week::III, Week::IV];
const FIRST_YEAR: u16 = 1940;
const START: u16 = 8 * 4 + 2; // September III, zero-based week of 1940
pub const LAST_TURN: u8 = 111;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidTurn,
    OutsideCampaign,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DateBasis {
    /// September III 1940 and March IV 1941 are explicit in §64.2.
    Scenario,
    FourWeekSchedule,
    /// January I 1943 extends the pattern beyond the last schedule row.
    Extrapolated,
}

/// A validated campaign week. No distinct stage can change its date.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CampaignDate(u8);

impl CampaignDate {
    pub fn from_turn(turn: u8) -> Result<Self, Error> {
        match turn {
            1..=LAST_TURN => Ok(Self(turn)),
            _ => Err(Error::InvalidTurn),
        }
    }

    pub fn from_date(year: u16, month: Month, week: Week) -> Result<Self, Error> {
        if !(FIRST_YEAR..=1943).contains(&year) {
            return Err(Error::OutsideCampaign);
        }
        let index = (year - FIRST_YEAR) * 48 + month as u16 * 4 + week as u16;
        if !(START..START + u16::from(LAST_TURN)).contains(&index) {
            return Err(Error::OutsideCampaign);
        }
        Ok(Self((index - START + 1) as u8))
    }

    pub fn turn(self) -> u8 {
        self.0
    }

    pub fn date(self) -> (u16, Month, Week) {
        let index = START + u16::from(self.0) - 1;
        (
            FIRST_YEAR + index / 48,
            MONTHS[usize::from(index % 48 / 4)],
            WEEKS[usize::from(index % 4)],
        )
    }

    pub fn basis(self) -> DateBasis {
        match self.0 {
            1 | 26 => DateBasis::Scenario,
            LAST_TURN => DateBasis::Extrapolated,
            _ => DateBasis::FourWeekSchedule,
        }
    }

    pub fn next_turn(self) -> Option<Self> {
        Self::from_turn(self.0 + 1).ok()
    }

    /// Inspect alternatives before requesting any dice.
    pub fn season(self, reading: Option<Reading>) -> SeasonBasis {
        let (_, month, week) = self.date();
        weather::season_basis(month, week, reading)
    }

    /// The host can pin a reading or submit a pair for comparison.
    pub fn weather(
        self,
        reading: Option<Reading>,
        dice: &[u8],
    ) -> Result<StageWeather<SeasonBasis>, weather::Error> {
        let (_, month, week) = self.date();
        weather::determine_with_reading(month, week, reading, dice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Month::*;
    use Week::*;

    #[test]
    fn campaign_anchors_and_progression() {
        for (turn, year, month, week) in [
            (1, 1940, September, III),
            (2, 1940, September, IV),
            (3, 1940, October, I),
            (6, 1940, October, IV),
            (7, 1940, November, I),
            (8, 1940, November, II),
            (14, 1940, December, IV),
            (15, 1941, January, I),
            (20, 1941, February, II),
            (26, 1941, March, IV),
            (63, 1942, January, I),
            (97, 1942, September, III),
            (110, 1942, December, IV),
            (111, 1943, January, I),
        ] {
            let d = CampaignDate::from_turn(turn).unwrap();
            assert_eq!(d.date(), (year, month, week));
            assert_eq!(
                d.basis(),
                match turn {
                    1 | 26 => DateBasis::Scenario,
                    111 => DateBasis::Extrapolated,
                    _ => DateBasis::FourWeekSchedule,
                }
            );
        }
        let mut cursor = CampaignDate::from_turn(1).ok();
        for turn in 1..=111 {
            let d = cursor.unwrap();
            assert_eq!(d.turn(), turn);
            let (year, month, week) = d.date();
            assert_eq!(CampaignDate::from_date(year, month, week), Ok(d));
            cursor = d.next_turn();
        }
        assert_eq!(cursor, None);
    }

    #[test]
    fn reject_dates_outside_the_campaign() {
        for turn in [0, 112, 255] {
            assert_eq!(CampaignDate::from_turn(turn), Err(Error::InvalidTurn));
        }
        for (year, month, week) in [
            (0, January, I),
            (1940, September, II),
            (1943, January, II),
            (u16::MAX, December, IV),
        ] {
            assert_eq!(
                CampaignDate::from_date(year, month, week),
                Err(Error::OutsideCampaign)
            );
        }
    }

    #[test]
    fn opening_and_final_weather() {
        use weather::{Error::*, Season::*, Weather::*};
        let start = CampaignDate::from_turn(1).unwrap();
        assert_eq!(start.season(None).resolved(), Err(AmbiguousSeason));
        assert_eq!(start.weather(None, &[5, 5]), Err(AmbiguousSeason));
        assert_eq!(start.weather(None, &[5, 5, 3]), Err(AmbiguousSeason));
        let fall = Some(Reading::Clarification063);
        let summer = Some(Reading::Correction064);
        assert_eq!(start.weather(fall, &[5, 5]), Err(MissingLocationDie));
        let sand = start.weather(fall, &[5, 5, 3]).unwrap();
        assert_eq!(sand.season().resolved(), Ok(Fall));
        assert_eq!(sand.rolled(), Sandstorm);
        assert_eq!(start.weather(summer, &[5, 5]).unwrap().rolled(), Hot);
        assert_eq!(start.weather(summer, &[5, 5, 3]), Err(UnexpectedDice));
        let end = CampaignDate::from_turn(111).unwrap();
        assert_eq!(
            end.weather(None, &[5, 3, 1]).unwrap().season(),
            SeasonBasis::Agreed(Winter)
        );
    }
}
