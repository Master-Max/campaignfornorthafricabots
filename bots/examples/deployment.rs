//! Private §64.3 opening rehearsal. §60.41 city proposals leave §59.2
//! stacking, organization, truck assignment and final deployment open.
use cna_engine::{
    setup::{Error, Seat, Setup},
    Side,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Proposal {
    pub front: &'static str,
    pub hex: &'static str,
}

/// Prefer the first available goal. Keep an existing first choice even
/// if lower-ranked alternatives would also be allowed.
pub fn choose(
    seat: Seat<'_>,
    front: &'static str,
    goals: &[&str],
) -> Result<Option<Proposal>, Error> {
    let current = match seat.proposed_city(front) {
        Ok(current) => current,
        Err(Error::NotCityChoice) => return Ok(None),
        Err(error) => return Err(error),
    };
    for goal in goals {
        match seat.choose_city(front, goal) {
            Ok(hex) => return Ok((current != Some(hex)).then_some(Proposal { front, hex })),
            Err(Error::OutsideArea) => continue,
            Err(error) => return Err(error),
        }
    }
    Ok(None)
}

/// Trusted host. The authenticated owner is fixed for the entire journal.
pub struct Practice {
    setup: Setup,
    owner: Side,
    accepted: Vec<Proposal>,
}

impl Practice {
    pub fn opening(owner: Side) -> Result<Self, Error> {
        Ok(Self {
            setup: Setup::opening()?,
            owner,
            accepted: Vec::new(),
        })
    }

    pub fn seat(&self) -> Seat<'_> {
        self.setup.seat(self.owner)
    }

    pub fn accepted(&self) -> &[Proposal] {
        &self.accepted
    }

    pub fn submit(&mut self, proposal: Proposal) -> Result<(), Error> {
        self.setup
            .city_planner(self.owner)
            .propose(proposal.front, proposal.hex)?;
        self.accepted.push(proposal);
        Ok(())
    }

    pub fn practice(
        &mut self,
        front: &'static str,
        goals: &[&str],
    ) -> Result<Option<Proposal>, Error> {
        let decision = choose(self.seat(), front, goals)?;
        if let Some(proposal) = decision {
            self.submit(proposal)?;
        }
        Ok(decision)
    }

    /// Revalidate the host's accepted commands in order, without goals or policy.
    pub fn replay(owner: Side, accepted: &[Proposal]) -> Result<Self, Error> {
        let mut run = Self::opening(owner)?;
        for &proposal in accepted {
            run.submit(proposal)?;
        }
        Ok(run)
    }
}

#[cfg(not(test))]
fn main() -> Result<(), Error> {
    let owner = Side::Commonwealth;
    let mut run = Practice::opening(owner)?;
    let hq = "s05-r05-c11";
    for goals in [["E3613", "E3714"], ["E3714", "E3613"], ["E3714", "E3613"]] {
        println!(
            "Private 2 NZ HQ proposal for {goals:?} = {:?}",
            run.practice(hq, &goals)?
        );
    }
    let replay = Practice::replay(owner, run.accepted())?;
    assert_eq!(
        replay.seat().proposed_city(hq)?,
        run.seat().proposed_city(hq)?
    );
    Ok(())
}
