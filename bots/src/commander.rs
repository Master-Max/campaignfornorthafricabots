//! Stateless Land schedule practice. The host offers only the acting seat a
//! prompt. Weather is the announced result at the fixture's ordinary D hex.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Conditions {
    Normal,
    Hot,
    Sandstorm,
    Rainstorm,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Prompt {
    Order {
        stage: u8,
    },
    Cycle {
        moving_first: bool,
        weather: Conditions,
        repeat_offered: bool,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Observation {
    pub revision: u64,
    pub prompt: Prompt,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    First,
    Second,
    Repeat,
    Finish,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Intent {
    pub expected_revision: u64,
    pub action: Action,
}

/// Follow §7.12's example. As a practice preference, repeat only when
/// moving first in non-storm weather and offered another cycle.
pub fn decide(view: Observation) -> Intent {
    let action = match view.prompt {
        Prompt::Order { stage: 2 } => Action::Second,
        Prompt::Order { .. } => Action::First,
        Prompt::Cycle {
            moving_first: true,
            weather: Conditions::Normal | Conditions::Hot,
            repeat_offered: true,
        } => Action::Repeat,
        Prompt::Cycle { .. } => Action::Finish,
    };
    Intent {
        expected_revision: view.revision,
        action,
    }
}
