//! Private selection rehearsal on ten provisional §64.3 records (§§60.31, 60.41).
//! Objectives are places to inspect, never destinations. No movement, stacking
//! permission, optional §59.2 regrouping or complete scenario is implied.
use cna_engine::{
    board::{CampaignBoard, LookupError},
    roster::{self, Candidate, Roster},
    Side,
};

type Id = &'static str;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exercise {
    pub owner: Side,
    pub priorities: Vec<Id>,
    /// Practice restriction on independent counters, not a deployment change.
    pub unavailable: Vec<Id>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Unauthorized,
    Address(LookupError),
    DuplicateLocation,
    Selection(roster::Error),
    Unavailable,
    DifferentHex,
    ReplayMismatch,
}

fn canonical(address: &str) -> Result<Id, Error> {
    CampaignBoard::atlas()
        .resolve(address)
        .map(|cell| cell.id)
        .map_err(Error::Address)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub hex: Id,
    pub counters: Vec<Candidate>,
    pub attachments: Vec<Candidate>,
}

pub struct Seat<'a> {
    roster: roster::Seat<'a>,
    exercise: &'a Exercise,
}

impl Exercise {
    /// The host supplies the authenticated identity separately from the choice.
    pub fn seat<'a>(
        &'a self,
        roster: &'a Roster,
        authenticated: Option<Side>,
    ) -> Result<Seat<'a>, Error> {
        if authenticated != Some(self.owner) {
            return Err(Error::Unauthorized);
        }
        Ok(Seat {
            roster: roster.seat(self.owner),
            exercise: self,
        })
    }
}

impl Seat<'_> {
    pub fn available(&self) -> Result<Vec<(Id, Id)>, Error> {
        self.roster
            .represented()
            .filter(|unit| !self.exercise.unavailable.contains(&unit.id))
            .map(|unit| Ok((unit.id, canonical(unit.hex.expect("represented"))?)))
            .collect()
    }

    pub fn select(&self, ids: &[&str]) -> Result<Group, Error> {
        let selected = self.roster.select(ids).map_err(Error::Selection)?;
        let hex = canonical(selected[0].hex.expect("selected"))?;
        for unit in &selected {
            if self.exercise.unavailable.contains(&unit.id) {
                return Err(Error::Unavailable);
            }
            if canonical(unit.hex.expect("selected"))? != hex {
                return Err(Error::DifferentHex);
            }
        }
        // §3.1 addendum and §59.2. Keep printed parentage on the original
        // record, and report only children of selected physical representatives.
        let attachments = self
            .roster
            .owned()
            .filter(|unit| unit.attached_to.is_some_and(|host| ids.contains(&host)))
            .copied()
            .collect();
        Ok(Group {
            hex,
            counters: selected.into_iter().copied().collect(),
            attachments,
        })
    }
}

// First occupied priority, all available counters in stable roster order.
fn choose(available: &[(Id, Id)], priorities: &[Id]) -> Option<Vec<Id>> {
    priorities.iter().find_map(|goal| {
        let ids: Vec<_> = available
            .iter()
            .filter(|(_, hex)| hex == goal)
            .map(|&(id, _)| id)
            .collect();
        (!ids.is_empty()).then_some(ids)
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub input: Exercise,
    pub choice: Option<Vec<Id>>,
    pub result: Option<Group>,
}

fn run(input: &Exercise, recorded: Option<&Record>) -> Result<Record, Error> {
    let roster = Roster::opening().map_err(Error::Selection)?;
    let seat = input.seat(&roster, Some(input.owner))?;
    let mut goals = Vec::new();
    for address in &input.priorities {
        let hex = canonical(address)?;
        if goals.contains(&hex) {
            return Err(Error::DuplicateLocation);
        }
        goals.push(hex);
    }
    let choice = match recorded {
        Some(record) => record.choice.clone(),
        None => choose(&seat.available()?, &goals),
    };
    let result = choice.as_deref().map(|ids| seat.select(ids)).transpose()?;
    let actual = Record {
        input: input.clone(),
        choice,
        result,
    };
    if recorded.is_some_and(|record| record != &actual) {
        return Err(Error::ReplayMismatch);
    }
    Ok(actual)
}

pub fn practice(input: &Exercise) -> Result<Record, Error> {
    run(input, None)
}

/// Host only. Check the retained inputs and receipt, not policy optimality.
pub fn replay(input: &Exercise, record: &Record) -> Result<Record, Error> {
    run(input, Some(record))
}

#[cfg(not(test))]
fn main() {
    for owner in [Side::Axis, Side::Commonwealth] {
        let input = Exercise {
            owner,
            priorities: vec!["C4120", "C3922", "C3918", "C3520"],
            unavailable: vec![],
        };
        let record = practice(&input).unwrap();
        assert_eq!(replay(&input, &record).unwrap(), record);
        println!("Private provisional opening selection: {:?}", record.result);
    }
}
