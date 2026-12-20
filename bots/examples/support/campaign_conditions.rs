//! Trusted §48 I, A and B adapter. The clock owns dates and revisions.
//! Keep map facts, dice, initiative state and the season ruling off the
//! seat interface. See engine/fixtures/{full-clock,land-turn}.md.
use cna_engine::{
    full_clock::{ClockError, Decision, FullClock, Input, Required, Stage, Work},
    initiative::{self, Choice, Initiative, MapFacts, Scenario},
    weather::{self, Reading, SeasonBasis, StageWeather},
    Side,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Clock(ClockError),
    Initiative(initiative::Error),
    Weather(weather::Error),
}

pub struct Conditions {
    contest: Option<Initiative>,
    reading: Reading,
}

impl Conditions {
    pub fn new(reading: Reading) -> Self {
        Self {
            contest: None,
            reading,
        }
    }

    // One atomic §7.14 submission, including all rerolls. A missing
    // deciding pair, invalid die, or extra pair discards the entire trial.
    pub fn determine(
        &mut self,
        clock: &mut FullClock,
        revision: u64,
        facts: MapFacts,
        pairs: &[[u8; 2]],
    ) -> Result<(), Error> {
        let view = clock.view();
        if view.required != Required::DetermineInitiative {
            return Err(Error::Clock(ClockError::UnexpectedAction));
        }
        let mut trial = Initiative::begin(Scenario::FullCampaign, view.date.turn(), facts)
            .map_err(Error::Initiative)?;
        for &[axis, cw] in pairs {
            trial.roll(axis, cw).map_err(Error::Initiative)?;
        }
        let initiative::Decision::Holder(holder) = trial.decision() else {
            return Err(Error::Initiative(initiative::Error::RollRequired));
        };
        clock
            .apply(revision, Input::Initiative(holder))
            .map_err(Error::Clock)?;
        self.contest = Some(trial);
        Ok(())
    }

    // Validate the decision on a copy before incrementing the engine's
    // declaration counter. Publish both together, exactly once per stage.
    pub fn declare(
        &mut self,
        clock: &mut FullClock,
        revision: u64,
        actor: Side,
        decision: Decision,
    ) -> Result<(), Error> {
        let choice = match decision {
            Decision::First => Choice::First,
            Decision::Second => Choice::Second,
            _ => return Err(Error::Clock(ClockError::UnexpectedAction)),
        };
        let mut next = *clock;
        next.decide(actor, revision, decision)
            .map_err(Error::Clock)?;
        let view = clock.view();
        let contest = self
            .contest
            .as_mut()
            .filter(|c| c.turn() == view.date.turn())
            .ok_or(Error::Initiative(initiative::Error::RollRequired))?;
        let stage = match view.stage {
            Some(Stage::First) => 1,
            Some(Stage::Second) => 2,
            Some(Stage::Third) => 3,
            None => return Err(Error::Clock(ClockError::UnexpectedAction)),
        };
        let order = contest
            .declare(stage, actor, choice)
            .map_err(Error::Initiative)?;
        assert_eq!(next.view().first, Some(order.player_a));
        *clock = next;
        Ok(())
    }

    // §29.1 uses the initiative holder even when that side declared last.
    // sep1979-063 and -064 disagree in September III. Always name a reading.
    pub fn forecast(
        &self,
        clock: &mut FullClock,
        revision: u64,
        actor: Side,
        dice: &[u8],
    ) -> Result<StageWeather<SeasonBasis>, Error> {
        let view = clock.view();
        if view.required != Required::Host(Work::Weather) || view.first.is_none() {
            return Err(Error::Clock(ClockError::UnexpectedAction));
        }
        if view.actor() != Some(actor) {
            return Err(Error::Clock(ClockError::WrongSide));
        }
        let weather = view
            .date
            .weather(Some(self.reading), dice)
            .map_err(Error::Weather)?;
        clock
            .apply(revision, Input::Complete(Work::Weather))
            .map_err(Error::Clock)?;
        Ok(weather)
    }
}
