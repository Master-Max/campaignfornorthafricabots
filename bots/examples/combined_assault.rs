//! Private host rehearsal of engine/fixtures/combined-assault.md. Synthetic
//! turn 31 Clear attack, detailed shared dumps, Axis then Commonwealth.
//! Stop at the §15.79 reading. No assault casualties, markers or clock step.

#[allow(dead_code)]
#[path = "armor.rs"]
mod practice;

use cna_engine::{
    allowance::Allowance,
    armor::{self, Exchange},
    assault::{Audit, Rolls, Setup, Stop, Support, View},
    assault_chart::Edition,
    calendar::CampaignDate,
    Side::{Axis, Commonwealth},
};
use practice::ACTORS;

pub mod policy {
    pub use super::practice::policy::{Bot, Priority};
    use cna_engine::{
        ammo::{Assault, Fire},
        armor::{Order, View},
        assault,
        assault_chart::Loss,
    };

    /// The foot battalion is already committed. Apply the armor policy to
    /// the owner's free budget, leaving the actual shared dump untouched.
    pub fn commit(bot: Bot, view: &View, foot: u8, reserve: u32) -> Option<Order> {
        let mut budget = view.clone();
        let infantry = u32::from(foot) * Fire::CloseAssault(Assault::Infantry).rate();
        budget.own.dump = budget
            .own
            .dump
            .checked_sub(infantry)?
            .saturating_sub(reserve);
        bot.commit(&budget)
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Plan {
        ReviewLoss,
        RequestAmmo,
        Hold,
    }

    /// Advisory only. Compare stock with another assault of this size.
    pub fn plan(view: &assault::View) -> Plan {
        if view.loss != Loss::Percent(0) {
            Plan::ReviewLoss
        } else if view.own.dump_remaining < view.own.assault_ammo {
            Plan::RequestAmmo
        } else {
            Plan::Hold
        }
    }
}

use policy::{Bot, Priority};

/// All inputs are fixed before either seat acts. Stage 91, serial 7 and
/// foot CPA 8 are synthetic. Only the host sees the two sets of rolls.
pub struct Host {
    setup: Setup,
    fire: [Option<[u8; 2]>; 2],
    rolls: [Rolls; 2],
}

impl Host {
    pub fn new(dumps: [u32; 2], axis_pair: [u8; 2]) -> Self {
        Self::with_pairs(dumps, [axis_pair, [6, 6]])
    }

    /// Host-only variation. Freeze both assault pairs before assignment.
    pub fn with_pairs(dumps: [u32; 2], pairs: [[u8; 2]; 2]) -> Self {
        // Reuse the dated tank profiles and identities from §14 practice.
        let mut patch = practice::start(dumps);
        let [axis, cw] = ACTORS.map(|actor| patch.seat(actor).unwrap().view());
        let foot = |id: &str, hex: &str, cpa| Support {
            infantry_id: id.into(),
            hex: hex.into(),
            toe: 8,
            maximum: 8,
            offense: 3,
            defense: 3,
            basic_morale: 0,
            infantry_cp: Allowance::new(91, 8, 0).unwrap(),
            tank_cp: Allowance::new(91, cpa, 0).unwrap(),
        };
        let setup = Setup {
            serial: axis.serial,
            phasing: axis.phasing,
            actors: ACTORS.map(str::to_owned),
            date: CampaignDate::from_turn(31).unwrap(),
            edition: Edition::September1979,
            support: [foot("03", &axis.own.hex, 25), foot("04", &cw.own.hex, 15)],
            tanks: [axis.own, cw.own],
        };
        Self {
            setup,
            fire: practice::ROLLS,
            rolls: pairs.map(|assault| Rolls {
                morale: [3, 3],
                assault,
            }),
        }
    }

