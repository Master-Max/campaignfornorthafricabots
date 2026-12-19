//! Land schedule practice. One prompt goes to the acting seat. No private
//! rolls, opposing objectives or candidate routes enter the observation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Conditions {
    Normal,
    Hot,
    Sandstorm,
    Rainstorm,
}

/// An owned objective before this stage's weather is announced. The uniform
/// Clear patch has one public price for the first step in any direction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Task {
    None,
    OtherMover,
    Tank {
        at_goal: bool,
        closed: bool,
        half_cp: u32,
        fuel: u32,
        step_half_cp: u32,
        step_fuel: u32,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Prompt {
    Order {
        task: Task,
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

/// Take the lead to advance an open, affordable objective. Otherwise wait.
/// Use an offered follow-up only when already leading in non-storm weather.
pub fn decide(view: Observation) -> Intent {
    let action = match view.prompt {
        Prompt::Order {
            task: Task::OtherMover,
        } => Action::First,
        Prompt::Order {
            task:
                Task::Tank {
                    at_goal: false,
                    closed: false,
                    half_cp,
                    fuel,
                    step_half_cp,
                    step_fuel,
                },
        } if half_cp >= step_half_cp && fuel >= step_fuel => Action::First,
        Prompt::Order { .. } => Action::Second,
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
