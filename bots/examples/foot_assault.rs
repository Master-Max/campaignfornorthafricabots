//! Private rehearsal of one Axis full assault (engine/fixtures/close-assault.md).
//! The host certifies earlier slots, commitments, supply and a Clear corridor.
//! No movement order, stage handoff or ruling on a stopped combat follows.

use cna_engine::{
    allowance::Allowance,
    assault_chart::Edition,
    clock::{Decision, LandClock, Required, Work},
    foot_assault::{Assault, Force, Input, Order, Prior, Rolls, Settlement, Stop, View},
    land_cycle::SupplyUnit,
    retreat::Marker,
    Side::{Axis, Commonwealth},
};

pub mod policy {
    use cna_engine::{
        foot_assault::{Order, SettledView, View},
        retreat::Marker,
        route::Board,
    };

    /// Hold as much ground as possible within a total percentage budget.
    /// If even the base loss exceeds it, accept no extra loss (§15.82).
    pub fn defend(view: &View, budget: u8) -> Order {
        let affordable = budget.saturating_sub(view.base_percent) / 10;
        Order {
            revision: view.revision,
            steps: view.minimum.saturating_sub(affordable),
        }
    }

    /// Private planning only. Recheck eligibility in a future movement window.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Plan {
        Hold,
        Advance,
        Rally,
        Recover,
        SeekReplacements,
    }

    pub fn attacker(view: &SettledView, defender_hex: &str) -> Plan {
        // §10.24. Only the counter location crosses from the public map.
        if defender_hex != "B1222" && remaining(view) >= 4 && view.cohesion() >= 0 {
            Plan::Advance
        } else {
            Plan::Hold
        }
    }

    fn remaining(view: &SettledView) -> u32 {
        let ledger = view.own.ledger;
        (2 * u32::from(ledger.basic_cp())).saturating_sub(ledger.spent_half_cp())
    }

    pub fn defender(view: &SettledView) -> Plan {
        let own = &view.own;
        if view.cohesion() < 0 {
            return Plan::Recover;
        }
        if 4 * u16::from(own.toe) <= 3 * u16::from(own.maximum) {
            return Plan::SeekReplacements;
        }
        // Budget for B1224 without excess CP. Allow for the current marker
        // persisting to movement (§§8.64–66), at 2 CP per Clear entry.
        let line = Board::example_path();
        let Some(start) = line.iter().position(|&hex| hex == own.hex) else {
            return Plan::Hold;
        };
        let goal = line.iter().position(|&hex| hex == "B1224").unwrap();
        let release = match own.marker {
            Marker::None => 0,
            Marker::Contact => 4,
            Marker::Engaged => 8,
        };
        if start < goal && remaining(view) >= release + 4 * (goal - start) as u32 {
            Plan::Rally
        } else {
            Plan::Hold
        }
    }
}

/// Trusted host inputs, Axis then Commonwealth. Ammo balances are after
/// any previous fire. Dice are fixed host inputs, including on stops.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fixture {
    pub forces: [Force; 2],
    pub rolls: [Rolls; 2],
    pub prior: Prior,
    pub edition: Edition,
}

pub fn row_one() -> Fixture {
    let foot = |id: &str, hex: &str, source: &str, offense, defense| Force {
        id: id.into(),
        hex: hex.into(),
        toe: 8,
        maximum: 8,
        offense,
        defense,
        basic_morale: 0,
        ledger: Allowance::new(1, 10, 0).unwrap().into(),
        marker: Marker::None,
        supply: Some(SupplyUnit {
            hex: source.into(),
            ammo: 8,
            fuel: 4,
        }),
    };
    let roll = |assault| Rolls {
        morale: [3, 3],
        assault,
    };
    Fixture {
        forces: [
            foot("001", "B1221", "B1220", 3, 2),
            foot("002", "B1222", "B1224", 2, 3),
        ],
        rolls: [roll([3, 4]), roll([2, 4])],
        prior: Prior::None,
        edition: Edition::September1979,
    }
}

pub fn row_four() -> Fixture {
    let mut scenario = row_one();
    scenario.forces[1].toe = 4;
    scenario.rolls[1].assault = [6, 5];
    scenario
}

pub fn assault_clock() -> LandClock {
    let mut clock = LandClock::default();
    loop {
        let r = clock.revision();
        match clock.required() {
            Required::DetermineInitiative => clock.resolve_initiative(r, Axis).unwrap(),
            Required::ChooseOrder(side) => clock.decide(r, side, Decision::First).unwrap(),
            Required::Host(Work::CloseAssault) => return clock,
            Required::Host(work) => clock.complete(r, work).unwrap(),
            _ => unreachable!("expected first Axis assault"),
        }
    }
}

/// Private host recording. Never pass this or the settlement to either policy.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Record {
    pub start: Fixture,
    pub decision: Option<(View, Order)>,
    pub result: Result<Settlement, Stop>,
    pub clock: LandClock,
    pub live: [Force; 2],
}

impl Fixture {
    pub fn input(&self) -> Input<'static> {
        Input {
            eligible: true,
            prior: self.prior,
            edition: self.edition,
            rolls: self.rolls,
            traces: [&["B1221", "B1220"], &["B1222", "B1223", "B1224"]],
            withdrawal: &["B1223", "B1224"],
        }
    }

    fn run(&self, choose: impl FnOnce(&View) -> Option<Order>) -> Option<Record> {
        let mut clock = assault_clock();
        let mut live = self.forces.clone();
        let mut decision = None;
        let result = match Assault::open(&mut clock, &mut live, self.input()) {
            Err(stop) => Err(stop),
            Ok(mut combat) => {
                if let Some(mut seat) = combat.seat(Commonwealth) {
                    let order = choose(seat.view())?;
                    if !seat.submit(order) {
                        return None;
                    }
                    decision = Some((seat.view().clone(), order));
                }
                combat.settle()
            }
        };
        Some(Record {
            start: self.clone(),
            decision,
            result,
            clock,
            live,
        })
    }

    pub fn play(&self, budget: u8) -> Record {
        self.run(|view| Some(policy::defend(view, budget))).unwrap()
    }
}

impl Record {
    pub fn replay_matches(&self) -> bool {
        self.start
            .run(|_| self.decision.as_ref().map(|(_, order)| *order))
            .as_ref()
            == Some(self)
    }

    pub fn plans(&self) -> Option<[policy::Plan; 2]> {
        let settlement = self.result.as_ref().ok()?;
        let axis = settlement.settled_view(Axis);
        let commonwealth = settlement.settled_view(Commonwealth);
        Some([
            policy::attacker(&axis, &commonwealth.own.hex),
            policy::defender(&commonwealth),
        ])
    }
}

#[cfg(not(test))]
fn main() {
    println!("Private host practice. Plans are advisory only.");
    for (fixture, budget) in [
        (row_one(), 10),
        (row_one(), 20),
        (row_four(), 0),
        (row_four(), 10),
        (row_four(), 20),
    ] {
        let record = fixture.play(budget);
        assert!(record.replay_matches());
        let result = record.result.as_ref().unwrap();
        let defender = result.settled_view(Commonwealth);
        println!(
            "Budget {budget}%, withdrew {} to {}, {} TOE, {} CP spent, cohesion {}, {:?}, plans {:?}, replay matched",
            result.withdrawn, defender.own.hex, defender.own.toe,
            defender.own.ledger.spent_half_cp() / 2, defender.cohesion(),
            defender.own.marker, record.plans().unwrap(),
        );
    }
}