    pub fn play(self, priorities: [Priority; 2], reserves: [u32; 2]) -> Result<Record, Stop> {
        let mut exchange = self.setup.exchange()?;
        let bots = [0, 1].map(|i| Bot {
            owner: [Axis, Commonwealth][i],
            priority: priorities[i],
        });
        for (i, actor) in self.setup.actors.iter().enumerate() {
            let mut seat = exchange.seat(actor).map_err(Stop::Armor)?;
            let order = policy::commit(
                bots[i],
                &seat.view(),
                self.setup.support[i].toe,
                reserves[i],
            )
            .ok_or(Stop::InsufficientAmmo)?;
            seat.submit(order).map_err(Stop::Armor)?;
        }
        let required = exchange.rolls_required().map_err(Stop::Armor)?;
        exchange.resolve(self.dice(required)).map_err(Stop::Armor)?;
        for (actor, bot) in self.setup.actors.iter().zip(bots) {
            let mut seat = exchange.seat(actor).map_err(Stop::Armor)?;
            if let Some(choice) = bot.allocate(&seat.view()) {
                seat.allocate(choice).map_err(Stop::Armor)?;
            }
        }
        self.finish(exchange)
    }

    fn dice(&self, required: [bool; 2]) -> [Option<[u8; 2]>; 2] {
        [0, 1].map(|i| self.fire[i].filter(|_| required[i]))
    }

    fn finish(self, exchange: Exchange) -> Result<Record, Stop> {
        // audit() requires both owners to be finished. Retain even on a
        // later chart stop, since resolve consumes the live exchange.
        let armor = exchange.audit().ok_or(Stop::Pending)?;
        let result = self.setup.resolve(exchange, self.rolls);
        Ok(Record {
            host: self,
            armor,
            result,
        })
    }
}

pub struct Record {
    host: Host,
    armor: armor::Audit,
    result: Result<Audit, Stop>,
}

impl Record {
    /// Host only. The stored result stays immutable after play.
    pub fn audit(&self) -> Result<&Audit, Stop> {
        self.result.as_ref().map_err(|stop| *stop)
    }

    /// Route the provisional receipt by the actor bound to the original seat.
    pub fn receipt(&self, actor: &str) -> Option<View> {
        let i = self.host.setup.actors.iter().position(|a| a == actor)?;
        Some(self.result.as_ref().ok()?.view([Axis, Commonwealth][i]))
    }

    /// Compare with the original host inputs, including equivalent rolls.
    /// Engine replay alone checks consistency with the *supplied* rolls.
    pub fn verify(&self, candidate: &Audit) -> Result<Audit, Stop> {
        if candidate.rolls != self.host.rolls || candidate.armor != self.armor {
            return Err(Stop::InvalidReplay);
        }
        self.host.setup.replay(candidate)
    }

    pub fn replay_matches(&self) -> bool {
        match &self.result {
            Ok(audit) => self.verify(audit).as_ref() == Ok(audit),
            Err(stop) => {
                let Ok(exchange) = self.host.setup.exchange() else {
                    return false;
                };
                let Ok(settled) = exchange.replay(&self.armor) else {
                    return false;
                };
                self.host.setup.resolve(settled, self.host.rolls) == Err(*stop)
            }
        }
    }
}

#[cfg(not(test))]
fn main() {
    use Priority::*;
    println!("Private host trace through §15.79, Axis then Commonwealth");
    for (dumps, priorities, reserves) in [
        ([18, 18], [KeepAssault, KeepFire], [0, 0]),
        ([18, 18], [KeepFire, KeepAssault], [0, 0]),
        ([18, 32], [Split, Split], [3, 0]),
    ] {
        let record = Host::new(dumps, [3, 4]).play(priorities, reserves).unwrap();
        assert!(record.replay_matches());
        let audit = record.audit().unwrap();
        println!(
            "Orders {:?}, losses {:?}, column {}, replay matched",
            audit.armor.orders,
            audit.armor.allocations,
            audit.column.chart_column()
        );
        for actor in ACTORS {
            let view = record.receipt(actor).unwrap();
            println!(
                "{actor} raw {}, ammo left {}, {:?}, plan {:?}",
                view.own.raw,
                view.own.dump_remaining,
                view.loss,
                policy::plan(&view)
            );
        }
    }
}
